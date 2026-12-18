//! A round of the first milestone: the plane comes in, a player ties a rope
//! to it and is dragged limp, and the plane is caught and pays, or is lost.

use engine::prelude::*;
use landho::{Event, LIVES, Phase, Tuning, World};

/// A run driven by the state: `pilot` gives each step's input from the world
/// as it is. Every step is checked. It returns the world at the end and each
/// event with its frame.
fn fly(frames: u32, mut pilot: impl FnMut(&World) -> Input) -> (World, Vec<(u32, Event)>) {
    let mut world = World::new(1, Tuning::at_once());
    let mut events = Vec::new();
    for _ in 0..frames {
        let input = pilot(&world);
        let mut step = Vec::new();
        world.step(&input, &mut step);
        if let Err(problem) = world.check_invariants() {
            panic!("frame {}: {problem}", world.frame);
        }
        events.extend(step.into_iter().map(|event| (world.frame, event)));
    }
    (world, events)
}

/// Stands still, and presses `a` the first step the hook is in reach.
/// `then` is held after the rope is tied.
fn tie_when_in_reach(then: Input) -> impl FnMut(&World) -> Input {
    move |world: &World| {
        if world.crew[0].tied || world.done.tied {
            then
        } else if world.can_tie(0) {
            Input {
                a: true,
                ..Input::NONE
            }
        } else {
            Input::NONE
        }
    }
}

fn first(events: &[(u32, Event)], wanted: fn(&Event) -> bool) -> Option<&(u32, Event)> {
    events.iter().find(|(_, event)| wanted(event))
}

#[test]
fn a_plane_no_one_ties_rolls_off_the_bow_and_is_lost() {
    let (world, events) = fly(1200, |_| Input::NONE);
    let lost = first(&events, |event| matches!(event, Event::Lost));
    assert!(lost.is_some(), "no plane lost: {events:?}");
    assert!(
        first(&events, |event| matches!(event, Event::Caught { .. })).is_none(),
        "{events:?}"
    );
    assert_eq!((world.lost, world.money), (1, 0));
}

#[test]
fn a_player_who_ties_on_is_dragged_limp_and_the_plane_is_caught_and_pays() {
    let (world, events) = fly(1200, tie_when_in_reach(Input::NONE));
    let tied = first(&events, |event| matches!(event, Event::Tied { seat: 0 }));
    let limp = first(&events, |event| matches!(event, Event::Limp { seat: 0 }));
    let caught = first(&events, |event| matches!(event, Event::Caught { .. }));
    let (Some(tied), Some(limp), Some(caught)) = (tied, limp, caught) else {
        panic!("tied, limp and caught are not all there: {events:?}");
    };
    assert!(tied.0 < limp.0 && limp.0 < caught.0, "{events:?}");
    let Event::Caught { damage, paid } = caught.1 else {
        unreachable!()
    };
    assert!(paid > 0 && damage < 0.5, "paid {paid} for damage {damage}");
    assert_eq!(world.money, paid);
    assert!(
        first(&events, |event| matches!(event, Event::Lost)).is_none(),
        "{events:?}"
    );
}

#[test]
fn the_rope_reads_the_pull_and_letting_go_unties_it() {
    let (world, events) = fly(600, |world: &World| {
        if world.crew[0].tied && world.frame >= world.crew[0].tied_at + 20 {
            // A fresh press: let go.
            Input {
                a: world.frame == world.crew[0].tied_at + 20,
                ..Input::NONE
            }
        } else if !world.done.tied && world.can_tie(0) {
            Input {
                a: true,
                ..Input::NONE
            }
        } else {
            Input::NONE
        }
    });
    assert!(
        first(&events, |event| matches!(event, Event::Cut { seat: 0 })).is_some(),
        "{events:?}"
    );
    assert!(!world.crew[0].tied);
    assert_eq!(world.pull(0), 0.0);
}

#[test]
fn a_limp_player_stands_again_after_a_while() {
    let tuning = Tuning::at_once();
    let (_, events) = fly(1200, tie_when_in_reach(Input::NONE));
    let limp = first(&events, |event| matches!(event, Event::Limp { seat: 0 })).map(|(frame, _)| *frame);
    let stood = first(&events, |event| matches!(event, Event::Stood { seat: 0 })).map(|(frame, _)| *frame);
    match (limp, stood) {
        (Some(limp), Some(stood)) => assert_eq!(stood, limp + tuning.limp_frames),
        _ => panic!("limp {limp:?} and stood {stood:?}: {events:?}"),
    }
}

#[test]
fn the_round_goes_prep_approach_catch_results_and_on_to_the_next() {
    let tuning = Tuning::at_once();
    let (world, events) = fly(1800, tie_when_in_reach(Input::NONE));
    let incoming: Vec<u32> = (events.iter())
        .filter_map(|(frame, event)| matches!(event, Event::Incoming { .. }).then_some(*frame))
        .collect();
    assert_eq!(incoming[0], tuning.prep_frames, "{events:?}");
    let touchdown = first(&events, |event| matches!(event, Event::Touchdown)).map(|(f, _)| *f);
    assert_eq!(
        touchdown,
        Some(tuning.prep_frames + tuning.approach_frames(1))
    );
    assert!(incoming.len() >= 2, "no second plane: {events:?}");
    assert!(world.round >= 2);
}

#[test]
fn three_lost_planes_end_the_run_and_the_next_starts_with_nothing() {
    let (world, events) = fly(5000, |_| Input::NONE);
    let over = first(&events, |event| matches!(event, Event::RunOver { .. }));
    assert!(over.is_some(), "{events:?}");
    let lost = (events.iter())
        .filter(|(_, event)| matches!(event, Event::Lost))
        .count();
    assert!(lost >= LIVES as usize);
    assert!(world.lost < LIVES && world.money == 0);
}

#[test]
fn the_mouse_turns_and_tilts_the_view_and_the_arrows_walk_the_way_it_faces() {
    let script = Script::parse_inline("~0,30:5 ~1047,0:1 up:30").expect("a valid script");
    let run = Run::<World>::new(1, Tuning::at_once(), script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    let world = runner.into_state();
    let start = landho::START;
    // Half a turn and a little: from the stern toward the bow.
    assert!(world.crew[0].heading.abs() < 0.1, "heading {}", world.crew[0].heading);
    assert!(world.crew[0].tilt > 0.4, "tilt {}", world.crew[0].tilt);
    assert!(
        world.player(0).pos.x > start.x + 20.0,
        "{:?}",
        world.player(0).pos
    );
    assert_eq!(world.phase, Phase::Prep);
}

#[test]
fn a_plane_that_hits_a_standing_player_knocks_them_flat() {
    let mut world = World::new(1, Tuning::at_once());
    let start = landho::START;
    world
        .physics
        .place(landho::PLAYER, vec3(start.x, 0.0, start.z), Turn3::NONE);
    let mut events = Vec::new();
    for _ in 0..600 {
        world.step(&Input::NONE, &mut events);
        if let Err(problem) = world.check_invariants() {
            panic!("frame {}: {problem}", world.frame);
        }
    }
    assert!(events.contains(&Event::Knocked { seat: 0 }), "{events:?}");
    assert!(world.done.knocked);
}

#[test]
fn a_wing_knocks_flat_a_player_who_stands_clear_of_the_planes_body() {
    // Beside the plane's path, past its box but under its lower wing: the box
    // passes them by, and the wing does not.
    let mut world = World::new(1, Tuning::at_once());
    let start = landho::START;
    let beside = landho::models::BIPLANE.size.y / 2.0 + landho::PLAYER_RADIUS + 9.0;
    world
        .physics
        .place(landho::PLAYER, vec3(start.x, beside, start.z), Turn3::NONE);
    let mut events = Vec::new();
    let mut knocked_beside = None;
    for _ in 0..600 {
        let mut step = Vec::new();
        world.step(&Input::NONE, &mut step);
        if let Err(problem) = world.check_invariants() {
            panic!("frame {}: {problem}", world.frame);
        }
        if step.contains(&Event::Knocked { seat: 0 }) {
            let (Some(plane), player) = (world.plane(), world.player(0)) else {
                panic!("frame {}: no plane", world.frame);
            };
            knocked_beside = Some((player.pos - plane.pos).y.abs());
        }
        events.extend(step);
    }
    let Some(gap) = knocked_beside else {
        panic!("never knocked: {events:?}");
    };
    // Knocked from further off the plane's middle line than its box reaches.
    let reach = landho::models::BIPLANE.size.y / 2.0 + landho::PLAYER_RADIUS;
    assert!(gap > reach, "knocked {gap} from the middle line, in the box's reach of {reach}");
}

#[test]
fn the_tie_window_is_long_enough_to_find_and_the_hint_comes_first() {
    // A player who stands where they start: the frames the hook is in reach,
    // and the frames before that the hint says to get to it.
    let (mut in_reach, mut near, mut near_first) = (0, 0, None);
    let (_, _) = fly(500, |world: &World| {
        if world.can_tie(0) {
            in_reach += 1;
        } else if world.hook_near(0) {
            near += 1;
            near_first.get_or_insert(world.frame);
        }
        Input::NONE
    });
    let tuning = Tuning::at_once();
    assert!(
        in_reach as f32 * DT >= 0.75,
        "the hook is in reach for {in_reach} frames"
    );
    assert!(
        near as f32 * DT >= 0.5,
        "the hint to get to the hook shows for {near} frames, first at {near_first:?}"
    );
    assert!(tuning.reach > tuning.line_length, "{tuning:?}");
}

#[test]
fn a_tied_player_who_walks_away_cannot_tow_the_plane_back() {
    // Tied on and dragged until the plane is caught, then walking toward the
    // stern, away from the hook, for three seconds of the results.
    let mut caught_at = None;
    let mut plane_x = Vec::new();
    let (world, events) = fly(1000, |world: &World| {
        if world.done.caught {
            caught_at.get_or_insert(world.frame);
            if let Some(plane) = world.plane() {
                plane_x.push(plane.pos.x);
            }
            // The view still faces the stern, as it did at the start.
            Input {
                up: true,
                ..Input::NONE
            }
        } else {
            tie_when_in_reach(Input::NONE)(world)
        }
    });
    assert!(caught_at.is_some() && world.crew[0].tied, "{events:?}");
    let (Some(first), Some(least)) = (
        plane_x.first(),
        plane_x.iter().copied().reduce(f32::min),
    ) else {
        panic!("no plane after the catch: {events:?}");
    };
    assert!(
        first - least < 8.0,
        "the plane was towed {} units back, from {first} to {least}",
        first - least
    );
}
