//! The game's picture: its assets folder is its asset list, the plane is seen
//! coming in over the stern from where the player starts, and the HUD says the
//! round, the pull and the payout.

use std::path::Path;

use engine::assets::check_folder;
use engine::prelude::*;
use engine::seen;
use landho::{BAR, Phase, Tuning, World};

#[test]
fn the_assets_folder_is_the_asset_list_and_it_loads() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    if let Err(problems) = check_folder(&folder, World::ASSETS) {
        panic!("assets:\n{problems}");
    }
}

fn run(script: &str) -> World {
    let script = Script::parse_inline(script).expect("a valid inline script");
    let run = Run::<World>::new(1, Tuning::default(), script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    runner.into_state()
}

#[test]
fn the_player_starts_facing_the_stern_and_sees_the_plane_come_in() {
    let tuning = Tuning::default();
    let world = run(&format!("wait:{}", tuning.prep_frames + 60));
    assert_eq!(world.phase, Phase::Approach);
    let seen = seen(&world);
    let plane = seen
        .tag("plane", landho::PLANE)
        .expect("the plane is drawn");
    assert!(plane.seen > 50 && plane.off == 0.0, "{plane:?}");
    let player = seen
        .tag("player", landho::PLAYER)
        .expect("the player is drawn");
    assert!(player.seen > 200 && player.hidden == 0, "{player:?}");
    let deck = seen.tag("deck", landho::DECK).expect("the deck is drawn");
    assert!(deck.seen > 20_000, "{deck:?}");
}

#[test]
fn the_banner_calls_the_plane_and_the_hint_bar_says_what_a_does() {
    let tuning = Tuning::default();
    let world = run(&format!("wait:{}", tuning.prep_frames + 10));
    assert_eq!(
        world.banner().as_deref(),
        Some("INCOMING: BIPLANE. ROUTINE.")
    );
    let line = BAR.line(&world.hints(), Device::Keyboard);
    assert_eq!(line, "arrows walk, mouse looks  click shoot");

    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("hud").count() >= 3);
    let frame = render(&world, Overlay::Off);
    assert_eq!(frame.pixel(4, 4), landho::SKY, "the sky at the top left");
}
