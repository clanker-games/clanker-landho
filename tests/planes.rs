//! The run's planes, a round each: the biplane, the prop trainer, the prop
//! fighter, the interceptor, the turboprop, the cargo plane and the bomber, and
//! the bomber again after them. Each flies as its own model,
//! with its own box, hook, wings, mass, speed, value and call; the trainer is
//! too heavy for one player bare-handed and a light anchor holds it; the
//! fighter comes in faster, and only a heavy anchor holds it; the interceptor
//! faster still, and a heavy anchor's line pops off its body.

use engine::prelude::*;
use landho::models::{
    AIRLINER, BIPLANE, BOMBER, CARGO, FIGHTER, HEAVY, HOPPER, INTERCEPTOR, JUMBO, PUSHER, PlaneModel, RACER, TRAINER,
    TRIPLANE, TURBOPROP,
};
use landho::{
    BUTTON_AT, COMPUTER_AT, Event, FIRE, Item, LIVES, PLANE, PLAYER, Phase, Plunger, TIE, Tuning,
    World, call, touchdown,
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

/// The numbers of `tuning.toml` as they were tuned, set here so a retune
/// does not break what these tests hold.
fn tuned(start: &str, run: &[&str]) -> Tuning {
    let mut tuning = Tuning {
        start: start.to_string(),
        run: run.iter().map(|name| name.to_string()).collect(),
        big_run: Vec::new(),
        start_money: 3000,
        tow_fall_speed: 140.0,
        tow_fall_frames: 6,
        plunger_hold: 11.0,
        plunger_hold_frames: 3,
        hook_catch: 14.0,
        ..Tuning::default()
    };
    (tuning.biplane.mass, tuning.biplane.speed, tuning.biplane.value) = (10.0, 200.0, 1000);
    (tuning.trainer.mass, tuning.trainer.speed, tuning.trainer.value) = (28.0, 200.0, 1500);
    (tuning.fighter.mass, tuning.fighter.speed, tuning.fighter.value) = (12.0, 280.0, 2000);
    (tuning.interceptor.mass, tuning.interceptor.speed, tuning.interceptor.value) = (10.0, 330.0, 2500);
    tuning
}

/// Puts seat 0 on their feet at `at` on the deck, still.
fn stand_at(world: &mut World, at: Vec3) {
    world.physics.place(PLAYER, vec3(at.x, at.y, 10.0), Turn3::NONE);
    world.physics.set_velocity(PLAYER, Vec3::ZERO);
    fly(world, 2, |_| Input::NONE);
}

/// Each of `presses` held for one step, a step with nothing held between.
fn tap(world: &mut World, presses: &[Input]) {
    for press in presses {
        fly(world, 1, |_| *press);
        fly(world, 1, |_| Input::NONE);
    }
}

/// Turns seat 0's view onto `target`, from where its camera stands.
fn aim_at(world: &mut World, target: Vec3) {
    for _ in 0..30 {
        let gap = target - world.eye(0);
        world.crew[0].heading = trig::atan2(gap.y, gap.x);
        world.crew[0].tilt = -trig::atan2(gap.z, gap.ground().length());
    }
}

/// One player beside the plane's path, clear of every plane's wings, who
/// ties the rope the first step its hook is in reach.
fn bare_handed(plane: &str) -> Vec<(u32, Event)> {
    let mut world = World::new(1, tuned("round", &[plane]));
    stand_at(&mut world, vec3(520.0, 66.0, 0.0));
    fly(&mut world, 2400, |world| {
        if !world.done.tied && world.can_tie(0) { A } else { Input::NONE }
    })
}

/// One player who buys an anchor, the heavy one or the light, has it flown
/// in, presses the button, sticks a plunger in it and ties it across to the
/// plane as it rolls by: the plane is held by the anchor alone.
fn anchored(plane: &str, heavy: bool) -> (Vec<(u32, Event)>, f32) {
    let mut world = World::new(1, tuned("deck", &[plane]));
    stand_at(&mut world, COMPUTER_AT + vec3(8.0, -18.0, 0.0));
    if heavy {
        tap(&mut world, &[A, DOWN, A, B]);
    } else {
        tap(&mut world, &[A, A, B]);
    }
    fly(&mut world, 900, |world| {
        if world.goods.is_empty() || world.supply.is_some() { Input::NONE } else { A }
    });
    let good = world.goods.first().expect("the anchor is on the deck");
    let item = if heavy { Item::HeavyAnchor } else { Item::Anchor };
    assert_eq!(good.item, item);
    let anchor = good.id;
    let from = world.physics.body(anchor).expect("it has a body").pos;
    stand_at(&mut world, BUTTON_AT + vec3(-14.0, -10.0, 0.0));
    tap(&mut world, &[A]);
    assert_eq!(world.phase, Phase::Prep);
    stand_at(&mut world, vec3(from.x - 10.0, from.y - 44.0, 0.0));
    aim_at(&mut world, from + vec3(0.0, 0.0, 14.0));
    let events = fly(&mut world, 30, |world| {
        if world.crew[0].plunger == Plunger::Held { Input::NONE.holding(FIRE) } else { Input::NONE }
    });
    assert!(events.iter().any(|(_, event)| *event == Event::Stuck { seat: 0, to: anchor }), "{events:?}");
    let mut tied = false;
    let events = fly(&mut world, 2400, |world| {
        let Some(plane) = world.plane().map(|plane| plane.pos) else {
            return Input::NONE;
        };
        if tied || world.phase != Phase::Catch || plane.x < from.x - 120.0 {
            return Input::NONE;
        }
        aim_at(world, plane);
        tied = true;
        Input::NONE.holding(TIE)
    });
    let across = Event::TiedAcross {
        seat: 0,
        from: anchor,
        to: PLANE,
    };
    assert!(events.iter().any(|(_, event)| *event == across), "{events:?}");
    let dragged = world.physics.body(anchor).map_or(f32::INFINITY, |body| (body.pos - from).length());
    (events, dragged)
}

#[test]
fn a_run_flies_the_biplane_the_trainer_and_the_fighter_each_as_itself() {
    let tuning = tuned("round", &["biplane", "trainer", "fighter"]);
    assert_eq!(
        [1, 2, 3, 4, 9].map(|round| tuning.plane(round).0),
        [BIPLANE, TRAINER, FIGHTER, FIGHTER, FIGHTER],
        "every round past the last flies the last again"
    );
    // A name that is no plane's flies the biplane.
    let odd = tuned("round", &["glider"]);
    assert_eq!(odd.plane(1).0, BIPLANE);

    // No one ties: each round's plane comes in, rolls off the bow and is
    // lost, and the third ends the run.
    let mut world = World::new(1, tuning.clone());
    let player = world.player_mass();
    let mut seen: Vec<(u32, PlaneModel)> = Vec::new();
    let mut approaches = Vec::new();
    while world.lost < LIVES {
        assert!(world.frame < 6000, "the run did not end: lost {}", world.lost);
        let round = world.round;
        let (model, numbers) = world.flying();
        let (model, numbers) = (model, *numbers);
        let events = fly(&mut world, 1, |_| Input::NONE);
        if events.iter().any(|(_, event)| *event == Event::Incoming { round }) {
            // It shows as its own model, and the pilot calls it.
            assert_eq!(world.banner(0).as_deref(), Some(call(&model)));
            let started = world.frame;
            while world.phase == Phase::Approach {
                // Its hook is where its model's is.
                let plane = world.plane().expect("it flies");
                let hook = world.hook().expect("it has a hook");
                assert!((hook - plane.pos - model.hook).length() < 0.01, "{}", model.name);
                fly(&mut world, 1, |_| Input::NONE);
            }
            assert_eq!(world.phase, Phase::Catch);
            approaches.push(world.frame - started);
            // On the deck it is as heavy as its numbers say, its wheels on
            // the deck, and as fast as its speed.
            let plane = world.plane().expect("it rolls");
            let mass = world.plane_mass().expect("it is a body");
            assert!((mass - numbers.mass * player).abs() < mass * 0.01, "{}: {mass}", model.name);
            assert!((plane.pos.z - touchdown(&model).z).abs() < 1.0, "{}: {:?}", model.name, plane.pos);
            assert!((plane.vel.x - numbers.speed).abs() < 15.0, "{}: {:?}", model.name, plane.vel);
            seen.push((round, model));
        }
    }
    assert_eq!(seen, [(1, BIPLANE), (2, TRAINER), (3, FIGHTER)]);
    // The fighter's approach is shorter by its speed.
    assert_eq!(approaches[0], tuning.approach_frames(1));
    assert!(approaches[2] < approaches[1] * 3 / 4, "{approaches:?}");
}

#[test]
fn a_run_flies_fourteen_planes_and_its_large_ones_are_each_larger() {
    let tuning = Tuning::default();
    assert_eq!(
        [1, 2, 3, 4, 5, 6, 7, 8, 9, 10, 11, 12, 13, 14, 15].map(|round| tuning.plane(round).0),
        [
            BIPLANE, PUSHER, HOPPER, TRAINER, TRIPLANE, FIGHTER, RACER, INTERCEPTOR, TURBOPROP, CARGO, HEAVY, BOMBER,
            AIRLINER, JUMBO, JUMBO,
        ],
        "the run as it ships"
    );
    // Each is longer, wider across its wings and heavier than the last.
    let span = |model: &PlaneModel| model.wing_points().iter().map(|point| point.y.abs()).fold(0.0, f32::max);
    let run = [FIGHTER, TURBOPROP, CARGO, BOMBER, AIRLINER, JUMBO];
    for pair in run.windows(2) {
        assert!(pair[1].size.x > pair[0].size.x + 20.0, "{} after {}", pair[1].name, pair[0].name);
        assert!(span(&pair[1]) > span(&pair[0]), "{} after {}", pair[1].name, pair[0].name);
        assert!(tuning.plane_of(pair[1].name).mass > tuning.plane_of(pair[0].name).mass, "{}", pair[1].name);
    }
    for model in [TURBOPROP, CARGO, BOMBER, AIRLINER, JUMBO] {
        let mut world = World::new(1, tuned("round", &[model.name]));
        let player = world.player_mass();
        let numbers = *world.flying().1;
        while world.phase != Phase::Approach {
            fly(&mut world, 1, |_| Input::NONE);
        }
        assert_eq!(world.banner(0).as_deref(), Some(call(&model)));
        while world.phase == Phase::Approach {
            let plane = world.plane().expect("it flies");
            let hook = world.hook().expect("it has a hook");
            assert!((hook - plane.pos - model.hook).length() < 0.01, "{}", model.name);
            fly(&mut world, 1, |_| Input::NONE);
        }
        let plane = world.plane().expect("it rolls");
        let mass = world.plane_mass().expect("it is a body");
        assert!((mass - numbers.mass * player).abs() < mass * 0.01, "{}: {mass}", model.name);
        assert!((plane.pos.z - touchdown(&model).z).abs() < 1.0, "{}: {:?}", model.name, plane.pos);
        assert!((plane.vel.x - numbers.speed).abs() < 15.0, "{}: {:?}", model.name, plane.vel);
        // Its hook rides low enough to snag a wire.
        let hook = world.hook().expect("it has a hook");
        assert!(hook.z < world.tuning.wire_snag, "{}: its hook at {hook:?}", model.name);
    }
}

#[test]
fn one_player_bare_handed_catches_the_biplane_and_loses_the_trainer_and_the_fighter() {
    for (plane, caught) in [("biplane", true), ("trainer", false), ("fighter", false)] {
        let events = bare_handed(plane);
        assert!(events.iter().any(|(_, event)| *event == Event::Tied { seat: 0 }), "{plane}: {events:?}");
        let end = ending(&events);
        assert_eq!(matches!(end, Some(Event::Caught { .. })), caught, "{plane}: {end:?}");
    }
}

#[test]
fn a_light_anchor_tied_across_holds_the_trainer_and_it_pays_more_than_the_biplane() {
    let (events, dragged) = anchored("trainer", false);
    let Some(Event::Caught { damage, paid }) = ending(&events) else {
        panic!("not caught: {events:?}");
    };
    assert!(dragged > 100.0, "the trainer dragged the anchor only {dragged} units");
    assert!(damage < 0.1 && paid > 1000, "paid {paid} for damage {damage}");
}

#[test]
fn the_fighter_runs_a_light_anchor_off_the_bow_and_a_heavy_one_holds_it() {
    let (light, _) = anchored("fighter", false);
    assert_eq!(ending(&light), Some(Event::Lost), "{light:?}");
    let (heavy, _) = anchored("fighter", true);
    let Some(Event::Caught { paid, .. }) = ending(&heavy) else {
        panic!("not caught: {heavy:?}");
    };
    assert!(paid > 1500, "paid {paid}");
}

#[test]
fn the_interceptor_comes_in_smaller_and_faster_than_the_fighter_and_pops_a_heavy_anchor_off_its_body() {
    // It flies as itself: its model's hook, its mass, its wheels on the deck
    // and its speed, called by the pilot.
    let tuning = tuned("round", &["interceptor"]);
    let mut world = World::new(1, tuning.clone());
    let player = world.player_mass();
    let numbers = *world.flying().1;
    assert_eq!(world.flying().0, INTERCEPTOR);
    while world.phase != Phase::Approach {
        fly(&mut world, 1, |_| Input::NONE);
    }
    assert_eq!(world.banner(0).as_deref(), Some(call(&INTERCEPTOR)));
    while world.phase == Phase::Approach {
        let plane = world.plane().expect("it flies");
        let hook = world.hook().expect("it has a hook");
        assert!((hook - plane.pos - INTERCEPTOR.hook).length() < 0.01);
        fly(&mut world, 1, |_| Input::NONE);
    }
    let plane = world.plane().expect("it rolls");
    let mass = world.plane_mass().expect("it is a body");
    assert!((mass - numbers.mass * player).abs() < mass * 0.01, "{mass}");
    assert!((plane.pos.z - touchdown(&INTERCEPTOR).z).abs() < 1.0, "{:?}", plane.pos);
    assert!((plane.vel.x - numbers.speed).abs() < 15.0, "{:?}", plane.vel);
    let hook = world.hook().expect("it has a hook");
    assert!(hook.z < world.tuning.wire_snag, "its hook at {hook:?}");

    // Smaller and lighter than the fighter, faster, so its approach is the
    // shortest yet, and it pays more.
    let fighter = tuning.plane_of("fighter");
    assert!(INTERCEPTOR.size.x < FIGHTER.size.x && numbers.mass < fighter.mass);
    assert!(numbers.speed > fighter.speed + 30.0 && numbers.value > fighter.value);
    let both = tuned("round", &["fighter", "interceptor"]);
    let (interceptor, fighter) = (both.approach_frames(2), both.approach_frames(1));
    assert!(interceptor + 12 < fighter, "the interceptor's approach {interceptor} frames, the fighter's {fighter}");

    // Bare-handed it is lost, and so with a light anchor. A heavy anchor,
    // which holds the fighter, is tied to its body by suction, and the
    // interceptor yanks it off and runs off the bow.
    assert_eq!(ending(&bare_handed("interceptor")), Some(Event::Lost));
    let (light, _) = anchored("interceptor", false);
    assert_eq!(ending(&light), Some(Event::Lost), "{light:?}");
    let (heavy, _) = anchored("interceptor", true);
    assert!(heavy.iter().any(|(_, event)| matches!(event, Event::Popped { .. })), "{heavy:?}");
    assert_eq!(ending(&heavy), Some(Event::Lost), "{heavy:?}");
}

#[test]
fn the_five_old_planes_each_fly_as_themselves_and_one_rope_holds_only_the_light_two() {
    let mut names = Vec::new();
    for (model, caught) in [(PUSHER, true), (HOPPER, true), (TRIPLANE, false), (RACER, false), (HEAVY, false)] {
        let mut world = World::new(1, tuned("round", &[model.name]));
        while world.phase != Phase::Catch {
            fly(&mut world, 1, |_| Input::NONE);
        }
        assert_eq!(world.flying().0, model);
        assert_eq!(world.phase, Phase::Catch, "{}", model.name);
        // None borrows another's call.
        assert_ne!(call(&model), call(&BIPLANE));
        names.push(call(&model));
        let plane = world.plane().expect("it rolls");
        assert!((plane.vel.x - world.flying().1.speed).abs() < 15.0, "{}: {:?}", model.name, plane.vel);
        // Its hook rides low enough to snag a wire.
        let hook = world.hook().expect("it has a hook");
        assert!(model.hooked && hook.z < world.tuning.wire_snag, "{}: its hook at {hook:?}", model.name);

        let events = bare_handed(model.name);
        assert!(events.iter().any(|(_, event)| *event == Event::Tied { seat: 0 }), "{}: {events:?}", model.name);
        let end = ending(&events);
        assert_eq!(matches!(end, Some(Event::Caught { .. })), caught, "{}: {end:?}", model.name);
    }
    names.sort_unstable();
    names.dedup();
    assert_eq!(names.len(), 5);
}

/// Pictures of the five old planes, each rolling up the deck toward a player
/// beside its path, to look at, in `out/shots/planes`.
#[test]
#[ignore = "pictures, for a person to look at"]
fn pictures() {
    std::fs::create_dir_all("out/shots/planes").expect("a folder for the pictures");
    // How far ahead of the plane the player stands, and how far to its side.
    for (model, ahead, aside) in
        [(PUSHER, 46.0, 62.0), (HOPPER, 46.0, 62.0), (TRIPLANE, 46.0, 62.0), (RACER, 56.0, 66.0), (HEAVY, 130.0, 110.0)]
    {
        let mut world = World::new(1, tuned("round", &[model.name]));
        while world.plane().is_none_or(|plane| world.phase != Phase::Catch || plane.pos.x < 250.0) {
            fly(&mut world, 1, |_| Input::NONE);
        }
        let at = world.plane().expect("it rolls").pos;
        world.physics.place(PLAYER, vec3(at.x + ahead, at.y + aside, 10.0), Turn3::NONE);
        aim_at(&mut world, at);
        let file = format!("out/shots/planes/{}.png", model.name);
        render(&world, Overlay::Off).write_png(file, 2).expect("a picture");
    }
}
