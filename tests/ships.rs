//! The ships: a run starts on the carrier and, once it has flown the
//! carrier's planes, moves on to the supercarrier, a longer and wider deck
//! with its island, button, shop and yellow square out to starboard and more
//! rings, for the airliner and the jumbo jet; a run that ends starts again on
//! the carrier. What the crew bought comes along.
//!
//! `cargo test --release --test ships -- --nocapture --ignored` prints what
//! stops each of the supercarrier's planes.

use engine::prelude::*;
use landho::{
    Chute, Event, FIRE, Item, PLANE, PLAYER, Phase, Plunger, SPOTS, Ship, TIE, Tuning, World,
};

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

fn ending(events: &[(u32, Event)]) -> Option<Event> {
    (events.iter()).find_map(|(_, event)| matches!(event, Event::Caught { .. } | Event::Lost).then(|| event.clone()))
}

const A: Input = Input {
    a: true,
    ..Input::NONE
};

/// A run of one plane on the carrier and `big` on the supercarrier, with
/// the numbers these tests were tuned with.
fn tuned(start: &str, big: &[&str]) -> Tuning {
    let mut tuning = Tuning {
        start: start.to_string(),
        run: vec!["biplane".to_string()],
        big_run: big.iter().map(|name| name.to_string()).collect(),
        start_money: 20_000,
        start_cable: 8,
        start_rows: 99,
        wire_brake: 5.0,
        wire_soft: 40.0,
        wire_payout: 260.0,
        wire_snag: 14.0,
        chute_drag: 1.8,
        chute_speed: 200.0,
        chute_open: 100.0,
        chute_least: 0.25,
        island_hit: 0.35,
        island_scrape: 0.3,
        ..Tuning::default()
    };
    (tuning.biplane.mass, tuning.biplane.speed, tuning.biplane.value) = (10.0, 200.0, 1000);
    tuning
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

/// A world on the supercarrier, waiting at its button before its first
/// round: the carrier's one plane flown and lost, untouched.
fn aboard(big: &[&str]) -> (World, Vec<(u32, Event)>) {
    let mut world = World::new(1, tuned("deck", big));
    let button = world.ship.button_at();
    stand_at(&mut world, button + vec3(-14.0, -10.0, 0.0));
    fly(&mut world, 1, |_| A);
    assert_eq!(world.phase, Phase::Prep);
    stand_at(&mut world, vec3(900.0, -140.0, 0.0));
    let mut events = fly(&mut world, 2400, |_| Input::NONE);
    assert_eq!(ending(&events), Some(Event::Lost));
    events.extend(fly(&mut world, 242, |_| Input::NONE));
    assert_eq!((world.round, world.phase), (2, Phase::Waiting));
    (world, events)
}

#[test]
fn a_run_moves_to_the_supercarrier_after_the_carriers_planes_and_back_when_it_ends() {
    let (mut world, events) = aboard(&["airliner"]);
    assert!(has(&events, |event| *event == Event::Moved { ship: Ship::Supercarrier }), "{events:?}");
    assert_eq!(world.ship, Ship::Supercarrier);
    assert_eq!(world.banner(0).as_deref(), Some("THE SUPERCARRIER. ROUND 2 NEXT"));
    // Its deck, island, button and shop are bodies where it has them.
    let deck = world.physics.body(landho::DECK).expect("a deck");
    assert!((deck.pos.x - 900.0).abs() < 0.1, "{deck:?}");
    let island = world.physics.body(landho::ISLAND).expect("an island");
    assert!((island.pos.y - 225.0).abs() < 0.1, "{island:?}");
    let rings = world.ship.rings();
    assert!(rings.len() > 30 && rings.iter().all(|(id, _, _)| world.physics.body(*id).is_some()));
    assert!(rings.iter().any(|(_, at, _)| at.x > 1600.0));
    // The player is at their start, and presses the button where it stands
    // now; the second round flies the airliner.
    assert!((world.player(0).pos - SPOTS[0]).ground().length() < 30.0, "{:?}", world.player(0).pos);
    let button = world.ship.button_at();
    assert!((button.y - 190.0).abs() < 0.1);
    stand_at(&mut world, button + vec3(-14.0, -10.0, 0.0));
    assert!(world.can_press(0));
    fly(&mut world, 1, |_| A);
    assert_eq!(world.phase, Phase::Prep);
    assert_eq!(world.flying().0.name, "airliner");
    stand_at(&mut world, vec3(900.0, -230.0, 0.0));
    // Untouched, it is lost off the longer deck's bow; two more lost end the
    // run, which starts again on the carrier.
    world.lost = 2;
    let events = fly(&mut world, 2400, |_| Input::NONE);
    assert_eq!(ending(&events), Some(Event::Lost));
    let events = fly(&mut world, 242, |_| Input::NONE);
    assert!(has(&events, |event| *event == Event::Moved { ship: Ship::Carrier }), "{events:?}");
    assert_eq!((world.ship, world.round), (Ship::Carrier, 1));
    let deck = world.physics.body(landho::DECK).expect("a deck");
    assert!((deck.pos.x - 600.0).abs() < 0.1, "{deck:?}");
    assert!(world.physics.body(landho::ship::FIRST_RING + 30).is_none());
}

#[test]
fn the_shop_and_the_supply_helicopter_work_at_their_places_on_the_supercarrier() {
    let (mut world, _) = aboard(&["airliner"]);
    let computer = world.ship.computer_at();
    stand_at(&mut world, computer + vec3(8.0, -18.0, 0.0));
    assert!(world.can_shop(0));
    let presses = [A, Input::NONE, A, Input::NONE, Input { b: true, ..Input::NONE }];
    let mut events = Vec::new();
    for press in presses {
        events.extend(fly(&mut world, 1, |_| press));
    }
    assert!(has(&events, |event| *event == Event::Bought { seat: 0, item: Item::Anchor }));
    let mut events = Vec::new();
    for _ in 0..900 {
        events.extend(fly(&mut world, 1, |_| Input::NONE));
        if has(&events, |event| matches!(event, Event::Delivered { .. })) {
            break;
        }
    }
    let good = world.goods.first().expect("the anchor is on the deck");
    let at = world.physics.body(good.id).expect("a body").pos;
    assert!((at - world.ship.pad_at()).ground().length() < 20.0, "{at:?}");
}

#[test]
fn what_the_crew_bought_on_the_carrier_comes_along() {
    let mut world = World::new(1, tuned("deck", &["airliner"]));
    world.crew[0].poles = 1;
    stand_at(&mut world, vec3(400.0, -100.0, 0.0));
    world.crew[0].heading = 0.0;
    fly(&mut world, 1, |_| A);
    let (pole, foot) = world.poles().next().expect("planted");
    let button = world.ship.button_at();
    stand_at(&mut world, button + vec3(-14.0, -10.0, 0.0));
    fly(&mut world, 1, |_| A);
    stand_at(&mut world, vec3(900.0, -140.0, 0.0));
    fly(&mut world, 2400, |_| Input::NONE);
    fly(&mut world, 242, |_| Input::NONE);
    assert_eq!(world.ship, Ship::Supercarrier);
    assert_eq!(world.poles().next(), Some((pole, foot)));
}

/// The supercarrier's ring at `x` on side `side`, -1 port and 1 starboard.
fn ring(world: &World, x: f32, side: f32) -> Vec3 {
    let found = world.ship.rings().into_iter().find(|(_, at, _)| at.x == x && at.y * side > 200.0);
    found.unwrap_or_else(|| panic!("no ring at {x} on side {side}")).1
}

/// Seat 0 lays a wire across the supercarrier at `x`, from the middle of its
/// deck: the plunger into the port ring and its line across to the
/// starboard one.
fn lay_wire(world: &mut World, x: f32) {
    let (port, starboard) = (ring(world, x, -1.0), ring(world, x, 1.0));
    stand_at(world, vec3(x - 30.0, -40.0, 0.0));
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

/// How plane `plane` does on the supercarrier with wires at `wires` and
/// `chutes` parachutes on its tail: its end and where it stopped.
fn try_with(plane: &str, wires: &[f32], chutes: usize) -> (Option<Event>, f32, usize) {
    let (mut world, _) = aboard(&[plane]);
    for x in wires {
        lay_wire(&mut world, *x);
    }
    let button = world.ship.button_at();
    stand_at(&mut world, button + vec3(-14.0, -10.0, 0.0));
    fly(&mut world, 1, |_| A);
    stand_at(&mut world, vec3(1000.0, -240.0, 0.0));
    let mut stopped = 0.0;
    let events = fly(&mut world, 2400, |world| {
        if world.phase == Phase::Catch && world.chutes.is_empty() && chutes > 0 {
            let tail = world.flying().0.hook + vec3(0.0, 0.0, 14.0);
            for index in 0..chutes {
                world.chutes.push(Chute {
                    to: PLANE,
                    at: tail + vec3(0.0, index as f32 * 4.0, 0.0),
                    open: false,
                    behind: vec3(-1.0, 0.0, 0.0),
                    pull: 0.0,
                });
            }
        }
        if let Some(plane) = world.plane() {
            stopped = plane.pos.x;
        }
        Input::NONE
    });
    let snagged = events.iter().filter(|(_, event)| matches!(event, Event::Snagged { .. })).count();
    (ending(&events), stopped, snagged)
}

const WIRES: [f32; 8] = [100.0, 225.0, 350.0, 475.0, 600.0, 850.0, 975.0, 1100.0];

#[test]
fn the_airliner_and_the_jumbo_are_lost_bare_and_held_by_wires() {
    for plane in ["airliner", "jumbo"] {
        let (bare, stopped, _) = try_with(plane, &[], 0);
        assert_eq!(bare, Some(Event::Lost), "{plane} bare stopped at {stopped}");
    }
    // The airliner takes four wires, the jumbo seven: one fewer loses each.
    for (plane, enough) in [("airliner", 4), ("jumbo", 7)] {
        let (end, stopped, snagged) = try_with(plane, &WIRES[..enough - 1], 0);
        assert_eq!(end, Some(Event::Lost), "{plane}, {} wires: at {stopped}, {snagged} snagged", enough - 1);
        let (end, stopped, snagged) = try_with(plane, &WIRES[..enough], 0);
        assert!(matches!(end, Some(Event::Caught { .. })), "{plane}, {enough} wires: {end:?} at {stopped}, {snagged} snagged");
    }
    // Or parachutes: two on the airliner, four on the jumbo.
    let (end, _, _) = try_with("airliner", &[], 2);
    assert!(matches!(end, Some(Event::Caught { .. })), "{end:?}");
    let (end, _, _) = try_with("jumbo", &[], 4);
    assert!(matches!(end, Some(Event::Caught { .. })), "{end:?}");
}

/// What stops each of the supercarrier's planes: wires alone, chutes alone.
#[test]
#[ignore]
fn what_stops_the_supercarriers_planes() {
    for plane in ["airliner", "jumbo"] {
        for count in 0..=8 {
            let (end, stopped, snagged) = try_with(plane, &WIRES[..count], 0);
            println!("{plane}, {count} wires: {end:?} at x {stopped:.0}, {snagged} snagged");
        }
        for count in [1, 2, 3, 4, 6, 8] {
            let (end, stopped, _) = try_with(plane, &[], count);
            println!("{plane}, {count} chutes: {end:?} at x {stopped:.0}");
        }
    }
}

/// Pictures of the supercarrier and its planes, for a person to look at:
/// `cargo test --release --test ships -- --ignored --nocapture pictures`
/// writes them in `out/shots`.
#[test]
#[ignore]
fn pictures() {
    std::fs::create_dir_all("out/shots").expect("a folder for the pictures");
    let shoot = |world: &World, name: &str| {
        let frame = render(world, Overlay::Off);
        frame.write_png(format!("out/shots/{name}.png"), 2).expect("a picture");
    };
    // The supercarrier's deck as the crew comes aboard, looking up it.
    let (mut world, _) = aboard(&["jumbo"]);
    stand_at(&mut world, vec3(260.0, -60.0, 0.0));
    aim_at(&mut world, vec3(900.0, 60.0, 10.0));
    fly(&mut world, 2, |_| Input::NONE);
    shoot(&world, "supercarrier_deck");
    // The jumbo coming in over the stern, and snagging seven wires.
    for x in &WIRES[..7] {
        lay_wire(&mut world, *x);
    }
    let button = world.ship.button_at();
    stand_at(&mut world, button + vec3(-14.0, -10.0, 0.0));
    fly(&mut world, 1, |_| A);
    stand_at(&mut world, vec3(420.0, -235.0, 0.0));
    let (mut approach, mut snagged, mut stopped) = (false, false, false);
    fly(&mut world, 3000, |world| {
        if let Some((pos, speed)) = world.plane().map(|plane| (plane.pos, plane.vel.length())) {
            if !approach && world.phase == Phase::Approach && pos.x > -260.0 {
                aim_at(world, pos);
                shoot(world, "jumbo_approach");
                approach = true;
            }
            if !snagged && world.wires.len() >= 3 {
                aim_at(world, pos);
                shoot(world, "jumbo_wires");
                snagged = true;
            }
            if !stopped && world.phase == Phase::Catch && speed < 8.0 {
                world.physics.place(PLAYER, vec3(pos.x - 330.0, -170.0, 10.0), Turn3::NONE);
                aim_at(world, pos);
                shoot(world, "jumbo_stopped");
                stopped = true;
            }
        }
        Input::NONE
    });
}
