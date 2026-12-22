//! Planes with no hook, and the net: the interceptor, the airliner and the
//! jumbo have no landing hook, so an arresting wire is never snagged by
//! them and a line on their tail holds by suction only; a net bought at the
//! shop and hung between two planted poles catches any plane by its nose,
//! holds harder than a wire and tears after one catch.

use engine::prelude::*;
use landho::{
    COMPUTER_AT, Event, Item, PLAYER, Phase, Tuning, World,
    models::PLANES,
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
const B: Input = Input {
    b: true,
    ..Input::NONE
};
const DOWN: Input = Input {
    down: true,
    ..Input::NONE
};

/// The game's own numbers, with a run of `run` on the carrier and `big` on
/// the supercarrier, every ring in, cable to spare and money to buy with.
fn tuned(run: &[&str], big: &[&str]) -> Tuning {
    Tuning {
        start: "deck".to_string(),
        run: run.iter().map(|name| name.to_string()).collect(),
        big_run: big.iter().map(|name| name.to_string()).collect(),
        start_money: 20_000,
        start_cable: 8,
        start_rows: 99,
        ..Tuning::default()
    }
}

fn stand_at(world: &mut World, at: Vec3, heading: f32) {
    world.physics.place(PLAYER, vec3(at.x, at.y, 10.0), Turn3::NONE);
    world.physics.set_velocity(PLAYER, Vec3::ZERO);
    world.crew[0].heading = heading;
    fly(world, 2, |_| Input::NONE);
}

fn tap(world: &mut World, presses: &[Input]) -> Vec<(u32, Event)> {
    let mut events = Vec::new();
    for press in presses {
        events.extend(fly(world, 1, |_| *press));
        events.extend(fly(world, 1, |_| Input::NONE));
    }
    events
}

/// Seat 0 plants a pole either side of the plane's path at `x`, `wide` from
/// its middle, and hangs a net between them, as a player does: `a` to plant,
/// `a` beside the first to tie its end, `a` to plant the second and `a`
/// beside it to hang it.
fn hang(world: &mut World, x: f32, wide: f32) -> Vec<(u32, Event)> {
    world.crew[0].poles += 2;
    world.crew[0].nets += 1;
    let mut events = Vec::new();
    for (side, heading) in [(-1.0, 1.57), (1.0, -1.57)] {
        let spot = vec3(x, side * wide, 0.0);
        let back = Vec2::from_angle(heading) * 11.0;
        stand_at(world, vec3(spot.x - back.x, spot.y - back.y, 0.0), heading);
        let planted = tap(world, &[A]);
        assert!(has(&planted, |event| *event == Event::Planted { seat: 0 }), "at {spot:?}: {planted:?}");
        events.extend(planted);
        events.extend(tap(world, &[A]));
    }
    assert!(has(&events, |event| *event == Event::NetTied { seat: 0 }), "{events:?}");
    assert!(has(&events, |event| *event == Event::NetHung { seat: 0 }), "{events:?}");
    events
}

/// The run started at the button and flown to its end, seat 0 out of the
/// way at `aside`.
fn start_and_fly(world: &mut World, aside: Vec3) -> Vec<(u32, Event)> {
    let button = world.ship.button_at();
    stand_at(world, button + vec3(-14.0, -10.0, 0.0), 0.0);
    tap(world, &[A]);
    assert_eq!(world.phase, Phase::Prep);
    stand_at(world, aside, 0.0);
    fly(world, 2400, |_| Input::NONE)
}

/// A world whose first round flies `plane` with nets hung at each of `at`,
/// across the plane's path `wide` from its middle, flown to its end.
fn netted(plane: &str, at: &[f32], wide: f32) -> (World, Vec<(u32, Event)>) {
    let mut world = World::new(1, tuned(&[plane], &[]));
    for x in at {
        hang(&mut world, *x, wide);
    }
    let events = start_and_fly(&mut world, vec3(900.0, -150.0, 0.0));
    (world, events)
}

/// The supercarrier's round flying `plane`, nets hung at each of `at`.
fn netted_big(plane: &str, at: &[f32], wide: f32) -> (World, Vec<(u32, Event)>) {
    let mut world = World::new(1, tuned(&["biplane"], &[plane]));
    // The carrier's one plane lost, which moves the run aboard.
    let events = start_and_fly(&mut world, vec3(900.0, -140.0, 0.0));
    assert_eq!(ending(&events), Some(Event::Lost));
    fly(&mut world, 242, |_| Input::NONE);
    assert_eq!((world.round, world.phase), (2, Phase::Waiting));
    for x in at {
        hang(&mut world, *x, wide);
    }
    let events = start_and_fly(&mut world, vec3(900.0, -230.0, 0.0));
    (world, events)
}

#[test]
fn the_interceptor_the_airliner_and_the_jumbo_have_no_hook() {
    let hookless: Vec<&str> = PLANES.iter().filter(|plane| !plane.hooked).map(|plane| plane.name).collect();
    assert_eq!(hookless, ["interceptor", "airliner", "jumbo"]);
}

#[test]
fn a_wire_never_snags_a_plane_with_no_hook_and_a_line_on_its_tail_holds_by_suction() {
    let mut world = World::new(1, Tuning { start: "round".to_string(), ..tuned(&["interceptor"], &[]) });
    let mut on_hook = None;
    let events = fly(&mut world, 2400, |world| {
        if on_hook.is_none() && world.plane().is_some() {
            let hook = world.hook().expect("its tail's tie");
            on_hook = Some(world.on_the_hook(hook));
        }
        Input::NONE
    });
    assert_eq!(on_hook, Some(false), "nothing clips onto a hook it has not got");
    assert!(!has(&events, |event| matches!(event, Event::Snagged { .. })));
}

#[test]
fn a_net_is_bought_taken_from_the_crate_and_hung_between_two_poles() {
    let mut world = World::new(1, tuned(&["biplane"], &[]));
    stand_at(&mut world, COMPUTER_AT + vec3(8.0, -18.0, 0.0), 0.0);
    let row = Item::ALL.iter().position(|item| *item == Item::Net).expect("it is sold");
    let mut presses = vec![A];
    presses.extend(std::iter::repeat_n(DOWN, row));
    presses.extend([A, B]);
    let events = tap(&mut world, &presses);
    assert!(has(&events, |event| *event == Event::Bought { seat: 0, item: Item::Net }), "{events:?}");
    assert_eq!(world.money, 20_000 - world.tuning.net_price);
    let mut events = Vec::new();
    for _ in 0..900 {
        events.extend(fly(&mut world, 1, |_| Input::NONE));
        if has(&events, |event| matches!(event, Event::Delivered { .. })) {
            break;
        }
    }
    let roll = world.goods.iter().find(|good| good.item == Item::Net).expect("it lies on the deck").id;
    let lying = world.physics.body(roll).expect("a body").pos;
    let events = fly(&mut world, 10, |world| {
        world.physics.place(PLAYER, vec3(lying.x, lying.y + 6.0, 10.0), Turn3::NONE);
        Input::NONE
    });
    assert!(has(&events, |event| *event == Event::PickedUp { seat: 0 }), "{events:?}");
    assert_eq!(world.crew[0].nets, 1);
    // Hung between two poles, it is off the crew's hands.
    world.crew[0].nets = 0;
    hang(&mut world, 500.0, 90.0);
    assert_eq!((world.crew[0].nets, world.nets.len()), (0, 1));
    // A pole pulled up takes the net down, back to the player who pulled it.
    let line = landho::BAR.line(&world.hints(0), Device::Keyboard);
    assert!(line.contains("pull up the pole"), "{line}");
    let events = tap(&mut world, &[A]);
    assert!(has(&events, |event| *event == Event::PulledUp { seat: 0 }), "{events:?}");
    assert_eq!((world.crew[0].nets, world.nets.len()), (1, 0));
}

#[test]
fn a_net_catches_the_interceptor_and_tears_after_one_catch() {
    let (world, events) = netted("interceptor", &[300.0], 100.0);
    assert!(has(&events, |event| matches!(event, Event::Netted { .. })), "{events:?}");
    let Some(Event::Caught { damage, .. }) = ending(&events) else {
        panic!("not caught: {:?}", ending(&events));
    };
    assert!(damage < 0.05, "a net costs little, and spares a light plane strain: {damage}");
    assert!(world.nets.is_empty(), "it is used up");
    // Untouched, it runs off the bow.
    let mut bare = World::new(1, Tuning { start: "round".to_string(), ..tuned(&["interceptor"], &[]) });
    stand_at(&mut bare, vec3(900.0, -150.0, 0.0), 0.0);
    assert_eq!(ending(&fly(&mut bare, 2400, |_| Input::NONE)), Some(Event::Lost));
}

#[test]
fn a_net_hung_where_no_plane_runs_stays_for_the_next_round() {
    let (world, events) = netted("biplane", &[300.0], 100.0);
    // The biplane is no hookless plane, but a net catches it all the same.
    assert!(has(&events, |event| matches!(event, Event::Netted { .. })), "{events:?}");
    assert!(world.nets.is_empty());
    // Hung along the port side, out of the plane's way.
    let mut world = World::new(1, tuned(&["biplane"], &[]));
    world.crew[0].poles = 2;
    world.crew[0].nets = 1;
    for x in [400.0, 600.0] {
        stand_at(&mut world, vec3(x - 11.0, -120.0, 0.0), 0.0);
        tap(&mut world, &[A, A]);
    }
    assert_eq!(world.nets.len(), 1);
    let events = start_and_fly(&mut world, vec3(900.0, -150.0, 0.0));
    assert_eq!(ending(&events), Some(Event::Lost));
    fly(&mut world, 242, |_| Input::NONE);
    assert_eq!(world.nets.len(), 1, "it is still hung");
}

#[test]
fn two_nets_hold_the_airliner_and_three_the_jumbo() {
    // One fewer loses each.
    let spots = [300.0, 600.0, 900.0];
    for (plane, enough) in [("airliner", 2), ("jumbo", 3)] {
        let (_, events) = netted_big(plane, &spots[..enough - 1], 200.0);
        assert_eq!(ending(&events), Some(Event::Lost), "{plane}, {} nets", enough - 1);
        let (_, events) = netted_big(plane, &spots[..enough], 200.0);
        assert!(
            matches!(ending(&events), Some(Event::Caught { damage, .. }) if damage < 0.15),
            "{plane}, {enough} nets: {:?}",
            ending(&events)
        );
    }
}

/// How many nets stop each hookless plane, and where it stops:
/// `cargo test --release --test nets -- --ignored --nocapture measure`.
#[test]
#[ignore]
fn measure() {
    for plane in PLANES {
        let span = plane.wing_points().iter().map(|point| point.y.abs()).fold(0.0, f32::max);
        println!("{} wings reach {span:.0}", plane.name);
    }
    let spots = [300.0, 600.0, 900.0, 1200.0];
    for count in 0..=2 {
        let (world, events) = netted("interceptor", &spots[..count], 100.0);
        let x = world.plane().map_or(0.0, |plane| plane.pos.x);
        println!("interceptor, {count} nets: {:?} at {x:.0}", ending(&events));
    }
    for plane in ["airliner", "jumbo"] {
        for count in 0..=4 {
            let (world, events) = netted_big(plane, &spots[..count], 200.0);
            let x = world.plane().map_or(0.0, |plane| plane.pos.x);
            let snapped = events.iter().filter(|(_, event)| *event == Event::PoleSnapped).count();
            println!("{plane}, {count} nets: {:?} at {x:.0}, {snapped} poles snapped", ending(&events));
        }
    }
}


/// Pictures of a net hung and a plane in it, for a person to look at:
/// `cargo test --release --test nets -- --ignored --nocapture pictures`
/// writes them in `out/shots`.
#[test]
#[ignore]
fn pictures() {
    std::fs::create_dir_all("out/shots").expect("a folder for the pictures");
    let shoot = |world: &World, name: &str| {
        let frame = render(world, Overlay::Off);
        frame.write_png(format!("out/shots/{name}.png"), 2).expect("a picture");
    };
    let look = |world: &mut World, target: Vec3| {
        for _ in 0..30 {
            let gap = target - world.eye(0);
            world.crew[0].heading = trig::atan2(gap.y, gap.x);
            world.crew[0].tilt = -trig::atan2(gap.z, gap.ground().length());
        }
    };
    let mut world = World::new(1, tuned(&["interceptor"], &[]));
    hang(&mut world, 500.0, 100.0);
    stand_at(&mut world, vec3(380.0, -150.0, 0.0), 0.0);
    look(&mut world, vec3(500.0, 0.0, 20.0));
    fly(&mut world, 2, |_| Input::NONE);
    shoot(&world, "net_hung");
    let button = world.ship.button_at();
    stand_at(&mut world, button + vec3(-14.0, -10.0, 0.0), 0.0);
    tap(&mut world, &[A]);
    stand_at(&mut world, vec3(420.0, -150.0, 0.0), 0.0);
    let mut shot = false;
    fly(&mut world, 2400, |world| {
        if let Some(pos) = world.plane().map(|plane| plane.pos)
            && !shot
            && !world.wires.is_empty()
            && pos.x > 540.0
        {
            look(world, pos);
            shoot(world, "net_caught");
            shot = true;
        }
        Input::NONE
    });
    assert!(shot);
}
