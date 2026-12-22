//! Parachutes: bought, flown in, taken from the deck, thrown, stuck to what
//! they meet and opened by its speed, holding it back; several add up, and
//! one on a player tied to the plane is braking equipment.

use engine::prelude::*;
use landho::{
    BAR, BUTTON_AT, CHUTE, COMPUTER_AT, Chute, Event, Item, PLANE, PLAYER, Phase, Tuning, World,
};

/// Steps `world` for at most `frames` steps with the input `pilot` gives,
/// every step checked, stopping once a plane is caught or lost; gives each
/// event with its frame.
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
        let over = (step.iter()).any(|event| matches!(event, Event::Caught { .. } | Event::Lost));
        events.extend(step.into_iter().map(|event| (world.frame, event)));
        if over {
            break;
        }
    }
    events
}

fn has(events: &[(u32, Event)], wanted: impl Fn(&Event) -> bool) -> bool {
    events.iter().any(|(_, event)| wanted(event))
}

/// The numbers of `tuning.toml` these tests depend on, set as they were
/// tuned, so a retune does not break what they hold.
fn tuned(tuning: Tuning, run: &str) -> Tuning {
    let mut tuning = Tuning {
        run: vec![run.to_string()],
        chute_drag: 1.8,
        chute_speed: 200.0,
        chute_open: 100.0,
        chute_least: 0.25,
        chute_flight: 60,
        island_hit: 0.35,
        island_scrape: 0.3,
        ..tuning
    };
    (tuning.biplane.mass, tuning.biplane.speed) = (10.0, 200.0);
    (tuning.turboprop.mass, tuning.turboprop.speed) = (40.0, 250.0);
    (tuning.cargo.mass, tuning.cargo.speed) = (70.0, 240.0);
    (tuning.bomber.mass, tuning.bomber.speed) = (110.0, 220.0);
    tuning
}

/// Turns seat 0's view onto `target`, from where its camera stands.
fn aim_at(world: &mut World, target: Vec3) {
    for _ in 0..30 {
        let gap = target - world.eye(0);
        world.crew[0].heading = trig::atan2(gap.y, gap.x);
        world.crew[0].tilt = -trig::atan2(gap.z, gap.ground().length());
    }
}

/// Puts seat 0 on their feet at `at` on the deck, still.
fn stand_at(world: &mut World, at: Vec3) {
    world
        .physics
        .place(PLAYER, vec3(at.x, at.y, 10.0), Turn3::NONE);
    world.physics.set_velocity(PLAYER, Vec3::ZERO);
    fly(world, 2, |_| Input::NONE);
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

/// Each of `presses` held for one step, a step with nothing held between.
fn tap(world: &mut World, presses: &[Input]) {
    for press in presses {
        fly(world, 1, |_| *press);
        fly(world, 1, |_| Input::NONE);
    }
}

/// A chute stuck by hand on body `to` at `at`, packed.
fn packed(to: u32, at: Vec3) -> Chute {
    Chute {
        to,
        at,
        open: false,
        behind: vec3(-1.0, 0.0, 0.0),
        pull: 0.0,
                    ..Chute::default()
    }
}

#[test]
fn a_parachute_is_bought_flown_in_and_taken_from_the_deck() {
    let tuning = tuned(
        Tuning {
            start_money: 1000,
            ..Tuning::default()
        },
        "biplane",
    );
    let mut world = World::new(1, tuning);
    stand_at(&mut world, COMPUTER_AT + vec3(8.0, -18.0, 0.0));
    // The fourth row of the list.
    tap(&mut world, &[A, DOWN, DOWN, DOWN]);
    assert_eq!(
        world.shop_rows(0).expect("the list is open")[3],
        "> PARACHUTE       $250"
    );
    tap(&mut world, &[A, B]);
    assert_eq!(world.money, 750);
    let mut delivered = false;
    for _ in 0..900 {
        let events = fly(&mut world, 1, |_| Input::NONE);
        delivered |= has(&events, |event| {
            matches!(event, Event::Delivered { items: 1 })
        });
        if delivered {
            break;
        }
    }
    assert!(delivered, "{:?}", world.supply);
    let pack = world.goods[0];
    assert_eq!((pack.item, pack.fuse), (Item::Parachute, 0));
    assert_eq!(world.name(pack.id), "PARACHUTE");
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert_eq!(
        list.tagged("chute_pack").count(),
        1,
        "the pack is drawn where it lies"
    );
    // Walked over, it is in their pocket, and the hint and the HUD say so.
    let lies = world
        .physics
        .body(pack.id)
        .expect("it lies on the deck")
        .pos;
    world
        .physics
        .place(PLAYER, vec3(lies.x - 6.0, lies.y, 10.0), Turn3::NONE);
    let events = fly(&mut world, 3, |_| Input::NONE);
    assert!(
        has(&events, |event| *event == Event::PickedUp { seat: 0 }),
        "{events:?}"
    );
    assert_eq!(
        (
            world.crew[0].chutes,
            world.crew[0].grenades,
            world.goods.len()
        ),
        (1, 0, 0)
    );
    assert!(
        BAR.line(&world.hints(0), Device::Keyboard)
            .ends_with("C  chute")
    );
    assert!(BAR.line(&world.hints(0), Device::Pad).ends_with("LB chute"));
    let mut list = DrawList::new();
    world.draw(&mut list);
    let counted = (list.commands().iter())
        .any(|command| matches!(&command.op, Op::Text { text, .. } if text == "CHUTES 1"));
    assert!(counted, "the HUD counts it");
    // The run's end takes it with the rest it bought.
    stand_at(&mut world, BUTTON_AT + vec3(-14.0, -10.0, 0.0));
    tap(&mut world, &[A]);
    world.lost = landho::LIVES - 1;
    let events = fly(&mut world, 1500, |_| Input::NONE);
    assert!(
        has(&events, |event| matches!(event, Event::Lost)),
        "{events:?}"
    );
    fly(&mut world, 300, |_| Input::NONE);
    assert_eq!((world.phase, world.crew[0].chutes), (Phase::Waiting, 0));
}

#[test]
fn a_pack_that_meets_the_deck_lies_there_and_is_taken_again() {
    let mut world = World::new(1, tuned(Tuning::default(), "biplane"));
    world.crew[0].chutes = 1;
    stand_at(&mut world, vec3(300.0, -40.0, 0.0));
    aim_at(&mut world, vec3(240.0, -40.0, 0.0));
    let events = fly(&mut world, 1, |_| Input::NONE.holding(CHUTE));
    assert!(
        has(&events, |event| *event == Event::ChuteThrown { seat: 0 }),
        "{events:?}"
    );
    assert_eq!((world.crew[0].chutes, world.goods.len()), (0, 1));
    // It does not stick to the thrower as it leaves their hand, nor to the
    // deck, and lies once its flight is over.
    let events = fly(&mut world, 70, |_| Input::NONE);
    assert!(
        !has(&events, |event| matches!(event, Event::ChuteStuck { .. })),
        "{events:?}"
    );
    assert!(world.chutes.is_empty());
    let pack = world.goods[0];
    assert_eq!((pack.item, pack.fuse), (Item::Parachute, 0));
    // Held, the button throws once; with an empty pocket it throws nothing.
    let lies = world
        .physics
        .body(pack.id)
        .expect("it lies on the deck")
        .pos;
    assert!(lies.x < 290.0, "it was thrown to {lies:?}");
    world
        .physics
        .place(PLAYER, vec3(lies.x + 6.0, lies.y, 10.0), Turn3::NONE);
    fly(&mut world, 3, |_| Input::NONE);
    assert_eq!((world.crew[0].chutes, world.goods.len()), (1, 0));
    world.crew[0].chutes = 0;
    let events = fly(&mut world, 5, |_| Input::NONE.holding(CHUTE));
    assert!(events.is_empty() && world.goods.is_empty(), "{events:?}");
}

#[test]
fn a_parachute_thrown_onto_the_plane_opens_and_stops_it() {
    let tuning = tuned(Tuning::at_once(), "biplane");
    let mut world = World::new(1, tuning.clone());
    world.crew[0].chutes = 1;
    // A player beside the plane's path, ahead of it as it rolls, throws at
    // its box.
    let rolling = tuning.prep_frames + tuning.approach_frames(1) + 20;
    fly(&mut world, rolling, |_| Input::NONE);
    assert_eq!(world.phase, Phase::Catch);
    let plane = *world.plane().expect("the plane rolls");
    stand_at(&mut world, vec3(plane.pos.x + 70.0, -60.0, 0.0));
    let plane = *world.plane().expect("the plane rolls");
    aim_at(&mut world, plane.pos + plane.vel * 0.25);
    let mut events = fly(&mut world, 1, |_| Input::NONE.holding(CHUTE));
    events.extend(fly(&mut world, 40, |_| Input::NONE));
    assert!(
        has(&events, |event| *event == Event::ChuteStuck { to: PLANE }),
        "{events:?}"
    );
    assert!(
        has(&events, |event| *event == Event::ChuteOpened { on: PLANE }),
        "{events:?}"
    );
    assert!(world.goods.is_empty() && world.done.chute_opened);
    let chute = world.chutes[0];
    assert!(chute.open && chute.pull > 0.0, "{chute:?}");
    assert!(
        chute.behind.x < -0.9,
        "it trails astern of the plane: {chute:?}"
    );
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("chute").count() > 0, "the canopy is drawn");
    // No one is tied on, and the plane, which would be lost, is caught.
    let events = fly(&mut world, 1500, |_| Input::NONE);
    assert!(
        has(
            &events,
            |event| matches!(event, Event::Caught { damage, .. } if *damage < 0.01)
        ),
        "{events:?}"
    );
    // The next round has none stuck on: each is used once.
    fly(&mut world, tuning.results_frames + 5, |_| Input::NONE);
    assert!(
        world.chutes.is_empty() && world.round == 2,
        "{:?}",
        world.chutes
    );
}

#[test]
fn a_packed_parachute_waits_for_speed_and_several_stop_a_larger_plane_sooner() {
    // A chute does not open on what stands still.
    let mut world = World::new(1, tuned(Tuning::default(), "biplane"));
    world.chutes.push(packed(PLAYER, vec3(-4.0, 0.0, 6.0)));
    fly(&mut world, 60, |_| Input::NONE);
    assert!(!world.chutes[0].open, "{:?}", world.chutes[0]);
    // The turboprop is lost with one stuck to its tail, and two stop it, and
    // three sooner.
    let stops = |count: usize| {
        let mut world = World::new(1, tuned(Tuning::at_once(), "turboprop"));
        let events = fly(&mut world, 2000, |world| {
            if world.phase == Phase::Catch && world.chutes.is_empty() {
                let tail = world.flying().0.hook + vec3(0.0, 0.0, 12.0);
                for index in 0..count {
                    world
                        .chutes
                        .push(packed(PLANE, tail + vec3(0.0, index as f32 * 4.0, 0.0)));
                }
            }
            Input::NONE
        });
        let caught = has(&events, |event| matches!(event, Event::Caught { .. }));
        caught.then(|| world.plane().expect("the plane stands").pos.x)
    };
    assert_eq!(stops(1), None);
    let two = stops(2).expect("two stop it");
    let three = stops(3).expect("three stop it");
    assert!(three < two - 100.0, "three at {three}, two at {two}");
}

#[test]
fn a_parachute_on_a_player_tied_to_the_plane_is_braking_equipment() {
    // The player ties on as the plane passes and is dragged: with a chute on
    // their back it opens and the plane stops shorter.
    let stopped = |chute: bool| {
        let mut world = World::new(1, tuned(Tuning::at_once(), "biplane"));
        if chute {
            world.chutes.push(packed(PLAYER, vec3(-4.0, 0.0, 6.0)));
        }
        let mut frame = 0;
        let events = fly(&mut world, 1500, |_| {
            frame += 1;
            if frame == 431 { A } else { Input::NONE }
        });
        assert!(
            has(&events, |event| matches!(event, Event::Caught { .. })),
            "{events:?}"
        );
        let opened = has(&events, |event| *event == Event::ChuteOpened { on: PLAYER });
        assert_eq!(opened, chute);
        world.plane().expect("the plane stands").pos.x
    };
    let bare = stopped(false);
    let braked = stopped(true);
    assert!(braked < bare - 60.0, "braked at {braked}, bare at {bare}");
}

#[test]
fn a_thrown_parachute_restored_at_any_frame_steps_as_the_run_did() {
    let tuning = tuned(Tuning::at_once(), "biplane");
    let mut world = World::new(1, tuning.clone());
    world.crew[0].chutes = 1;
    let rolling = tuning.prep_frames + tuning.approach_frames(1) + 20;
    fly(&mut world, rolling, |_| Input::NONE);
    let ahead = world.plane().expect("the plane rolls").pos.x + 70.0;
    stand_at(&mut world, vec3(ahead, -60.0, 0.0));
    let plane = *world.plane().expect("the plane rolls");
    aim_at(&mut world, plane.pos + plane.vel * 0.25);
    let mut opened = false;
    for step in 0..200 {
        let input = if step == 0 {
            Input::NONE.holding(CHUTE)
        } else {
            Input::NONE
        };
        let text = snapshot_json(&world, u64::from(world.frame));
        let mut restored = restore::<World>(&text).expect("the state restores").state;
        let mut events = Vec::new();
        world.step(&input, &mut events);
        restored.step(&input, &mut Vec::new());
        assert_eq!(
            state_hash(&world),
            state_hash(&restored),
            "frame {}",
            world.frame - 1
        );
        opened |= events
            .iter()
            .any(|event| matches!(event, Event::ChuteOpened { .. }));
    }
    assert!(opened);
}

/// A plane with `count` parachutes stuck on its tail at touchdown, put there
/// by hand, and how it ends and where it stopped.
fn chuted(tuning: Tuning, count: usize) -> (Option<Event>, f32) {
    let mut world = World::new(1, tuning);
    fly(&mut world, 2000, |world| {
        if world.phase == Phase::Catch && world.chutes.is_empty() && world.phase_frames < 2 {
            let tail = world.flying().0.hook;
            for index in 0..count {
                world.chutes.push(packed(
                    PLANE,
                    tail + vec3(0.0, index as f32 * 4.0 - 6.0, 12.0),
                ));
            }
        }
        Input::NONE
    });
    let stopped = world.plane().map_or(f32::NAN, |plane| plane.pos.x);
    let end = world.outcome.map(|outcome| {
        if outcome.caught {
            Event::Caught {
                damage: outcome.damage,
                paid: outcome.paid,
            }
        } else {
            Event::Lost
        }
    });
    (end, stopped)
}

/// What parachutes alone do to each plane: `cargo test --release --test
/// chutes -- --nocapture --ignored`.
#[test]
#[ignore]
fn what_chutes_hold() {
    let planes = std::env::var("PLANES")
        .unwrap_or_else(|_| "biplane trainer fighter interceptor turboprop cargo bomber".into());
    for plane in planes.split_whitespace() {
        for count in [0usize, 1, 2, 3, 4, 6, 8] {
            let tuning = Tuning {
                run: vec![plane.to_string()],
                ..Tuning::at_once()
            };
            let (end, stopped) = chuted(tuning, count);
            let end = match end {
                Some(Event::Caught { damage, paid }) => {
                    format!("caught {:.0}% ${paid}", damage * 100.0)
                }
                Some(Event::Lost) => "lost".to_string(),
                other => format!("{other:?}"),
            };
            println!("{plane:9} {count} chutes: {end:18} stopped at x {stopped:5.0}");
        }
    }
}
