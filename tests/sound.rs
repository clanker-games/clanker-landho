//! The sounds: a round plays each of its moments, every sound of the assets
//! is one something plays, only its own player hears a plunger come back,
//! and the voices, the sounds that last, follow the state: the sea, the
//! plane's engine from astern on the side the plane is seen, a helicopter's
//! rotor, steps, a limp player scraping along the deck and a gun's reel.

use engine::prelude::*;
use engine::seen;
use engine::sound::{Sounding, sounding};
use landho::sound::{PAN, SEA_ON_DECK, STEPS_PACE};
use landho::{Event, Item, PLANE, Phase, SEATS, Tuning, World, player_id};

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
    ];
    check_sounds::<World>(&events).unwrap_or_else(|problem| panic!("{problem:?}"));
    let mut played: Vec<&str> = (events.iter())
        .filter_map(|event| World::sound_seat(event, 0))
        .collect();
    played.extend(["sea", "engine", "rotor", "scrape", "steps", "reel", "fire"]);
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
