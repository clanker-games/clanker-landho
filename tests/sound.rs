//! The sounds: a round plays each of its moments, every sound of the assets
//! is one something plays, only its own player hears a plunger come back,
//! and the voices, the sounds that last, follow the state: the sea, the
//! plane's engine from astern on the side the plane is seen and by the kind of
//! plane it is, a wire that holds it, a helicopter's rotor, steps, a limp
//! player scraping along the deck and a gun's reel, the water by the ship's
//! side and over a head under it, a gull, a fan, the foam cannon and the winch.

use engine::prelude::*;
use engine::seen;
use engine::sound::{Sounding, sounding};
use landho::sound::{GULL_EVERY, GULL_LASTS, LAPS_ON_DECK, PAN, SEA_ON_DECK, STEPS_PACE, engine_of};
use landho::{
    BUTTON_AT, Event, FIRE, Item, PLANE, PLAYER, Phase, Plunger, SEA_LEVEL, SEATS, TIE, Tuning, Upgrade,
    World, player_id,
};

/// A script run from frame 0 with a run started at once, a track a seat and
/// the seats it gives no track away, every step checked as `sim` checks it,
/// the sounds its events name and the voices its states name among it. Gives
/// `keep` each state, and returns the last with every event and its frame.
fn play(script: &str, mut keep: impl FnMut(&World)) -> (World, Vec<(u64, Event)>) {
    play_with(Tuning::at_once(), script, &mut keep)
}

fn play_with(
    tuning: Tuning,
    script: &str,
    keep: &mut dyn FnMut(&World),
) -> (World, Vec<(u64, Event)>) {
    let parse = |script: &str| Script::parse_for::<World>(script).expect("a valid script");
    let frames = Run::<World>::new(1, tuning.clone(), parse(script)).end();
    let empty = SEATS - script.split('|').count();
    let crew = format!("{script}{}", format!(" | away:{frames}").repeat(empty));
    let run = Run::<World>::new(1, tuning, parse(&crew));
    let mut runner = run.runner();
    while runner.frame() < run.end() {
        runner.step();
        if let Err(problem) = check_runner(&runner) {
            panic!("frame {}: {problem:?}", runner.frame());
        }
        keep(runner.state());
    }
    let events = (runner.events().iter())
        .map(|framed| (framed.frame, framed.event.clone()))
        .collect();
    (runner.into_state(), events)
}

/// Seat `seat`'s voices of `name` in a state.
fn voices(world: &World, seat: u32, name: &str) -> Vec<Sounding> {
    (sounding(world, seat).into_iter())
        .filter(|voice| voice.name == name)
        .collect()
}

fn voice(world: &World, name: &str) -> Option<Sounding> {
    voices(world, 0, name).into_iter().next()
}

/// Where a thing drawn for seat 0 is across the picture, from -1, its left
/// edge, to 1.
fn across(world: &World, kind: &str, id: u32) -> f32 {
    let seen = seen(world);
    let row = seen.tag(kind, id).unwrap_or_else(|| panic!("{kind} {id} is not drawn"));
    let bounds = row.bounds.unwrap_or_else(|| panic!("{kind} {id} is not on the canvas"));
    let middle = bounds.x as f32 + bounds.w as f32 / 2.0;
    middle / (seen.canvas.0 as f32 / 2.0) - 1.0
}

#[test]
fn a_round_plays_its_moments_in_order() {
    // The player ties on as the plane passes, is yanked limp and dragged, and
    // the plane is caught.
    let (world, events) = play("wait:430 a wait:400", |_| {});
    assert!(world.done.caught, "{events:?}");
    let heard: Vec<&str> = (events.iter())
        .filter_map(|(_, event)| World::sound_seat(event, 0))
        .collect();
    let mut wanted = ["incoming", "touchdown", "tie", "yank", "paid"].into_iter().peekable();
    for name in &heard {
        if wanted.peek() == Some(name) {
            wanted.next();
        }
    }
    assert_eq!(wanted.next(), None, "heard {heard:?}");
    // The bell is the plane's showing and the payout its catch, on their frames.
    let frame_of = |wanted: &str| {
        (events.iter())
            .find(|(_, event)| World::sound_seat(event, 0) == Some(wanted))
            .map(|(frame, _)| *frame)
    };
    let tuning = Tuning::at_once();
    assert_eq!(frame_of("incoming"), Some(u64::from(tuning.prep_frames)));
    assert_eq!(World::sound(&Event::Caught { damage: 0.0, paid: 1000 }), Some("paid"));
}

#[test]
fn every_sound_of_the_file_is_one_an_event_or_a_voice_plays() {
    let events = [
        Event::Incoming { round: 1 },
        Event::Touchdown,
        Event::Joined { seat: 0 },
        Event::Left { seat: 0 },
        Event::Tied { seat: 0 },
        Event::Cut { seat: 0 },
        Event::Limp { seat: 0 },
        Event::Knocked { seat: 0 },
        Event::Tripped { seat: 0 },
        Event::Shot { seat: 0 },
        Event::Stuck { seat: 0, to: 0 },
        Event::Missed { seat: 0 },
        Event::ShotAcross { seat: 0 },
        Event::TiedAcross { seat: 0, from: 0, to: 3 },
        Event::Dropped { seat: 0 },
        Event::Stood { seat: 0 },
        Event::Started { seat: 0 },
        Event::Fell { seat: 0 },
        Event::Winched { seat: 0 },
        Event::Rescued { seat: 0 },
        Event::Bought { seat: 0, item: Item::Grenade },
        Event::SupplyInbound { items: 1 },
        Event::Delivered { items: 1 },
        Event::SupplyLost { items: 1 },
        Event::Sunk { item: Item::Anchor },
        Event::PickedUp { seat: 0 },
        Event::Threw { seat: 0 },
        Event::Pulse { pushed: 0 },
        Event::Blasted { seat: 0 },
        Event::ChuteThrown { seat: 0 },
        Event::ChuteStuck { to: 0 },
        Event::ChuteOpened { on: 0 },
        Event::Caught { damage: 0.0, paid: 1000 },
        Event::Lost,
        Event::RunOver { money: 0 },
        Event::Fitted { seat: 0, slot: 0, upgrade: None },
        Event::HarpoonShot { seat: 0 },
        Event::Harpooned { seat: 0 },
        Event::HarpoonMissed { seat: 0 },
        Event::OnTheDrum,
        Event::Foaming { seat: 0 },
        Event::Slipped { seat: 0 },
        Event::Bailed { seat: 0 },
        Event::Saved { seat: 0 },
        Event::HookSlipped { from: 20, to: 21 },
        Event::FireOut,
        Event::Switched { seat: 0, material: landho::Material::Band },
        Event::Frayed,
        Event::Snapped { material: landho::Material::Chain },
        Event::NoCable { seat: 0 },
        Event::Detonated { seat: 0, channel: 1 },
        Event::Chose { seat: 0 },
        Event::Crumpled,
        Event::PoleSnapped,
        Event::RampKnocked,
    ];
    check_sounds::<World>(&events).unwrap_or_else(|problem| panic!("{problem:?}"));
    let mut played: Vec<&str> = (events.iter())
        .filter_map(|event| World::sound_seat(event, 0))
        .collect();
    played.extend(["sea", "laps", "engine", "engine_big", "jet", "strain", "fire", "rotor", "fan"]);
    played.extend(["foam", "winch", "scrape", "steps", "reel"]);
    // Each sound of the file is a table, `[name]`, or a line, `name = {`.
    let file = include_str!("../assets/sounds.toml");
    let names = file.lines().filter_map(|line| {
        let table = line.strip_prefix('[').and_then(|rest| rest.strip_suffix(']'));
        let inline = line.split_once(" = {").map(|(name, _)| name);
        table.or(inline).filter(|name| !name.starts_with('[') && !name.contains('.'))
    });
    let mut count = 0;
    for name in names {
        assert!(played.contains(&name), "nothing plays `{name}`");
        count += 1;
    }
    // The recordings are files of their own.
    let recordings = World::ASSETS.iter().filter_map(|file| file.name.strip_suffix(".wav"));
    played.extend(["under", "gulls"]);
    for name in recordings {
        assert!(played.contains(&name), "nothing plays `{name}`");
        count += 1;
    }
    // Some events share a sound, and every sound played is one of the file.
    played.sort_unstable();
    played.dedup();
    assert_eq!(count, played.len(), "{count} sounds read from the file, {played:?} played");
}

#[test]
fn only_its_own_player_hears_a_plunger_come_back_or_a_grenade_picked_up() {
    let own = [
        Event::Missed { seat: 1 },
        Event::Dropped { seat: 1 },
        Event::PickedUp { seat: 1 },
        Event::NoCable { seat: 1 },
        Event::Chose { seat: 1 },
        Event::Detonated { seat: 1, channel: 1 },
    ];
    for event in own {
        assert!(World::sound_seat(&event, 1).is_some(), "{event:?}");
        assert_eq!(World::sound_seat(&event, 0), None, "{event:?}");
    }
    // A shot, a splash and a knock are the deck's: every seat hears them.
    for event in [Event::Shot { seat: 1 }, Event::Fell { seat: 1 }, Event::Knocked { seat: 1 }] {
        for seat in 0..SEATS as u32 {
            assert!(World::sound_seat(&event, seat).is_some(), "{event:?} for {seat}");
        }
    }
}

#[test]
fn a_still_deck_is_the_sea_and_nothing_else() {
    let (world, _) = play_with(Tuning::default(), "wait:30", &mut |_| {});
    assert_eq!(world.phase, Phase::Waiting);
    let heard = sounding(&world, 0);
    assert_eq!(heard.len(), 1, "{heard:?}");
    assert_eq!(heard[0].name, "sea");
    assert!((heard[0].heard.level - SEA_ON_DECK).abs() < 0.05, "{heard:?}");
}

#[test]
fn the_engine_comes_up_from_astern_on_the_side_the_plane_is_seen() {
    let tuning = Tuning::at_once();
    let (first, last) = (tuning.prep_frames + 5, tuning.prep_frames + tuning.approach_frames(1) - 5);
    let mut levels = Vec::new();
    let (world, _) = play(&format!("wait:{last}"), |world| {
        if world.frame >= first {
            let engine = voice(world, "engine").expect("the engine is heard on the approach");
            levels.push(engine.heard.level);
        }
    });
    assert_eq!(world.phase, Phase::Approach);
    assert!(levels.windows(2).all(|pair| pair[1] >= pair[0]), "{levels:?}");
    assert!(levels[0] > 0.1 && levels[levels.len() - 1] > levels[0] + 0.3, "{levels:?}");
    // The player faces the stern, and the plane is on the side it is seen.
    let engine = voice(&world, "engine").expect("the engine");
    let seen = across(&world, "plane", PLANE);
    assert!(seen.abs() > 0.02 && engine.heard.pan.abs() > 0.02, "{seen} {engine:?}");
    assert_eq!(seen.signum(), engine.heard.pan.signum(), "{seen} {engine:?}");
    assert!(engine.heard.pan.abs() <= PAN);
    // Turned a quarter round to their left, the stern is on their right.
    let (turned, _) = play(&format!("wait:{} ~-524,0:1", last - 1), |_| {});
    let engine = voice(&turned, "engine").expect("the engine");
    assert!(engine.heard.pan > 0.5, "{engine:?}");
    let (turned, _) = play(&format!("wait:{} ~524,0:1", last - 1), |_| {});
    let engine = voice(&turned, "engine").expect("the engine");
    assert!(engine.heard.pan < -0.5, "{engine:?}");
}

#[test]
fn the_engine_dies_as_the_plane_is_stopped() {
    let mut rolling = None;
    let (world, events) = play("wait:430 a wait:400", |world| {
        if world.frame == 380 {
            rolling = voice(world, "engine");
        }
    });
    // Rolling up the deck past the player it is loud; caught and still, gone.
    let rolling = rolling.expect("the engine as the plane rolls");
    assert!(rolling.heard.level > 0.5 && rolling.pitch > 0.8, "{rolling:?}");
    assert_eq!(world.phase, Phase::Results, "{events:?}");
    assert!(world.plane().is_some());
    assert_eq!(voice(&world, "engine"), None);
}

#[test]
fn a_walk_is_steps_and_standing_still_is_none() {
    let mut walking = None;
    let (world, _) = play("up:60 wait:40", |world| {
        if world.frame == 50 {
            walking = voice(world, "steps");
        }
    });
    let walking = walking.expect("steps on a walk");
    assert!(walking.heard.level > 0.5, "{walking:?}");
    assert!((walking.pitch - 1.0).abs() < 0.2, "{walking:?}");
    assert!(walking.heard.pan.abs() < 0.05, "their own steps are in the middle: {walking:?}");
    assert_eq!(voice(&world, "steps"), None);
}

#[test]
fn a_limp_player_dragged_scrapes_along_the_deck_and_takes_no_steps() {
    let mut scraped = 0;
    let (_, events) = play("wait:430 a wait:400", |world| {
        let scrape = voice(world, "scrape");
        if world.crew[0].limp == 0 {
            assert_eq!(scrape, None, "frame {}", world.frame);
        } else {
            assert_eq!(voice(world, "steps"), None, "frame {}", world.frame);
        }
        if let Some(scrape) = scrape {
            assert!(scrape.heard.level <= 1.0 && scrape.pitch <= 1.2, "{scrape:?}");
            scraped += 1;
        }
    });
    assert!(events.iter().any(|(_, event)| *event == Event::Limp { seat: 0 }), "{events:?}");
    assert!(scraped > 20, "scraped on {scraped} frames");
}

#[test]
fn a_held_fire_on_a_stuck_plunger_winds_the_reel_and_the_player_scurries() {
    // The plunger sticks in the deck ahead, then a held fire reels in, which
    // pulls the player along on their feet faster than they walk.
    let mut reeled = 0;
    let mut fastest: f32 = 0.0;
    let (world, events) = play("wait:5 ~0,100 fire wait:20 fire:30 wait:10", |world| {
        if voice(world, "reel").is_some() {
            reeled += 1;
            fastest = fastest.max(voice(world, "steps").map_or(0.0, |steps| steps.pitch));
        }
    });
    assert!(fastest > 1.05 && fastest <= STEPS_PACE.1, "the fastest steps were {fastest}");
    assert!(events.iter().any(|(_, event)| matches!(event, Event::Stuck { .. })), "{events:?}");
    assert!((10..=30).contains(&reeled), "reeled on {reeled} frames");
    assert_eq!(voice(&world, "reel"), None);
}

#[test]
fn a_helicopter_is_heard_coming_and_the_sea_is_loud_to_a_swimmer() {
    // Seat 0 is put over the deck's port side, the deck waiting at the button.
    let mut world = World::new(1, Tuning::default());
    world.physics.place(player_id(0), vec3(520.0, -175.0, 10.0), Turn3::NONE);
    let mut inputs = [Input::AWAY; SEATS];
    inputs[0] = Input::NONE;
    let mut rotors = Vec::new();
    let mut wettest: f32 = 0.0;
    let mut gone_quiet = false;
    for _ in 0..3000 {
        let mut events = Vec::new();
        world.step_players(&inputs, &mut events);
        check_step(&world, &events).unwrap_or_else(|problem| panic!("{problem:?}"));
        let rotor = voice(&world, "rotor");
        assert!(rotor.is_none() || world.crew[0].heli.is_some());
        if let Some(rotor) = rotor {
            rotors.push(rotor.heard.level);
        }
        wettest = wettest.max(voice(&world, "sea").expect("the sea").heard.level);
        if world.done.rescued && world.crew[0].heli.is_none() {
            gone_quiet = voice(&world, "rotor").is_none();
            break;
        }
    }
    assert!(gone_quiet, "the helicopter never left: {:?}", world.crew[0].heli);
    assert!(wettest > 0.95, "the sea to a swimmer is {wettest}");
    let loudest = rotors.iter().copied().fold(0.0, f32::max);
    assert!(rotors.len() > 200 && rotors[0] < 0.6 && loudest > 0.9, "{loudest} of {}", rotors.len());
}

#[test]
fn a_teammate_is_heard_on_the_side_they_are_seen_and_each_seat_hears_its_own_near() {
    // Seat 1 walks on the spot they start, across the deck from seat 0.
    let (world, _) = play("wait:40 | up:40", |_| {});
    let steps = voices(&world, 0, "steps");
    assert_eq!(steps.len(), 1, "{steps:?}");
    let seen = across(&world, "player", player_id(1));
    assert!(seen.abs() > 0.05, "{seen}");
    assert_eq!(steps[0].heard.pan.signum(), seen.signum(), "{seen} {steps:?}");
    // Their own steps are nearer to seat 1 than to seat 0, and in the middle.
    let own = voices(&world, 1, "steps");
    assert!(own[0].heard.level > steps[0].heard.level, "{own:?} {steps:?}");
    assert!(own[0].heard.pan.abs() < 0.05, "{own:?}");
}

/// A world as the game ships, with nothing yet to do on its deck.
fn deck(tuning: Tuning) -> World {
    World::new(1, tuning)
}

/// `frames` steps of `world` with seat 0's `input` held, each checked.
fn fly(world: &mut World, frames: u32, input: Input) -> Vec<Event> {
    let mut inputs = [Input::AWAY; SEATS];
    inputs[0] = input;
    let mut all = Vec::new();
    for _ in 0..frames {
        let mut events = Vec::new();
        world.step_players(&inputs, &mut events);
        check_step(world, &events).unwrap_or_else(|problem| panic!("{problem:?}"));
        all.extend(events);
    }
    all
}

/// Seat 0 stood at `at` on the deck, looking at `target`.
fn stand(world: &mut World, at: Vec3, target: Vec3) {
    world.physics.place(PLAYER, vec3(at.x, at.y, 10.0), Turn3::NONE);
    world.physics.set_velocity(PLAYER, Vec3::ZERO);
    fly(world, 2, Input::NONE);
    for _ in 0..30 {
        let gap = target - world.eye(0);
        world.crew[0].heading = trig::atan2(gap.y, gap.x);
        let down = -trig::atan2(gap.z, gap.ground().length());
        world.crew[0].tilt = down.clamp(-world.tuning.tilt_up, world.tuning.tilt_down);
    }
}

#[test]
fn each_kind_of_plane_has_the_engines_it_has() {
    let kinds = [
        ("biplane", "engine"),
        ("pusher", "engine"),
        ("interceptor", "engine"),
        ("turboprop", "engine_big"),
        ("cargo", "engine_big"),
        ("bomber", "engine_big"),
        ("airliner", "jet"),
        ("jumbo", "jet"),
    ];
    for (plane, wanted) in kinds {
        let tuning = Tuning { run: vec![plane.to_string()], big_run: Vec::new(), ..Tuning::at_once() };
        let approach = tuning.prep_frames + 60;
        let mut world = deck(tuning);
        fly(&mut world, approach, Input::NONE);
        assert_eq!(world.phase, Phase::Approach);
        assert_eq!(engine_of(&world), wanted, "{plane}");
        let heard: Vec<String> = (sounding(&world, 0).iter())
            .map(|voice| voice.name.to_string())
            .filter(|name| ["engine", "engine_big", "jet"].contains(&name.as_str()))
            .collect();
        assert_eq!(heard, [wanted], "{plane}");
    }
}

#[test]
fn the_water_is_heard_by_the_ships_side_and_from_that_side() {
    let mut world = deck(Tuning::default());
    let half = world.ship.width() / 2.0;
    // By the port edge, looking to the bow, it is on the left; to the stern,
    // on the right.
    stand(&mut world, vec3(500.0, -half + 12.0, 0.0), vec3(1100.0, -half + 12.0, 0.0));
    let ahead = voice(&world, "laps").expect("the water at the hull");
    stand(&mut world, vec3(500.0, -half + 12.0, 0.0), vec3(0.0, -half + 12.0, 0.0));
    let astern = voice(&world, "laps").expect("the water at the hull");
    assert!(ahead.heard.pan < -0.3 && astern.heard.pan > 0.3, "{ahead:?} {astern:?}");
    assert!(ahead.heard.level <= LAPS_ON_DECK, "{ahead:?}");
    // In the middle of the deck there is none.
    stand(&mut world, vec3(500.0, 0.0, 0.0), vec3(1100.0, 0.0, 0.0));
    assert_eq!(voice(&world, "laps"), None);
}

#[test]
fn a_head_under_the_sea_hears_the_deep_and_little_of_the_waves() {
    let mut world = deck(Tuning::default());
    fly(&mut world, 5, Input::NONE);
    world.physics.place(PLAYER, vec3(500.0, -300.0, SEA_LEVEL + 20.0), Turn3::NONE);
    let over = voice(&world, "sea").expect("the sea");
    assert!(voice(&world, "laps").expect("the water").heard.level > 0.6);
    assert_eq!(voice(&world, "under"), None);
    world.physics.place(PLAYER, vec3(500.0, -300.0, SEA_LEVEL - 20.0), Turn3::NONE);
    let under = voice(&world, "sea").expect("the sea");
    assert!(voice(&world, "under").is_some());
    assert_eq!(voice(&world, "laps"), None);
    assert!(under.heard.level < over.heard.level * 0.5, "{under:?} {over:?}");
}

#[test]
fn a_gull_goes_by_now_and_then_while_the_deck_waits() {
    let mut world = deck(Tuning::default());
    let mut frames = Vec::new();
    for _ in 0..GULL_EVERY * 2 + GULL_LASTS + 10 {
        fly(&mut world, 1, Input::NONE);
        if voice(&world, "gulls").is_some() {
            frames.push(world.frame);
        }
    }
    assert_eq!(frames.first(), Some(&GULL_EVERY));
    assert_eq!(frames.len() as u32, GULL_LASTS * 2, "twice, for its cry's length");
    // Its cry is heard to its end, and no more of it.
    let cry = World::ASSETS.iter().find(|file| file.name == "gulls.wav").expect("the gull");
    let seconds = (cry.bytes.len() as f32 - 44.0) / 2.0 / 44_100.0;
    let steps = seconds * 60.0;
    assert!((steps - GULL_LASTS as f32).abs() <= 1.0, "it lasts {steps} steps");
}

#[test]
fn a_fan_the_foam_cannon_and_the_winch_are_heard_while_they_run() {
    let mut world = deck(Tuning::at_once());
    world.set_down(Item::Fan, vec3(700.0, -60.0, 0.0)).expect("there is room");
    world.fit_out(Upgrade::Foam);
    world.fit_out(Upgrade::Winch);
    let (foam, winch) = (world.ship.mounts()[0], world.ship.mounts()[1]);
    stand(&mut world, vec3(640.0, -60.0, 0.0), vec3(700.0, -60.0, 10.0));
    assert!(voice(&world, "fan").is_some());
    stand(&mut world, foam + vec3(-20.0, 0.0, 0.0), foam + vec3(200.0, 60.0, 0.0));
    let far = voice(&world, "fan").expect("the fan keeps its place");
    assert_eq!(far.heard.level, 0.0, "a fan down the deck is too far off");
    assert_eq!(voice(&world, "foam"), None);
    fly(&mut world, 5, Input::NONE.holding(FIRE));
    assert!(voice(&world, "foam").expect("the foam").heard.level > 0.8);
    fly(&mut world, 1, Input::NONE);
    assert_eq!(voice(&world, "foam"), None);
    stand(&mut world, winch + vec3(-20.0, 0.0, 0.0), winch);
    assert_eq!(voice(&world, "winch"), None);
    fly(&mut world, 5, Input { a: true, ..Input::NONE });
    assert!(voice(&world, "winch").expect("the winch").heard.level > 0.8);
    fly(&mut world, 1, Input::NONE);
    assert_eq!(voice(&world, "winch"), None);
}

#[test]
fn a_fan_out_of_hearing_keeps_its_place_before_the_next() {
    let mut world = deck(Tuning::default());
    for x in [150.0, 900.0] {
        world.set_down(Item::Fan, vec3(x, -60.0, 0.0)).expect("there is room");
    }
    stand(&mut world, vec3(840.0, -60.0, 0.0), vec3(900.0, -60.0, 10.0));
    let fans = voices(&world, 0, "fan");
    assert_eq!(fans.len(), 2);
    assert!(fans[0].heard.level == 0.0 && fans[1].heard.level > 0.5, "{fans:?}");
}

#[test]
fn a_player_carried_high_beside_the_ship_hears_no_water_at_its_hull() {
    let mut world = deck(Tuning::default());
    fly(&mut world, 5, Input::NONE);
    let half = world.ship.width() / 2.0;
    world.physics.place(PLAYER, vec3(500.0, half + 100.0, 150.0), Turn3::NONE);
    assert_eq!(voice(&world, "laps"), None);
}

#[test]
fn a_harpoons_line_is_silent_until_it_pulls() {
    let mut world = deck(Tuning { run: vec!["biplane".to_string()], ..Tuning::at_once() });
    world.fit_out(Upgrade::Harpoon);
    while world.phase != Phase::Catch {
        fly(&mut world, 1, Input::NONE);
        assert!(world.frame < 1000, "the plane never touched down");
    }
    let mount = world.ship.mounts()[0];
    stand(&mut world, mount + vec3(-20.0, 0.0, 0.0), mount);
    let (mut slack, mut taut, mut pitch) = (0, 0, 0.0_f32);
    for _ in 0..900 {
        let ready = world.wires.is_empty() && world.fittings.bolt.is_none();
        if let Some(plane) = world.plane().copied().filter(|_| ready) {
            let at = plane.pos + plane.vel * 0.12;
            for _ in 0..30 {
                let gap = at - world.eye(0);
                world.crew[0].heading = trig::atan2(gap.y, gap.x);
                world.crew[0].tilt = -trig::atan2(gap.z, gap.ground().length());
            }
        }
        let shoot = ready && world.plane().is_some_and(|plane| plane.pos.x > mount.x - 150.0);
        fly(&mut world, 1, if shoot { Input::NONE.holding(FIRE) } else { Input::NONE });
        if world.phase != Phase::Catch {
            break;
        }
        let Some(wire) = world.wires.first() else { continue };
        let creak = voice(&world, "strain");
        if wire.pull == 0.0 {
            slack += 1;
            assert_eq!(creak, None, "frame {}: a slack line creaks", world.frame);
        } else if let Some(creak) = creak {
            taut += 1;
            pitch = pitch.max(creak.pitch);
        }
    }
    assert!(slack > 5 && taut > 5, "slack on {slack} frames and creaking on {taut}");
    assert!(pitch > 0.85 && pitch < 1.25, "{pitch}");
}

#[test]
fn a_wire_that_holds_a_plane_creaks_until_it_is_still() {
    let mut world = deck(Tuning {
        run: vec!["biplane".to_string()],
        start_rows: 99,
        start_cable: 8,
        ..Tuning::default()
    });
    // A wire from ring to ring, laid with the gun as a player lays it.
    let across = |side: f32| {
        let rings = world.ship.rings();
        let near = |at: &Vec3| (at.x - 350.0).abs() + (at.y.signum() - side).abs() * 1000.0;
        rings.iter().map(|(_, at, _)| *at).min_by(|a, b| near(a).total_cmp(&near(b))).expect("a ring")
    };
    let (port, starboard) = (across(-1.0), across(1.0));
    stand(&mut world, port + vec3(-40.0, 30.0, 0.0), port + vec3(0.0, 0.0, 4.0));
    while !matches!(world.crew[0].plunger, Plunger::Stuck { .. }) && world.frame < 200 {
        let input = if world.crew[0].plunger == Plunger::Held { Input::NONE.holding(FIRE) } else { Input::NONE };
        fly(&mut world, 1, input);
    }
    let at = world.player(0).pos;
    stand(&mut world, at, starboard + vec3(0.0, 0.0, 4.0));
    fly(&mut world, 1, Input::NONE.holding(TIE));
    fly(&mut world, 40, Input::NONE);
    assert_eq!(world.ties.len(), 1, "no wire was laid");
    stand(&mut world, BUTTON_AT + vec3(-14.0, -10.0, 0.0), BUTTON_AT);
    fly(&mut world, 1, Input { a: true, ..Input::NONE });
    stand(&mut world, vec3(500.0, -130.0, 0.0), port);
    let mut levels = Vec::new();
    let mut before = 0;
    for _ in 0..1500 {
        fly(&mut world, 1, Input::NONE);
        match voice(&world, "strain") {
            Some(creak) => levels.push(creak.heard.level),
            None if world.wires.is_empty() => before += 1,
            None => {}
        }
        if world.phase == Phase::Results {
            break;
        }
    }
    assert!(world.done.caught && before > 100, "{:?}", world.done);
    assert!(levels.len() > 15, "it creaked on {} frames", levels.len());
    assert_eq!(voice(&world, "strain"), None, "a plane that stands still strains nothing");
}

#[test]
fn a_row_chosen_in_the_shop_ticks_and_one_that_stays_does_not() {
    let mut world = deck(Tuning::default());
    let computer = world.ship.computer_at();
    stand(&mut world, computer + vec3(-16.0, 0.0, 0.0), computer);
    fly(&mut world, 1, Input { a: true, ..Input::NONE });
    assert!(world.crew[0].shop.is_some(), "the list is not open");
    let chose = Event::Chose { seat: 0 };
    assert!(!fly(&mut world, 3, Input::NONE).contains(&chose));
    let held = fly(&mut world, 3, Input { down: true, ..Input::NONE });
    assert_eq!(held.iter().filter(|event| **event == chose).count(), 1, "{held:?}");
    assert_eq!(World::sound_seat(&chose, 0), Some("tick"));
}
