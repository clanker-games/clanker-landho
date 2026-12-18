//! The chain of links over the rope (decision 1): laid at a tie, hanging and
//! lying on the deck, held together under a heavy plane, trailing from the
//! plane after a let go, gone at the round's end, and tripping a standing
//! player it whips into.

use engine::prelude::*;
use landho::{Event, LINE, LINK_IDS, LINK_JOINT_IDS, LINKS, PLAYER, START, Tuning, WING_WELD, World};
use physics::prelude::*;

/// A run that ties on at `tie` and presses `a` again at `cut`, if any, with
/// every step checked. `look` is called after each step.
fn run(
    frames: u32,
    tie: u32,
    cut: Option<u32>,
    mut look: impl FnMut(&World, Option<u32>),
) -> (World, Vec<Event>) {
    let mut world = World::new(1, Tuning::at_once());
    let (mut events, mut stood_at) = (Vec::new(), None);
    for frame in 0..frames {
        let input = Input {
            a: frame == tie || Some(frame) == cut,
            ..Input::NONE
        };
        let before = events.len();
        world.step(&input, &mut events);
        if let Err(problem) = world.check_invariants() {
            panic!("frame {}: {problem}", world.frame);
        }
        if events[before..].contains(&Event::Stood { seat: 0 }) {
            stood_at = Some(world.frame);
        }
        look(&world, stood_at);
    }
    (world, events)
}

/// The most any of the chain's joints is pulled apart, in units. A player
/// who stands is put on their feet at once, which parts the chain's first
/// joint for a step or two until it catches up: those steps are left out.
fn stretch(world: &World, stood_at: Option<u32>) -> f32 {
    if stood_at.is_some_and(|at| world.frame <= at + 2) {
        return 0.0;
    }
    (world.physics.joints())
        .filter(|joint| LINK_JOINT_IDS.contains(&joint.id))
        .map(|joint| (joint.from - joint.to).length())
        .fold(0.0, f32::max)
}

#[test]
fn a_tie_lays_the_chain_which_hangs_lies_on_the_deck_and_holds_together() {
    let (mut most, mut lowest, mut joints) = (0.0f32, f32::MAX, 0);
    let (world, events) = run(800, 430, None, |world, stood_at| {
        if !world.crew[0].tied {
            return;
        }
        most = most.max(stretch(world, stood_at));
        // The plane's own weld, its box to its wings, is no line's.
        let lines = world.physics.joints().filter(|joint| joint.id != WING_WELD);
        joints = joints.max(lines.count());
        for link in world.physics.bodies().filter(|body| LINK_IDS.contains(&body.id)) {
            lowest = lowest.min(link.pos.z);
        }
    });
    assert!(events.contains(&Event::Caught { damage: 0.0, paid: 1000 }) || world.done.caught, "{events:?}");
    assert_eq!(joints, LINKS as usize + 2, "the rope and the chain's joints");
    assert!(
        (0.0..2.0).contains(&lowest),
        "the lowest link lies at {lowest}, on the deck at 1"
    );
    assert!(most < 3.0, "a joint of the chain parted {most} units");
}

#[test]
fn dragged_off_the_bow_the_chain_still_holds_together() {
    // Tied far up the deck, the plane drags the player off the bow, the
    // heaviest load the chain sees.
    let mut world = World::new(1, Tuning::at_once());
    let ahead = START + vec3(380.0, 0.0, 0.0);
    world.physics.place(PLAYER, ahead, Turn3::NONE);
    let (mut most, mut tied, mut stood_at) = (0.0f32, false, None);
    let mut events = Vec::new();
    for _ in 0..800 {
        let input = Input {
            a: !world.done.tied && world.can_tie(0),
            ..Input::NONE
        };
        let before = events.len();
        world.step(&input, &mut events);
        if let Err(problem) = world.check_invariants() {
            panic!("frame {}: {problem}", world.frame);
        }
        if events[before..].contains(&Event::Stood { seat: 0 }) {
            stood_at = Some(world.frame);
        }
        tied |= world.crew[0].tied;
        if world.crew[0].tied {
            most = most.max(stretch(&world, stood_at));
        }
    }
    // The plane rolls over links of its own chain as it is yanked and they run
    // on under it, which parts a joint by up to 4 units for a step: never by a
    // link's own length.
    assert!(tied, "{events:?}");
    assert!(
        most < world.link_length(0),
        "a joint of the chain parted {most} units, a link being {}",
        world.link_length(0)
    );
}

#[test]
fn letting_go_leaves_the_chain_trailing_from_the_plane_until_the_round_ends() {
    let mut trailing = false;
    let (world, events) = run(1100, 430, Some(440), |world, _| {
        if world.frame == 450 {
            trailing = !world.crew[0].tied
                && world.crew[0].chain
                && world.physics.joint(LINE).is_none()
                && world.physics.joint(LINK_JOINT_IDS.start).is_none()
                && world.physics.joint(LINK_JOINT_IDS.end - 1).is_some();
        }
    });
    assert!(events.contains(&Event::Cut { seat: 0 }), "{events:?}");
    assert!(trailing, "the chain does not trail from the plane");
    assert!(events.contains(&Event::Lost), "{events:?}");
    assert!(!world.crew[0].chain && world.physics.bodies().all(|body| !LINK_IDS.contains(&body.id)));
}

/// A world with a chain of loose links, all far off but the first, which is
/// thrown at the standing player's legs at `speed`.
fn thrown_link(speed: f32) -> Vec<Event> {
    let mut world = World::new(1, Tuning::at_once());
    let size = vec3(5.0, 2.0, 2.0);
    for (index, id) in LINK_IDS.enumerate() {
        let far = vec3(100.0 + index as f32 * 10.0, -100.0, 1.0);
        world.physics.add(id, NewBody3::dynamic(Shape3::Box { size }, far));
    }
    let legs = START + vec3(20.0, 0.0, -6.0);
    world.physics.place(LINK_IDS.start, legs, Turn3::NONE);
    world.physics.set_velocity(LINK_IDS.start, vec3(-speed, 0.0, 0.0));
    world.crew[0].chain = true;
    let mut events = Vec::new();
    for _ in 0..20 {
        world.step(&Input::NONE, &mut events);
        if let Err(problem) = world.check_invariants() {
            panic!("frame {}: {problem}", world.frame);
        }
    }
    events
}

#[test]
fn a_link_whipped_into_a_standing_player_trips_them_and_a_slow_one_does_not() {
    let tuning = Tuning::at_once();
    let fast = thrown_link(tuning.trip_speed * 2.0);
    assert!(fast.contains(&Event::Tripped { seat: 0 }), "{fast:?}");
    let slow = thrown_link(tuning.trip_speed * 0.4);
    assert!(!slow.contains(&Event::Tripped { seat: 0 }), "{slow:?}");
}
