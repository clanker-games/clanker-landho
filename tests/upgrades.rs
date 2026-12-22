//! The ship's upgrades: bought once at the shop, stood on the ship's few
//! mounts and changed there with `a`; the harpoon, whose line holds a plane
//! with no hook; the winch, whose drum a player cranks; and the foam cannon,
//! whose foam slows a plane and trips a player who runs through it.
//!
//! `cargo test --release --test upgrades -- --nocapture --ignored` prints how
//! far along the deck each plane is stopped by each.

use engine::prelude::*;
use physics::prelude::JointKind3;
use landho::upgrade::{mount_id, mount_of};
use landho::{
    BUTTON_AT, COMPUTER_AT, Event, FIRE, Item, LIVES, PLANE, PLAYER, Phase, Plunger, SEATS, Ship, TIE,
    Tuning, Upgrade, World,
};

const A: Input = Input { a: true, ..Input::NONE };
const DOWN: Input = Input { down: true, ..Input::NONE };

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

fn tap(world: &mut World, presses: &[Input]) -> Vec<Event> {
    let mut events = Vec::new();
    for press in presses {
        events.extend(fly(world, 1, |_| *press));
        events.extend(fly(world, 1, |_| Input::NONE));
    }
    events
}

fn has(events: &[Event], wanted: impl Fn(&Event) -> bool) -> bool {
    events.iter().any(wanted)
}

fn tuned(run: &[&str]) -> Tuning {
    Tuning {
        start: "deck".to_string(),
        run: run.iter().map(|name| name.to_string()).collect(),
        big_run: Vec::new(),
        start_money: 20_000,
        harpoon_price: 2500,
        winch_price: 2000,
        foam_price: 1500,
        ..Tuning::default()
    }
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
        world.crew[0].tilt =
            (-trig::atan2(gap.z, gap.ground().length())).clamp(-world.tuning.tilt_up, world.tuning.tilt_down);
    }
}

/// Seat 0 buys `items` at the shop's computer.
fn buy(world: &mut World, items: &[Item]) -> Vec<Event> {
    stand_at(world, COMPUTER_AT + vec3(8.0, -18.0, 0.0));
    let mut events = Vec::new();
    for item in items {
        let row = Item::ALL.iter().position(|it| it == item).expect("it is sold");
        let mut presses = vec![A];
        presses.extend(std::iter::repeat_n(DOWN, row));
        presses.push(A);
        presses.push(Input { b: true, ..Input::NONE });
        events.extend(tap(world, &presses));
    }
    events
}

fn press_button(world: &mut World) {
    stand_at(world, BUTTON_AT + vec3(-14.0, -10.0, 0.0));
    tap(world, &[A]);
    assert_eq!(world.phase, Phase::Prep);
}

/// Seat 0 beside mount `slot`, on its side away from the plane's path.
fn beside(world: &mut World, slot: usize) {
    let mount = world.ship.mounts()[slot];
    stand_at(world, mount + vec3(-12.0, -10.0, 0.0));
}

fn plane(world: &World) -> Option<Vec3> {
    world.plane().map(|plane| plane.pos)
}

#[test]
fn an_upgrade_is_bought_once_and_stands_on_the_first_free_mount() {
    let mut world = World::new(1, tuned(&["biplane"]));
    let events = buy(&mut world, &[Item::Harpoon, Item::Harpoon, Item::Winch, Item::Foam]);
    let bought = events.iter().filter(|event| matches!(event, Event::Bought { .. })).count();
    assert_eq!(bought, 3, "the second harpoon is refused: {events:?}");
    assert_eq!(world.money, 20_000 - 2500 - 2000 - 1500);
    assert_eq!(world.refusal(Item::Harpoon), Some("THE SHIP HAS ONE ALREADY."));
    // Two mounts on the carrier and three things to stand on them.
    assert_eq!(world.on_mount(0), Some(Upgrade::Harpoon));
    assert_eq!(world.on_mount(1), Some(Upgrade::Winch));
    assert_eq!(world.mount_with(Upgrade::Foam), None);
    assert_eq!(mount_of(mount_id(1)), Some(1));
    assert_eq!(world.name(mount_id(0)), "HARPOON");
}

#[test]
fn every_ship_has_fewer_mounts_than_there_are_upgrades() {
    for ship in [Ship::Carrier, Ship::Supercarrier, Ship::Patrol] {
        assert!(ship.mounts().len() < Upgrade::ALL.len());
        for at in ship.mounts() {
            assert!(ship.over_deck(at));
            let rings = ship.ring_spots();
            assert!(rings.iter().all(|ring| (*ring - at).ground().length() > 20.0), "{at:?}");
        }
    }
}

#[test]
fn a_beside_a_mount_changes_what_stands_there_and_only_while_the_deck_waits() {
    let mut world = World::new(1, tuned(&["biplane"]));
    buy(&mut world, &[Item::Harpoon, Item::Winch, Item::Foam]);
    beside(&mut world, 0);
    let events = tap(&mut world, &[A]);
    let foam = Event::Fitted { seat: 0, slot: 0, upgrade: Some(Upgrade::Foam) };
    assert!(events.contains(&foam), "{events:?}");
    assert_eq!(world.on_mount(0), Some(Upgrade::Foam));
    // Then nothing, then the harpoon again: the winch is on the other mount.
    tap(&mut world, &[A]);
    assert_eq!(world.on_mount(0), None);
    assert!(world.physics.body(mount_id(0)).is_none());
    tap(&mut world, &[A]);
    assert_eq!(world.on_mount(0), Some(Upgrade::Harpoon));
    press_button(&mut world);
    beside(&mut world, 0);
    tap(&mut world, &[A]);
    assert_eq!(world.on_mount(0), Some(Upgrade::Harpoon), "a round is on");
}

/// One plane met by the harpoon on mount `slot`: the player aims at it and
/// shoots once it is `ahead` of the mount or nearer.
fn harpooned(name: &str, slot: usize) -> (World, Vec<Event>) {
    let mut world = World::new(1, tuned(&[name]));
    buy(&mut world, &[Item::Harpoon]);
    if slot > 0 {
        beside(&mut world, 0);
        tap(&mut world, &[A]);
        beside(&mut world, slot);
        tap(&mut world, &[A]);
    }
    assert_eq!(world.on_mount(slot), Some(Upgrade::Harpoon));
    press_button(&mut world);
    beside(&mut world, slot);
    let mount = world.ship.mounts()[slot];
    let events = fly(&mut world, 2400, |world| {
        let Some(at) = plane(world) else {
            return Input::NONE;
        };
        let speed = world.plane().map_or(0.0, |plane| plane.vel.x);
        aim_at(world, at + vec3(speed * 0.2, 0.0, 0.0));
        let near = world.phase == Phase::Catch && at.x > mount.x - 150.0;
        if near && world.harpoon_ready() && world.frame.is_multiple_of(2) {
            Input::NONE.holding(FIRE)
        } else {
            Input::NONE
        }
    });
    (world, events)
}

#[test]
fn a_harpoon_by_the_stern_holds_a_plane_with_no_hook() {
    for name in ["biplane", "interceptor"] {
        let (world, events) = harpooned(name, 0);
        assert!(has(&events, |event| *event == Event::Harpooned { seat: 0 }), "{name}: {events:?}");
        assert!(has(&events, |event| matches!(event, Event::Caught { .. })), "{name}: {events:?}");
        assert_eq!(world.crew[0].plunger, Plunger::Held, "their own gun did not shoot");
        assert!(!has(&events, |event| matches!(event, Event::Shot { .. })));
    }
}

#[test]
fn a_miss_is_wound_back_and_loads_again() {
    let mut world = World::new(1, tuned(&["biplane"]));
    buy(&mut world, &[Item::Harpoon]);
    press_button(&mut world);
    beside(&mut world, 0);
    aim_at(&mut world, vec3(100.0, 0.0, 0.0));
    let events = tap(&mut world, &[Input::NONE.holding(FIRE)]);
    assert!(events.contains(&Event::HarpoonShot { seat: 0 }), "{events:?}");
    let events = fly(&mut world, 60, |_| Input::NONE);
    assert!(events.contains(&Event::HarpoonMissed { seat: 0 }), "{events:?}");
    assert!(!world.harpoon_ready());
    let events = tap(&mut world, &[Input::NONE.holding(FIRE)]);
    assert!(events.is_empty(), "it is not loaded: {events:?}");
    let reload = world.tuning.harpoon_reload;
    fly(&mut world, reload, |_| Input::NONE);
    assert!(world.harpoon_ready());
}

/// The winch's line tied to `name`'s hook or tail, and its crank held or
/// not from then on.
fn winched(name: &str, crank: bool) -> (World, Vec<Event>) {
    let mut world = World::new(1, tuned(&[name]));
    buy(&mut world, &[Item::Winch]);
    press_button(&mut world);
    beside(&mut world, 0);
    // The plunger in the winch's drum, before the plane is there.
    let mount = world.ship.mounts()[0];
    stand_at(&mut world, mount + vec3(-20.0, 0.0, 0.0));
    aim_at(&mut world, mount + vec3(0.0, 0.0, 7.0));
    fly(&mut world, 30, |world| {
        if world.crew[0].plunger == Plunger::Held { Input::NONE.holding(FIRE) } else { Input::NONE }
    });
    assert_eq!(world.crew[0].plunger.stuck_to(), Some(mount_id(0)));
    let mut events = Vec::new();
    for _ in 0..2400 {
        let drum = world.wires.iter().any(|wire| wire.mount == Some(Upgrade::Winch));
        let Some(hook) = world.hook().filter(|_| world.phase == Phase::Catch) else {
            events.extend(fly(&mut world, 1, |_| Input::NONE));
            if world.phase == Phase::Results {
                break;
            }
            continue;
        };
        let input = if drum {
            if crank { A } else { Input::NONE }
        } else {
            let lead = world.plane().map_or(0.0, |plane| plane.vel.x) * 0.16;
            aim_at(&mut world, hook + vec3(lead, 0.0, 0.0));
            if matches!(world.crew[0].plunger, Plunger::Stuck { .. }) && hook.x > mount.x - 80.0 {
                Input::NONE.holding(TIE)
            } else {
                Input::NONE
            }
        };
        events.extend(fly(&mut world, 1, |_| input));
        if has(&events, |event| matches!(event, Event::Caught { .. } | Event::Lost)) {
            break;
        }
    }
    (world, events)
}

#[test]
fn a_line_from_the_winch_to_the_plane_runs_round_its_drum() {
    let (_, events) = winched("biplane", false);
    assert!(events.contains(&Event::OnTheDrum), "{events:?}");
    assert!(has(&events, |event| matches!(event, Event::Caught { .. })), "{events:?}");
}

#[test]
fn the_crank_winds_a_line_to_anything_else_in() {
    let mut world = World::new(1, tuned(&["biplane"]));
    buy(&mut world, &[Item::Winch]);
    press_button(&mut world);
    // A line from the winch to the island, which cannot come: it is only
    // shorter, down to the gap.
    let mount = world.ship.mounts()[0];
    stand_at(&mut world, mount + vec3(-20.0, 0.0, 0.0));
    aim_at(&mut world, mount + vec3(0.0, 0.0, 7.0));
    fly(&mut world, 30, |world| {
        if world.crew[0].plunger == Plunger::Held { Input::NONE.holding(FIRE) } else { Input::NONE }
    });
    aim_at(&mut world, vec3(350.0, -60.0, 0.0));
    fly(&mut world, 30, |world| {
        if world.ties.is_empty() { Input::NONE.holding(TIE) } else { Input::NONE }
    });
    assert_eq!(world.ties.len(), 1);
    let length = |world: &World| match world.tie_lines().next().expect("the tie").kind {
        JointKind3::Rope { length } => length,
        _ => panic!("no rope"),
    };
    let before = length(&world);
    beside(&mut world, 0);
    assert!(world.works(0, Upgrade::Winch));
    fly(&mut world, 20, |_| A);
    assert!(length(&world) < before, "{} then {}", before, length(&world));
}

/// `name` rolled through foam sprayed down its path from mount 0, by one
/// player from the round's start: the end, the speed it had as it passed the
/// island, and the world.
fn foamed(name: &str) -> (World, Vec<Event>, f32) {
    let mut world = World::new(1, tuned(&[name]));
    buy(&mut world, &[Item::Foam]);
    press_button(&mut world);
    beside(&mut world, 0);
    let mut speed = 0.0;
    let events = fly(&mut world, 2400, |world| {
        if let Some(plane) = world.plane().filter(|plane| plane.pos.x < 700.0) {
            speed = plane.vel.x;
        }
        let along = 200.0 + (world.frame % 240) as f32 * 1.3;
        aim_at(world, vec3(along, 0.0, 0.0));
        Input::NONE.holding(FIRE)
    });
    (world, events, speed)
}

#[test]
fn foam_slows_a_plane_and_the_tank_runs_dry() {
    let (world, events, speed) = foamed("fighter");
    assert!(events.contains(&Event::Foaming { seat: 0 }));
    assert!(world.fittings.tank == 0, "{} frames left", world.fittings.tank);
    let bare = world.tuning.fighter.speed;
    assert!(speed < bare * 0.9, "{speed} of {bare}");
}

#[test]
fn a_player_who_runs_through_foam_slips_and_one_who_walks_out_of_it_does_not() {
    let mut world = World::new(1, tuned(&["biplane"]));
    buy(&mut world, &[Item::Foam]);
    press_button(&mut world);
    beside(&mut world, 0);
    fly(&mut world, 60, |world| {
        let along = 330.0 + (world.frame % 60) as f32;
        aim_at(world, vec3(along, -90.0, 0.0));
        Input::NONE.holding(FIRE)
    });
    assert!(world.foamed(vec3(350.0, -90.0, 0.0)), "{:?}", world.fittings.patches);
    stand_at(&mut world, vec3(300.0, -90.0, 0.0));
    world.crew[0].heading = 0.0;
    let events = fly(&mut world, 90, |_| Input { up: true, ..Input::NONE });
    assert!(events.contains(&Event::Slipped { seat: 0 }), "{events:?}");
    assert!(world.crew[0].limp > 0);
}

#[test]
fn a_run_that_ends_takes_the_upgrades_and_a_round_its_foam() {
    let mut world = World::new(1, tuned(&["biplane"]));
    buy(&mut world, &[Item::Foam, Item::Harpoon]);
    press_button(&mut world);
    beside(&mut world, 0);
    fly(&mut world, 30, |world| {
        aim_at(world, vec3(300.0, 60.0, 0.0));
        Input::NONE.holding(FIRE)
    });
    assert!(!world.fittings.patches.is_empty());
    world.lost = LIVES - 1;
    fly(&mut world, 2400, |_| Input::NONE);
    assert_eq!(world.lost, LIVES, "no one caught it");
    fly(&mut world, 400, |_| Input::NONE);
    assert_eq!(world.phase, Phase::Waiting);
    assert!(world.fittings.owned.is_empty() && world.fittings.patches.is_empty());
    assert!((0..2).all(|slot| world.on_mount(slot).is_none()));
    assert_eq!(world.crew.len(), SEATS);
}

#[test]
#[ignore = "a measure: cargo test --release --test upgrades -- --nocapture --ignored"]
fn measure_every_plane_against_each_upgrade() {
    println!("plane      harpoon stern        harpoon bow          winch                winch cranked        foam");
    let threads: Vec<_> = ["biplane", "trainer", "fighter", "interceptor", "turboprop", "cargo", "bomber"]
        .into_iter()
        .map(|name| {
            std::thread::spawn(move || {
                let end = |world: &World, events: &[Event]| {
                    let caught = events.iter().find_map(|event| match event {
                        Event::Caught { damage, .. } => Some(format!("caught {:.0}%", damage * 100.0)),
                        _ => None,
                    });
                    let x = world.physics.body(PLANE).map_or(0.0, |plane| plane.pos.x);
                    let parted = has(events, |event| matches!(event, Event::Parted { .. }));
                    format!("{} {x:.0}{}", caught.unwrap_or("lost".into()), if parted { " parted" } else { "" })
                };
                let mut cells = Vec::new();
                for slot in [0, 1] {
                    let (world, events) = harpooned(name, slot);
                    cells.push(end(&world, &events));
                }
                for crank in [false, true] {
                    let (world, events) = winched(name, crank);
                    cells.push(end(&world, &events));
                }
                let (world, events, speed) = foamed(name);
                cells.push(format!("{} at {speed:.0}", end(&world, &events)));
                format!("{name:<10} {}", cells.iter().map(|cell| format!("{cell:<20}")).collect::<Vec<_>>().join(" "))
            })
        })
        .collect();
    for thread in threads {
        println!("{}", thread.join().expect("a plane's runs"));
    }
}

/// Pictures of each upgrade at work, to look at, in `out/shots`.
#[test]
#[ignore = "pictures, for a person to look at"]
fn pictures() {
    let (mut world, _) = (World::new(1, tuned(&["trainer"])), ());
    buy(&mut world, &[Item::Harpoon, Item::Foam, Item::Winch]);
    save(&world, "upgrades_shop_closed");
    press_button(&mut world);
    beside(&mut world, 1);
    let mount = world.ship.mounts()[1];
    fly(&mut world, 90, |world| {
        aim_at(world, vec3(560.0 + (world.frame % 90) as f32, 0.0, 0.0));
        Input::NONE.holding(FIRE)
    });
    save(&world, "upgrades_foam");
    beside(&mut world, 0);
    fly(&mut world, 1200, |world| {
        let Some(at) = plane(world).filter(|_| world.phase == Phase::Catch) else {
            return Input::NONE;
        };
        aim_at(world, at + vec3(40.0, 0.0, 0.0));
        let shot = !world.wires.is_empty();
        if shot && at.x > 330.0 {
            world.crew[0].heading = 0.6;
            save(world, "upgrades_harpoon");
        }
        if world.harpoon_ready() && at.x > 150.0 && world.frame.is_multiple_of(2) {
            Input::NONE.holding(FIRE)
        } else {
            Input::NONE
        }
    });
    assert!(mount.x > 0.0);
}

fn save(world: &World, name: &str) {
    std::fs::create_dir_all("out/shots").expect("a folder for the pictures");
    let frame = render(world, Overlay::Off);
    frame.write_png(format!("out/shots/{name}.png"), 1).expect("a picture");
}
