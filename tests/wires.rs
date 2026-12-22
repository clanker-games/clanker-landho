//! Arresting wires: a line tied across the deck from a ring on one side to a
//! ring on the other, which the plane's hook snags as it rolls over it and
//! which pays out against a brake. A wire holds a plane back gently; one that
//! pays out all it has parts; several add up; and only the hook snags one.

use engine::prelude::*;
use landho::{
    BUTTON_AT, Chute, Event, FIRE, ISLAND, PLANE, PLAYER, Phase, Plunger, RING_IDS, RING_SPOTS, TIE,
    Tuning, WINGS, World,
};

/// Steps `world` for at most `frames` steps with the input `pilot` gives,
/// every step checked, stopping once a plane is caught or lost; gives each
/// event with its frame.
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

fn ending(events: &[(u32, Event)]) -> Option<Event> {
    (events.iter()).find_map(|(_, event)| matches!(event, Event::Caught { .. } | Event::Lost).then(|| event.clone()))
}

fn count(events: &[(u32, Event)], wanted: impl Fn(&Event) -> bool) -> usize {
    events.iter().filter(|(_, event)| wanted(event)).count()
}

/// The numbers of `tuning.toml` these tests depend on, set as they were
/// tuned, so a retune does not break what they hold.
fn tuned(run: &[&str]) -> Tuning {
    let mut tuning = Tuning {
        start: "deck".to_string(),
        run: run.iter().map(|name| name.to_string()).collect(),
        wire_brake: 5.0,
        wire_soft: 40.0,
        wire_payout: 260.0,
        wire_snag: 14.0,
        start_cable: 8,
        start_rows: 99,
        island_hit: 0.35,
        island_scrape: 0.3,
        chute_drag: 1.8,
        chute_speed: 200.0,
        chute_open: 100.0,
        chute_least: 0.25,
        ..Tuning::default()
    };
    (tuning.biplane.mass, tuning.biplane.speed, tuning.biplane.value) = (10.0, 200.0, 1000);
    (tuning.interceptor.mass, tuning.interceptor.speed, tuning.interceptor.value) = (10.0, 330.0, 2500);
    (tuning.turboprop.mass, tuning.turboprop.speed, tuning.turboprop.value) = (40.0, 250.0, 3000);
    (tuning.cargo.mass, tuning.cargo.speed, tuning.cargo.value) = (70.0, 240.0, 4000);
    // Neither the fire nor the bent hook is what these hold.
    (tuning.turboprop.burns, tuning.cargo.hook_slip) = (0.0, 0.0);
    (tuning.bomber.mass, tuning.bomber.speed, tuning.bomber.value) = (110.0, 220.0, 6000);
    tuning
}

/// Puts seat 0 on their feet at `at` on the deck, still.
fn stand_at(world: &mut World, at: Vec3) {
    world.physics.place(PLAYER, vec3(at.x, at.y, 10.0), Turn3::NONE);
    world.physics.set_velocity(PLAYER, Vec3::ZERO);
    fly(world, 2, |_| Input::NONE);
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

/// The ring in the deck on side `side`, -1 port and 1 starboard, at `x`.
fn ring(x: f32, side: f32) -> (u32, Vec3) {
    (RING_IDS.zip(RING_SPOTS))
        .find(|(_, at)| at.x == x && at.y * side > 100.0)
        .unwrap_or_else(|| panic!("no ring at {x} on side {side}"))
}

/// Seat 0 lays a wire across the deck at `x`, as a player does: stands by
/// the port side, shoots the plunger into the ring there, and ties its line
/// across to the ring opposite. Gives the events.
fn lay_wire(world: &mut World, x: f32) -> Vec<(u32, Event)> {
    let (port, port_at) = ring(x, -1.0);
    let (starboard, starboard_at) = ring(x, 1.0);
    // Across the stern, from inboard of its rings; along the sides, from
    // astern of the port ring.
    let from = if x < 50.0 { vec3(60.0, -70.0, 0.0) } else { vec3(x - 40.0, -110.0, 0.0) };
    stand_at(world, from);
    aim_at(world, port_at + vec3(0.0, 0.0, 4.0));
    let mut events = fly(world, 30, |world| {
        if world.crew[0].plunger == Plunger::Held { Input::NONE.holding(FIRE) } else { Input::NONE }
    });
    assert!(
        events.iter().any(|(_, event)| *event == Event::Stuck { seat: 0, to: port }),
        "the plunger is not in the ring at {x}: {events:?}"
    );
    aim_at(world, starboard_at + vec3(0.0, 0.0, 4.0));
    let mut shot = false;
    events.extend(fly(world, 40, |_| {
        let input = if shot { Input::NONE } else { Input::NONE.holding(TIE) };
        shot = true;
        input
    }));
    let across = Event::TiedAcross {
        seat: 0,
        from: port,
        to: starboard,
    };
    assert!(events.iter().any(|(_, event)| *event == across), "no wire across at {x}: {events:?}");
    events
}

/// A world flying `plane` with wires laid across the deck at each of `at`
/// while the deck waits, and the run started at the button, the player then
/// standing well clear by the port side.
fn wired(tuning: Tuning, at: &[f32]) -> World {
    let mut world = World::new(1, tuning);
    for x in at {
        lay_wire(&mut world, *x);
    }
    stand_at(&mut world, BUTTON_AT + vec3(-14.0, -10.0, 0.0));
    fly(&mut world, 1, |_| Input { a: true, ..Input::NONE });
    assert_eq!(world.phase, Phase::Prep);
    stand_at(&mut world, vec3(900.0, -130.0, 0.0));
    world
}

/// How a plane did against wires: its end, where it stopped, the wires it
/// snagged and those that parted, and whether its wing hit the island.
#[derive(Debug)]
struct Try {
    end: Option<Event>,
    stopped: f32,
    snagged: usize,
    parted: usize,
    island: bool,
}

fn try_wires(tuning: Tuning, at: &[f32]) -> Try {
    try_with(tuning, at, 0)
}

/// As [`try_wires`], with `chutes` parachutes stuck on the plane's tail as
/// it touches down.
fn try_with(tuning: Tuning, at: &[f32], chutes: usize) -> Try {
    let mut world = wired(tuning, at);
    let mut island = false;
    let mut stopped = 0.0;
    let events = fly(&mut world, 2400, |world| {
        if world.phase == Phase::Catch && world.chutes.is_empty() {
            let tail = world.flying().0.hook + vec3(0.0, 0.0, 12.0);
            for index in 0..chutes {
                world.chutes.push(Chute {
                    to: PLANE,
                    at: tail + vec3(0.0, index as f32 * 4.0, 0.0),
                    open: false,
                    behind: vec3(-1.0, 0.0, 0.0),
                    pull: 0.0,
                    ..Chute::default()
                });
            }
        }
        if let Some(plane) = world.plane() {
            stopped = plane.pos.x;
        }
        let touching = world.physics.touching(WINGS);
        island |= touching.iter().any(|touch| touch.other == ISLAND);
        Input::NONE
    });
    Try {
        end: ending(&events),
        stopped,
        snagged: count(&events, |event| matches!(event, Event::Snagged { .. })),
        parted: count(&events, |event| matches!(event, Event::Parted { .. })),
        island,
    }
}

#[test]
fn a_wire_across_the_deck_is_snagged_by_the_hook_and_holds_the_biplane_gently() {
    let tuning = tuned(&["biplane"]);
    let mut world = wired(tuning, &[350.0]);
    assert_eq!(world.ties.len(), 1, "the wire is a line tied across");
    let events = fly(&mut world, 2400, |_| Input::NONE);
    let snagged = events.iter().find_map(|(frame, event)| matches!(event, Event::Snagged { .. }).then_some(*frame));
    let Some(snagged) = snagged else {
        panic!("not snagged: {events:?}");
    };
    // It was snagged as the hook passed over it, and left the ties for the
    // plane's wires.
    let Some(Event::Caught { damage, paid }) = ending(&events) else {
        panic!("not caught: {events:?}");
    };
    assert!(damage < 0.02 && paid > 980, "a wire stops it gently: damage {damage}, paid {paid}");
    assert_eq!(count(&events, |event| matches!(event, Event::Parted { .. })), 0);
    let caught = events.last().map_or(0, |(frame, _)| *frame);
    assert!(caught > snagged, "snagged at {snagged}, caught at {caught}");
    assert!(world.ties.is_empty() && world.wires.len() == 1, "{:?} {:?}", world.ties, world.wires);
    // The wire runs from each ring to the hook, drawn as two cables.
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert_eq!(list.tagged("wire").count(), 2);
    let plane = world.plane().expect("caught").pos;
    assert!(plane.x < 1000.0, "it stopped at {plane:?}");
    // Untouched, the same plane rolls off the bow.
    let mut bare = World::new(1, tuned(&["biplane"]));
    stand_at(&mut bare, BUTTON_AT + vec3(-14.0, -10.0, 0.0));
    let events = fly(&mut bare, 1, |_| Input { a: true, ..Input::NONE });
    let events = [events, fly(&mut bare, 2400, |_| Input::NONE)].concat();
    assert_eq!(ending(&events), Some(Event::Lost), "{events:?}");
}

#[test]
fn a_wire_is_snagged_only_by_the_hook_and_a_line_from_a_ring_to_the_deck_is_none() {
    // A wire across the stern's rings, behind where the biplane's hook comes
    // down, is never passed over and stays a line tied across.
    let mut world = World::new(1, tuned(&["biplane"]));
    let (from, from_at) = (RING_IDS.start, RING_SPOTS[0]);
    let (to, to_at) = (RING_IDS.start + 3, RING_SPOTS[3]);
    stand_at(&mut world, vec3(60.0, -80.0, 0.0));
    aim_at(&mut world, from_at + vec3(0.0, 0.0, 4.0));
    let events = fly(&mut world, 30, |world| {
        if world.crew[0].plunger == Plunger::Held { Input::NONE.holding(FIRE) } else { Input::NONE }
    });
    assert!(events.iter().any(|(_, event)| *event == Event::Stuck { seat: 0, to: from }), "{events:?}");
    aim_at(&mut world, to_at + vec3(0.0, 0.0, 4.0));
    let mut shot = false;
    let events = fly(&mut world, 40, |_| {
        let input = if shot { Input::NONE } else { Input::NONE.holding(TIE) };
        shot = true;
        input
    });
    assert!(events.iter().any(|(_, event)| *event == Event::TiedAcross { seat: 0, from, to }), "{events:?}");
    stand_at(&mut world, BUTTON_AT + vec3(-14.0, -10.0, 0.0));
    fly(&mut world, 1, |_| Input { a: true, ..Input::NONE });
    stand_at(&mut world, vec3(900.0, -130.0, 0.0));
    let events = fly(&mut world, 2400, |_| Input::NONE);
    assert_eq!(count(&events, |event| matches!(event, Event::Snagged { .. })), 0, "{events:?}");
    assert_eq!(ending(&events), Some(Event::Lost));

    // A line from a ring across to the deck by the other side holds by
    // suction at the deck, and is no wire: the hook passes over it.
    let mut world = World::new(1, tuned(&["biplane"]));
    let (port, port_at) = ring(350.0, -1.0);
    stand_at(&mut world, vec3(310.0, -110.0, 0.0));
    aim_at(&mut world, port_at + vec3(0.0, 0.0, 4.0));
    fly(&mut world, 30, |world| {
        if world.crew[0].plunger == Plunger::Held { Input::NONE.holding(FIRE) } else { Input::NONE }
    });
    aim_at(&mut world, vec3(350.0, 130.0, 0.0));
    let mut shot = false;
    let events = fly(&mut world, 40, |_| {
        let input = if shot { Input::NONE } else { Input::NONE.holding(TIE) };
        shot = true;
        input
    });
    let to_deck = Event::TiedAcross {
        seat: 0,
        from: port,
        to: landho::DECK,
    };
    assert!(events.iter().any(|(_, event)| *event == to_deck), "{events:?}");
    stand_at(&mut world, BUTTON_AT + vec3(-14.0, -10.0, 0.0));
    fly(&mut world, 1, |_| Input { a: true, ..Input::NONE });
    stand_at(&mut world, vec3(900.0, -130.0, 0.0));
    let events = fly(&mut world, 2400, |_| Input::NONE);
    assert_eq!(count(&events, |event| matches!(event, Event::Snagged { .. })), 0, "{events:?}");
}

#[test]
fn each_larger_plane_parts_one_wire_more_than_the_last_wants() {
    // One wire parts under the turboprop and it goes off the bow; two hold
    // it. Two part under the cargo plane; three hold it.
    for (plane, few, enough) in [
        ("turboprop", &[225.0][..], &[100.0, 225.0][..]),
        ("cargo", &[100.0, 225.0][..], &[100.0, 225.0, 350.0][..]),
    ] {
        let short = try_wires(tuned(&[plane]), few);
        assert_eq!((short.snagged, short.parted), (few.len(), few.len()), "{plane}: {:?}", short.end);
        assert_eq!(short.end, Some(Event::Lost), "{plane}");
        let held = try_wires(tuned(&[plane]), enough);
        assert_eq!(held.snagged, enough.len(), "{plane}: {:?}", held.end);
        assert!(held.parted < enough.len(), "{plane}: every wire parted");
        let Some(Event::Caught { damage, paid }) = held.end else {
            panic!("{plane}: not caught: {:?}", held.end);
        };
        assert!(damage < 0.02, "{plane}: damage {damage}, paid {paid}");
        assert!(!held.island, "{plane}");
    }
}

#[test]
fn the_bomber_is_crumpled_on_the_island_unless_five_wires_one_across_the_stern_stop_it_short() {
    // Bare, it runs into the island at speed and is wrecked or thrown off
    // the deck by it; with one wire it is caught against the island, dear.
    let bare = try_wires(tuned(&["bomber"]), &[]);
    assert!(bare.island, "stopped at {}", bare.stopped);
    let costly = |end: &Option<Event>| match end {
        Some(Event::Caught { damage, .. }) => *damage > 0.1,
        Some(Event::Lost) => true,
        _ => false,
    };
    assert!(costly(&bare.end), "{:?}", bare.end);
    let one = try_wires(tuned(&["bomber"]), &[225.0]);
    assert!(one.island && costly(&one.end), "{:?}", one.end);
    // With three it reaches the island slowly, and is caught against it:
    // the island is no free backstop, and a wing crumpled on it costs a
    // third of the pay however slowly it came.
    let three = try_wires(tuned(&["bomber"]), &[100.0, 225.0, 350.0]);
    let Some(Event::Caught { damage, .. }) = three.end else {
        panic!("not caught: {:?}", three.end);
    };
    assert!(
        three.island && damage >= 0.35,
        "damage {damage}, on the island {}",
        three.island
    );
    // Five, the first across the stern, where its hook comes down, stop it
    // short of the island, clean.
    let five = try_wires(tuned(&["bomber"]), &[6.0, 100.0, 225.0, 350.0, 475.0]);
    assert!(!five.island, "it stopped at {}, its wing on the island", five.stopped);
    let Some(Event::Caught { damage, .. }) = five.end else {
        panic!("not caught: {:?}", five.end);
    };
    assert!(damage < 0.02, "damage {damage}");
}

/// What wires do to each plane: `cargo test --release --test wires --
/// --nocapture --ignored`.
#[test]
#[ignore]
fn what_wires_hold() {
    let layouts: [&[f32]; 6] = [
        &[],
        &[225.0],
        &[100.0, 225.0],
        &[100.0, 225.0, 350.0],
        &[100.0, 225.0, 350.0, 475.0],
        &[6.0, 100.0, 225.0, 350.0, 475.0],
    ];
    let planes = std::env::var("PLANES").unwrap_or_else(|_| "biplane trainer fighter interceptor turboprop cargo bomber".into());
    for plane in planes.split_whitespace() {
        for at in layouts {
            let tuning = Tuning {
                start: "deck".to_string(),
                run: vec![plane.to_string()],
                start_rows: 99,
                start_cable: 8,
                ..Tuning::default()
            };
            let result = try_wires(tuning, at);
            let end = match result.end {
                Some(Event::Caught { damage, paid }) => format!("caught {:.0}% ${paid}", damage * 100.0),
                Some(Event::Lost) => "lost".to_string(),
                other => format!("{other:?}"),
            };
            println!(
                "{plane:9} {} wires: {end:18} stopped at x {:5.0}, snagged {}, parted {}, island {}",
                at.len(),
                result.stopped,
                result.snagged,
                result.parted,
                result.island
            );
        }
    }
    let _ = PLANE;
}

#[test]
fn wires_and_parachutes_add_up_against_the_bomber() {
    // Three wires and one chute leave it on the island; a second chute stops
    // it short, and so do two wires and three chutes.
    let three = [100.0, 225.0, 350.0];
    let one = try_with(tuned(&["bomber"]), &three, 1);
    assert!(one.island, "{one:?}");
    let two = try_with(tuned(&["bomber"]), &three, 2);
    assert!(
        !two.island && matches!(two.end, Some(Event::Caught { damage, .. }) if damage < 0.02),
        "{two:?}"
    );
    let more = try_with(tuned(&["bomber"]), &[100.0, 225.0], 3);
    assert!(
        !more.island && matches!(more.end, Some(Event::Caught { damage, .. }) if damage < 0.02),
        "{more:?}"
    );
    // The cargo plane, which one wire alone loses, is caught with one chute
    // more.
    let cargo = try_with(tuned(&["cargo"]), &[225.0], 1);
    assert!(
        matches!(cargo.end, Some(Event::Caught { damage, .. }) if damage < 0.02),
        "{cargo:?}"
    );
}

#[test]
fn the_interceptor_has_no_hook_for_a_wire_and_one_parachute_holds_it() {
    // Untouched it runs off the bow; it has no hook, so it rolls over every
    // wire, and one chute on its tail stops it.
    let bare = try_wires(tuned(&["interceptor"]), &[]);
    assert_eq!(bare.end, Some(Event::Lost), "{bare:?}");
    let wires = try_wires(tuned(&["interceptor"]), &[100.0, 225.0, 350.0]);
    assert!(wires.snagged == 0 && wires.end == Some(Event::Lost), "{wires:?}");
    let chute = try_with(tuned(&["interceptor"]), &[], 1);
    assert!(
        matches!(chute.end, Some(Event::Caught { damage, .. }) if damage < 0.02),
        "{chute:?}"
    );
}
