//! A whole run played as a careful crew of one would, to check that the
//! money works: from nothing in the purse, each round's plane is stopped by
//! arresting wires laid while the deck waits, the cable for them bought by
//! the spool at the shop when the crew runs short, or for a plane with no
//! hook by nets hung between poles bought there, through the carrier's
//! seven planes and on the supercarrier to the jumbo jet twice. Every plane is
//! caught, the purse never pays for what it cannot afford, and the cable
//! costs something without eating the pay.
//!
//! `cargo test --release --test economy -- --nocapture` prints the run.

use engine::prelude::*;
use landho::{Event, FIRE, Item, PLAYER, Phase, Plunger, Ship, TIE, Tuning, World};

fn fly(world: &mut World, frames: u32, mut pilot: impl FnMut(&mut World) -> Input) -> Vec<(u32, Event)> {
    let mut events = Vec::new();
    for _ in 0..frames {
        let input = pilot(world);
        let mut step = Vec::new();
        world.step(&input, &mut step);
        if let Err(problem) = world.check_invariants() {
            panic!("frame {}: {problem}", world.frame);
        }
        let over = step.iter().any(|event| matches!(event, Event::Caught { .. } | Event::Lost));
        events.extend(step.into_iter().map(|event| (world.frame, event)));
        if over {
            break;
        }
    }
    events
}

fn has(events: &[(u32, Event)], wanted: impl Fn(&Event) -> bool) -> bool {
    events.iter().any(|(_, event)| wanted(event))
}

const A: Input = Input {
    a: true,
    ..Input::NONE
};

fn tap(world: &mut World, presses: &[Input]) -> Vec<(u32, Event)> {
    let mut events = Vec::new();
    for press in presses {
        events.extend(fly(world, 1, |_| *press));
        events.extend(fly(world, 1, |_| Input::NONE));
    }
    events
}

fn stand_at(world: &mut World, at: Vec3) {
    world.physics.place(PLAYER, vec3(at.x, at.y, 10.0), Turn3::NONE);
    world.physics.set_velocity(PLAYER, Vec3::ZERO);
    fly(world, 2, |_| Input::NONE);
}

fn aim_at(world: &mut World, target: Vec3) {
    for _ in 0..30 {
        let gap = target - world.eye(0);
        world.crew[0].heading = trig::atan2(gap.y, gap.x);
        world.crew[0].tilt = -trig::atan2(gap.z, gap.ground().length());
    }
}

/// The ring of the ship the run is on at `x`, on side `side`: -1 port, 1
/// starboard. Across the stern, `x` is 6 and the rings are those 110 out.
fn ring(world: &World, x: f32, side: f32) -> Vec3 {
    let found = (world.ship.rings().into_iter())
        .filter(|(_, at, _)| at.x == x && at.y * side > 100.0)
        .min_by(|a, b| a.1.y.abs().total_cmp(&b.1.y.abs()));
    found.unwrap_or_else(|| panic!("no ring at {x} on side {side}")).1
}

/// Seat 0 lays a wire across the deck at `x`.
fn lay_wire(world: &mut World, x: f32) {
    let (port, starboard) = (ring(world, x, -1.0), ring(world, x, 1.0));
    stand_at(world, vec3((x - 30.0).max(40.0), -40.0, 0.0));
    aim_at(world, port + vec3(0.0, 0.0, 4.0));
    let mut events = fly(world, 30, |world| {
        if world.crew[0].plunger == Plunger::Held { Input::NONE.holding(FIRE) } else { Input::NONE }
    });
    aim_at(world, starboard + vec3(0.0, 0.0, 4.0));
    let mut shot = false;
    events.extend(fly(world, 40, |_| {
        let input = if shot { Input::NONE } else { Input::NONE.holding(TIE) };
        shot = true;
        input
    }));
    assert!(has(&events, |event| matches!(event, Event::TiedAcross { .. })), "no wire at {x}: {events:?}");
}

/// Seat 0 buys `count` rows of rings at the shop, which go in at once.
fn buy_rows(world: &mut World, count: u32) {
    let computer = world.ship.computer_at();
    stand_at(world, computer + vec3(8.0, -18.0, 0.0));
    let row = Item::ALL.iter().position(|item| *item == Item::RingRow).expect("sold");
    let mut presses = vec![A];
    presses.extend(std::iter::repeat_n(Input { down: true, ..Input::NONE }, row));
    presses.extend(std::iter::repeat_n(A, count as usize));
    presses.push(Input { b: true, ..Input::NONE });
    let (money, rows) = (world.money, world.rows);
    tap(world, &presses);
    assert_eq!(world.rows, rows + count);
    assert_eq!(world.money, money - count * world.tuning.row_price, "the purse paid for it");
}

/// The rows of rings the deck needs for wires at each of `wires`.
fn rows_for(world: &World, wires: &[f32]) -> u32 {
    let rows = world.ship.ring_rows();
    (wires.iter())
        .map(|x| rows.iter().position(|row| row.iter().any(|(_, at, _)| at.x == *x)).expect("a row there") as u32 + 1)
        .max()
        .unwrap_or(0)
}

/// Seat 0 buys `spools` spools of cable and waits for them.
fn buy_cable(world: &mut World, spools: u32) {
    let computer = world.ship.computer_at();
    stand_at(world, computer + vec3(8.0, -18.0, 0.0));
    let row = Item::ALL.iter().position(|item| *item == Item::Cable).expect("sold");
    let mut presses = vec![A];
    presses.extend(std::iter::repeat_n(Input { down: true, ..Input::NONE }, row));
    presses.extend(std::iter::repeat_n(A, spools as usize));
    presses.push(Input { b: true, ..Input::NONE });
    let money = world.money;
    tap(world, &presses);
    assert_eq!(world.money, money - spools * world.tuning.cable_price, "the purse paid for it");
    let mut events = Vec::new();
    while !has(&events, |event| matches!(event, Event::Delivered { .. })) || world.supply.is_some() {
        events.extend(fly(world, 1, |_| Input::NONE));
        assert!(events.len() < 3000 && world.frame < 1_000_000, "no delivery");
        if world.orders.is_empty() && world.supply.is_none() {
            break;
        }
    }
}

/// Where each round's wires go, by its plane: across the stern for the
/// bomber, whose hook comes down past the side rings' first.
fn wires_for(plane: &str) -> Vec<f32> {
    match plane {
        "turboprop" => vec![100.0, 225.0],
        "cargo" => vec![100.0, 225.0, 350.0],
        "heavy" => vec![100.0, 225.0, 350.0, 475.0],
        "bomber" => vec![100.0, 225.0, 350.0, 475.0, 600.0],
        // The biplane, bare-handed: the rope tied to its hook; the planes
        // with no hook, nets.
        "biplane" | "pusher" | "hopper" | "interceptor" | "airliner" | "jumbo" => vec![],
        _ => vec![100.0],
    }
}

/// How many nets each round's plane needs: those with no hook.
fn nets_for(plane: &str) -> u32 {
    match plane {
        "interceptor" => 1,
        "airliner" => 2,
        "jumbo" => 3,
        _ => 0,
    }
}

/// Seat 0 buys `poles` poles and `nets` nets, waits for the crate, and
/// takes everything in it.
fn buy_nets(world: &mut World, poles: u32, nets: u32) {
    let computer = world.ship.computer_at();
    stand_at(world, computer + vec3(8.0, -18.0, 0.0));
    let down = Input { down: true, ..Input::NONE };
    let at = |item: Item| Item::ALL.iter().position(|it| *it == item).expect("sold");
    let mut presses = vec![A];
    presses.extend(std::iter::repeat_n(down, at(Item::Pole)));
    presses.extend(std::iter::repeat_n(A, poles as usize));
    presses.extend(std::iter::repeat_n(down, at(Item::Net) - at(Item::Pole)));
    presses.extend(std::iter::repeat_n(A, nets as usize));
    presses.push(Input { b: true, ..Input::NONE });
    let money = world.money;
    tap(world, &presses);
    let cost = poles * world.tuning.pole_price + nets * world.tuning.net_price;
    assert_eq!(world.money, money - cost, "the purse paid for it");
    let mut events = Vec::new();
    while world.supply.is_some() || !world.orders.is_empty() {
        events.extend(fly(world, 1, |_| Input::NONE));
        assert!(events.len() < 4000, "no delivery");
    }
    let goods: Vec<u32> = (world.goods.iter())
        .filter(|good| matches!(good.item, Item::Pole | Item::Net) && !good.planted)
        .map(|good| good.id)
        .collect();
    for id in goods {
        // Walking over one may take its neighbours too.
        if let Some(body) = world.physics.body(id) {
            let at = body.pos;
            stand_at(world, vec3(at.x, at.y + 4.0, 0.0));
        }
    }
    assert!(world.crew[0].nets >= nets, "the nets were taken");
}

/// Seat 0 pulls up every pole planted on the deck, to carry.
fn pull_up_poles(world: &mut World) {
    let feet: Vec<Vec3> = world.poles().map(|(_, foot)| foot).collect();
    for foot in feet {
        stand_at(world, foot + vec3(-11.0, 0.0, 0.0));
        world.crew[0].heading = 0.0;
        tap(world, &[A]);
    }
    assert_eq!(world.poles().count(), 0);
}

/// Seat 0 plants a pole either side of the plane's path at `x`, `wide` out,
/// and hangs a net between them.
fn hang(world: &mut World, x: f32, wide: f32) {
    let mut events = Vec::new();
    for (side, heading) in [(-1.0, 1.57), (1.0, -1.57)] {
        let back = Vec2::from_angle(heading) * 11.0;
        stand_at(world, vec3(x - back.x, side * wide - back.y, 0.0));
        world.crew[0].heading = heading;
        events.extend(tap(world, &[A, A]));
    }
    assert!(has(&events, |event| *event == Event::NetHung { seat: 0 }), "no net at {x}: {events:?}");
}

#[test]
fn a_whole_run_pays_for_its_cable_and_catches_every_plane() {
    let mut world = World::new(7, Tuning::default());
    assert_eq!((world.money, world.cable), (0, world.tuning.start_cable));
    let (mut spent, mut earned) = (0, 0);
    // Every plane of the run, and the last one again.
    let rounds = world.tuning.run.len() + world.tuning.big_run.len() + 1;
    for _ in 0..rounds {
        assert_eq!(world.phase, Phase::Waiting);
        let round = world.round;
        let plane = world.flying().0.name;
        let wires = wires_for(plane);
        let short = (wires.len() as u32).saturating_sub(world.cable);
        let spool = world.tuning.cable_spool.max(1);
        let spools = short.div_ceil(spool);
        assert!(
            world.money >= spools * world.tuning.cable_price,
            "round {round}: ${} cannot pay for {spools} spools",
            world.money
        );
        if spools > 0 {
            buy_cable(&mut world, spools);
            spent += spools * world.tuning.cable_price;
        }
        let rows = rows_for(&world, &wires).saturating_sub(world.rows);
        assert!(world.money >= rows * world.tuning.row_price, "round {round}: cannot pay for {rows} rows");
        if rows > 0 {
            buy_rows(&mut world, rows);
            spent += rows * world.tuning.row_price;
        }
        for x in &wires {
            lay_wire(&mut world, *x);
        }
        let nets = nets_for(plane);
        if nets > 0 {
            pull_up_poles(&mut world);
            let poles = (2 * nets).saturating_sub(world.crew[0].poles);
            let cost = poles * world.tuning.pole_price + nets * world.tuning.net_price;
            assert!(world.money >= cost, "round {round}: ${} cannot pay ${cost} for nets", world.money);
            buy_nets(&mut world, poles, nets);
            spent += cost;
            let wide = match world.ship {
                Ship::Carrier | Ship::Patrol => 100.0,
                Ship::Supercarrier => 200.0,
            };
            for x in [300.0, 600.0, 900.0].into_iter().take(nets as usize) {
                hang(&mut world, x, wide);
            }
        }
        let button = world.ship.button_at();
        stand_at(&mut world, button + vec3(-14.0, -10.0, 0.0));
        tap(&mut world, &[A]);
        assert_eq!(world.phase, Phase::Prep);
        let clear = match world.ship {
            Ship::Carrier | Ship::Patrol => vec3(900.0, -140.0, 0.0),
            Ship::Supercarrier => vec3(1000.0, -240.0, 0.0),
        };
        let rope = wires.is_empty() && nets == 0;
        stand_at(&mut world, if rope { vec3(520.0, 66.0, 0.0) } else { clear });
        let events = fly(&mut world, 3000, |world| {
            if rope && !world.crew[0].tied && world.can_tie(0) { A } else { Input::NONE }
        });
        let paid = events.iter().find_map(|(_, event)| match event {
            Event::Caught { paid, .. } => Some(*paid),
            _ => None,
        });
        let Some(paid) = paid else {
            panic!("round {round}, the {plane}, was lost with {} wires and {nets} nets", wires.len());
        };
        earned += paid;
        println!(
            "round {round:>2} {:<12} {plane:<10} {} wires, {nets} nets, {spools} spools, {rows} rows: paid ${paid:>5}, purse ${:>6}, cable {}",
            world.ship.name(),
            wires.len(),
            world.money,
            world.cable
        );
        let results = world.tuning.results_frames + 2;
        fly(&mut world, results, |_| Input::NONE);
    }
    assert_eq!(world.ship, Ship::Supercarrier);
    // The cable and the rings cost something, and far less than the run earned.
    println!("earned ${earned}, spent ${spent} on cable, rings, poles and nets");
    assert!(spent > 0 && spent * 4 < earned, "spent {spent} of {earned}");
}
