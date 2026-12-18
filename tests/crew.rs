//! A crew of several players (decision 7): who is on the deck, the plane
//! scaled to the crew, a player who joins during a catch watching until the
//! next round (decision 8), a player who leaves, a teammate as the anchor of a
//! line tied across to the plane, and each seat's own view.

use engine::prelude::*;
use landho::{
    DECK, Event, FIRE, PLANE, PLAYER, Phase, Plunger, SEATS, SPOTS, TIE, Tuning, World, player_id,
    seat_of,
};

/// The inputs of a step: `played` seats hold nothing, the rest are away.
fn seats(played: usize) -> [Input; SEATS] {
    std::array::from_fn(|seat| if seat < played { Input::NONE } else { Input::AWAY })
}

/// A world stepped by `pilot` for `frames` steps, every step checked, with
/// each event and its frame.
fn fly(
    world: &mut World,
    frames: u32,
    mut pilot: impl FnMut(&mut World) -> [Input; SEATS],
) -> Vec<(u32, Event)> {
    let mut events = Vec::new();
    for _ in 0..frames {
        let inputs = pilot(world);
        let mut step = Vec::new();
        world.step_players(&inputs, &mut step);
        if let Err(problem) = world.check_invariants() {
            panic!("frame {}: {problem}", world.frame);
        }
        events.extend(step.into_iter().map(|event| (world.frame, event)));
    }
    events
}

fn has(events: &[(u32, Event)], wanted: &Event) -> bool {
    events.iter().any(|(_, event)| event == wanted)
}

fn at(events: &[(u32, Event)], wanted: &Event) -> Option<u32> {
    (events.iter()).find_map(|(frame, event)| (event == wanted).then_some(*frame))
}

/// Turns seat `seat`'s view onto `target`, from where its camera stands,
/// which moves as the view turns.
fn aim_at(world: &mut World, seat: usize, target: Vec3) {
    for _ in 0..30 {
        let gap = target - world.eye(seat);
        world.crew[seat].heading = trig::atan2(gap.y, gap.x);
        world.crew[seat].tilt = -trig::atan2(gap.z, gap.ground().length());
    }
}

/// The bodies of seat `seat`.
fn bodies_of(world: &World, seat: usize) -> usize {
    (world.physics.bodies())
        .filter(|body| seat_of(body.id).is_some_and(|(of, _)| of == seat))
        .count()
}

#[test]
fn alone_the_other_seats_have_no_one_on_the_deck() {
    let mut world = World::new(1, Tuning::at_once());
    fly(&mut world, 30, |_| seats(1));
    assert_eq!(world.crew_size(), 1);
    assert!(world.here(0));
    for seat in 1..SEATS {
        assert!(!world.here(seat) && bodies_of(&world, seat) == 0, "seat {seat}");
    }
}

#[test]
fn two_players_come_on_in_prep_and_the_plane_is_as_heavy_as_both() {
    let tuning = Tuning::at_once();
    let touchdown = tuning.prep_frames + tuning.approach_frames(1) + 1;
    let mut pair = World::new(1, tuning.clone());
    let events = fly(&mut pair, touchdown, |_| seats(2));
    assert_eq!(at(&events, &Event::Joined { seat: 1 }), Some(1), "{events:?}");
    assert_eq!(pair.crew_size(), 2);
    let gap = pair.player(1).pos - SPOTS[1];
    assert!(gap.ground().length() < 1.0, "seat 1 starts at {:?}", pair.player(1).pos);

    let mut alone = World::new(1, tuning);
    fly(&mut alone, touchdown, |_| seats(1));
    let mass = |world: &World| world.physics.mass(PLANE).expect("the plane is down");
    let (pair, alone) = (mass(&pair), mass(&alone));
    assert!((pair / alone - 2.0).abs() < 0.01, "{pair} for two, {alone} for one");
}

#[test]
fn a_player_who_joins_during_a_catch_watches_until_the_next_round() {
    let tuning = Tuning::at_once();
    let comes = tuning.prep_frames + tuning.approach_frames(1) + 10;
    let mut world = World::new(1, tuning);
    let mut events = fly(&mut world, comes + 20, |world| {
        seats(if world.frame + 1 >= comes { 2 } else { 1 })
    });
    assert_eq!(world.phase, Phase::Catch);
    assert!(!world.here(1) && bodies_of(&world, 1) == 0);
    assert_eq!(world.banner(1).as_deref(), Some("YOU JOIN AT THE NEXT ROUND."));
    // Their screen is the deck from where they will stand, with no reticle.
    let mut list = DrawList::new();
    world.draw_seat(1, &mut list);
    assert!(list.tagged("plane").count() > 0 && list.tagged("reticle").count() == 0);

    events.extend(fly(&mut world, 1200, |_| seats(2)));
    let next = (events.iter()).find_map(|(frame, event)| match event {
        Event::Incoming { round: 2 } => Some(*frame),
        _ => None,
    });
    let joined = at(&events, &Event::Joined { seat: 1 });
    let (Some(next), Some(joined)) = (next, joined) else {
        panic!("no second round with seat 1 on the deck: {events:?}");
    };
    assert!(joined > comes + 20 && joined < next, "joined at {joined}, round 2 at {next}");
    assert!(world.here(1));
}

#[test]
fn a_player_who_leaves_takes_their_body_and_their_plunger_with_them() {
    let mut world = World::new(1, Tuning::at_once());
    fly(&mut world, 5, |_| seats(2));
    world.crew[1].tilt = 0.4;
    let events = fly(&mut world, 30, |world| {
        let mut inputs = seats(2);
        inputs[1] = if world.frame == 6 { Input::NONE.holding(FIRE) } else { Input::NONE };
        inputs
    });
    assert!(has(&events, &Event::Stuck { seat: 1, to: DECK }), "{events:?}");
    assert!(bodies_of(&world, 1) == 2);
    let events = fly(&mut world, 5, |_| seats(1));
    assert!(has(&events, &Event::Left { seat: 1 }), "{events:?}");
    assert_eq!(bodies_of(&world, 1), 0);
    assert_eq!(world.crew[1].plunger, Plunger::Held);
    assert!(world.here(0) && world.crew_size() == 1);
}

#[test]
fn a_teammate_shot_and_tied_across_to_the_plane_is_braking_equipment() {
    let tuning = Tuning::at_once();
    let mut world = World::new(1, tuning.clone());
    fly(&mut world, 5, |_| seats(2));
    // Seat 1 shoots seat 0, across the deck from it.
    let teammate = world.player(0).pos;
    aim_at(&mut world, 1, teammate);
    assert_eq!(world.aim(1).map(|hit| hit.body), Some(PLAYER));
    let events = fly(&mut world, 30, |world| {
        let mut inputs = seats(2);
        inputs[1] = if world.frame == 6 { Input::NONE.holding(FIRE) } else { Input::NONE };
        inputs
    });
    assert!(has(&events, &Event::Stuck { seat: 1, to: PLAYER }), "{events:?}");

    // Then ties the line across to the plane as it rolls up the deck.
    let tie_at = tuning.prep_frames + tuning.approach_frames(1) + 60;
    let frames = tie_at + 400 - world.frame;
    let mut most_pull = 0.0f32;
    let events = fly(&mut world, frames, |world| {
        if world.frame + 1 == tie_at
            && let Some(plane) = world.plane()
        {
            let plane = plane.pos;
            aim_at(world, 1, plane);
        }
        if world.frame > tie_at {
            most_pull = most_pull.max(world.pull(0));
        }
        let mut inputs = seats(2);
        inputs[1] = if world.frame + 1 == tie_at + 1 { Input::NONE.holding(TIE) } else { Input::NONE };
        inputs
    });
    let across = Event::TiedAcross {
        seat: 1,
        from: player_id(0),
        to: PLANE,
    };
    assert!(has(&events, &across), "{events:?}");
    assert_eq!(world.crew[1].plunger, Plunger::Held, "seat 1's hands are free");
    // The plane pulls seat 0, who did nothing, off their feet.
    assert!(most_pull > tuning.limp_pull, "the most pull on seat 0 was {most_pull}");
    assert!(has(&events, &Event::Limp { seat: 0 }), "{events:?}");
}

#[test]
fn each_seat_sees_the_deck_from_behind_its_own_shoulder() {
    let mut world = World::new(1, Tuning::at_once());
    fly(&mut world, 5, |_| seats(2));
    assert!((world.eye(0) - world.eye(1)).length() > 50.0);
    let picture = |seat: u32| {
        let mut list = DrawList::new();
        world.draw_seat(seat, &mut list);
        list
    };
    let (zero, one) = (picture(0), picture(1));
    assert_ne!(zero, one);
    // Each draws both players, and its own reticle and hints.
    for list in [&zero, &one] {
        assert_eq!(list.tagged("player").filter(|c| c.tag.is_some_and(|t| t.id == player_id(1))).count(), 2);
        assert!(list.tagged("reticle").count() > 0);
    }
}

#[test]
fn a_script_of_two_tracks_walks_each_player_and_runs_the_same_twice() {
    // A seat a script gives no track holds nothing and plays: the four not
    // played are away for the whole run.
    let script = "wait:5 | right:40 | away:40 | away:40 | away:40 | away:40";
    let run = || {
        let script = Script::parse_for::<World>(script).expect("a valid script");
        let run = Run::<World>::new(1, Tuning::at_once(), script);
        let mut runner = run.runner();
        runner.run_to(run.end());
        runner.into_state()
    };
    let (once, twice) = (run(), run());
    assert_eq!(once, twice);
    assert!(once.here(1) && once.crew_size() == 2);
    // Seat 1 faces the stern, so right is away from the island, toward -y.
    let moved = once.player(1).pos - SPOTS[1];
    assert!(moved.y < -15.0, "seat 1 moved {moved:?}");
    assert!((once.player(0).pos - SPOTS[0]).ground().length() < 1.0);
}
