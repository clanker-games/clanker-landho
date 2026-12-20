//! What the crew buys besides anchors, grenades and parachutes, and what
//! lines cost: cable that each tie across uses up, sold by the spool; poles
//! carried, planted in the deck and pulled up, which hold a line high and
//! between two of which a wire strung high is a barricade the plane runs
//! into; and deck fans that blow on what is in front of them.

use engine::prelude::*;
use landho::{
    BUTTON_AT, COMPUTER_AT, Event, FIRE, Item, PLAYER, Phase, Plunger, RING_IDS, RING_SPOTS,
    TIE, Tuning, World,
};

fn fly(world: &mut World, frames: u32, mut pilot: impl FnMut(&mut World) -> Input) -> Vec<(u32, Event)> {
    let mut events = Vec::new();
    for _ in 0..frames {
        let input = pilot(world);
        let mut step = Vec::new();
        world.step(&input, &mut step);
        if let Err(problem) = world.check_invariants() {
            panic!("frame {}: {problem}", world.frame);
        }
        let over = step.iter().any(|event| matches!(event, Event::Caught { .. } | Event::Lost));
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

fn ending(events: &[(u32, Event)]) -> Option<Event> {
    (events.iter()).find_map(|(_, event)| matches!(event, Event::Caught { .. } | Event::Lost).then(|| event.clone()))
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

/// The numbers these tests were tuned with.
fn tuned(run: &[&str]) -> Tuning {
    let mut tuning = Tuning {
        start: "deck".to_string(),
        run: run.iter().map(|name| name.to_string()).collect(),
        start_money: 5000,
        start_cable: 3,
        start_rows: 99,
        cable_price: 500,
        cable_spool: 4,
        pole_price: 400,
        pole_height: 48.0,
        pole_hit: 0.04,
        barricade_hit: 0.08,
        fan_price: 600,
        fan_reach: 360.0,
        fan_cone: 0.35,
        fan_push: 2.0,
        fan_brake: 2.0,
        wire_brake: 5.0,
        wire_soft: 40.0,
        wire_payout: 260.0,
        wire_snag: 14.0,
        ..Tuning::default()
    };
    (tuning.biplane.mass, tuning.biplane.speed, tuning.biplane.value) = (10.0, 200.0, 1000);
    (tuning.trainer.mass, tuning.trainer.speed, tuning.trainer.value) = (28.0, 200.0, 1500);
    tuning
}

/// Puts seat 0 on their feet at `at`, still, facing `heading`.
fn stand_at(world: &mut World, at: Vec3, heading: f32) {
    world.physics.place(PLAYER, vec3(at.x, at.y, 10.0), Turn3::NONE);
    world.physics.set_velocity(PLAYER, Vec3::ZERO);
    world.crew[0].heading = heading;
    fly(world, 2, |_| Input::NONE);
}

fn tap(world: &mut World, presses: &[Input]) -> Vec<(u32, Event)> {
    let mut events = Vec::new();
    for press in presses {
        events.extend(fly(world, 1, |_| *press));
        events.extend(fly(world, 1, |_| Input::NONE));
    }
    events
}

fn aim_at(world: &mut World, target: Vec3) {
    for _ in 0..30 {
        let gap = target - world.eye(0);
        world.crew[0].heading = trig::atan2(gap.y, gap.x);
        world.crew[0].tilt = -trig::atan2(gap.z, gap.ground().length());
    }
}

/// The ring at `x` on side `side`, -1 port and 1 starboard.
fn ring(x: f32, side: f32) -> (u32, Vec3) {
    (RING_IDS.zip(RING_SPOTS))
        .find(|(_, at)| at.x == x && at.y * side > 100.0)
        .unwrap_or_else(|| panic!("no ring at {x} on side {side}"))
}

/// Seat 0 shoots the plunger at `first` and ties its line across to
/// `second`, and gives the events of the shot and the tie.
fn shoot_and_tie(world: &mut World, first: Vec3, second: Vec3) -> Vec<(u32, Event)> {
    aim_at(world, first);
    let mut events = fly(world, 30, |world| {
        if world.crew[0].plunger == Plunger::Held { Input::NONE.holding(FIRE) } else { Input::NONE }
    });
    aim_at(world, second);
    let mut shot = false;
    events.extend(fly(world, 40, |_| {
        let input = if shot { Input::NONE } else { Input::NONE.holding(TIE) };
        shot = true;
        input
    }));
    events
}

/// Seat 0 buys the shop's row `row` once, and stands by until the crate has
/// opened; gives the events.
fn buy_and_wait(world: &mut World, row: usize) -> Vec<(u32, Event)> {
    stand_at(world, COMPUTER_AT + vec3(8.0, -18.0, 0.0), 0.0);
    let mut presses = vec![A];
    presses.extend(std::iter::repeat_n(DOWN, row));
    presses.extend([A, B]);
    let mut events = tap(world, &presses);
    assert!(
        has(&events, |event| *event == Event::Bought { seat: 0, item: Item::ALL[row] }),
        "row {row} was not bought: {events:?}"
    );
    for _ in 0..900 {
        events.extend(fly(world, 1, |_| Input::NONE));
        if has(&events, |event| matches!(event, Event::Delivered { .. })) {
            return events;
        }
    }
    panic!("nothing was delivered")
}

fn row(item: Item) -> usize {
    Item::ALL.iter().position(|it| *it == item).expect("it is sold")
}

/// The run started at the button, seat 0 then put at `at`.
fn start(world: &mut World, at: Vec3) {
    stand_at(world, BUTTON_AT + vec3(-14.0, -10.0, 0.0), 0.0);
    tap(world, &[A]);
    assert_eq!(world.phase, Phase::Prep);
    stand_at(world, at, 0.0);
}

#[test]
fn each_tie_across_uses_a_length_of_cable_and_with_none_left_none_is_tied() {
    let mut world = World::new(1, Tuning { start_cable: 1, ..tuned(&["biplane"]) });
    assert_eq!(world.cable, 1, "a run starts with its start_cable");
    let (port, port_at) = ring(225.0, -1.0);
    let (_, starboard_at) = ring(225.0, 1.0);
    stand_at(&mut world, vec3(185.0, -110.0, 0.0), 0.0);
    let events = shoot_and_tie(&mut world, port_at + vec3(0.0, 0.0, 4.0), starboard_at + vec3(0.0, 0.0, 4.0));
    assert!(has(&events, |event| matches!(event, Event::TiedAcross { .. })), "{events:?}");
    assert_eq!(world.cable, 0);
    // The next tie: the plunger sticks, and the gun clicks empty.
    let (_, other_at) = ring(350.0, 1.0);
    stand_at(&mut world, vec3(310.0, -110.0, 0.0), 0.0);
    let events = shoot_and_tie(&mut world, port_at + vec3(0.0, 0.0, 4.0), other_at + vec3(0.0, 0.0, 4.0));
    assert!(has(&events, |event| *event == Event::Stuck { seat: 0, to: port }), "{events:?}");
    assert!(has(&events, |event| *event == Event::NoCable { seat: 0 }), "{events:?}");
    assert!(!has(&events, |event| matches!(event, Event::ShotAcross { .. } | Event::TiedAcross { .. })));
    assert_eq!(world.ties.len(), 1);
    assert!(matches!(world.crew[0].plunger, Plunger::Stuck { .. }));
    let line = landho::BAR.line(&world.hints(0), Device::Keyboard);
    assert!(line.contains("no cable"), "{line}");
}

#[test]
fn a_spool_bought_is_cable_for_the_crew_and_no_body_on_the_deck() {
    let mut world = World::new(1, tuned(&["biplane"]));
    let events = buy_and_wait(&mut world, row(Item::Cable));
    assert!(has(&events, |event| *event == Event::Delivered { items: 1 }), "{events:?}");
    assert_eq!(world.cable, 3 + 4);
    assert_eq!(world.money, 5000 - 500);
    assert!(world.goods.is_empty(), "{:?}", world.goods);
}

#[test]
fn a_run_that_ends_takes_the_cable_back_to_what_it_starts_with() {
    let mut world = World::new(1, Tuning { start: "round".to_string(), ..tuned(&["biplane"]) });
    world.cable = 11;
    world.lost = 2;
    let events = fly(&mut world, 2000, |_| Input::NONE);
    assert_eq!(ending(&events), Some(Event::Lost));
    fly(&mut world, 300, |_| Input::NONE);
    assert_eq!((world.round, world.lost, world.cable), (1, 0, 3));
}

#[test]
fn a_pole_is_taken_from_the_crate_planted_with_a_and_pulled_up_again() {
    let mut world = World::new(1, tuned(&["biplane"]));
    buy_and_wait(&mut world, row(Item::Pole));
    let pole = world.goods.iter().find(|good| good.item == Item::Pole).expect("it lies on the deck").id;
    let lying = world.physics.body(pole).expect("a body").pos;
    assert!(lying.z < 6.0, "it lies on the deck: {lying:?}");
    // Walked over, near one end of it: it is carried.
    let end = world.physics.body(pole).unwrap().turn.apply(vec3(18.0, 0.0, 0.0));
    let events = fly(&mut world, 10, |world| {
        world.physics.place(PLAYER, vec3(lying.x + end.x, lying.y + end.y + 6.0, 10.0), Turn3::NONE);
        Input::NONE
    });
    assert!(has(&events, |event| *event == Event::PickedUp { seat: 0 }), "{events:?}");
    assert_eq!(world.crew[0].poles, 1);
    assert!(world.goods.is_empty());
    // Planted ahead of them, upright and fixed: a line holds on it.
    stand_at(&mut world, vec3(400.0, -100.0, 0.0), 0.0);
    let line = landho::BAR.line(&world.hints(0), Device::Keyboard);
    assert!(line.contains("plant the pole"), "{line}");
    let events = tap(&mut world, &[A]);
    assert!(has(&events, |event| *event == Event::Planted { seat: 0 }), "{events:?}");
    let (id, foot) = world.poles().next().expect("a pole stands");
    assert!((foot - vec3(411.0, -100.0, 0.0)).length() < 2.0, "{foot:?}");
    assert!(world.is_post(id) && world.holds(Some(id)));
    let body = world.physics.body(id).unwrap();
    assert_eq!(body.kind, physics::prelude::BodyKind3::Fixed);
    assert!((body.pos.z - 24.0).abs() < 0.5);
    assert_eq!(world.crew[0].poles, 0);
    // a beside it pulls it up again.
    let line = landho::BAR.line(&world.hints(0), Device::Keyboard);
    assert!(line.contains("pull up the pole"), "{line}");
    let events = tap(&mut world, &[A]);
    assert!(has(&events, |event| *event == Event::PulledUp { seat: 0 }), "{events:?}");
    assert_eq!((world.crew[0].poles, world.poles().count()), (1, 0));
}

#[test]
fn a_pole_is_not_planted_off_the_deck_by_the_island_or_on_a_ring() {
    let mut world = World::new(1, tuned(&["biplane"]));
    world.crew[0].poles = 1;
    for (at, heading) in [
        (vec3(500.0, -150.0, 0.0), -1.57),
        (vec3(760.0, 92.0, 0.0), 1.57),
        (RING_SPOTS[3] + vec3(-10.0, 0.0, 0.0), 0.0),
        (BUTTON_AT + vec3(-14.0, 0.0, 0.0), 0.0),
    ] {
        stand_at(&mut world, at, heading);
        assert!(world.plant_spot(0).is_none(), "{at:?} {heading}");
    }
}

/// A world flying `plane`, seat 0 holding `poles` poles, which it plants at
/// each of `spots` while the deck waits, and then the lines `ties` tied
/// between two places each.
fn rigged(plane: &str, spots: &[(Vec3, f32)], ties: &[(Vec3, Vec3)]) -> World {
    let mut world = World::new(1, Tuning { start_cable: 8, ..tuned(&[plane]) });
    world.crew[0].poles = spots.len() as u32;
    for (spot, heading) in spots {
        let back = Vec2::from_angle(*heading) * 11.0;
        stand_at(&mut world, vec3(spot.x - back.x, spot.y - back.y, 0.0), *heading);
        let events = tap(&mut world, &[A]);
        assert!(has(&events, |event| *event == Event::Planted { seat: 0 }), "at {spot:?}: {events:?}");
    }
    for (from, to) in ties {
        stand_at(&mut world, vec3(from.x - 60.0, from.y.signum() * 100.0, 0.0), 0.0);
        let events = shoot_and_tie(&mut world, *from, *to);
        assert!(has(&events, |event| matches!(event, Event::TiedAcross { .. })), "{from:?} to {to:?}: {events:?}");
    }
    world
}

#[test]
fn a_line_on_a_pole_is_tied_where_it_hit_up_high_and_never_pops() {
    let world = rigged(
        "biplane",
        &[(vec3(500.0, -120.0, 0.0), 0.0)],
        &[(vec3(500.0, -120.0, 40.0), ring(475.0, 1.0).1 + vec3(0.0, 0.0, 4.0))],
    );
    let tie = world.tie_lines().next().expect("tied");
    assert!(tie.from.z > 30.0, "it is tied high on the pole: {:?}", tie.from);
    assert!(world.is_wire(tie), "pole to ring is a wire");
    assert!(world.holds_at(Some(tie.a), tie.from));
}

/// The deck rigged with a barricade across the runway at `x`: two poles,
/// one either side of the plane's path at `wide` from its middle, and a wire
/// strung between them at `high`. Flown with the run started and seat 0 out
/// of the way.
fn barricade(plane: &str, x: f32, wide: f32, high: f32) -> (World, Vec<(u32, Event)>) {
    let (port, starboard) = (vec3(x, -wide, 0.0), vec3(x, wide, 0.0));
    let mut world = rigged(
        plane,
        &[(port, 1.57), (starboard, -1.57)],
        &[(port + vec3(0.0, 0.0, high), starboard + vec3(0.0, 0.0, high))],
    );
    assert!(world.tie_lines().all(|tie| world.is_wire(tie)));
    start(&mut world, vec3(900.0, -150.0, 0.0));
    let events = fly(&mut world, 2400, |_| Input::NONE);
    (world, events)
}

#[test]
fn a_wire_strung_high_between_two_poles_is_a_barricade_the_plane_runs_into() {
    let (world, events) = barricade("biplane", 500.0, 80.0, 18.0);
    assert!(has(&events, |event| matches!(event, Event::Barricaded { .. })), "{events:?}");
    assert!(!has(&events, |event| matches!(event, Event::Snagged { .. } | Event::PoleSnapped)));
    let Some(Event::Caught { damage, .. }) = ending(&events) else {
        panic!("not caught: {:?}", ending(&events));
    };
    assert!((0.08..0.2).contains(&damage), "a barricade costs, and no more: {damage}");
    assert!(world.plane().is_some_and(|plane| plane.pos.x < 1100.0));
    // The same plane untouched is lost.
    let mut bare = World::new(1, Tuning { start: "round".to_string(), ..tuned(&["biplane"]) });
    stand_at(&mut bare, vec3(900.0, -150.0, 0.0), 0.0);
    assert_eq!(ending(&fly(&mut bare, 2400, |_| Input::NONE)), Some(Event::Lost));
}

#[test]
fn a_wire_between_poles_strung_over_the_plane_is_passed_under() {
    let (_, events) = barricade("biplane", 500.0, 80.0, 44.0);
    assert!(!has(&events, |event| matches!(event, Event::Barricaded { .. } | Event::Snagged { .. })));
    assert_eq!(ending(&events), Some(Event::Lost));
}

#[test]
fn a_pole_in_the_planes_path_snaps_and_costs_it() {
    let mut world = rigged("biplane", &[(vec3(500.0, 0.0, 0.0), 0.0)], &[]);
    start(&mut world, vec3(900.0, -150.0, 0.0));
    let mut damage = 0.0;
    let events = fly(&mut world, 2400, |world| {
        damage = world.damage;
        Input::NONE
    });
    assert!(has(&events, |event| *event == Event::PoleSnapped), "{events:?}");
    assert_eq!(world.poles().count(), 0);
    assert!(damage >= 0.04, "{damage}");
}

/// A world flying `plane` with `count` fans bought, set down at the bow
/// across the runway, blowing toward the stern.
fn fanned(plane: &str, count: usize) -> World {
    let mut world = World::new(1, tuned(&[plane]));
    for _ in 0..count {
        buy_and_wait(&mut world, row(Item::Fan));
    }
    let fans: Vec<u32> = world.fans().map(|(id, _, _)| id).collect();
    assert_eq!(fans.len(), count);
    for (index, id) in fans.iter().enumerate() {
        let y = (index as f32 - (count as f32 - 1.0) / 2.0) * 40.0;
        world.physics.place(*id, vec3(1150.0, y, 15.5), Turn3::about_z(std::f32::consts::PI));
        world.physics.set_velocity(*id, Vec3::ZERO);
    }
    world
}

#[test]
fn a_fan_turned_by_a_blows_the_way_the_player_faces() {
    let mut world = World::new(1, tuned(&["biplane"]));
    let events = buy_and_wait(&mut world, row(Item::Fan));
    assert!(has(&events, |event| *event == Event::Delivered { items: 1 }));
    let (id, at, toward) = world.fans().next().expect("a fan");
    assert!(toward.x < -0.99, "it comes facing the stern: {toward:?}");
    stand_at(&mut world, at + vec3(-18.0, 0.0, 0.0), 1.2);
    let line = landho::BAR.line(&world.hints(0), Device::Keyboard);
    assert!(line.contains("turn the fan"), "{line}");
    let events = tap(&mut world, &[A]);
    assert!(has(&events, |event| *event == Event::FanTurned { seat: 0 }));
    let (_, _, toward) = world.fans().find(|(fan, _, _)| *fan == id).unwrap();
    assert!((toward.angle() - 1.2).abs() < 0.05, "{toward:?}");
}

#[test]
fn a_fan_pushes_a_player_in_front_of_it_and_not_one_beside_it() {
    let mut world = fanned("biplane", 1);
    stand_at(&mut world, vec3(1050.0, 0.0, 0.0), 0.0);
    fly(&mut world, 60, |_| Input::NONE);
    let pushed = world.player(0).pos;
    assert!(pushed.x < 1040.0, "blown toward the stern: {pushed:?}");
    stand_at(&mut world, vec3(1050.0, 90.0, 0.0), 0.0);
    fly(&mut world, 60, |_| Input::NONE);
    assert!((world.player(0).pos.x - 1050.0).abs() < 2.0, "{:?}", world.player(0).pos);
}

#[test]
fn fans_at_the_bow_blowing_astern_slow_the_plane() {
    let rolled = |fans: usize| {
        let mut world = fanned("biplane", fans);
        start(&mut world, vec3(700.0, -150.0, 0.0));
        let mut far: f32 = 0.0;
        let events = fly(&mut world, 2400, |world| {
            if let Some(plane) = world.plane() {
                far = far.max(plane.pos.x);
            }
            Input::NONE
        });
        (ending(&events), far)
    };
    let (none, _) = rolled(0);
    let (two, far) = rolled(2);
    assert_eq!(none, Some(Event::Lost));
    assert!(matches!(two, Some(Event::Caught { .. })), "{two:?}, rolled to {far}");
}

/// Pictures of the new things, for a person to look at:
/// `cargo test --release --test gear -- --ignored --nocapture pictures`
/// writes them in `out/shots`.
#[test]
#[ignore]
fn pictures() {
    std::fs::create_dir_all("out/shots").expect("a folder for the pictures");
    let shoot = |world: &World, name: &str| {
        let frame = render(world, Overlay::Off);
        frame.write_png(format!("out/shots/{name}.png"), 2).expect("a picture");
    };
    // Two poles with a barricade strung between them across the runway,
    // and two fans at the bow blowing astern, seen from the stern.
    let mut world = fanned("biplane", 2);
    world.crew[0].poles = 2;
    world.cable = 8;
    for (spot, heading) in [(vec3(500.0, -80.0, 0.0), 1.57), (vec3(500.0, 80.0, 0.0), -1.57)] {
        let back = Vec2::from_angle(heading) * 11.0;
        stand_at(&mut world, vec3(spot.x - back.x, spot.y - back.y, 0.0), heading);
        tap(&mut world, &[A]);
    }
    stand_at(&mut world, vec3(440.0, -100.0, 0.0), 0.0);
    shoot_and_tie(&mut world, vec3(500.0, -80.0, 20.0), vec3(500.0, 80.0, 20.0));
    stand_at(&mut world, vec3(330.0, -30.0, 0.0), 0.0);
    aim_at(&mut world, vec3(520.0, 0.0, 20.0));
    fly(&mut world, 3, |_| Input::NONE);
    shoot(&world, "barricade_and_fans");
    // The plane run into it.
    start(&mut world, vec3(380.0, -130.0, 0.0));
    let mut shot = false;
    fly(&mut world, 2400, |world| {
        if !shot && world.wires.first().is_some_and(|wire| wire.paid() > 60.0) {
            aim_at(world, world.plane().unwrap().pos);
            shoot(world, "barricade_holding");
            shot = true;
        }
        Input::NONE
    });
    // A pile of boxes in the plane's path.
    let mut world = World::new(1, Tuning { start_money: 100_000, start_rows: 2, ..tuned(&["biplane"]) });
    for _ in 0..3 {
        buy_and_wait(&mut world, row(Item::Boxes));
    }
    let boxes: Vec<u32> = (world.goods.iter()).filter(|good| good.item == Item::Boxes).map(|good| good.id).collect();
    for (index, id) in boxes.iter().enumerate() {
        let (layer, place) = (index / 6, index % 6);
        let at = vec3(470.0 + (place / 3) as f32 * 13.0, (place % 3) as f32 * 13.0 - 13.0, 6.2 + layer as f32 * 12.5);
        world.physics.place(*id, at, Turn3::NONE);
        world.physics.set_velocity(*id, Vec3::ZERO);
    }
    stand_at(&mut world, vec3(380.0, -40.0, 0.0), 0.0);
    aim_at(&mut world, vec3(480.0, 0.0, 10.0));
    fly(&mut world, 20, |_| Input::NONE);
    shoot(&world, "boxes_and_rings");
    // The shop's list.
    let mut world = World::new(1, tuned(&["biplane"]));
    stand_at(&mut world, COMPUTER_AT + vec3(8.0, -18.0, 0.0), 0.0);
    tap(&mut world, &[A, DOWN, DOWN, DOWN, DOWN]);
    shoot(&world, "shop_list");
}

#[test]
fn a_run_starts_with_no_rings_and_the_shop_puts_in_a_row_at_a_time_for_the_run() {
    let mut world = World::new(1, Tuning { start_rows: 0, ..tuned(&["biplane"]) });
    assert!(world.rings().is_empty());
    assert!(RING_IDS.clone().all(|id| world.physics.body(id).is_none()));
    // A row is a pair across the deck at the stern's end, in at once.
    stand_at(&mut world, COMPUTER_AT + vec3(8.0, -18.0, 0.0), 0.0);
    let mut presses = vec![A];
    presses.extend(std::iter::repeat_n(DOWN, row(Item::RingRow)));
    presses.push(A);
    let events = tap(&mut world, &presses);
    assert!(has(&events, |event| *event == Event::Bought { seat: 0, item: Item::RingRow }));
    assert_eq!((world.rows, world.money, world.on_its_way()), (1, 4500, 0));
    let rings = world.rings();
    assert_eq!(rings.len(), 2);
    assert!(rings.iter().all(|(id, at, _)| at.x == 100.0 && world.physics.body(*id).is_some()));
    assert!(rings[0].1.y * rings[1].1.y < 0.0, "one each side");
    tap(&mut world, &[A, B]);
    assert_eq!(world.rings()[2].1.x, 225.0);
    // Every row in, and the shop sells no more.
    world.money = 100_000;
    let every = world.ship.ring_rows().len();
    stand_at(&mut world, COMPUTER_AT + vec3(8.0, -18.0, 0.0), 0.0);
    let mut presses = vec![A];
    presses.extend(std::iter::repeat_n(DOWN, row(Item::RingRow)));
    presses.extend(std::iter::repeat_n(A, every + 2));
    presses.push(B);
    tap(&mut world, &presses);
    assert_eq!(world.rows as usize, every);
    assert_eq!(world.rings().len(), RING_SPOTS.len());
    assert_eq!(world.refusal(Item::RingRow), Some("EVERY ROW OF RINGS IS IN."));
    // They stay for the round after, and go with the run.
    let mut world = World::new(1, Tuning { start: "round".to_string(), start_rows: 2, ..tuned(&["biplane"]) });
    assert_eq!(world.rings().len(), 4);
    world.lost = 2;
    fly(&mut world, 2000, |_| Input::NONE);
    fly(&mut world, 300, |_| Input::NONE);
    assert_eq!((world.round, world.rows, world.rings().len()), (1, 2, 4));
}

#[test]
fn boxes_come_five_to_a_stack_to_at_most_thirty_and_the_plane_bounces_them() {
    let mut world = World::new(1, Tuning { start_money: 100_000, ..tuned(&["biplane"]) });
    let events = buy_and_wait(&mut world, row(Item::Boxes));
    assert!(has(&events, |event| *event == Event::Delivered { items: 5 }), "{events:?}");
    let boxes: Vec<u32> = (world.goods.iter()).filter(|good| good.item == Item::Boxes).map(|good| good.id).collect();
    assert_eq!(boxes.len(), 5);
    for id in &boxes {
        let body = world.physics.body(*id).expect("a body");
        assert!(body.pos.z < 30.0 && (body.pos - world.ship.pad_at()).ground().length() < 60.0, "{body:?}");
    }
    assert_eq!(world.name(boxes[0]), "BOX");
    // Up to thirty, then the shop says so.
    stand_at(&mut world, COMPUTER_AT + vec3(8.0, -18.0, 0.0), 0.0);
    let mut presses = vec![A];
    presses.extend(std::iter::repeat_n(DOWN, row(Item::Boxes)));
    presses.extend(std::iter::repeat_n(A, 7));
    tap(&mut world, &presses);
    assert_eq!(world.boxes(), 30);
    assert_eq!(world.shop_status(0).as_deref(), Some("NO ROOM FOR MORE BOXES."));
    // A pile in the plane's path is knocked about by it.
    for (index, id) in boxes.iter().enumerate() {
        let at = vec3(420.0, (index as f32 - 2.0) * 13.0, 6.5);
        world.physics.place(*id, at, Turn3::NONE);
        world.physics.set_velocity(*id, Vec3::ZERO);
    }
    tap(&mut world, &[B]);
    start(&mut world, vec3(900.0, -150.0, 0.0));
    let events = fly(&mut world, 2400, |_| Input::NONE);
    assert!(ending(&events).is_some());
    let moved = (boxes.iter())
        .filter(|id| world.physics.body(**id).is_none_or(|body| body.pos.x > 440.0 || body.pos.y.abs() > 40.0))
        .count();
    assert!(moved >= 3, "the plane hit {moved} of the pile");
}
