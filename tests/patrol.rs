//! The patrol boat: chosen at the shop for nothing before a run's first
//! round, a tiny deck with one mount, no rings, and a mast any line holds
//! fast to; its own small planes, which pay more; and the way back to the
//! carrier.
//!
//! `cargo test --release --test patrol -- --nocapture --ignored` prints how
//! each of its planes fares.

use engine::prelude::*;
use landho::models::PLANES;
use physics::prelude::NewJoint3;
use landho::{
    BAR, Chute, DECK, Event, FIRE, ISLAND, Item, PLANE, PLAYER, Phase, Plunger, SEATS, Ship, TIE_IDS,
    Tuning, Upgrade, World,
};

const A: Input = Input { a: true, ..Input::NONE };

fn fly(world: &mut World, frames: u32, mut pilot: impl FnMut(&mut World) -> Input) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..frames {
        let input = pilot(world);
        let mut step = Vec::new();
        world.step(&input, &mut step);
        if let Err(problem) = world.check_invariants() {
            panic!("frame {}: {problem}", world.frame);
        }
        let over = step.iter().any(|event| matches!(event, Event::Caught { .. } | Event::Lost));
        events.extend(step);
        if over {
            break;
        }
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
        world.crew[0].tilt =
            (-trig::atan2(gap.z, gap.ground().length())).clamp(-world.tuning.tilt_up, world.tuning.tilt_down);
    }
}

/// Seat 0 opens the shop and takes the row that changes ships.
fn change_ships(world: &mut World) -> Vec<Event> {
    let computer = world.ship.computer_at();
    stand_at(world, computer + vec3(8.0, -18.0, 0.0));
    let up = Input { up: true, ..Input::NONE };
    let rows_up = Item::ALL.len() - Item::ALL.iter().position(|it| *it == Item::Ship).expect("a row");
    let mut presses = vec![A];
    presses.extend(std::iter::repeat_n(up, rows_up));
    presses.push(A);
    let mut events = Vec::new();
    for press in presses {
        events.extend(fly(world, 1, |_| press));
        events.extend(fly(world, 1, |_| Input::NONE));
    }
    events
}

fn aboard(run: &[&str]) -> World {
    let tuning = Tuning {
        start: "deck".to_string(),
        ship: Ship::Patrol,
        boat_run: run.iter().map(|name| name.to_string()).collect(),
        ..Tuning::default()
    };
    let mut world = World::new(1, tuning);
    fly(&mut world, 5, |_| Input::NONE);
    world
}

#[test]
fn the_crew_changes_ships_at_the_shop_for_nothing_and_back() {
    let mut world = World::new(1, Tuning { start_money: 0, ..Tuning::default() });
    assert_eq!(world.ship, Ship::Carrier);
    let events = change_ships(&mut world);
    assert!(events.contains(&Event::Moved { ship: Ship::Patrol }), "{events:?}");
    assert_eq!((world.ship, world.money), (Ship::Patrol, 0));
    assert!(world.crew[0].shop.is_none());
    assert!(world.ship.over_deck(world.player(0).pos));
    assert!(world.rings().is_empty() && world.all_rows());
    assert_eq!(world.name(ISLAND), "MAST");
    let events = change_ships(&mut world);
    assert!(events.contains(&Event::Moved { ship: Ship::Carrier }), "{events:?}");
    // Past the first round there is no going back.
    world.round = 2;
    assert_eq!(world.refusal(Item::Ship), Some("ONLY BEFORE THE FIRST ROUND."));
    world.round = 1;
    world.set_down(Item::Boxes, vec3(300.0, 60.0, 0.0)).expect("there is room");
    assert_eq!(world.refusal(Item::Ship), Some("NOT WITH YOUR THINGS ON THE DECK."));
}

#[test]
fn everything_on_the_boat_stands_on_its_deck_clear_of_every_plane_of_its_run() {
    let ship = Ship::Patrol;
    let mut places = vec![ship.button_at(), ship.computer_at(), ship.pad_at(), ship.island_box().0];
    places.extend(ship.mounts());
    places.extend(ship.spots());
    let tuning = Tuning::default();
    let mut wide = 0.0f32;
    for name in &tuning.boat_run {
        let model = PLANES.iter().find(|model| model.name == name).expect("a plane's name");
        wide = model.wing_points().iter().map(|point| point.y.abs()).fold(wide, f32::max);
    }
    for (index, at) in places.iter().enumerate() {
        assert!(ship.over_deck(*at), "{at:?}");
        assert!(at.y.abs() > wide + 5.0, "{at:?} is in the way of a wing {wide} out");
        for other in &places[..index] {
            assert!((*at - *other).ground().length() > 14.0, "{at:?} and {other:?}");
        }
    }
    assert_eq!(ship.mounts().len(), 1);
}

#[test]
fn a_round_on_the_boat_flies_its_own_planes_and_pays_more() {
    let mut world = aboard(&["biplane", "fighter"]);
    assert_eq!(BAR.line(&world.hints(0), Device::Keyboard), "button by the mast starts  LMB shoot");
    assert_eq!(world.banner(0).as_deref(), Some("PRESS THE BUTTON BY THE MAST"));
    assert_eq!(world.tuning.plane(2).0.name, "fighter");
    assert_eq!(world.tuning.ship_of(20), Ship::Patrol, "it stays aboard");
    let button = world.ship.button_at();
    stand_at(&mut world, button + vec3(-14.0, -10.0, 0.0));
    fly(&mut world, 1, |_| A);
    assert_eq!(world.phase, Phase::Prep);
    // Two parachutes on its tail stop the biplane on the short deck.
    let events = fly(&mut world, 2400, |world| {
        if world.phase == Phase::Catch && world.chutes.is_empty() {
            let at = world.flying().0.hook + vec3(0.0, 0.0, 14.0);
            for _ in 0..2 {
                world.chutes.push(Chute { to: PLANE, at, behind: vec3(-1.0, 0.0, 0.0), ..Chute::default() });
            }
        }
        Input::NONE
    });
    let paid = events.iter().find_map(|event| match event {
        Event::Caught { damage, paid } => Some((*damage, *paid)),
        _ => None,
    });
    let (damage, paid) = paid.unwrap_or_else(|| panic!("it is caught: {events:?}"));
    let most = world.tuning.biplane.value as f32 * world.tuning.boat_pay;
    assert!((paid as f32 - most * (1.0 - damage)).abs() < 2.0 && paid > world.tuning.biplane.value);
}

/// Seat 0 ties the mast to the plane's hook as it passes, and how that ends.
fn from_the_mast(name: &str) -> (World, Vec<Event>, f32) {
    let mut world = aboard(&[name]);
    let button = world.ship.button_at();
    stand_at(&mut world, button + vec3(-14.0, -10.0, 0.0));
    fly(&mut world, 1, |_| A);
    let mast = world.ship.island_box().0;
    stand_at(&mut world, vec3(mast.x - 60.0, 80.0, 0.0));
    aim_at(&mut world, vec3(mast.x, mast.y, 14.0));
    fly(&mut world, 40, |world| {
        if world.crew[0].plunger == Plunger::Held { Input::NONE.holding(FIRE) } else { Input::NONE }
    });
    assert_eq!(world.crew[0].plunger.stuck_to(), Some(ISLAND));
    assert!(world.holds(Some(ISLAND)) && !world.holds(Some(DECK)));
    let (mut far, mut tied) = (0.0f32, false);
    let events = fly(&mut world, 2400, |world| {
        let Some(plane) = world.plane().copied().filter(|_| world.phase == Phase::Catch) else {
            return Input::NONE;
        };
        far = far.max(plane.pos.x);
        // The line's other end clipped onto the hook as it passes, as one
        // shot at it does.
        let hook = world.hook().expect("a hook");
        let id = TIE_IDS.start;
        if world.ties.is_empty() && !tied && hook.x > 380.0 {
            let from = world.lines_on(PLAYER).next().expect("the plunger's line").to;
            let length = (hook - from).length() + 4.0;
            let line = NewJoint3::rope(ISLAND, from, Some(PLANE), hook, length);
            tied = world.physics.join(id, line);
            world.ties.push(id);
        }
        Input::NONE
    });
    (world, events, far)
}

#[test]
fn a_line_from_the_mast_to_the_plane_holds_it() {
    let (world, events, far) = from_the_mast("biplane");
    let caught = events.iter().any(|event| matches!(event, Event::Caught { .. }));
    assert!(caught, "{events:?}, {} strands, as far as {far}", world.strands.len());
}

#[test]
fn a_crew_of_six_starts_on_the_boat_and_is_brought_back_to_it() {
    let mut world = aboard(&["biplane"]);
    let none = [Input::NONE; SEATS];
    for _ in 0..5 {
        world.step_players(&none, &mut Vec::new());
        world.check_invariants().expect("it holds");
    }
    for seat in 0..SEATS {
        assert!(world.ship.over_deck(world.player(seat).pos), "seat {seat}");
    }
    // One in the sea is set down on the boat's own deck.
    world.physics.place(PLAYER, vec3(300.0, -190.0, -70.0), Turn3::NONE);
    let events = fly(&mut world, 3000, |_| Input::NONE);
    assert!(events.contains(&Event::Rescued { seat: 0 }), "{events:?}");
    assert!((world.player(0).pos - world.ship.spots()[0]).ground().length() < 40.0);
}

#[test]
fn the_boats_one_mount_takes_one_upgrade() {
    let mut world = World::new(1, Tuning::default());
    world.fittings.owned = vec![Upgrade::Harpoon, Upgrade::Winch];
    change_ships(&mut world);
    assert_eq!(world.on_mount(0), Some(Upgrade::Harpoon));
    assert_eq!(world.mount_with(Upgrade::Winch), None);
}

/// Pictures of the boat, to look at, in `out/shots`.
#[test]
#[ignore = "pictures, for a person to look at"]
fn pictures() {
    std::fs::create_dir_all("out/shots").expect("a folder for the pictures");
    let shoot = |world: &World, name: &str| {
        render(world, Overlay::Off).write_png(format!("out/shots/{name}.png"), 1).expect("a picture");
    };
    let mut world = aboard(&["biplane"]);
    shoot(&world, "boat_start");
    stand_at(&mut world, vec3(40.0, -60.0, 0.0));
    aim_at(&mut world, vec3(400.0, 40.0, 40.0));
    shoot(&world, "boat_deck");
}

#[test]
#[ignore = "a measure: cargo test --release --test patrol -- --nocapture --ignored"]
fn measure_the_boats_planes_from_the_mast_and_by_chutes() {
    for name in Tuning::default().boat_run {
        let hooked = PLANES.iter().any(|model| model.name == name && model.hooked);
        let end = |events: &[Event]| {
            events.iter().find_map(|event| match event {
                Event::Caught { damage, paid } => Some(format!("caught {:.0}% ${paid}", damage * 100.0)),
                Event::Lost => Some("lost".to_string()),
                _ => None,
            })
        };
        let mast = if hooked {
            let (_, events, far) = from_the_mast(&name);
            format!("{:?} at {far:.0}", end(&events))
        } else {
            "no hook".to_string()
        };
        let mut line = format!("{name:<12} mast {mast:<34}");
        for chutes in 0..=3 {
            let mut world = aboard(&[&name]);
            let button = world.ship.button_at();
            stand_at(&mut world, button + vec3(-14.0, -10.0, 0.0));
            fly(&mut world, 1, |_| A);
            let mut far = 0.0f32;
            let events = fly(&mut world, 2400, |world| {
                if let Some(plane) = world.plane().filter(|_| world.phase == Phase::Catch) {
                    far = far.max(plane.pos.x);
                    let at = world.flying().0.hook + vec3(0.0, 0.0, 14.0);
                    while world.chutes.len() < chutes {
                        let behind = vec3(-1.0, 0.0, 0.0);
                        world.chutes.push(Chute { to: PLANE, at, behind, ..Chute::default() });
                    }
                }
                Input::NONE
            });
            line += &format!(" | {chutes}: {} {far:.0}", end(&events).unwrap_or_default());
        }
        println!("{line}");
    }
}
