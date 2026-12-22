//! What is wrong with a plane and what its pilot says: the turboprop burns
//! until foam or a pulse puts the fire out, the cargo plane's bent hook misses
//! some of the wires, and the pilot calls each plane twice and remarks on
//! what is done to it.

use engine::prelude::*;
use landho::upgrade::Patch;
use landho::{CANVAS_SIZE, Event, Phase, Remark, Tuning, World, call};

fn fly(world: &mut World, frames: u32) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..frames {
        world.step(&Input::NONE, &mut events);
        if let Err(problem) = world.check_invariants() {
            panic!("frame {}: {problem}", world.frame);
        }
    }
    events
}

/// A round of `name` just touched down.
fn rolling(name: &str, seed: u64, change: impl Fn(&mut Tuning)) -> World {
    let mut tuning = Tuning { run: vec![name.to_string()], ..Tuning::at_once() };
    change(&mut tuning);
    let mut world = World::new(seed, tuning);
    while world.phase != Phase::Catch {
        fly(&mut world, 1);
    }
    world
}

#[test]
fn the_turboprop_burns_until_foam_or_a_pulse_puts_it_out() {
    let mut world = rolling("turboprop", 1, |_| {});
    assert!(world.burning);
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("fire").count() >= 10);
    fly(&mut world, 60);
    let burns = world.tuning.turboprop.burns;
    assert!((world.damage - burns).abs() < 0.01, "{} in a second, not {burns}", world.damage);
    // Foam under it.
    let ahead = world.plane().expect("it rolls").pos.ground();
    world.fittings.patches.push(Patch { at: ahead, reach: 12.0 });
    let events = fly(&mut world, 2);
    assert!(events.contains(&Event::FireOut) && !world.burning, "{events:?}");
    let damage = world.damage;
    fly(&mut world, 30);
    assert_eq!(world.damage, damage);

    // A pulse beside it.
    let mut world = rolling("turboprop", 1, |_| {});
    let at = world.plane().expect("it rolls").pos;
    let id = world.set_down(landho::Item::Grenade, vec3(at.x + 60.0, -110.0, 0.0)).expect("room");
    for good in &mut world.goods {
        if good.id == id {
            good.fuse = 2;
        }
    }
    let events = fly(&mut world, 4);
    assert!(events.contains(&Event::FireOut), "{events:?}");
    // The others do not burn.
    assert!(!rolling("biplane", 1, |_| {}).burning);
}

#[test]
fn a_bent_hook_misses_some_of_the_wires_and_they_lie_there_still() {
    let met = |seed: u64, slip: f32| {
        let mut world = rolling("cargo", seed, |tuning| {
            tuning.cargo.hook_slip = slip;
            tuning.start_rows = 99;
        });
        // A wire laid ring to ring ahead of the hook, as a crew's is.
        let hook = world.hook().expect("it has one").x;
        let ship = world.ship;
        let spots = ship.ring_spots();
        let ids: Vec<u32> = landho::RING_IDS.collect();
        let port = (0..spots.len())
            .filter(|i| spots[*i].x > hook + 30.0 && spots[*i].y < -100.0)
            .min_by(|a, b| spots[*a].x.total_cmp(&spots[*b].x))
            .expect("a ring");
        let other = (0..spots.len())
            .find(|i| spots[*i].x == spots[port].x && spots[*i].y > 100.0)
            .expect("the ring across");
        let (a, b) = (spots[port] + vec3(0.0, 0.0, 3.0), spots[other] + vec3(0.0, 0.0, 3.0));
        let length = (b - a).length() + 2.0;
        let id = landho::TIE_IDS.start;
        let rope = physics::prelude::NewJoint3::rope(ids[port], a, Some(ids[other]), b, length);
        assert!(world.physics.join(id, rope));
        world.ties.push(id);
        let events = fly(&mut world, 110);
        let slipped = events.iter().any(|event| matches!(event, Event::HookSlipped { .. }));
        let snagged = events.iter().any(|event| matches!(event, Event::Snagged { .. }));
        assert!(slipped != snagged, "{events:?}");
        assert_eq!(world.ties.len(), usize::from(slipped), "one it missed lies there still");
        slipped
    };
    let missed = (0..40).filter(|seed| met(*seed, 0.3)).count();
    assert!((4..=22).contains(&missed), "{missed} of 40 at 0.3");
    assert!((0..5).all(|seed| !met(seed, 0.0)) && (0..5).all(|seed| met(seed, 1.0)));
}

#[test]
fn the_pilot_calls_twice_and_remarks_on_each_thing_once() {
    let mut tuning = Tuning { run: vec!["turboprop".to_string()], ..Tuning::at_once() };
    tuning.turboprop.burns = 0.05;
    let mut world = World::new(1, tuning);
    let prep = world.tuning.prep_frames;
    fly(&mut world, prep + 5);
    assert_eq!(world.banner(0).as_deref(), Some("INCOMING: REGIONAL TURBOPROP. ROUTINE."));
    let approach = world.tuning.approach_frames(1);
    fly(&mut world, approach - 10);
    assert_eq!(world.banner(0).as_deref(), Some("CORRECTION. IT APPEARS TO BE ON FIRE."));
    while world.phase != Phase::Catch {
        fly(&mut world, 1);
    }
    assert_eq!(world.banner(0), None);
    let at = world.plane().expect("it rolls").pos.ground();
    world.fittings.patches.push(Patch { at, reach: 12.0 });
    fly(&mut world, 2);
    assert_eq!(world.banner(0).as_deref(), Some(Remark::FireOut.line()));
    fly(&mut world, 140);
    assert_eq!(world.banner(0), None, "it goes away");
    assert_eq!(world.radio.said, [Remark::FireOut]);
}

#[test]
fn every_line_the_pilot_says_fits_the_picture() {
    let most = (CANVAS_SIZE.0 as usize - 16) / 16;
    let tuning = Tuning::default();
    for round in 1..=(tuning.run.len() + tuning.big_run.len()) as u32 {
        let mut world = World::new(1, tuning.clone());
        world.round = round;
        let lines = [call(&world.flying().0), world.second_call()];
        for line in lines {
            assert!(line.len() <= most, "{line} is {} long", line.len());
        }
    }
    use Remark::*;
    for remark in [
        Tied, Snagged, Slipped, Barricade, Net, Harpoon, Winch, Chute, Ramp, Pulse, FireOut, Wing, Parted,
    ] {
        assert!(remark.line().len() <= most, "{}", remark.line());
    }
}

/// A picture of the turboprop on fire, to look at, in `out/shots`.
#[test]
#[ignore = "a picture, for a person to look at"]
fn pictures() {
    let mut world = rolling("turboprop", 1, |_| {});
    fly(&mut world, 30);
    std::fs::create_dir_all("out/shots").expect("a folder for the pictures");
    render(&world, Overlay::Off).write_png("out/shots/pilot_fire.png", 1).expect("a picture");
}
