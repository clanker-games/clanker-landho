//! What lines are made of: the crew buys chain and rubber band once and every
//! gun switches between them at any time; a rope pulled too hard frays and
//! snaps; a chain has no slack, holds a plane harder and shorter, and whips
//! when it snaps; a rubber band stretches, pulls back, and shoots a plane back
//! the way it came.
//!
//! `cargo test --release --test materials -- --nocapture --ignored` prints
//! how each plane fares over wires of each.

use engine::prelude::*;
use landho::{
    COMPUTER_AT, Event, FIRE, Item, LIVES, MATERIAL, Material, PLANE, PLAYER, Phase, Plunger,
    RING_IDS, RING_SPOTS, Strand, TIE_IDS, Tuning, World,
};
use physics::prelude::{JointKind3, NewJoint3};

fn fly(world: &mut World, frames: u32, mut pilot: impl FnMut(&mut World) -> Input) -> Vec<Event> {
    let mut events = Vec::new();
    for _ in 0..frames {
        let input = pilot(world);
        let mut step = Vec::new();
        world.step(&input, &mut step);
        if let Err(problem) = world.check_invariants() {
            panic!("frame {}: {problem}", world.frame);
        }
        let over = step.iter().any(|event| matches!(event, Event::Caught { .. } | Event::Lost));
        events.extend(step);
        if over {
            break;
        }
    }
    events
}

fn has(events: &[Event], wanted: impl Fn(&Event) -> bool) -> bool {
    events.iter().any(wanted)
}

fn deck(money: u32) -> World {
    let tuning = Tuning {
        start: "deck".to_string(),
        start_money: money,
        start_rows: 99,
        start_cable: 9,
        chain_price: 600,
        band_price: 500,
        ..Tuning::default()
    };
    let mut world = World::new(1, tuning);
    fly(&mut world, 5, |_| Input::NONE);
    world
}

fn stand_at(world: &mut World, at: Vec3) {
    world.physics.place(PLAYER, vec3(at.x, at.y, 10.0), Turn3::NONE);
    world.physics.set_velocity(PLAYER, Vec3::ZERO);
    fly(world, 2, |_| Input::NONE);
}

fn aim_at(world: &mut World, target: Vec3) {
    for _ in 0..30 {
        let gap = target - world.eye(0);
        world.crew[0].heading = trig::atan2(gap.y, gap.x);
        world.crew[0].tilt = -trig::atan2(gap.z, gap.ground().length());
    }
}

const SWITCH: Input = Input::NONE.holding(MATERIAL);

/// A wire of `material` between the two rings at `x`, as a crew ties one.
fn lay(world: &mut World, x: f32, material: Material) -> u32 {
    let ring = |side: f32| {
        (RING_IDS.zip(RING_SPOTS)).find(|(_, at)| at.x == x && at.y * side > 100.0).expect("a ring")
    };
    let ((a, from), (b, to)) = (ring(-1.0), ring(1.0));
    let (from, to) = (from + vec3(0.0, 0.0, 3.0), to + vec3(0.0, 0.0, 3.0));
    let gap = (to - from).length();
    let (length, rest) = match material {
        Material::Rope => (gap + world.tuning.plunger_slack, 0.0),
        Material::Chain => (gap + 0.5, 0.0),
        Material::Band => (gap * world.tuning.band_stretch, gap),
    };
    let id = TIE_IDS.clone().find(|id| !world.ties.contains(id)).expect("room for a tie");
    assert!(world.physics.join(id, NewJoint3::rope(a, from, Some(b), to, length)));
    world.ties.push(id);
    if material != Material::Rope {
        world.strands.push(Strand { id, material, rest, wear: 0.0 });
    }
    id
}

/// How a round of `name` over a wire of each of `wires` ends: its events, and
/// where the plane was farthest and last.
fn over(name: &str, wires: &[(f32, Material)]) -> (World, Vec<Event>, f32, f32) {
    let tuning = Tuning { run: vec![name.to_string()], start_rows: 99, ..Tuning::at_once() };
    let mut world = World::new(1, tuning);
    world.tuning.cargo.hook_slip = 0.0;
    fly(&mut world, 5, |_| Input::NONE);
    // Out of the way of the ends.
    stand_at(&mut world, vec3(30.0, -70.0, 0.0));
    for (x, material) in wires {
        lay(&mut world, *x, *material);
    }
    let (mut most, mut last) = (0.0f32, 0.0);
    let events = fly(&mut world, 2400, |world| {
        if let Some(plane) = world.plane().filter(|_| world.phase == Phase::Catch) {
            last = plane.pos.x;
            most = most.max(last);
        }
        Input::NONE
    });
    (world, events, most, last)
}

/// The rings along the sides, a row each.
fn rows() -> Vec<f32> {
    let mut rows: Vec<f32> = RING_SPOTS.iter().filter(|at| at.y > 100.0 && at.x > 50.0).map(|at| at.x).collect();
    rows.retain(|x| RING_SPOTS.iter().any(|at| at.x == *x && at.y < -100.0));
    rows
}

#[test]
fn the_crew_buys_a_material_once_and_every_gun_switches_at_any_time() {
    let mut world = deck(3000);
    let events = fly(&mut world, 1, |_| SWITCH);
    assert!(events.is_empty() && world.crew[0].material == Material::Rope, "there is only rope");
    fly(&mut world, 1, |_| Input::NONE);
    stand_at(&mut world, COMPUTER_AT + vec3(8.0, -18.0, 0.0));
    let down = Input { down: true, ..Input::NONE };
    let a = Input { a: true, ..Input::NONE };
    let row = Item::ALL.iter().position(|it| *it == Item::Chain).expect("it is sold");
    let mut presses = vec![a];
    presses.extend(std::iter::repeat_n(down, row));
    presses.extend([a, a, down, a, Input { b: true, ..Input::NONE }]);
    for press in presses {
        fly(&mut world, 1, |_| press);
        fly(&mut world, 1, |_| Input::NONE);
    }
    assert_eq!(world.materials, [Material::Chain, Material::Band]);
    assert_eq!(world.money, 3000 - 600 - 500, "the second chain is refused");
    assert_eq!(world.refusal(Item::Chain), Some("EVERY GUN HAS IT ALREADY."));
    let mut seen = Vec::new();
    for _ in 0..3 {
        fly(&mut world, 1, |_| SWITCH);
        fly(&mut world, 1, |_| Input::NONE);
        seen.push(world.crew[0].material);
    }
    assert_eq!(seen, [Material::Chain, Material::Band, Material::Rope]);
    // A run's end takes them.
    world.crew[0].material = Material::Band;
    world.lost = LIVES - 1;
    world.phase = Phase::Prep;
    fly(&mut world, 3000, |_| Input::NONE);
    fly(&mut world, 400, |_| Input::NONE);
    assert_eq!(world.lost, 0, "the run is over");
    assert!(world.materials.is_empty() && world.crew[0].material == Material::Rope);
}

#[test]
fn a_shot_is_what_the_gun_was_set_to_and_a_chain_has_no_slack() {
    let mut world = deck(0);
    world.materials = vec![Material::Chain, Material::Band];
    stand_at(&mut world, vec3(200.0, 0.0, 0.0));
    let length = |material: Material, world: &mut World| {
        world.crew[0].material = material;
        aim_at(world, vec3(300.0, 0.0, 0.0));
        fly(world, 30, |world| {
            if world.crew[0].plunger == Plunger::Held { Input::NONE.holding(FIRE) } else { Input::NONE }
        });
        let line = world.lines_on(PLAYER).next().copied().expect("a line");
        let JointKind3::Rope { length } = line.kind else { panic!("no rope") };
        let strand = world.strand(line.id);
        assert_eq!(strand.material, material);
        let gap = (line.to - line.from).length();
        // Switched now, the line that is out stays what it is.
        fly(world, 1, |_| SWITCH);
        assert_eq!(world.strand(line.id).material, material);
        assert_ne!(world.crew[0].material, material);
        fly(world, 1, |_| Input { b: true, ..Input::NONE });
        fly(world, 1, |_| Input::NONE);
        assert!(world.strands.iter().all(|strand| strand.id != line.id));
        (length - gap, strand.rest)
    };
    assert!(length(Material::Rope, &mut world).0 > 3.0);
    assert!(length(Material::Chain, &mut world).0 < 1.0);
    let (slack, rest) = length(Material::Band, &mut world);
    assert!(slack > 80.0 && rest > 60.0, "{slack} past {rest}");
}

#[test]
fn a_chain_wire_stops_a_plane_shorter_than_a_rope_at_more_damage() {
    let x = rows()[2];
    let (_, rope, far, _) = over("biplane", &[(x, Material::Rope)]);
    let (_, chain, near, _) = over("biplane", &[(x, Material::Chain)]);
    let damage = |events: &[Event]| {
        events.iter().find_map(|event| match event {
            Event::Caught { damage, .. } => Some(*damage),
            _ => None,
        })
    };
    assert!(damage(&rope).is_some() && damage(&chain).is_some(), "{rope:?} {chain:?}");
    assert!(near < far - 20.0, "a chain to {near}, a rope to {far}");
    assert!(damage(&chain) >= damage(&rope));
}

#[test]
fn a_band_shoots_the_plane_back_the_way_it_came() {
    let x = rows()[2];
    let (_, events, most, last) = over("biplane", &[(x, Material::Band)]);
    assert!(has(&events, |event| matches!(event, Event::Snagged { .. })), "{events:?}");
    assert!(last < most - 20.0, "from {most} back to {last}");
}

#[test]
fn a_chain_that_snaps_whips_who_stands_by_its_end() {
    let x = rows()[1];
    let tuning = Tuning { run: vec!["bomber".to_string()], start_rows: 99, ..Tuning::at_once() };
    let mut world = World::new(1, tuning);
    fly(&mut world, 5, |_| Input::NONE);
    lay(&mut world, x, Material::Chain);
    let events = fly(&mut world, 2400, |world| {
        // Held by the port end until it goes.
        if !world.wires.is_empty() && world.crew[0].limp == 0 {
            world.physics.place(PLAYER, vec3(x + 14.0, -118.0, 10.0), Turn3::NONE);
        }
        Input::NONE
    });
    let snapped = Event::Snapped { material: Material::Chain };
    let at = events.iter().position(|event| *event == snapped).expect("one chain is too little");
    assert!(events[at..].contains(&Event::Knocked { seat: 0 }), "{events:?}");
}

#[test]
fn a_rope_pulled_too_hard_frays_and_then_snaps() {
    let mut world = deck(0);
    world.tuning.rope_holds = 0.5;
    // A plunger's line from the player to a ring, and the player hauled off.
    let (ring, at) = RING_IDS.zip(RING_SPOTS).find(|(_, at)| at.x > 300.0).expect("a ring");
    stand_at(&mut world, vec3(at.x, at.y * 0.4, 0.0));
    aim_at(&mut world, at + vec3(0.0, 0.0, 3.0));
    fly(&mut world, 40, |world| {
        if world.crew[0].plunger == Plunger::Held { Input::NONE.holding(FIRE) } else { Input::NONE }
    });
    assert_eq!(world.crew[0].plunger.stuck_to(), Some(ring));
    let mut events = Vec::new();
    for _ in 0..240 {
        let away = vec3(0.0, -at.y.signum() * 4.0 * world.weight(), 0.0);
        world.physics.force(PLAYER, away, None);
        events.extend(fly(&mut world, 1, |_| Input::NONE));
    }
    let frayed = events.iter().position(|event| *event == Event::Frayed).expect("it frays first");
    let snapped = Event::Snapped { material: Material::Rope };
    let gone = events.iter().position(|event| *event == snapped).expect("then it snaps");
    assert!(frayed < gone);
    assert_eq!(world.crew[0].plunger, Plunger::Held);
}

#[test]
fn a_player_on_a_band_is_shot_along_it() {
    let mut world = deck(0);
    world.materials = vec![Material::Band];
    world.crew[0].material = Material::Band;
    stand_at(&mut world, vec3(200.0, 0.0, 0.0));
    aim_at(&mut world, vec3(290.0, 0.0, 0.0));
    fly(&mut world, 30, |world| {
        if world.crew[0].plunger == Plunger::Held { Input::NONE.holding(FIRE) } else { Input::NONE }
    });
    // Drawn back past its rest, and let go.
    world.physics.place(PLAYER, vec3(60.0, 0.0, 10.0), Turn3::NONE);
    world.physics.set_velocity(PLAYER, Vec3::ZERO);
    let mut fastest = 0.0f32;
    fly(&mut world, 60, |world| {
        fastest = fastest.max(world.player(0).vel.x);
        Input::NONE
    });
    assert!(fastest > world.tuning.walk_speed * 1.5, "{fastest}");
}

#[test]
fn a_band_round_restored_at_any_frame_steps_as_the_run_did() {
    let tuning = Tuning { run: vec!["biplane".to_string()], start_rows: 99, ..Tuning::at_once() };
    let mut world = World::new(1, tuning);
    fly(&mut world, 5, |_| Input::NONE);
    lay(&mut world, rows()[2], Material::Band);
    while world.phase != Phase::Catch {
        fly(&mut world, 1, |_| Input::NONE);
    }
    for _ in 0..240 {
        let text = snapshot_json(&world, u64::from(world.frame));
        let mut other = restore::<World>(&text).expect("the state restores").state;
        fly(&mut world, 1, |_| Input::NONE);
        fly(&mut other, 1, |_| Input::NONE);
        assert_eq!(state_hash(&world), state_hash(&other), "frame {}", world.frame);
    }
}

#[test]
#[ignore = "a measure: cargo test --release --test materials -- --nocapture --ignored"]
fn measure_every_plane_over_wires_of_each_material() {
    let threads: Vec<_> = ["biplane", "trainer", "fighter", "turboprop", "cargo", "bomber"]
        .into_iter()
        .map(|name| {
            std::thread::spawn(move || {
                let mut line = format!("{name:<10}");
                for material in Material::ALL {
                    for count in 1..=3usize {
                        let wires: Vec<(f32, Material)> =
                            rows().into_iter().skip(1).take(count).map(|x| (x, material)).collect();
                        let (world, events, most, last) = over(name, &wires);
                        let caught = events.iter().find_map(|event| match event {
                            Event::Caught { damage, .. } => Some(format!("{:.0}%", damage * 100.0)),
                            _ => None,
                        });
                        let snaps = events.iter().filter(|event| matches!(event, Event::Parted { .. })).count();
                        let there = world.physics.body(PLANE).is_some();
                        line += &format!(
                            " {}{count} {:<4} {most:>4.0}>{last:<4.0} -{snaps}{}|",
                            &material.name()[..1],
                            caught.unwrap_or("LOST".into()),
                            if there { "" } else { "*" }
                        );
                    }
                }
                line
            })
        })
        .collect();
    for thread in threads {
        println!("{}", thread.join().expect("a plane's runs"));
    }
}

/// Pictures of a wire of each material, to look at, in `out/shots`.
#[test]
#[ignore = "pictures, for a person to look at"]
fn pictures() {
    std::fs::create_dir_all("out/shots").expect("a folder for the pictures");
    let shoot = |world: &World, name: &str| {
        render(world, Overlay::Off).write_png(format!("out/shots/{name}.png"), 1).expect("a picture");
    };
    let mut world = deck(5000);
    world.materials = vec![Material::Chain, Material::Band];
    for (x, material) in rows().into_iter().zip([Material::Rope, Material::Chain, Material::Band]) {
        lay(&mut world, x, material);
    }
    let id = world.ties[0];
    world.strands.push(Strand { id, material: Material::Rope, rest: 0.0, wear: 0.7 });
    world.crew[0].material = Material::Band;
    stand_at(&mut world, vec3(10.0, -50.0, 0.0));
    aim_at(&mut world, vec3(240.0, 20.0, 0.0));
    shoot(&world, "lines");
}
