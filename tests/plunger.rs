//! The plunger gun and its reticle: the reticle locks on what is in range in
//! the middle of the picture, a click sticks a plunger there with a line back
//! to the player, a held click reels them in, `b` drops it, a shot at nothing
//! comes back, and a plunger on the plane catches it.

use engine::prelude::*;
use landho::{DECK, Event, PLANE, PLAYER, PLUNGER, Plunger, Tuning, World};

/// A world stepped by `pilot` for `frames` steps, every step checked, with
/// its events.
fn fly(
    world: &mut World,
    frames: u32,
    mut pilot: impl FnMut(&mut World) -> Input,
) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..frames {
        let input = pilot(world);
        world.step(&input, &mut events);
        if let Err(problem) = world.check_invariants() {
            panic!("frame {}: {problem}", world.frame);
        }
    }
    events
}

fn click() -> Input {
    Input {
        mouse_left: true,
        ..Input::NONE
    }
}

/// A world a few steps in, the view tilted `tilt` down from level.
fn looking(tilt: f32) -> World {
    let mut world = World::new(1, Tuning::default());
    fly(&mut world, 5, |_| Input::NONE);
    world.tilt = tilt;
    world
}

fn reticle_locks(world: &World) -> bool {
    let mut list = DrawList::new();
    world.draw(&mut list);
    // The corners round the cross, tagged 1, show only when it locks.
    list.tagged("reticle")
        .any(|command| command.tag.is_some_and(|tag| tag.id == 1))
}

#[test]
fn the_reticle_locks_on_the_deck_in_range_and_not_on_the_sky() {
    let deck = looking(0.4);
    assert_eq!(deck.aim().map(|hit| hit.body), Some(DECK));
    assert!(reticle_locks(&deck));
    let sky = looking(-0.4);
    assert!(sky.aim().is_none());
    assert!(!reticle_locks(&sky));
}

#[test]
fn a_click_sticks_the_plunger_where_the_reticle_looks_with_a_line_back() {
    let mut world = looking(0.4);
    let Some(aimed) = world.aim() else {
        panic!("the reticle locks on nothing");
    };
    let events = fly(&mut world, 60, |world| {
        if world.frame == 6 { click() } else { Input::NONE }
    });
    assert!(events.contains(&Event::Shot), "{events:?}");
    assert!(events.contains(&Event::Stuck { to: DECK }), "{events:?}");
    let Plunger::Stuck { to: DECK, length } = world.plunger else {
        panic!("{:?}", world.plunger);
    };
    let plunger = world.physics.body(PLUNGER).expect("the plunger is out");
    let off = (plunger.pos - aimed.at).length();
    assert!(off < 3.0, "it stuck {off} units from where the reticle looked");
    let apart = (plunger.pos - world.player().pos).length();
    assert!(length >= apart && length < apart + 6.0, "a line {length} long, {apart} apart");
}

#[test]
fn holding_the_click_reels_the_player_in_and_b_drops_the_plunger() {
    let tuning = Tuning::default();
    let mut world = looking(0.4);
    fly(&mut world, 30, |world| {
        if world.frame == 6 { click() } else { Input::NONE }
    });
    let apart = |world: &World| match world.physics.body(PLUNGER) {
        Some(plunger) => (plunger.pos - world.player().pos).length(),
        None => f32::NAN,
    };
    let before = apart(&world);
    fly(&mut world, 150, |_| click());
    let after = apart(&world);
    assert!(before > 60.0 && after < tuning.reel_min + 6.0, "from {before} to {after}");
    assert!(world.player().vel.length() < 10.0, "{:?}", world.player().vel);

    let events = fly(&mut world, 3, |world| Input {
        b: world.plunger != Plunger::Held,
        ..Input::NONE
    });
    assert!(events.contains(&Event::Dropped), "{events:?}");
    assert_eq!(world.plunger, Plunger::Held);
    assert!(world.physics.body(PLUNGER).is_none());
}

#[test]
fn a_shot_at_the_sky_comes_back_to_the_gun() {
    let mut world = looking(-0.4);
    let events = fly(&mut world, 120, |world| {
        if world.frame == 6 { click() } else { Input::NONE }
    });
    assert!(events.contains(&Event::Shot) && events.contains(&Event::Missed), "{events:?}");
    assert_eq!(world.plunger, Plunger::Held);
}

/// Turns the view onto the plane's middle, from where the camera stands.
fn aim_at_plane(world: &mut World) {
    let Some(plane) = world.plane().map(|plane| plane.pos) else {
        return;
    };
    for _ in 0..3 {
        let gap = plane - world.eye();
        world.heading = trig::atan2(gap.y, gap.x);
        world.tilt = -trig::atan2(gap.z, gap.ground().length());
    }
}

#[test]
fn a_plunger_on_the_plane_sticks_to_it_and_drags_the_plane_to_a_stop() {
    let tuning = Tuning::default();
    let mut world = World::new(1, Tuning::default());
    let shoot_at = tuning.prep_frames + tuning.approach_frames() + 100;
    let events = fly(&mut world, 900, |world| {
        if world.frame + 1 == shoot_at {
            aim_at_plane(world);
        }
        if world.frame + 1 == shoot_at + 1 { click() } else { Input::NONE }
    });
    assert!(events.contains(&Event::Stuck { to: PLANE }), "{events:?}");
    let caught = events.iter().any(|event| matches!(event, Event::Caught { .. }));
    assert!(caught, "{events:?}");
    assert!(world.physics.body(PLAYER).is_some());
}
