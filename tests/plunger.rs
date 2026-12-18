//! The plunger gun and its reticle: the gun's two clicks are actions on the
//! mouse and a pad's triggers, the reticle locks on what is in range in the
//! middle of the picture, a click sticks a plunger there with a line back to
//! the player, a held click reels them in, `b` drops it, a shot at nothing
//! comes back, a plunger on the plane catches it, and a right click ties the
//! line across from where the plunger stuck to what it looks at.

use engine::prelude::*;
use landho::{
    BAR, DECK, Event, FIRE, PLANE, PLAYER, PLUNGER, Plunger, TAIL, TIE, TIE_IDS, Tuning, WINGS,
    World,
};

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
    Input::NONE.holding(FIRE)
}

fn right_click() -> Input {
    Input::NONE.holding(TIE)
}

#[test]
fn the_guns_clicks_are_actions_on_the_mouse_and_a_pads_triggers() {
    let action = |act: Act| World::ACTIONS[act.index()];
    assert_eq!(action(FIRE).keys, [Some(Bind::MouseLeft), None]);
    assert_eq!(action(FIRE).pad, Some(Bind::PadRT));
    assert_eq!(action(TIE).keys, [Some(Bind::MouseRight), None]);
    assert_eq!(action(TIE).pad, Some(Bind::PadLT));
    // The hint names each as the device in hand has it.
    let world = looking(0.4);
    let hints = world.hints(0);
    let (keys, pad) = (BAR.line(&hints, Device::Keyboard), BAR.line(&hints, Device::Pad));
    assert!(keys.ends_with("LMB shoot") && pad.ends_with("RT  shoot"), "{keys:?} {pad:?}");
}

/// A world a few steps in, the view tilted `tilt` down from level.
fn looking(tilt: f32) -> World {
    let mut world = World::new(1, Tuning::at_once());
    fly(&mut world, 5, |_| Input::NONE);
    world.crew[0].tilt = tilt;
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
    assert_eq!(deck.aim(0).map(|hit| hit.body), Some(DECK));
    assert!(reticle_locks(&deck));
    let sky = looking(-0.4);
    assert!(sky.aim(0).is_none());
    assert!(!reticle_locks(&sky));
}

#[test]
fn a_click_sticks_the_plunger_where_the_reticle_looks_with_a_line_back() {
    let mut world = looking(0.4);
    let Some(aimed) = world.aim(0) else {
        panic!("the reticle locks on nothing");
    };
    let events = fly(&mut world, 60, |world| {
        if world.frame == 6 { click() } else { Input::NONE }
    });
    assert!(events.contains(&Event::Shot { seat: 0 }), "{events:?}");
    assert!(events.contains(&Event::Stuck { seat: 0, to: DECK }), "{events:?}");
    let Plunger::Stuck { to: DECK, length } = world.crew[0].plunger else {
        panic!("{:?}", world.crew[0].plunger);
    };
    let plunger = world.physics.body(PLUNGER).expect("the plunger is out");
    let off = (plunger.pos - aimed.at).length();
    assert!(off < 3.0, "it stuck {off} units from where the reticle looked");
    let apart = (plunger.pos - world.player(0).pos).length();
    assert!(length >= apart && length < apart + 6.0, "a line {length} long, {apart} apart");
}

#[test]
fn holding_the_click_reels_the_player_in_and_b_drops_the_plunger() {
    let tuning = Tuning::at_once();
    let mut world = looking(0.4);
    fly(&mut world, 30, |world| {
        if world.frame == 6 { click() } else { Input::NONE }
    });
    let apart = |world: &World| match world.physics.body(PLUNGER) {
        Some(plunger) => (plunger.pos - world.player(0).pos).length(),
        None => f32::NAN,
    };
    let before = apart(&world);
    fly(&mut world, 150, |_| click());
    let after = apart(&world);
    assert!(before > 60.0 && after < tuning.reel_min + 6.0, "from {before} to {after}");
    assert!(world.player(0).vel.length() < 10.0, "{:?}", world.player(0).vel);

    let events = fly(&mut world, 3, |world| Input {
        b: world.crew[0].plunger != Plunger::Held,
        ..Input::NONE
    });
    assert!(events.contains(&Event::Dropped { seat: 0 }), "{events:?}");
    assert_eq!(world.crew[0].plunger, Plunger::Held);
    assert!(world.physics.body(PLUNGER).is_none());
}

#[test]
fn a_shot_at_the_sky_comes_back_to_the_gun() {
    let mut world = looking(-0.4);
    let events = fly(&mut world, 120, |world| {
        if world.frame == 6 { click() } else { Input::NONE }
    });
    assert!(events.contains(&Event::Shot { seat: 0 }) && events.contains(&Event::Missed { seat: 0 }), "{events:?}");
    assert_eq!(world.crew[0].plunger, Plunger::Held);
}

/// Turns the view onto the plane's middle, from where the camera stands.
fn aim_at_plane(world: &mut World) {
    aim_at(world, Vec3::ZERO);
}

/// Seat 0 looks at `at` on the plane, from the middle of its box.
fn aim_at(world: &mut World, at: Vec3) {
    let Some(plane) = world.plane().map(|plane| plane.pos + plane.turn.apply(at)) else {
        return;
    };
    for _ in 0..3 {
        let gap = plane - world.eye(0);
        world.crew[0].heading = trig::atan2(gap.y, gap.x);
        world.crew[0].tilt = -trig::atan2(gap.z, gap.ground().length());
    }
}

/// A world with the plunger stuck in the deck by the player's feet, a few
/// steps after the shot.
fn stuck_in_the_deck() -> World {
    let mut world = looking(0.4);
    let events = fly(&mut world, 30, |world| {
        if world.frame == 6 { click() } else { Input::NONE }
    });
    assert!(events.contains(&Event::Stuck { seat: 0, to: DECK }), "{events:?}");
    world
}

#[test]
fn a_right_click_at_the_sky_comes_back_and_leaves_the_plunger_stuck() {
    let mut world = stuck_in_the_deck();
    world.crew[0].tilt = -0.4;
    let shot_at = world.frame + 1;
    let events = fly(&mut world, 90, |world| {
        if world.frame + 1 == shot_at { right_click() } else { Input::NONE }
    });
    assert!(events.contains(&Event::ShotAcross { seat: 0 }), "{events:?}");
    assert!(events.contains(&Event::Missed { seat: 0 }), "{events:?}");
    assert!(matches!(world.crew[0].plunger, Plunger::Stuck { to: DECK, .. }), "{:?}", world.crew[0].plunger);
    assert!(world.physics.body(TAIL).is_none() && world.ties.is_empty());
}

#[test]
fn a_right_click_on_the_plane_ties_the_deck_to_it_and_frees_the_player() {
    let tuning = Tuning::at_once();
    let mut world = stuck_in_the_deck();
    let tie_at = tuning.prep_frames + tuning.approach_frames(1) + 60;
    let mut tied_at = None;
    let events = fly(&mut world, 900, |world| {
        if world.frame + 1 == tie_at {
            aim_at_plane(world);
        }
        if tied_at.is_none() && !world.ties.is_empty() {
            tied_at = Some(world.frame);
        }
        if world.frame + 1 == tie_at + 1 { right_click() } else { Input::NONE }
    });
    assert!(events.contains(&Event::TiedAcross { seat: 0, from: DECK, to: PLANE }), "{events:?}");
    // The plunger is back in the gun, and its line is gone from the player.
    assert!(tied_at.is_some_and(|frame| frame < tie_at + 20), "tied at {tied_at:?}");
    assert!(!events.contains(&Event::Limp { seat: 0 }), "{events:?}");
    let caught = events.iter().any(|event| matches!(event, Event::Caught { .. }));
    assert!(caught, "{events:?}");
}

#[test]
fn a_tie_across_holds_the_plane_on_a_line_to_the_deck_while_the_player_walks_off() {
    let tuning = Tuning::at_once();
    let mut world = stuck_in_the_deck();
    let tie_at = tuning.prep_frames + tuning.approach_frames(1) + 60;
    let frames = tie_at + 40 - world.frame;
    fly(&mut world, frames, |world| {
        if world.frame + 1 == tie_at {
            aim_at_plane(world);
        }
        if world.frame + 1 == tie_at + 1 { right_click() } else { Input::NONE }
    });
    assert_eq!(world.crew[0].plunger, Plunger::Held);
    assert!(world.physics.body(PLUNGER).is_none());
    let ties: Vec<_> = world.tie_lines().copied().collect();
    assert_eq!(ties.len(), 1, "{:?}", world.ties);
    let tie = ties[0];
    assert!(TIE_IDS.contains(&tie.id) && tie.a == DECK && tie.b == Some(PLANE), "{tie:?}");
    // Its hands free, the player walks away and the plane stays on its line.
    let start = world.player(0).pos;
    fly(&mut world, 120, |_| Input { up: true, ..Input::NONE });
    assert!((world.player(0).pos - start).length() > 60.0, "{:?}", world.player(0).pos);
    assert_eq!(world.tie_lines().count(), 1);
}

#[test]
fn a_plunger_on_the_plane_sticks_to_it_and_drags_the_plane_to_a_stop() {
    let tuning = Tuning::at_once();
    let mut world = World::new(1, Tuning::at_once());
    let shoot_at = tuning.prep_frames + tuning.approach_frames(1) + 100;
    let events = fly(&mut world, 900, |world| {
        if world.frame + 1 == shoot_at {
            aim_at_plane(world);
        }
        if world.frame + 1 == shoot_at + 1 { click() } else { Input::NONE }
    });
    assert!(events.contains(&Event::Stuck { seat: 0, to: PLANE }), "{events:?}");
    let caught = events.iter().any(|event| matches!(event, Event::Caught { .. }));
    assert!(caught, "{events:?}");
    assert!(world.physics.body(PLAYER).is_some());
}

#[test]
fn a_plunger_shot_into_a_wing_sticks_to_the_plane_and_drags_it_to_a_stop() {
    // The lower wing, out past the box's side, toward the player.
    let tuning = Tuning::at_once();
    let mut world = World::new(1, Tuning::at_once());
    let shoot_at = tuning.prep_frames + tuning.approach_frames(1) + 100;
    let mut aimed = None;
    let events = fly(&mut world, 900, |world| {
        if world.frame + 1 == shoot_at {
            aim_at(world, vec3(14.0, 28.0, -3.0));
            aimed = world.aim(0).map(|hit| hit.body);
        }
        if world.frame + 1 == shoot_at + 1 { click() } else { Input::NONE }
    });
    assert_eq!(aimed, Some(WINGS), "the reticle looks at the wing");
    assert_eq!(World::name_of(WINGS), World::name_of(PLANE));
    assert!(events.contains(&Event::Stuck { seat: 0, to: PLANE }), "{events:?}");
    let caught = events.iter().any(|event| matches!(event, Event::Caught { .. }));
    assert!(caught, "{events:?}");
}

#[test]
fn a_plunger_stuck_to_the_plane_as_it_comes_in_holds_on_through_its_touchdown() {
    let tuning = Tuning::at_once();
    let touchdown = tuning.prep_frames + tuning.approach_frames(1);
    let shoot_at = touchdown - 40;
    let mut world = World::new(1, Tuning::at_once());
    let events = fly(&mut world, touchdown + 30, |world| {
        if world.frame + 1 == shoot_at {
            aim_at_plane(world);
        }
        if world.frame + 1 == shoot_at + 1 { click() } else { Input::NONE }
    });
    let stuck = events.iter().position(|event| *event == Event::Stuck { seat: 0, to: PLANE });
    let down = events.iter().position(|event| *event == Event::Touchdown);
    assert!(stuck.is_some() && stuck < down, "{events:?}");
    assert!(!events.contains(&Event::Dropped { seat: 0 }), "{events:?}");
    assert_eq!(world.crew[0].plunger.stuck_to(), Some(PLANE));
}
