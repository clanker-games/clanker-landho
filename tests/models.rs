//! The game's solids: the mesh files are what `examples/models` gives, every
//! solid is closed but the sheets that cast a plane's shadow, each plane sits
//! in the box its body is with its hook and its propeller on it and its
//! shadow's solid inside it, the round draws the biplane, the plunger and the
//! island from them, and the hangar stands every one of them on the deck.
//!
//! `cargo test --release --test models -- --nocapture --ignored` prints what a
//! frame costs to draw through a catch and in the hangar.

// A clock, for the measure. Nothing here is a game's state.
#![allow(clippy::disallowed_types)]

// The parts the mesh files are written from, the same files the example
// `models` is built of.
#[path = "../examples/models/build.rs"]
mod build;
#[path = "../examples/models/files.rs"]
mod files;
#[path = "../examples/models/gear.rs"]
mod gear;
#[path = "../examples/models/heli.rs"]
mod heli;
#[path = "../examples/models/planes.rs"]
mod planes;
#[path = "../examples/models/ship.rs"]
mod ship;

use std::collections::BTreeSet;
use std::path::Path;
use std::time::Instant;

use engine::assets::Assets;
use engine::prelude::*;
use engine::seen;
use landho::models::{self, PLANES, facing};
use landho::{ISLAND, PLANE, Phase, Tuning, World};

fn assets() -> Assets {
    match Assets::load(World::ASSETS) {
        Ok(assets) => assets,
        Err(errors) => panic!("assets:\n{errors}"),
    }
}

/// The names of the solids a frame draws.
fn solids_drawn(world: &World) -> BTreeSet<&'static str> {
    let mut list = DrawList::new();
    world.draw(&mut list);
    (list.commands().iter())
        .filter_map(|command| match command.op {
            Op::Solid { name, .. } => Some(name),
            _ => None,
        })
        .collect()
}

fn hangar() -> World {
    let tuning = Tuning {
        start: "hangar".to_string(),
        ..Tuning::at_once()
    };
    World::new(1, tuning)
}

#[test]
fn the_mesh_files_are_what_the_models_give() {
    let folder = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets");
    for (name, text) in files::files() {
        let file = std::fs::read_to_string(folder.join(name)).unwrap_or_default();
        assert!(
            file.replace("\r\n", "\n") == text,
            "assets/{name} is not what examples/models gives: run `cargo run -q --example models`"
        );
    }
}

#[test]
fn every_mesh_is_a_closed_solid_but_the_shadows_sheets() {
    let assets = assets();
    let (mut count, mut shadows) = (0, 0);
    for mesh in assets.meshes() {
        assert!(mesh.is_solid(), "{} is no solid", mesh.name());
        count += 1;
        // A plane's shadow is cast by open sheets inside it, never seen.
        if mesh.name().ends_with("_shadow") {
            shadows += 1;
            continue;
        }
        let open = mesh.open_edges();
        assert!(open.is_empty(), "{} has open edges: {open:?}", mesh.name());
    }
    assert_eq!((count, shadows), (41, PLANES.len()));
}

#[test]
fn what_casts_a_planes_shadow_is_inside_the_plane_and_has_few_faces() {
    let assets = assets();
    for plane in PLANES {
        let (low, high) = assets.mesh(plane.name).expect(plane.name).bounds();
        let shadow = assets.mesh(plane.shadow).expect(plane.shadow);
        let (shadow_low, shadow_high) = shadow.bounds();
        for axis in 0..3 {
            assert!(
                shadow_low[axis] >= low[axis] && shadow_high[axis] <= high[axis],
                "{}: {shadow_low:?} to {shadow_high:?}",
                plane.shadow
            );
        }
        // It reaches most of the way to each wing's tip, so the shadow on the
        // deck is the plane's.
        assert!(shadow_high[1] > high[1] * 0.9, "{}: {shadow_high:?}", plane.shadow);
        assert!(shadow.triangles().len() <= 48, "{}: {}", plane.shadow, shadow.triangles().len());
    }
}

#[test]
fn each_plane_sits_in_its_box_with_its_hook_and_its_propeller() {
    // Every plane a run names is one of these, so none falls back to the
    // biplane, and each round flies the one it names.
    let tuning = Tuning::default();
    for (round, name) in (1..).zip(&tuning.run) {
        assert!(PLANES.iter().any(|plane| plane.name == name), "{name}");
        assert_eq!(tuning.plane(round).0.name, name);
    }
    let assets = assets();
    for plane in PLANES {
        let mesh = assets.mesh(plane.name).expect(plane.name);
        let (low, high) = mesh.bounds();
        // Its wheels stand on the box's floor, and it is as long as the box
        // within a few units; its wings and its fin reach past it.
        assert!((low[2] + plane.size.z / 2.0).abs() < 0.05, "{}: {low:?}", plane.name);
        let length = high[0] - low[0];
        assert!((length - plane.size.x).abs() < 6.0, "{}: {length} long", plane.name);
        assert!(high[1] - low[1] > plane.size.y, "{}", plane.name);
        // The hook, or on a plane with none the tail's tie, is low at the tail.
        let hook = plane.hook;
        assert!(hook.x - 2.0 <= low[0] + 3.0 && hook.x > low[0] - 0.5, "{}: {hook:?}", plane.name);
        assert!(hook.z > low[2] && hook.z < 0.0, "{}: {hook:?}", plane.name);
        // A single propeller is on the nose, and several are on the wings,
        // ahead of the plane's middle; each one's blades clear the ground.
        let prop = assets.mesh(plane.prop).expect(plane.prop);
        let (prop_low, _) = prop.bounds();
        let reach = prop_low[1].abs().max(prop_low[2].abs());
        assert!(!plane.props.is_empty(), "{}", plane.name);
        for at in plane.props {
            if plane.props.len() == 1 {
                assert!((at.x - high[0]).abs() < 0.5, "{}: {at:?}", plane.name);
            } else {
                assert!(at.x > 0.0 && at.x < high[0] && at.y.abs() + reach < high[1], "{}: {at:?}", plane.name);
            }
            assert!(at.z - reach > low[2], "{}: a propeller hits the deck", plane.name);
        }
    }
}

#[test]
fn each_planes_wings_are_a_body_inside_the_plane_from_tip_to_tip() {
    let assets = assets();
    for plane in PLANES {
        let (low, high) = assets.mesh(plane.name).expect(plane.name).bounds();
        let points = plane.wing_points();
        for point in &points {
            let at = [point.x, point.y, point.z];
            for axis in 0..3 {
                assert!(
                    at[axis] >= low[axis] - 0.01 && at[axis] <= high[axis] + 0.01,
                    "{}: {point:?} is outside {low:?} to {high:?}",
                    plane.name
                );
            }
        }
        // They reach each tip, and stand clear of the deck the box rests on.
        let span = points.iter().map(|point| point.y.abs()).fold(0.0, f32::max);
        assert!((span - high[1]).abs() < 1.0, "{}: wings reach {span}, the plane {}", plane.name, high[1]);
        let lowest = points.iter().map(|point| point.z).fold(f32::MAX, f32::min);
        assert!(lowest > -plane.size.z / 2.0 + 2.0, "{}: wings at {lowest}", plane.name);
    }
}

#[test]
fn facing_turns_a_solid_the_way_asked() {
    let ahead = vec3(1.0, 0.0, 0.0);
    for toward in [
        vec3(1.0, 0.0, 0.0),
        vec3(-3.0, 2.0, 0.0),
        vec3(0.0, 0.0, -1.0),
        vec3(0.0, 0.0, 2.0),
        vec3(-1.0, -0.4, 0.25),
        vec3(2.0, 5.0, -3.0),
    ] {
        let turned = facing(toward).apply(ahead);
        let wanted = toward * (1.0 / toward.length());
        assert!((turned - wanted).length() < 0.001, "{toward:?}: {turned:?}");
    }
    assert_eq!(facing(Vec3::ZERO), Turn3::NONE);
}

#[test]
fn a_round_draws_the_biplane_the_island_and_the_plunger_as_solids() {
    let script = Script::parse_for::<World>("wait:5 ~0,100 fire wait:150").expect("a valid script");
    let run = Run::<World>::new(1, Tuning::at_once(), script);
    let mut runner = run.runner();
    runner.run_to(run.end());
    let world = runner.into_state();
    assert_eq!(world.phase, Phase::Approach);
    let drawn = solids_drawn(&world);
    for name in ["biplane", "biplane_shadow", "prop2", "island", "radar", "plunger"] {
        assert!(drawn.contains(name), "{name} is not drawn: {drawn:?}");
    }
    // Nothing of the hangar is in a round.
    assert!(!drawn.contains("heli") && !drawn.contains("trainer"), "{drawn:?}");
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert_eq!(list.tagged("plane").count(), 3);
    assert!(list.tagged("plane").all(|command| command.tag.is_some_and(|tag| tag.id == PLANE)));
    assert_eq!(list.tagged("island").count(), 2);
    assert!(list.tagged("island").all(|command| command.tag.is_some_and(|tag| tag.id == ISLAND)));
}

#[test]
fn the_propeller_turns_while_the_plane_flies_and_stops_when_it_is_caught() {
    // The way one blade points, in the plane's own frame.
    let prop = |world: &World| -> Vec3 {
        let mut list = DrawList::new();
        world.draw(&mut list);
        let turn = (list.commands().iter())
            .find_map(|command| match command.op {
                Op::Solid { name: "prop2", orient, .. } => orient,
                _ => None,
            })
            .expect("the propeller is drawn");
        let plane = world.plane().expect("the plane is there").turn;
        (plane.inverse() * turn).apply(vec3(0.0, 0.0, 1.0))
    };
    let mut world = World::new(1, Tuning::at_once());
    let mut events = Vec::new();
    let approach = world.tuning.prep_frames + 30;
    for _ in 0..approach {
        world.step(&Input::NONE, &mut events);
    }
    let first = prop(&world);
    world.step(&Input::NONE, &mut events);
    assert!((prop(&world) - first).length() > 0.3, "it turns on the approach");
    // Tied at the hook as it passes, the plane is caught and stands still.
    for frame in approach + 1..1100 {
        let input = Input {
            a: frame == 430,
            ..Input::NONE
        };
        world.step(&input, &mut events);
        if world.phase == Phase::Results {
            break;
        }
    }
    assert_eq!(world.phase, Phase::Results);
    let still = prop(&world);
    world.step(&Input::NONE, &mut events);
    assert!((prop(&world) - still).length() < 0.001, "it is still once the plane is");
}

#[test]
fn the_hangar_stands_every_solid_on_the_deck_and_no_plane_comes() {
    let mut world = hangar();
    let mut events = Vec::new();
    for _ in 0..world.tuning.prep_frames + 240 {
        world.step(&Input::NONE, &mut events);
        if let Err(problem) = world.check_invariants() {
            panic!("frame {}: {problem}", world.frame);
        }
    }
    assert_eq!(world.phase, Phase::Prep);
    assert!(world.plane().is_none() && events.is_empty(), "{events:?}");
    assert_eq!(world.banner(0).as_deref(), Some("THE HANGAR. WALK ABOUT."));

    let drawn = solids_drawn(&world);
    let assets = assets();
    for mesh in assets.meshes() {
        assert!(drawn.contains(mesh.name()), "{} is not in the hangar", mesh.name());
    }
    // From where the player starts, the planes and the helicopter show.
    let seen = seen(&world);
    for id in [100, 101, 102] {
        let plane = seen.tag("plane", id).expect("a parked plane is drawn");
        assert!(plane.seen > 150, "plane {id}: {plane:?}");
    }
    let heli = seen.tag("heli", 0).expect("the helicopter is drawn");
    assert!(heli.seen > 300, "{heli:?}");
    let deck = seen.tag("deck", landho::DECK).expect("the deck is drawn");
    assert!(deck.shaded_by("heli") > 50, "the helicopter's shadow is on the deck: {deck:?}");
}

#[test]
fn what_turns_is_where_its_carrier_has_it() {
    // Each place of `models` is inside the box of the solid that carries it,
    // or on its top.
    let assets = assets();
    let on = |name: &str, at: Vec3, slack: f32| {
        let (low, high) = assets.mesh(name).expect(name).bounds();
        let inside = (0..3).all(|axis| {
            let value = [at.x, at.y, at.z][axis];
            value >= low[axis] - slack && value <= high[axis] + slack
        });
        assert!(inside, "{at:?} is not on {name}: {low:?} to {high:?}");
    };
    on("heli", models::ROTOR_AT, 0.5);
    on("heli", models::TAIL_ROTOR_AT, 3.5);
    on("heli", models::SLING_AT, 0.5);
    on("crate", models::CRATE_TOP, 0.5);
    on("anchor", models::ANCHOR_RING, 0.5);
    on("fan", models::FAN_BLADES_AT, 0.5);
    on("harpoon_base", models::HARPOON_AT, 0.5);
    on("island", models::RADAR_AT, 0.5);
}

#[test]
fn an_anchors_body_is_the_anchor_as_drawn() {
    // The corners of the hull an anchor's body is are on the `anchor` solid,
    // and reach its box every way, so what the plane drags and a plunger
    // sticks to is what the picture shows.
    let (low, high) = assets().mesh("anchor").expect("anchor").bounds();
    let hull = landho::supply::ANCHOR_HULL;
    for axis in 0..3 {
        let along = |point: &Vec3| [point.x, point.y, point.z][axis];
        let least = hull.iter().map(along).fold(f32::INFINITY, f32::min);
        let most = hull.iter().map(along).fold(f32::NEG_INFINITY, f32::max);
        assert!((least - low[axis]).abs() < 1.0, "axis {axis}: {least} and {}", low[axis]);
        assert!((most - high[axis]).abs() < 1.0, "axis {axis}: {most} and {}", high[axis]);
    }
}

#[test]
#[should_panic(expected = "the starts are")]
fn a_start_the_game_does_not_know_is_refused() {
    let tuning = Tuning {
        start: "hanger".to_string(),
        ..Tuning::at_once()
    };
    let _ = World::new(1, tuning);
}

/// The time to draw each frame of `frames` steps of a world, `a` pressed at
/// step `tie_at`: the median and the most, in milliseconds.
fn draw_times(mut world: World, frames: u32, tie_at: u32) -> (f64, f64) {
    let mut events = Vec::new();
    let mut times = Vec::new();
    for frame in 0..frames {
        let input = Input {
            a: frame == tie_at,
            ..Input::NONE
        };
        world.step(&input, &mut events);
        let began = Instant::now();
        let picture = render(&world, Overlay::Off);
        times.push(began.elapsed().as_secs_f64() * 1000.0);
        std::hint::black_box(picture);
    }
    times.sort_by(|a, b| a.total_cmp(b));
    (times[times.len() / 2], times[times.len() - 1])
}

#[test]
#[ignore = "a measure, run in release: cargo test --release --test models -- --nocapture --ignored"]
fn what_a_frame_costs_to_draw() {
    // A tie and a drag, the plane rolling past the camera on the way.
    let (median, most) = draw_times(World::new(1, Tuning::at_once()), 831, 430);
    println!("a catch: median {median:.2} ms, most {most:.2} ms");
    let (median, most) = draw_times(hangar(), 240, u32::MAX);
    println!("the hangar: median {median:.2} ms, most {most:.2} ms");
}
