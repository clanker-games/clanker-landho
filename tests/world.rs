//! The game's picture: its assets folder is its asset list, the plane is seen
//! coming in over the stern from where the player starts, the HUD says the
//! round, the pull and the payout, and the scene is drawn by its light: a sky
//! that pales to the horizon, a far sea in haze, and shadows on the deck.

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
    let run = Run::<World>::new(1, Tuning::at_once(), script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    runner.into_state()
}

#[test]
fn the_player_starts_facing_the_stern_and_sees_the_plane_come_in() {
    let tuning = Tuning::at_once();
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
    // Nothing hides the vest and the helmet but the figure's own trim.
    let own = player.hidden_by.iter().all(|(by, _)| by.starts_with("trim:"));
    assert!(player.seen > 200 && own, "{player:?}");
    let deck = seen.tag("deck", landho::DECK).expect("the deck is drawn");
    assert!(deck.seen > 20_000, "{deck:?}");
}

#[test]
fn the_banner_calls_the_plane_and_the_hint_bar_says_what_a_does() {
    let tuning = Tuning::at_once();
    let world = run(&format!("wait:{}", tuning.prep_frames + 10));
    assert_eq!(
        world.banner(0).as_deref(),
        Some("INCOMING: BIPLANE. ROUTINE.")
    );
    let line = BAR.line(&world.hints(0), Device::Keyboard);
    assert_eq!(line, "walk, look about  LMB shoot");
    let line = BAR.line(&world.hints(0), Device::Pad);
    assert_eq!(line, "walk, look about  RT  shoot");

    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("hud").count() >= 3);
}

#[test]
fn the_sky_pales_to_the_horizon_and_the_far_sea_fades_into_it() {
    let world = run("wait:1");
    let frame = render(&world, Overlay::Off);
    // The sea's far edge is on row 161 at the start, with the sky above it.
    let (high, low) = (frame.pixel(4, 4), frame.pixel(4, 158));
    assert_eq!(low, landho::HORIZON, "the sky at the horizon");
    assert!(
        high.r < low.r - 40 && high.b > high.r,
        "the sky is bluer overhead: {high:?} over {low:?}"
    );
    // The sea just under the horizon is all but the horizon's color, and the
    // sea near the ship is its own blue.
    let (far, near) = (frame.pixel(4, 163), frame.pixel(4, 250));
    let apart = |a: Color, b: Color| {
        (a.r as i32 - b.r as i32).abs()
            + (a.g as i32 - b.g as i32).abs()
            + (a.b as i32 - b.b as i32).abs()
    };
    assert!(apart(far, low) < 60, "the far sea is in haze: {far:?}");
    assert!(apart(near, low) > 150, "the near sea is not: {near:?}");
}

#[test]
fn the_player_and_the_plane_cast_shadows_on_the_deck_and_the_sea_casts_none() {
    // The plane has touched down and rolls past the player.
    let world = run("wait:400");
    assert_eq!(world.phase, Phase::Catch);
    let seen = seen(&world);
    let deck = seen.tag("deck", landho::DECK).expect("the deck is drawn");
    assert!(deck.shaded_by("player") > 100, "{deck:?}");
    assert!(deck.shaded_by("plane") > 100, "{deck:?}");
    assert_eq!(deck.shaded_by("sea"), 0);
    let hull = seen.tag("hull", 0).expect("the hull is drawn");
    assert_eq!(hull.shaded_by("sea"), 0);
}

#[test]
fn the_island_shades_the_deck_beside_it() {
    // Half round, the player faces the bow with the island ahead on the right.
    let world = run("~1047,-40:1 wait:5");
    let seen = seen(&world);
    let island = seen.tag("island", landho::ISLAND).expect("the island is drawn");
    assert!(island.seen > 2_000, "{island:?}");
    let deck = seen.tag("deck", landho::DECK).expect("the deck is drawn");
    assert!(deck.shaded_by("island") > 1_000, "{deck:?}");
}
