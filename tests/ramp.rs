//! The ramp: bought, flown in and set down rising toward the bow, turned by
//! `a`, and what a plane that rolls onto it loses.

use engine::prelude::*;
use landho::{BUTTON_AT, COMPUTER_AT, Event, Item, PLAYER, Phase, Tuning, World};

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
const B: Input = Input {
    b: true,
    ..Input::NONE
};
const DOWN: Input = Input {
    down: true,
    ..Input::NONE
};

/// The numbers these tests were tuned with.
fn tuned(run: &[&str]) -> Tuning {
    Tuning {
        start: "deck".to_string(),
        run: run.iter().map(|name| name.to_string()).collect(),
        big_run: Vec::new(),
        start_money: 5000,
        ramp_price: 350,
        ramp_slow: 0.05,
        ramp_hit: 0.03,
        ramp_reach: 30.0,
        ..Tuning::default()
    }
}

/// Puts seat 0 on their feet at `at`, still, facing `heading`.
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

fn row(item: Item) -> usize {
    Item::ALL.iter().position(|it| *it == item).expect("it is sold")
}

/// Seat 0 buys a ramp, and stands by until the crate has opened.
fn buy_ramp(world: &mut World) -> Vec<(u32, Event)> {
    stand_at(world, COMPUTER_AT + vec3(8.0, -18.0, 0.0), 0.0);
    let mut presses = vec![A];
    presses.extend(std::iter::repeat_n(DOWN, row(Item::Ramp)));
    presses.extend([A, B]);
    let mut events = tap(world, &presses);
    assert!(has(&events, |event| *event == Event::Bought { seat: 0, item: Item::Ramp }), "{events:?}");
    for _ in 0..1500 {
        events.extend(fly(world, 1, |_| Input::NONE));
        if has(&events, |event| matches!(event, Event::Delivered { .. })) {
            break;
        }
    }
    fly(world, 30, |_| Input::NONE);
    events
}

/// The run started at the button, seat 0 then put at `at`.
fn start(world: &mut World, at: Vec3) {
    stand_at(world, BUTTON_AT + vec3(-14.0, -10.0, 0.0), 0.0);
    tap(world, &[A]);
    assert_eq!(world.phase, Phase::Prep);
    stand_at(world, at, 0.0);
}

/// Seat 0 takes the ramp that lies on the deck and sets it down with its
/// middle at `at`, rising toward `heading`.
fn carry_and_set(world: &mut World, at: Vec3, heading: f32) -> Vec<(u32, Event)> {
    let lies = (world.goods.iter())
        .find(|good| good.item == Item::Ramp && !good.planted)
        .and_then(|good| world.physics.body(good.id))
        .expect("a ramp lies on the deck")
        .pos;
    stand_at(world, lies, 0.0);
    assert_eq!(world.crew[0].ramps, 1, "taken by walking over it");
    let back = Vec2::from_angle(heading) * -36.0;
    stand_at(world, at + vec3(back.x, back.y, 0.0), heading);
    tap(world, &[A])
}

/// A run of `plane` with `count` ramps on its path, each rising toward
/// `heading`, that no one catches: the events, the plane's speed as it
/// passed the island, and the world at its end.
fn rolled(plane: &str, count: usize, heading: f32) -> (Vec<(u32, Event)>, f32, World) {
    let mut world = World::new(1, tuned(&[plane]));
    for index in 0..count {
        buy_ramp(&mut world);
        carry_and_set(&mut world, vec3(400.0 + 120.0 * index as f32, 0.0, 0.0), heading);
    }
    start(&mut world, vec3(700.0, -150.0, 0.0));
    let mut speed = 0.0;
    let events = fly(&mut world, 2400, |world| {
        if let Some(plane) = world.plane().filter(|plane| plane.pos.x < 760.0) {
            speed = plane.vel.x;
        }
        Input::NONE
    });
    (events, speed, world)
}

fn ending(events: &[(u32, Event)]) -> Option<&Event> {
    (events.iter())
        .map(|(_, event)| event)
        .find(|event| matches!(event, Event::Caught { .. } | Event::Lost))
}

#[test]
fn a_ramp_is_bought_flown_in_carried_and_set_down_rising_the_way_the_player_faces() {
    let mut world = World::new(1, tuned(&["biplane"]));
    let events = buy_ramp(&mut world);
    assert!(has(&events, |event| *event == Event::Delivered { items: 1 }), "{events:?}");
    assert_eq!(world.money, 5000 - 350);
    let lying = world.goods[0];
    assert_eq!((lying.item, lying.planted, world.name(lying.id)), (Item::Ramp, false, "RAMP"));
    assert_eq!(world.ramps().count(), 0, "it lies loose, and is none to roll up yet");
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert_eq!(list.tagged("ramp").count(), 1);
    // Walked over, it is carried; a sets it down ahead, rising the way the
    // player faces.
    let lies = world.physics.body(lying.id).unwrap().pos;
    stand_at(&mut world, lies, 0.0);
    assert_eq!((world.crew[0].ramps, world.goods.len()), (1, 0));
    stand_at(&mut world, vec3(364.0, 0.0, 0.0), 0.4);
    let line = landho::BAR.line(&world.hints(0), Device::Keyboard);
    assert!(line.contains("set the ramp down"), "{line}");
    let events = tap(&mut world, &[A]);
    assert!(has(&events, |event| *event == Event::RampSet { seat: 0 }), "{events:?}");
    assert_eq!(world.crew[0].ramps, 0);
    let (id, foot, rise) = world.ramps().next().expect("a ramp is set");
    assert!((rise.angle() - 0.4).abs() < 0.01, "{rise:?}");
    assert!((foot - world.player(0).pos).ground().length() < 40.0 && foot.z == 0.0, "{foot:?}");
    // It is a fixed wedge: a player walks up it, and does not shove it.
    fly(&mut world, 60, |_| Input { up: true, ..Input::NONE });
    assert!(world.player(0).pos.z > 12.0, "{:?}", world.player(0).pos);
    assert_eq!(world.physics.body(id).unwrap().pos, foot);
    // a beside it lifts it again.
    stand_at(&mut world, foot + vec3(-10.0, 26.0, 0.0), 0.0);
    let line = landho::BAR.line(&world.hints(0), Device::Keyboard);
    assert!(line.contains("lift the ramp"), "{line}");
    let events = tap(&mut world, &[A]);
    assert!(has(&events, |event| *event == Event::RampLifted { seat: 0 }), "{events:?}");
    assert_eq!((world.crew[0].ramps, world.goods.len()), (1, 0));
}

#[test]
fn a_ramp_is_set_down_only_where_the_deck_is_clear() {
    let mut world = World::new(1, tuned(&["biplane"]));
    world.crew[0].ramps = 2;
    // Not at the deck's edge, nor on the yellow square.
    stand_at(&mut world, vec3(400.0, -150.0, 0.0), -1.5);
    assert_eq!(world.ramp_spot(0), None);
    stand_at(&mut world, landho::PAD_AT + vec3(-30.0, 0.0, 0.0), 0.0);
    assert_eq!(world.ramp_spot(0), None);
    // Nor on another ramp.
    stand_at(&mut world, vec3(364.0, 0.0, 0.0), 0.0);
    let events = tap(&mut world, &[A, A]);
    assert_eq!(events.iter().filter(|(_, event)| *event == Event::RampSet { seat: 0 }).count(), 1);
    assert_eq!((world.crew[0].ramps, world.ramps().count()), (1, 1));
}

#[test]
fn a_plane_that_rolls_up_a_ramp_is_jolted_slower_and_it_costs() {
    let (none, clear, _) = rolled("biplane", 0, 0.0);
    let (one, jolted, world) = rolled("biplane", 1, 0.0);
    assert_eq!(ending(&none), Some(&Event::Lost));
    assert!(!has(&none, |event| *event == Event::Ramped));
    // One jolt for the one pass over it, and the ramp is where it was set.
    assert_eq!(one.iter().filter(|(_, event)| *event == Event::Ramped).count(), 1, "{one:?}");
    assert!(!has(&one, |event| *event == Event::RampKnocked));
    assert!(jolted < clear - 25.0, "{jolted} from {clear}");
    assert!(world.damage >= 0.03, "{}", world.damage);
    let (_, foot, _) = world.ramps().next().expect("it is still set");
    assert!((foot - vec3(400.0, 0.0, 0.0)).length() < 6.0, "{foot:?}");
    // One ramp alone stops no plane.
    assert_eq!(ending(&one), Some(&Event::Lost));
}

#[test]
fn two_ramps_stop_the_biplane_and_cost_some_of_what_it_pays() {
    let (two, _, _) = rolled("biplane", 2, 0.0);
    assert_eq!(two.iter().filter(|(_, event)| *event == Event::Ramped).count(), 2);
    let Some(Event::Caught { damage, paid }) = ending(&two) else {
        panic!("{:?}", ending(&two));
    };
    assert!((0.06..0.3).contains(damage) && *paid < 1000, "{damage} {paid}");
}

#[test]
fn a_larger_plane_loses_speed_to_each_ramp_and_rolls_on() {
    let (_, clear, _) = rolled("fighter", 0, 0.0);
    let (_, one, _) = rolled("fighter", 1, 0.0);
    let (events, two, _) = rolled("fighter", 2, 0.0);
    assert!(one < clear - 20.0 && two < one - 10.0, "{clear} {one} {two}");
    assert_eq!(ending(&events), Some(&Event::Lost));
}

#[test]
fn a_ramp_met_from_its_high_end_is_knocked_loose_and_stops_no_plane() {
    let (_, clear, _) = rolled("biplane", 0, 0.0);
    let (events, speed, world) = rolled("biplane", 1, std::f32::consts::PI);
    assert!(has(&events, |event| *event == Event::RampKnocked), "{events:?}");
    assert!(!has(&events, |event| *event == Event::Ramped));
    // It is no wall: the plane rolls on about as fast, and is lost.
    assert!(speed > clear - 25.0, "{speed} from {clear}");
    assert_eq!(ending(&events), Some(&Event::Lost));
    assert!((world.damage - 0.03).abs() < 0.02, "{}", world.damage);
    // The ramp lies loose where it was shoved, to be carried again, if it
    // did not go in the sea.
    assert_eq!(world.ramps().count(), 0);
    assert!(world.goods.iter().all(|good| good.item == Item::Ramp && !good.planted));
}

#[test]
fn a_run_that_ends_takes_the_ramps_with_it() {
    let mut world = World::new(1, tuned(&["biplane"]));
    buy_ramp(&mut world);
    carry_and_set(&mut world, vec3(400.0, 100.0, 0.0), 0.0);
    world.crew[0].ramps = 1;
    start(&mut world, vec3(700.0, -150.0, 0.0));
    world.lost = landho::LIVES - 1;
    fly(&mut world, 1500, |_| Input::NONE);
    let events = fly(&mut world, 300, |_| Input::NONE);
    assert!(has(&events, |event| matches!(event, Event::RunOver { .. })), "{events:?}");
    assert!(world.goods.is_empty() && world.crew[0].ramps == 0);
}

/// Every plane against no ramp, one and two: what it rolls at as it passes
/// the island, its damage and how its round ends.
#[test]
#[ignore = "a measure, to tune by"]
fn measure_every_plane_over_ramps() {
    for plane in ["biplane", "trainer", "fighter", "interceptor", "turboprop", "cargo", "bomber"] {
        for count in [0, 1, 2] {
            let (events, speed, world) = rolled(plane, count, 0.0);
            let rode = events.iter().filter(|(_, event)| *event == Event::Ramped).count();
            println!(
                "{plane} with {count}: rode {rode}, speed {speed:.0}, damage {:.3}, {:?}",
                world.damage,
                ending(&events)
            );
        }
    }
}
