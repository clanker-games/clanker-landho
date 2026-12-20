//! Lines that hold and lines that pop, and the crew's feet: every start spot
//! is clear of the widest plane's wings; a line that tows a player faster
//! than they can run takes them off their feet; a line held by a plunger's
//! suction pops off under a hard stop; and a ring in the deck, an anchor or
//! the plane's hook holds whatever pulls it, with no cup drawn there.

use engine::prelude::*;
use landho::models::PLANES;
use landho::{
    DECK, Event, FIRE, LINK_IDS, PLANE, PLAYER, PLAYER_HEIGHT, PLAYER_RADIUS, PLUNGER, Phase, Plunger, RING_IDS,
    RING_SPOTS, SEATS, SPOTS, TIE, Tuning, World,
};

/// Steps `world` for `frames` steps with the input `pilot` gives, every step
/// checked, and gives each event with its frame.
fn fly(world: &mut World, frames: u32, mut pilot: impl FnMut(&mut World) -> Input) -> Vec<(u32, Event)> {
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

fn has(events: &[(u32, Event)], wanted: impl Fn(&Event) -> bool) -> bool {
    events.iter().any(|(_, event)| wanted(event))
}

fn at(events: &[(u32, Event)], wanted: impl Fn(&Event) -> bool) -> Option<u32> {
    events.iter().find_map(|(frame, event)| wanted(event).then_some(*frame))
}

/// A run started at once, with the numbers of `tuning.toml` that these tests
/// depend on set as they were tuned, so a retune does not break them.
fn tuned() -> Tuning {
    Tuning {
        start_rows: 99,
        tow_fall_speed: 140.0,
        tow_fall_frames: 6,
        plunger_hold: 11.0,
        plunger_hold_frames: 3,
        hook_catch: 14.0,
        ..Tuning::at_once()
    }
}

/// Turns seat 0's view onto `target`, from where its camera stands, which
/// moves as the view turns.
fn aim_at(world: &mut World, target: Vec3) {
    for _ in 0..30 {
        let gap = target - world.eye(0);
        world.crew[0].heading = trig::atan2(gap.y, gap.x);
        world.crew[0].tilt = -trig::atan2(gap.z, gap.ground().length());
    }
}

/// The name in the middle of seat 0's reticle, if it locks on something.
fn reticle_name(world: &World) -> Option<String> {
    let mut list = DrawList::new();
    world.draw(&mut list);
    list.tagged("reticle").find_map(|command| match &command.op {
        Op::Text { text, .. } if command.tag.is_some_and(|tag| tag.id == 2) => Some(text.clone()),
        _ => None,
    })
}

#[test]
fn every_start_spot_is_clear_of_the_widest_wings_and_a_crew_waiting_there_is_not_knocked() {
    // A wing low enough to hit a player standing, with room for the figure's
    // helmet over the capsule, reaches no start spot; the large planes' high
    // wings pass over the crew's heads.
    let head_room = PLAYER_HEIGHT + 6.0;
    let reach = (PLANES.iter())
        .flat_map(|plane| plane.wing_points().into_iter().map(move |point| (plane, point)))
        .filter(|(plane, point)| point.z + plane.size.z / 2.0 < head_room)
        .map(|(_, point)| point.y.abs())
        .fold(0.0f32, f32::max);
    assert!(reach >= 56.0, "the fighter's wings reach {reach}");
    for (seat, spot) in SPOTS.iter().enumerate() {
        assert!(spot.y.abs() - PLAYER_RADIUS > reach + 4.0, "seat {seat} at {spot:?}, wings reach {reach}");
    }
    // A crew of six stands at its starts while the fighter, the widest low
    // wing, and the bomber, the widest high one, come in and roll the length
    // of the deck.
    for plane in ["fighter", "bomber"] {
        let tuning = Tuning {
            run: vec![plane.to_string()],
            ..tuned()
        };
        let mut world = World::new(1, tuning);
        let mut events = Vec::new();
        for _ in 0..900 {
            let mut step = Vec::new();
            world.step_players(&[Input::NONE; SEATS], &mut step);
            events.extend(step);
        }
        assert!(events.contains(&Event::Touchdown), "{plane}: {events:?}");
        assert!(!events.iter().any(|event| matches!(event, Event::Knocked { .. })), "{plane}: {events:?}");
    }
}

/// A player at their start who ties on at frame 431, as the plane rolls by,
/// with `tuning`.
fn tie_at_431(tuning: Tuning) -> Vec<(u32, Event)> {
    let mut world = World::new(1, tuning);
    fly(&mut world, 900, |world| Input {
        a: world.frame + 1 == 431,
        ..Input::NONE
    })
}

#[test]
fn a_line_that_tows_a_player_faster_than_they_can_run_takes_them_off_their_feet() {
    // From the start the rope comes taut gently, and yanks no one: without
    // the rule the player rides the whole drag on their boots.
    let untouched = Tuning {
        tow_fall_speed: f32::MAX,
        ..tuned()
    };
    let events = tie_at_431(untouched);
    assert!(has(&events, |event| *event == Event::Tied { seat: 0 }), "{events:?}");
    assert!(!has(&events, |event| *event == Event::Limp { seat: 0 }), "{events:?}");
    // With it, they go over within a few steps of going faster than a run.
    let events = tie_at_431(tuned());
    let tied = at(&events, |event| *event == Event::Tied { seat: 0 });
    let limp = at(&events, |event| *event == Event::Limp { seat: 0 });
    let (Some(tied), Some(limp)) = (tied, limp) else {
        panic!("not tied and limp: {events:?}");
    };
    assert!(limp > tied && limp < tied + 90, "tied at {tied}, limp at {limp}");
}

/// The script of AGENTS.md: a plunger shot into the deck by the player's
/// feet, and its line tied across to the plane as it rolls past.
fn deck_tie(tuning: Tuning) -> (World, Vec<(u32, Event)>) {
    let mut world = World::new(1, tuning);
    let events = fly(&mut world, 780, |world| {
        let frame = world.frame + 1;
        let mut input = Input::NONE;
        if frame == 6 {
            input = Input { look: (0, 100), ..Input::NONE }.holding(FIRE);
        }
        if frame == 17 {
            input.look = (0, -100);
        }
        if frame == 378 {
            input = Input { look: (150, 40), ..Input::NONE }.holding(TIE);
        }
        input
    });
    (world, events)
}

#[test]
fn a_line_held_by_the_plungers_suction_on_the_deck_pops_off_under_a_hard_stop() {
    let across = Event::TiedAcross {
        seat: 0,
        from: DECK,
        to: PLANE,
    };
    let popped = Event::Popped { from: DECK, to: PLANE };
    // Suction that held anything holds the plane.
    let (_, events) = deck_tie(Tuning {
        plunger_hold: f32::MAX,
        ..tuned()
    });
    assert!(has(&events, |event| *event == across), "{events:?}");
    assert!(!has(&events, |event| *event == popped), "{events:?}");
    // As tuned it pops off as the line snaps taut, and the line is gone.
    let (world, events) = deck_tie(tuned());
    let (Some(tied), Some(off)) = (at(&events, |event| *event == across), at(&events, |event| *event == popped)) else {
        panic!("not tied and popped: {events:?}");
    };
    assert!(off > tied && off < tied + 120, "tied at {tied}, popped at {off}");
    assert!(world.ties.is_empty() && world.done.popped);
}

/// From beside the stern, a plunger shot into the stern's ring nearest and
/// its line's other end at the plane's hook as it rolls by, with `tuning`:
/// the events from the shot at the hook, and the reticle's name for the hook.
fn ring_to_hook(tuning: Tuning) -> (Vec<(u32, Event)>, Option<String>) {
    let mut world = World::new(1, tuning);
    // The rings stand along the edges and across the stern, each named by
    // the reticle and drawn.
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert_eq!(list.tagged("ring").count(), RING_SPOTS.len());
    let ring = RING_IDS.start + 2;
    let spot = RING_SPOTS[2];
    assert!(spot.x < 10.0 && spot.y > 0.0, "{spot:?}");

    // From beside the stern, clear of the plane's path, a plunger shot into
    // the ring clips on, and no cup is drawn there.
    world.physics.place(PLAYER, vec3(70.0, 95.0, 10.0), Turn3::NONE);
    world.physics.set_velocity(PLAYER, Vec3::ZERO);
    fly(&mut world, 2, |_| Input::NONE);
    aim_at(&mut world, spot + vec3(0.0, 0.0, 4.0));
    assert_eq!(world.aim(0).map(|hit| hit.body), Some(ring));
    assert_eq!(reticle_name(&world).as_deref(), Some("RING"));
    let events = fly(&mut world, 20, |world| {
        if world.crew[0].plunger == Plunger::Held { Input::NONE.holding(FIRE) } else { Input::NONE }
    });
    assert!(has(&events, |event| *event == Event::Stuck { seat: 0, to: ring }), "{events:?}");
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("plunger").all(|command| command.tag.is_none_or(|tag| tag.id != PLUNGER)));

    // As the plane rolls by, the line's other end is shot at its hook, led
    // by how far the plane rolls while it flies, and clips onto the hook.
    let mut aimed = None;
    let events = fly(&mut world, 700, |world| {
        let (Some(plane), Some(hook)) = (world.plane().copied(), world.hook()) else {
            return Input::NONE;
        };
        if aimed.is_some() || world.phase != Phase::Catch || hook.x < 160.0 {
            return Input::NONE;
        }
        // Looked at, the hook is named; the shot is led ahead of it.
        aim_at(world, hook);
        aimed = Some(reticle_name(world));
        let flight = (hook - world.muzzle(0)).length() / world.tuning.plunger_speed;
        aim_at(world, hook + plane.vel * flight);
        Input::NONE.holding(TIE)
    });
    let across = Event::TiedAcross {
        seat: 0,
        from: ring,
        to: PLANE,
    };
    assert!(has(&events, |event| *event == across), "{events:?}");
    (events, aimed.flatten())
}

#[test]
fn a_line_from_a_ring_in_the_stern_to_the_planes_hook_holds_and_stops_the_plane() {
    let (events, aimed) = ring_to_hook(tuned());
    assert_eq!(aimed.as_deref(), Some("HOOK"), "the reticle names the hook");
    assert!(!has(&events, |event| matches!(event, Event::Popped { .. })), "{events:?}");
    assert!(has(&events, |event| matches!(event, Event::Caught { .. })), "{events:?}");
    // The same line with no hook to clip onto, held on the plane by suction,
    // pops off: the hook held a stop suction does not.
    let suction = Tuning {
        hook_catch: 0.0,
        ..tuned()
    };
    let (events, aimed) = ring_to_hook(suction);
    assert_eq!(aimed.as_deref(), Some("PLANE"));
    let ring = RING_IDS.start + 2;
    assert!(has(&events, |event| *event == Event::Popped { from: ring, to: PLANE }), "{events:?}");
}

#[test]
fn a_ring_an_anchor_and_the_hook_hold_and_nothing_else_does() {
    let mut world = World::new(1, tuned());
    fly(&mut world, 2, |_| Input::NONE);
    assert!(world.holds(None) && world.holds(Some(RING_IDS.start)));
    for id in [DECK, PLANE, PLAYER] {
        assert!(!world.holds(Some(id)), "{id}");
    }
    // The plane's hook, once it is in the air, and its body away from it.
    let prep = world.tuning.prep_frames;
    fly(&mut world, prep + 5, |_| Input::NONE);
    let hook = world.hook().expect("the plane is coming");
    assert!(world.holds_at(Some(PLANE), hook + vec3(0.0, 0.0, 10.0)));
    assert!(!world.holds_at(Some(PLANE), hook + vec3(30.0, 0.0, 0.0)));
}

#[test]
fn a_plunger_stuck_in_a_chain_is_back_in_the_gun_when_the_chain_goes() {
    // Two players: seat 0 ties the rope to the trainer, too heavy for them,
    // and seat 2, on the same side, shoots a plunger into seat 0's chain as it lies on the deck.
    let tuning = Tuning {
        run: vec!["trainer".to_string()],
        ..tuned()
    };
    let mut world = World::new(1, tuning);
    let mut stuck_to_a_link = false;
    let mut shot = false;
    let mut events = Vec::new();
    for _ in 0..1500 {
        let mut inputs = [Input::AWAY; SEATS];
        inputs[0] = Input {
            a: !world.done.tied && world.can_tie(0),
            ..Input::NONE
        };
        inputs[2] = Input::NONE;
        if world.crew[0].chain && !shot && world.crew[2].limp == 0 && world.here(2) {
            // The first link the reticle locks onto, looked at from seat 2.
            for id in LINK_IDS {
                let Some(link) = world.physics.body(id).map(|link| link.pos) else {
                    continue;
                };
                for _ in 0..30 {
                    let gap = link - world.eye(2);
                    world.crew[2].heading = trig::atan2(gap.y, gap.x);
                    world.crew[2].tilt = -trig::atan2(gap.z, gap.ground().length());
                }
                if world.aim(2).is_some_and(|hit| hit.body == id) {
                    inputs[2] = Input::NONE.holding(FIRE);
                    shot = true;
                    break;
                }
            }
        }
        let mut step = Vec::new();
        world.step_players(&inputs, &mut step);
        if let Err(problem) = world.check_invariants() {
            panic!("frame {}: {problem}", world.frame);
        }
        stuck_to_a_link |= world.crew[2].plunger.stuck_to().is_some_and(|to| LINK_IDS.contains(&to));
        events.extend(step);
    }
    assert!(stuck_to_a_link, "seat 2's plunger never stuck in the chain: {events:?}");
    assert!(events.contains(&Event::Lost), "{events:?}");
    assert!(!world.crew[0].chain && world.crew[2].plunger == Plunger::Held);
}
