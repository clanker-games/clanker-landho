//! The rescue: a player who falls in the sea is not put back at once. They
//! float, a helicopter flies in, winches them up, carries them over the deck
//! and sets them down at their start, then flies off.

use engine::prelude::*;
use landho::{
    Event, FALL_Z, Lift, PLAYER, SEA_LEVEL, SEATS, SPOTS, Tuning, World, heli_id, player_id,
    seat_of, winch_id,
};

/// Steps `world` with `inputs` for `frames` steps, every step checked, and
/// gives each event with its frame.
fn fly(world: &mut World, frames: u32, inputs: &[Input]) -> Vec<(u32, Event)> {
    let mut events = Vec::new();
    for _ in 0..frames {
        let mut step = Vec::new();
        world.step_players(inputs, &mut step);
        if let Err(problem) = world.check_invariants() {
            panic!("frame {}: {problem}", world.frame);
        }
        events.extend(step.into_iter().map(|event| (world.frame, event)));
    }
    events
}

fn at(events: &[(u32, Event)], wanted: &Event) -> Option<u32> {
    events.iter().find(|(_, event)| event == wanted).map(|(frame, _)| *frame)
}

/// The inputs of a step: `played` seats hold nothing, the rest are away.
fn seats(played: usize) -> [Input; SEATS] {
    std::array::from_fn(|seat| if seat < played { Input::NONE } else { Input::AWAY })
}

/// A world waiting at the button, no plane coming, with seat 0's player
/// stepped off the deck's port side.
fn overboard() -> World {
    let mut world = World::new(1, Tuning::default());
    let off = vec3(520.0, -175.0, 10.0);
    world.physics.place(PLAYER, off, Turn3::NONE);
    world
}

#[test]
fn a_player_in_the_sea_floats_until_a_helicopter_comes_and_is_not_put_back_at_once() {
    let mut world = overboard();
    let events = fly(&mut world, 120, &seats(1));
    let fell = at(&events, &Event::Fell { seat: 0 }).expect("fell");
    assert!(fell < 60, "fell at {fell}: {events:?}");
    // Two seconds on, still in the sea, afloat, and fetched by no one yet.
    let pos = world.player(0).pos;
    assert!(pos.z < FALL_Z, "back on the deck at {pos:?}");
    assert!((pos.z - SEA_LEVEL).abs() < 12.0, "not afloat: {pos:?}");
    assert!(world.crew[0].limp > 0 && world.crew[0].rescuing());
    assert!(world.physics.body(heli_id(0)).is_some(), "no helicopter");
    assert!(at(&events, &Event::Rescued { seat: 0 }).is_none(), "{events:?}");
    let banner = world.banner(0).unwrap_or_default();
    assert!(banner.contains("OVERBOARD"), "{banner}");
}

#[test]
fn the_helicopter_winches_them_up_and_sets_them_down_at_their_start() {
    let mut world = overboard();
    let mut events = Vec::new();
    let mut highest_carried = f32::MIN;
    for _ in 0..1500 {
        events.extend(fly(&mut world, 1, &seats(1)));
        if world.crew[0].heli.is_some_and(|heli| heli.lift == Lift::Carry) {
            highest_carried = highest_carried.max(world.player(0).pos.z);
        }
        if world.done.rescued && world.crew[0].heli.is_none() && world.crew[0].limp == 0 {
            break;
        }
    }
    let order = [
        Event::Fell { seat: 0 },
        Event::Winched { seat: 0 },
        Event::Rescued { seat: 0 },
        Event::Stood { seat: 0 },
    ];
    let frames: Vec<Option<u32>> = order.iter().map(|event| at(&events, event)).collect();
    let Some(frames) = frames.into_iter().collect::<Option<Vec<u32>>>() else {
        panic!("not all of {order:?}: {events:?}");
    };
    assert!(frames.windows(2).all(|pair| pair[0] < pair[1]), "{frames:?}");
    // Carried over the island's top, 120 above the deck.
    assert!(highest_carried > 130.0, "carried at most {highest_carried} high");
    // Back on the deck at their start, on their feet, the helicopter gone.
    let pos = world.player(0).pos;
    let gap = (pos - SPOTS[0]).ground().length();
    assert!(gap < 30.0 && pos.z > 0.0, "stood at {pos:?}, {gap} from the start");
    assert!(world.crew[0].heli.is_none(), "{:?}", world.crew[0].heli);
    assert!(world.physics.body(heli_id(0)).is_none());
    assert!(world.physics.joint(winch_id(0)).is_none());
    assert!(world.done.fell && world.done.rescued);
    // The whole of it is a while, not a teleport, and not forever.
    let took = frames[2] - frames[0];
    assert!((240..900).contains(&took), "rescued {took} frames after the fall");
}

#[test]
fn a_player_on_the_winch_line_swings_under_the_helicopter() {
    let mut world = overboard();
    let mut events = Vec::new();
    for _ in 0..900 {
        events.extend(fly(&mut world, 1, &seats(1)));
        if world.crew[0].heli.is_some_and(|heli| heli.lift == Lift::Carry) {
            break;
        }
    }
    let line = world.physics.joint(winch_id(0)).expect("a winch line");
    assert_eq!((line.a, line.b), (player_id(0), Some(heli_id(0))));
    let hook = world.heli_hook(0).expect("a hook");
    let gap = hook - world.player(0).pos;
    assert!(gap.z > 0.0 && gap.length() < 40.0, "the player is {gap:?} from the hook");
}

#[test]
fn the_helicopter_and_its_line_are_drawn() {
    let mut world = overboard();
    let mut events = Vec::new();
    for _ in 0..900 {
        events.extend(fly(&mut world, 1, &seats(1)));
        if world.crew[0].heli.is_some_and(|heli| heli.lift == Lift::Hoist) {
            break;
        }
    }
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("heli").count() >= 4, "no helicopter drawn");
    assert_eq!(list.tagged("winch").count(), 1, "no winch line drawn");
}

#[test]
fn a_player_who_leaves_from_the_sea_takes_their_helicopter_with_them() {
    let mut world = World::new(1, Tuning::default());
    fly(&mut world, 5, &seats(2));
    world.physics.place(player_id(1), vec3(600.0, 180.0, 10.0), Turn3::NONE);
    let events = fly(&mut world, 60, &seats(2));
    assert!(at(&events, &Event::Fell { seat: 1 }).is_some(), "{events:?}");
    assert!(world.physics.body(heli_id(1)).is_some());
    fly(&mut world, 3, &seats(1));
    let left = (world.physics.bodies()).filter(|body| seat_of(body.id).is_some_and(|(seat, _)| seat == 1));
    assert_eq!(left.count(), 0, "seat 1 left bodies behind");
}
