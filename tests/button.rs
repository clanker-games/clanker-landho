//! The button by the island: the game as it ships starts no run by itself,
//! and the first plane comes only once a player walks to the button and
//! presses `a`.

use engine::prelude::*;
use landho::{BUTTON, BUTTON_AT, Event, LIVES, Phase, Tuning, World};

/// Steps `world` for `frames` steps with the input `pilot` gives, every step
/// checked, and gives each event with its frame.
fn fly(
    world: &mut World,
    frames: u32,
    mut pilot: impl FnMut(&mut World) -> Input,
) -> Vec<(u32, Event)> {
    let mut events = Vec::new();
    for _ in 0..frames {
        let input = pilot(world);
        let mut step = Vec::new();
        world.step(&input, &mut step);
        if let Err(problem) = world.check_invariants() {
            panic!("frame {}: {problem}", world.frame);
        }
        events.extend(step.into_iter().map(|event| (world.frame, event)));
    }
    events
}

fn press() -> Input {
    Input {
        a: true,
        ..Input::NONE
    }
}

/// Walks seat 0 to the button, facing it, and presses `a` once it is in
/// reach. Gives the frame it pressed at.
fn walk_and_press(world: &mut World) -> Vec<(u32, Event)> {
    let mut pressed = false;
    fly(world, 400, |world| {
        if pressed {
            return Input::NONE;
        }
        if world.can_press(0) {
            pressed = true;
            return press();
        }
        let gap = (BUTTON_AT - world.player(0).pos).ground();
        world.crew[0].heading = gap.angle();
        Input {
            up: true,
            ..Input::NONE
        }
    })
}

#[test]
fn no_run_starts_until_someone_presses_the_button() {
    let mut world = World::new(1, Tuning::default());
    assert_eq!(world.phase, Phase::Waiting);
    let events = fly(&mut world, 600, |_| Input::NONE);
    assert_eq!(world.phase, Phase::Waiting);
    assert!(world.plane().is_none());
    assert!(events.iter().all(|(_, event)| !matches!(event, Event::Incoming { .. })), "{events:?}");
    let banner = world.banner(0).unwrap_or_default();
    assert!(banner.contains("BUTTON"), "{banner}");
    let hints = format!("{:?}", world.hints(0));
    assert!(hints.contains("button by the island"), "{hints}");
}

#[test]
fn pressing_a_away_from_the_button_does_nothing() {
    let mut world = World::new(1, Tuning::default());
    assert!(!world.can_press(0));
    let events = fly(&mut world, 30, |world| if world.frame % 2 == 0 { press() } else { Input::NONE });
    assert_eq!(world.phase, Phase::Waiting, "{events:?}");
}

#[test]
fn a_player_who_walks_to_the_button_and_presses_it_starts_the_run() {
    let tuning = Tuning::default();
    let mut world = World::new(1, tuning.clone());
    let mut events = walk_and_press(&mut world);
    let started = events.iter().find(|(_, event)| *event == Event::Started { seat: 0 });
    let Some(&(started, _)) = started else {
        panic!("never pressed: {events:?}");
    };
    assert!(world.done.started);
    events.extend(fly(&mut world, tuning.prep_frames + 10, |_| Input::NONE));
    let incoming = events.iter().find(|(_, event)| matches!(event, Event::Incoming { round: 1 }));
    let Some(&(incoming, _)) = incoming else {
        panic!("no plane came: {events:?}");
    };
    // The prep counts from the press, the press's own step its first.
    assert_eq!(incoming - started, tuning.prep_frames - 1);
    assert!(world.plane().is_some());
}

#[test]
fn the_hint_says_a_presses_it_in_reach_and_the_button_is_a_body() {
    let mut world = World::new(1, Tuning::default());
    let near = BUTTON_AT + vec3(-14.0, -10.0, 10.0);
    world.physics.place(landho::PLAYER, near, Turn3::NONE);
    fly(&mut world, 2, |_| Input::NONE);
    assert!(world.can_press(0));
    let hints = format!("{:?}", world.hints(0));
    assert!(hints.contains("start the run"), "{hints}");
    assert!(world.physics.body(BUTTON).is_some());
    assert_eq!(World::name_of(BUTTON), "BUTTON");
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert_eq!(list.tagged("button").count(), 3, "the paint, the post and the cap");
}

#[test]
fn a_run_that_ends_waits_at_the_button_again() {
    let mut world = World::new(1, Tuning::default());
    walk_and_press(&mut world);
    assert_ne!(world.phase, Phase::Waiting);
    world.lost = LIVES - 1;
    let events = fly(&mut world, 1500, |_| Input::NONE);
    assert!(events.iter().any(|(_, event)| matches!(event, Event::RunOver { .. })), "{events:?}");
    assert_eq!(world.phase, Phase::Waiting);
    let over = events.iter().find(|(_, event)| matches!(event, Event::RunOver { .. }));
    let over = over.map_or(0, |(frame, _)| *frame);
    let after = events.iter().filter(|(frame, _)| *frame > over);
    assert!(after.clone().all(|(_, event)| !matches!(event, Event::Incoming { .. })), "{events:?}");
}

#[test]
fn a_run_at_once_starts_in_its_prep_with_no_button_press() {
    let world = World::new(1, Tuning::at_once());
    assert_eq!(world.phase, Phase::Prep);
}
