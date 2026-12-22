//! The detonator: bought once and the crew's for the run, a thrown grenade
//! then has no fuse and waits on a channel of its thrower's, each click sets
//! off the next channel in order, `a` beside a grenade sets its channel, each
//! player's click calls only their own, and a round begins again at channel
//! 1.

use engine::prelude::*;
use landho::{
    BAR, BUTTON_AT, COMPUTER_AT, DETONATE, Event, Item, LIVES, Phase, SEATS, SPOTS,
    THROW, Tuning, World, player_id,
};

/// A world stepped by `pilot`, who gives each seat's input, for `frames`
/// steps, every step checked.
fn fly_crew(
    world: &mut World,
    frames: u32,
    mut pilot: impl FnMut(&mut World) -> [Input; SEATS],
) -> Vec<(u32, Event)> {
    let mut events = Vec::new();
    for _ in 0..frames {
        let inputs = pilot(world);
        let mut step = Vec::new();
        world.step_players(&inputs, &mut step);
        if let Err(problem) = world.check_invariants() {
            panic!("frame {}: {problem}", world.frame);
        }
        events.extend(step.into_iter().map(|event| (world.frame, event)));
    }
    events
}

/// Seat 0 alone on the deck, holding `input`.
fn solo(input: Input) -> [Input; SEATS] {
    std::array::from_fn(|seat| if seat == 0 { input } else { Input::AWAY })
}

fn fly(world: &mut World, frames: u32, mut pilot: impl FnMut(&mut World) -> Input) -> Vec<(u32, Event)> {
    fly_crew(world, frames, |world| solo(pilot(world)))
}

fn has(events: &[(u32, Event)], wanted: impl Fn(&Event) -> bool) -> bool {
    events.iter().any(|(_, event)| wanted(event))
}

fn count(events: &[(u32, Event)], wanted: impl Fn(&Event) -> bool) -> usize {
    events.iter().filter(|(_, event)| wanted(event)).count()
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

/// The numbers these tests were tuned with: a pulse that reaches no farther
/// than between two grenades thrown apart, so one going off leaves the next
/// where it lies.
fn tuned() -> Tuning {
    Tuning {
        start: "deck".to_string(),
        run: vec!["biplane".to_string()],
        big_run: Vec::new(),
        start_money: 5000,
        detonator_price: 600,
        channel_reach: 22.0,
        pickup_reach: 14.0,
        grenade_speed: 220.0,
        grenade_fuse: 150,
        pulse_reach: 30.0,
        ..Tuning::default()
    }
}

/// Puts seat `seat` on their feet at `at`, still, facing `heading`.
fn stand(world: &mut World, seat: usize, at: Vec3, heading: f32) {
    world.physics.place(player_id(seat), vec3(at.x, at.y, 10.0), Turn3::NONE);
    world.physics.set_velocity(player_id(seat), Vec3::ZERO);
    world.crew[seat].heading = heading;
    world.crew[seat].tilt = 0.0;
}

fn tap(world: &mut World, presses: &[Input]) -> Vec<(u32, Event)> {
    let mut events = Vec::new();
    for press in presses {
        events.extend(fly(world, 1, |_| *press));
        events.extend(fly(world, 1, |_| Input::NONE));
    }
    events
}

fn click() -> Input {
    Input::NONE.holding(DETONATE)
}

/// Seat 0, with the detonator and `grenades` in their pocket, throws each a
/// different way from the middle of the deck, and waits until they lie.
fn thrown(grenades: u32) -> World {
    let mut world = World::new(1, tuned());
    world.detonator = true;
    world.crew[0].grenades = grenades;
    for index in 0..grenades {
        stand(&mut world, 0, vec3(400.0, 0.0, 0.0), -0.6 + 0.4 * index as f32);
        fly(&mut world, 2, |_| Input::NONE);
        tap(&mut world, &[Input::NONE.holding(THROW)]);
    }
    fly(&mut world, 150, |_| Input::NONE);
    assert_eq!(world.goods.len(), grenades as usize, "{:?}", world.goods);
    world
}

/// Where the grenade on seat 0's channel `channel` lies.
fn lies(world: &World, channel: u32) -> Vec3 {
    let id = world.armed(0, channel).next().expect("one waits on the channel");
    world.physics.body(id).expect("its body").pos
}

fn row(item: Item) -> usize {
    Item::ALL.iter().position(|it| *it == item).expect("it is sold")
}

#[test]
fn the_detonator_is_bought_once_and_is_the_crews_at_once() {
    let mut world = World::new(1, tuned());
    assert!(!world.detonator);
    stand(&mut world, 0, COMPUTER_AT + vec3(8.0, -18.0, 0.0), 0.0);
    fly(&mut world, 2, |_| Input::NONE);
    let mut presses = vec![A];
    presses.extend(std::iter::repeat_n(DOWN, row(Item::Detonator)));
    presses.push(A);
    let events = tap(&mut world, &presses);
    assert!(has(&events, |event| *event == Event::Bought { seat: 0, item: Item::Detonator }), "{events:?}");
    assert!(world.detonator);
    assert_eq!(world.money, 5000 - 600);
    // No helicopter brings it, and the shop sells no second one.
    assert!(world.orders.is_empty() && world.supply.is_none());
    assert_eq!(world.refusal(Item::Detonator), Some("THE CREW HAS ITS DETONATOR."));
    let events = tap(&mut world, &[A, B]);
    assert!(!has(&events, |event| matches!(event, Event::Bought { .. })), "{events:?}");
    assert_eq!(world.money, 5000 - 600);
}

#[test]
fn the_detonator_is_on_f_and_a_pads_y() {
    let action = World::ACTIONS[DETONATE.index()];
    assert_eq!(action.keys, [Some(Bind::F), None]);
    assert_eq!(action.pad, Some(Bind::PadNorth));
}

#[test]
fn without_it_a_click_does_nothing_and_a_grenade_burns_its_fuse() {
    let mut world = World::new(1, tuned());
    world.crew[0].grenades = 1;
    stand(&mut world, 0, vec3(500.0, 0.0, 0.0), 0.0);
    fly(&mut world, 2, |_| Input::NONE);
    tap(&mut world, &[Input::NONE.holding(THROW)]);
    assert_eq!((world.goods[0].channel, world.goods[0].fuse > 0), (0, true));
    let events = tap(&mut world, &[click()]);
    assert!(events.is_empty(), "{events:?}");
    let events = fly(&mut world, 160, |_| Input::NONE);
    assert!(has(&events, |event| matches!(event, Event::Pulse { .. })), "{events:?}");
}

#[test]
fn with_it_a_thrown_grenade_has_no_fuse_and_waits_on_the_next_channel() {
    let mut world = thrown(3);
    let waiting: Vec<(u32, u32, u32)> =
        world.goods.iter().map(|good| (good.channel, good.seat, good.fuse)).collect();
    assert_eq!(waiting, [(1, 0, 0), (2, 0, 0), (3, 0, 0)]);
    // Its fuse's time and more goes by, and none goes off.
    let events = fly(&mut world, 200, |_| Input::NONE);
    assert!(!has(&events, |event| matches!(event, Event::Pulse { .. })), "{events:?}");
    let id = world.armed(0, 2).next().unwrap();
    assert_eq!(world.name(id), "GRENADE CH2");
    // One that waits on a channel is not taken by walking over it.
    let at = lies(&world, 2);
    stand(&mut world, 0, at + vec3(-5.0, 0.0, 0.0), 0.0);
    fly(&mut world, 5, |_| Input::NONE);
    assert_eq!((world.crew[0].grenades, world.goods.len()), (0, 3));
    // As many lights on each as its channel.
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert_eq!(list.tagged("channel").count(), 1 + 2 + 3);
}

#[test]
fn each_click_sets_off_the_next_channel_in_order() {
    let mut world = thrown(3);
    let line = BAR.line(&world.hints(0), Device::Keyboard);
    assert!(line.contains("F detonate"), "{line}");
    assert_eq!(world.next_channel(0), Some(1));
    for channel in 1..=3 {
        let at = lies(&world, channel);
        // Held, the click is one click.
        let events = fly(&mut world, 8, |_| click());
        fly(&mut world, 2, |_| Input::NONE);
        assert_eq!(count(&events, |event| matches!(event, Event::Detonated { .. })), 1, "{events:?}");
        assert!(has(&events, |event| *event == Event::Detonated { seat: 0, channel }), "{events:?}");
        assert_eq!(count(&events, |event| matches!(event, Event::Pulse { .. })), 1, "{events:?}");
        assert_eq!(world.goods.len(), (3 - channel) as usize);
        assert!(world.blasts.iter().any(|blast| (blast.at - at).length() < 1.0), "{:?}", world.blasts);
    }
    // Nothing waits: a click is nothing, and the hint is gone.
    assert_eq!(world.next_channel(0), None);
    let events = tap(&mut world, &[click()]);
    assert!(events.is_empty(), "{events:?}");
    let line = BAR.line(&world.hints(0), Device::Keyboard);
    assert!(!line.contains("detonate"), "{line}");
}

#[test]
fn a_channel_holds_as_many_as_are_set_on_it_and_they_go_off_together() {
    let mut world = thrown(4);
    let channels: Vec<u32> = world.goods.iter().map(|good| good.channel).collect();
    assert_eq!(channels, [1, 2, 3, 1], "the fourth is on the channel with the fewest");
    let events = tap(&mut world, &[click()]);
    assert!(has(&events, |event| *event == Event::Detonated { seat: 0, channel: 1 }), "{events:?}");
    assert_eq!(count(&events, |event| matches!(event, Event::Pulse { .. })), 2, "{events:?}");
    let channels: Vec<u32> = world.goods.iter().map(|good| good.channel).collect();
    assert_eq!(channels, [2, 3]);
}

#[test]
fn a_beside_a_grenade_sets_its_channel_up_and_past_the_last_to_none() {
    let mut world = thrown(1);
    let at = lies(&world, 1);
    stand(&mut world, 0, at + vec3(-18.0, 0.0, 0.0), 0.0);
    fly(&mut world, 2, |_| Input::NONE);
    let line = BAR.line(&world.hints(0), Device::Keyboard);
    assert!(line.contains("set its channel"), "{line}");
    for channel in [2, 3, 0, 1] {
        let events = tap(&mut world, &[A]);
        assert!(has(&events, |event| *event == Event::Channel { seat: 0, channel }), "{events:?}");
        assert_eq!(world.goods[0].channel, channel);
    }
    // Off its channels it is a grenade lying on the deck, taken by walking
    // over it.
    tap(&mut world, &[A, A, A]);
    assert_eq!((world.goods[0].channel, world.goods[0].seat), (0, 0));
    assert_eq!(world.next_channel(0), None);
    stand(&mut world, 0, at + vec3(-5.0, 0.0, 0.0), 0.0);
    fly(&mut world, 3, |_| Input::NONE);
    assert_eq!((world.crew[0].grenades, world.goods.len()), (1, 0));
}

#[test]
fn a_round_begins_again_at_channel_1() {
    let mut world = thrown(3);
    let events = tap(&mut world, &[click()]);
    assert!(has(&events, |event| *event == Event::Detonated { seat: 0, channel: 1 }), "{events:?}");
    assert_eq!(world.crew[0].called, 1);
    // The next plane is called at the button: the next click is channel 1's
    // again, where a new grenade waits, and not channel 2's.
    world.crew[0].grenades = 1;
    stand(&mut world, 0, BUTTON_AT + vec3(-14.0, -10.0, 0.0), 0.0);
    fly(&mut world, 2, |_| Input::NONE);
    tap(&mut world, &[A]);
    assert_eq!((world.phase, world.crew[0].called), (Phase::Prep, 0));
    stand(&mut world, 0, vec3(600.0, 60.0, 0.0), 0.3);
    fly(&mut world, 2, |_| Input::NONE);
    tap(&mut world, &[Input::NONE.holding(THROW)]);
    fly(&mut world, 60, |_| Input::NONE);
    let channels: Vec<u32> = world.goods.iter().map(|good| good.channel).collect();
    assert_eq!(channels, [2, 3, 1]);
    for channel in [1, 2, 3] {
        let events = tap(&mut world, &[click()]);
        assert!(has(&events, |event| *event == Event::Detonated { seat: 0, channel }), "{events:?}");
    }
}

#[test]
fn a_click_from_a_player_knocked_flat_still_calls() {
    // A pulse that reaches the thrower: the first grenade is dropped at
    // their own feet, the second thrown well clear.
    let tuning = Tuning {
        pulse_reach: 100.0,
        ..tuned()
    };
    let mut world = World::new(1, tuning);
    world.detonator = true;
    world.crew[0].grenades = 2;
    stand(&mut world, 0, vec3(500.0, 0.0, 0.0), 0.0);
    world.crew[0].tilt = 1.0;
    fly(&mut world, 2, |_| Input::NONE);
    tap(&mut world, &[Input::NONE.holding(THROW)]);
    world.crew[0].tilt = -0.3;
    tap(&mut world, &[Input::NONE.holding(THROW)]);
    fly(&mut world, 150, |_| Input::NONE);
    let events = tap(&mut world, &[click()]);
    assert!(has(&events, |event| *event == Event::Blasted { seat: 0 }), "{events:?}");
    assert!(world.crew[0].limp > 0);
    let events = tap(&mut world, &[click()]);
    assert!(has(&events, |event| *event == Event::Detonated { seat: 0, channel: 2 }), "{events:?}");
    assert!(world.goods.is_empty());
}

#[test]
fn each_players_click_calls_only_their_own_and_one_who_leaves_leaves_theirs_lying() {
    let mut world = World::new(1, tuned());
    world.detonator = true;
    let two = |first: Input, second: Input| -> [Input; SEATS] {
        std::array::from_fn(|seat| match seat {
            0 => first,
            1 => second,
            _ => Input::AWAY,
        })
    };
    fly_crew(&mut world, 3, |_| two(Input::NONE, Input::NONE));
    assert!(world.crew[1].here, "the second seat came on the deck");
    world.crew[0].grenades = 1;
    world.crew[1].grenades = 1;
    stand(&mut world, 0, vec3(400.0, -40.0, 0.0), -0.2);
    stand(&mut world, 1, vec3(400.0, 40.0, 0.0), 0.2);
    fly_crew(&mut world, 2, |_| two(Input::NONE, Input::NONE));
    let throw = Input::NONE.holding(THROW);
    fly_crew(&mut world, 1, |_| two(throw, throw));
    fly_crew(&mut world, 150, |_| two(Input::NONE, Input::NONE));
    let waiting: Vec<(u32, u32)> = world.goods.iter().map(|good| (good.seat, good.channel)).collect();
    assert_eq!(waiting, [(0, 1), (1, 1)], "each on their own channel 1");
    // The second player's click sets off theirs alone.
    let events = fly_crew(&mut world, 1, |_| two(Input::NONE, click()));
    assert!(has(&events, |event| *event == Event::Detonated { seat: 1, channel: 1 }), "{events:?}");
    assert_eq!(count(&events, |event| matches!(event, Event::Pulse { .. })), 1);
    fly_crew(&mut world, 1, |_| two(Input::NONE, Input::NONE));
    assert_eq!(world.goods.len(), 1);
    assert_eq!(world.next_channel(1), None);
    // They set the first player's to their own channel 1 with a beside it,
    // and then leave: it waits on none, and lies to be taken.
    let at = lies(&world, 1);
    stand(&mut world, 1, at + vec3(0.0, 18.0, 0.0), 0.0);
    fly_crew(&mut world, 2, |_| two(Input::NONE, Input::NONE));
    let events = fly_crew(&mut world, 1, |_| two(Input::NONE, A));
    assert!(has(&events, |event| *event == Event::Channel { seat: 1, channel: 1 }), "{events:?}");
    assert_eq!((world.goods[0].seat, world.goods[0].channel), (1, 1));
    assert_eq!((world.next_channel(0), world.next_channel(1)), (None, Some(1)));
    let events = fly_crew(&mut world, 2, |_| two(Input::NONE, Input::AWAY));
    assert!(has(&events, |event| *event == Event::Left { seat: 1 }), "{events:?}");
    assert_eq!((world.goods[0].seat, world.goods[0].channel), (0, 0));
}

#[test]
fn a_run_that_ends_takes_the_detonator_with_it() {
    let mut world = thrown(2);
    stand(&mut world, 0, BUTTON_AT + vec3(-14.0, -10.0, 0.0), 0.0);
    fly(&mut world, 2, |_| Input::NONE);
    tap(&mut world, &[A]);
    stand(&mut world, 0, SPOTS[0] + vec3(0.0, -60.0, 0.0), 0.0);
    world.lost = LIVES - 1;
    let events = fly(&mut world, 1500, |_| Input::NONE);
    assert!(has(&events, |event| matches!(event, Event::RunOver { .. })), "{events:?}");
    assert!(!world.detonator && world.goods.is_empty());
    assert_eq!(world.refusal(Item::Detonator), None);
}

/// A round of the biplane in its catch, the crew with the detonator.
fn rolling() -> World {
    let mut world = World::new(
        1,
        Tuning { run: vec!["interceptor".to_string()], ..Tuning::at_once() },
    );
    world.detonator = true;
    while world.phase != Phase::Catch {
        fly(&mut world, 1, |_| Input::NONE);
    }
    world
}

#[test]
fn a_parachute_thrown_with_the_detonator_opens_at_the_click_and_not_by_its_speed() {
    let mut world = rolling();
    // A pack in flight that meets the plane's back.
    world.crew[0].chutes = 1;
    let chute = Input::NONE.holding(landho::CHUTE);
    let (at, vel) = world.plane().map(|plane| (plane.pos, plane.vel)).expect("it rolls");
    let from = at + vec3(0.0, 0.0, world.flying().0.size.z / 2.0 + 14.0);
    let events = fly(&mut world, 1, |_| chute);
    assert!(has(&events, |event| *event == Event::ChuteThrown { seat: 0 }), "{events:?}");
    let pack = world.goods[0];
    assert_eq!((pack.channel, pack.seat), (1, 0));
    assert_eq!(world.next_channel(0), None, "in flight it waits on nothing");
    world.physics.place(pack.id, from, Turn3::NONE);
    world.physics.set_velocity(pack.id, vel + vec3(0.0, 0.0, -80.0));
    let events = fly(&mut world, 60, |_| Input::NONE);
    assert!(has(&events, |event| matches!(event, Event::ChuteStuck { .. })), "{events:?}");
    assert!(!has(&events, |event| matches!(event, Event::ChuteOpened { .. })), "it waits");
    assert!(world.plane().expect("it rolls").vel.x > world.tuning.chute_open);
    assert_eq!((world.chutes[0].open, world.chutes[0].channel), (false, 1));
    let speed = world.plane().expect("it rolls").vel.x;
    let events = fly(&mut world, 30, |world| {
        if world.chutes[0].open { Input::NONE } else { Input::NONE.holding(DETONATE) }
    });
    assert!(has(&events, |event| *event == Event::Detonated { seat: 0, channel: 1 }));
    assert!(has(&events, |event| matches!(event, Event::ChuteOpened { .. })), "{events:?}");
    assert!(world.plane().expect("it rolls").vel.x < speed - 30.0, "it brakes the plane");
    assert_eq!(world.next_channel(0), None);
}

#[test]
fn a_parachute_that_met_nothing_lies_on_no_channel_to_be_taken() {
    let mut world = rolling();
    world.crew[0].chutes = 1;
    fly(&mut world, 1, |_| Input::NONE.holding(landho::CHUTE));
    let flight = world.tuning.chute_flight;
    fly(&mut world, flight + 2, |_| Input::NONE);
    assert!(world.goods.iter().all(|good| good.channel == 0));
}

#[test]
fn a_fan_on_a_channel_is_still_until_its_click_and_waits_again_next_round() {
    let mut world = World::new(1, Tuning { start: "deck".to_string(), ..Tuning::default() });
    world.detonator = true;
    fly(&mut world, 5, |_| Input::NONE);
    // A fan as one bought and flown in stands, blowing on a box before it.
    let stand = world.player(0).pos;
    let fan = world.set_down(Item::Fan, vec3(stand.x - 20.0, stand.y, 0.0)).expect("there is room");
    let pack = world.set_down(Item::Boxes, vec3(stand.x - 80.0, stand.y, 0.0)).expect("there is room");
    fly(&mut world, 5, |_| Input::NONE);
    let blown = |world: &mut World, frames: u32| {
        let body = |world: &World| world.physics.body(pack).expect("it stands").pos;
        world.physics.place(pack, vec3(stand.x - 80.0, stand.y, 6.1), Turn3::NONE);
        world.physics.set_velocity(pack, Vec3::ZERO);
        let from = body(world);
        fly(world, frames, |_| Input::NONE);
        (body(world) - from).ground().length()
    };
    assert_eq!(world.fan_near(0), Some(fan));
    assert!(blown(&mut world, 30) > 5.0, "on no channel it blows");
    let events = fly(&mut world, 1, |_| B);
    assert!(has(&events, |event| *event == Event::Channel { seat: 0, channel: 1 }), "{events:?}");
    assert_eq!(world.name(fan), "FAN CH1");
    assert!(blown(&mut world, 30) < 1.0, "on a channel it is still");
    assert_eq!(world.next_channel(0), Some(1));
    let events = fly(&mut world, 1, |_| Input::NONE.holding(DETONATE));
    assert!(has(&events, |event| *event == Event::Detonated { seat: 0, channel: 1 }));
    assert!(blown(&mut world, 30) > 5.0, "the click starts it");
    assert_eq!(world.next_channel(0), None, "it has had its click");
    // Past the last channel it blows on its own again.
    for _ in 0..3 {
        fly(&mut world, 1, |_| B);
        fly(&mut world, 1, |_| Input::NONE);
    }
    assert_eq!(world.name(fan), "FAN");
    assert!(blown(&mut world, 30) > 5.0);
}
