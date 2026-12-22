//! A parachute that saves its player: opened in the air it lifts, brakes and
//! glides them, and sets them on the deck on their feet, or lets them down in
//! the sea, where they are fetched; on their feet on the deck it is thrown.

use engine::prelude::*;
use landho::{BAR, CHUTE, Event, PLAYER, Tuning, World};

fn fly(world: &mut World, frames: u32, mut pilot: impl FnMut(&mut World) -> Input) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..frames {
        let input = pilot(world);
        world.step(&input, &mut events);
        if let Err(problem) = world.check_invariants() {
            panic!("frame {}: {problem}", world.frame);
        }
    }
    events
}

/// A player flung from `at` at `vel`, with `chutes` in their pocket.
fn flung(at: Vec3, vel: Vec3, chutes: u32) -> World {
    let mut world = World::new(1, Tuning { start: "deck".to_string(), ..Tuning::default() });
    fly(&mut world, 2, |_| Input::NONE);
    world.crew[0].chutes = chutes;
    world.crew[0].limp = world.tuning.limp_frames;
    world.crew[0].limp_at = world.frame;
    world.physics.set_upright(PLAYER, false);
    world.physics.place(PLAYER, at, Turn3::NONE);
    world.physics.set_velocity(PLAYER, vel);
    fly(&mut world, 1, |_| Input::NONE);
    world
}

const CLICK: Input = Input::NONE.holding(CHUTE);

/// Opens the chute at once, then flies `steer` until they are down.
fn bail(world: &mut World, steer: Input) -> Vec<Event> {
    let mut events = fly(world, 1, |_| CLICK);
    for _ in 0..1200 {
        events.extend(fly(world, 1, |_| steer));
        if events.iter().any(|event| matches!(event, Event::Saved { .. } | Event::Fell { .. })) {
            break;
        }
    }
    events
}

#[test]
fn a_chute_opened_in_the_air_over_the_deck_sets_them_down_on_their_feet() {
    let mut world = flung(vec3(500.0, 0.0, 60.0), vec3(200.0, 60.0, 80.0), 2);
    assert!(world.can_bail(0));
    assert_eq!(BAR.line(&world.hints(0), Device::Keyboard), "C  OPEN YOUR CHUTE");
    let events = bail(&mut world, Input::NONE);
    assert!(events.contains(&Event::Bailed { seat: 0 }), "{events:?}");
    assert!(events.contains(&Event::Saved { seat: 0 }), "{events:?}");
    assert_eq!((world.crew[0].limp, world.crew[0].canopy, world.crew[0].chutes), (0, 0, 1));
}

#[test]
fn one_flung_over_the_side_glides_back_to_the_deck() {
    // Past the port side, still climbing, as the wing of a plane flings them.
    let start = vec3(600.0, -190.0, 40.0);
    let vel = vec3(60.0, -120.0, 60.0);
    let mut world = flung(start, vel, 1);
    assert!(!world.ship.over_deck(world.player(0).pos));
    let events = bail(&mut world, Input::NONE);
    assert!(events.contains(&Event::Saved { seat: 0 }), "{events:?} at {:?}", world.player(0).pos);
    // With none in their pocket they are in the sea.
    let mut world = flung(start, vel, 0);
    assert!(!world.can_bail(0));
    let events = bail(&mut world, Input::NONE);
    assert!(events.contains(&Event::Fell { seat: 0 }), "{events:?}");
}

#[test]
fn the_arrows_glide_them_the_way_the_view_faces() {
    let mut world = flung(vec3(500.0, 0.0, 90.0), Vec3::ZERO, 1);
    world.crew[0].heading = 0.0;
    fly(&mut world, 1, |_| CLICK);
    let from = world.player(0).pos.x;
    fly(&mut world, 90, |_| Input { up: true, ..Input::NONE });
    assert!(world.player(0).pos.x > from + 60.0, "{from} to {:?}", world.player(0).pos);
    assert!(world.player(0).vel.z >= -world.tuning.save_fall - 2.0);
}

#[test]
fn one_opened_too_far_out_lets_them_down_in_the_sea_to_be_fetched() {
    let mut world = flung(vec3(600.0, -700.0, 30.0), Vec3::ZERO, 1);
    let events = bail(&mut world, Input::NONE);
    assert!(events.contains(&Event::Bailed { seat: 0 }));
    assert!(events.contains(&Event::Fell { seat: 0 }), "{events:?}");
    assert_eq!(world.crew[0].canopy, 0);
    assert!(world.crew[0].rescuing());
}

#[test]
fn on_their_feet_on_the_deck_it_is_thrown() {
    let mut world = World::new(1, Tuning { start: "deck".to_string(), ..Tuning::default() });
    fly(&mut world, 10, |_| Input::NONE);
    world.crew[0].chutes = 1;
    let events = fly(&mut world, 1, |_| CLICK);
    assert_eq!(events, [Event::ChuteThrown { seat: 0 }]);
}

#[test]
fn a_descent_restored_at_any_frame_ends_the_same() {
    let mut world = flung(vec3(600.0, -190.0, 40.0), vec3(60.0, -120.0, 60.0), 1);
    fly(&mut world, 1, |_| CLICK);
    let steer = Input { right: true, ..Input::NONE };
    for _ in 0..12 {
        let saved = snapshot_json(&world, u64::from(world.frame));
        let mut other = restore::<World>(&saved).expect("it is a state").state;
        fly(&mut world, 15, |_| steer);
        fly(&mut other, 15, |_| steer);
        assert_eq!(state_hash(&world), state_hash(&other), "frame {}", world.frame);
    }
}
