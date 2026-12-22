//! The shop and what it sells: the deck waits at the button before each
//! round, the computer by the button opens a list while it waits, the list's
//! rows are chosen and bought with the run's money, a list longer than the
//! screen scrolls with the chosen row, the supply helicopter
//! sets a crate of what was bought down on the yellow square, an anchor tied
//! across to the plane is dragged and stops it, and a grenade is taken,
//! thrown and goes off.

use engine::prelude::*;
use landho::shop::{SHOP_ROWS, window};
use landho::{
    BAR, BUTTON_AT, COMPUTER, COMPUTER_AT, CRATE, DECK_WIDTH, Event, FIRE, GOODS, Haul, Item,
    LIVES, PAD_AT, PLANE, PLAYER, Phase, Plunger, SEATS, SUPPLY, THROW, TIE, Tuning, World,
};

/// Steps `world` for `frames` steps with the input `pilot` gives, every step
/// checked, and gives each event with its frame.
fn fly(
    world: &mut World,
    frames: u32,
    mut pilot: impl FnMut(&mut World) -> Input,
) -> Vec<(u32, Event)> {
    let mut events = Vec::new();
    for _ in 0..frames {
        let input = pilot(world);
        let mut step = Vec::new();
        world.step(&input, &mut step);
        if let Err(problem) = world.check_invariants() {
            panic!("frame {}: {problem}", world.frame);
        }
        events.extend(step.into_iter().map(|event| (world.frame, event)));
    }
    events
}

fn has(events: &[(u32, Event)], wanted: impl Fn(&Event) -> bool) -> bool {
    events.iter().any(|(_, event)| wanted(event))
}

/// A world that waits at the button, its run with `money` to spend.
fn rich(money: u32) -> World {
    let tuning = Tuning {
        start_money: money,
        ..Tuning::default()
    };
    World::new(1, tuning)
}

const A: Input = Input {
    a: true,
    ..Input::NONE
};
const B: Input = Input {
    b: true,
    ..Input::NONE
};
const UP: Input = Input {
    up: true,
    ..Input::NONE
};
const DOWN: Input = Input {
    down: true,
    ..Input::NONE
};

/// Puts seat 0 on their feet at `at` on the deck, still.
fn stand_at(world: &mut World, at: Vec3) {
    world.physics.place(PLAYER, vec3(at.x, at.y, 10.0), Turn3::NONE);
    world.physics.set_velocity(PLAYER, Vec3::ZERO);
    fly(world, 2, |_| Input::NONE);
}

/// Seat 0 stood at the computer, clear of the button's reach.
fn at_the_computer(world: &mut World) {
    stand_at(world, COMPUTER_AT + vec3(8.0, -18.0, 0.0));
    assert!(world.can_shop(0) && !world.can_press(0));
}

/// Each of `presses` held for one step, a step with nothing held between.
fn tap(world: &mut World, presses: &[Input]) -> Vec<(u32, Event)> {
    let mut events = Vec::new();
    for press in presses {
        events.extend(fly(world, 1, |_| *press));
        events.extend(fly(world, 1, |_| Input::NONE));
    }
    events
}

/// Steps with nothing held until the crate has opened, and gives the events.
fn until_delivered(world: &mut World) -> Vec<(u32, Event)> {
    let mut events = Vec::new();
    for _ in 0..900 {
        events.extend(fly(world, 1, |_| Input::NONE));
        if has(&events, |event| matches!(event, Event::Delivered { .. })) {
            return events;
        }
    }
    panic!("nothing was delivered: {events:?} {:?}", world.supply);
}

/// Turns seat 0's view onto `target`, from where its camera stands.
fn aim_at(world: &mut World, target: Vec3) {
    for _ in 0..30 {
        let gap = target - world.eye(0);
        world.crew[0].heading = trig::atan2(gap.y, gap.x);
        world.crew[0].tilt = -trig::atan2(gap.z, gap.ground().length());
    }
}

/// The place of the first thing on the deck that is an `item`.
fn good(world: &World, item: Item) -> (u32, Vec3) {
    let good = (world.goods.iter()).find(|good| good.item == item).expect("it is on the deck");
    (good.id, world.physics.body(good.id).expect("it has a body").pos)
}

#[test]
fn a_opens_the_shop_at_the_computer_and_b_closes_it() {
    let mut world = rich(1000);
    assert!(!world.can_shop(0), "not from where the crew starts");
    at_the_computer(&mut world);
    assert_eq!(BAR.line(&world.hints(0), Device::Keyboard), "Z shop  LMB shoot");
    assert!(world.shop_rows(0).is_none());
    tap(&mut world, &[A]);
    assert_eq!(world.crew[0].shop, Some(0));
    assert_eq!(world.phase, Phase::Waiting, "a did not press the button");
    let rows = world.shop_rows(0).expect("the list is open");
    assert_eq!(
        rows,
        [
            "> ANCHOR          $300",
            "  HEAVY ANCHOR    $800",
            "  PULSE GRENADE   $150",
            "  PARACHUTE       $250",
            "  CABLE SPOOL     $800",
            "  POLE            $400",
            "  DECK FAN        $600",
            "  RING ROW        $500",
            "  BOXES X5        $150",
            "  NET             $400",
            "  DETONATOR       $600",
            "  RAMP            $350",
            "  HARPOON        $2500",
            "  WINCH POST     $2000",
            "  FOAM CANNON    $1500",
            "  CHAIN           $600",
            "  RUBBER BAND     $700",
            "  CHANGE SHIPS      $0"
        ]
    );
    assert_eq!(
        BAR.line(&world.hints(0), Device::Keyboard),
        "up, down choose  Z buy  X close"
    );
    // The list is drawn over the picture, and the reticle is not.
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert_eq!(list.tagged("reticle").count(), 0);
    let panel = list.tagged("hud").filter(|command| command.tag.is_some_and(|tag| tag.id == 6));
    assert_eq!(panel.count(), Item::ALL.len().min(SHOP_ROWS));
    // b closes it, and drops no plunger and fires nothing.
    let events = tap(&mut world, &[B]);
    assert!(world.crew[0].shop.is_none() && events.is_empty(), "{events:?}");
}

#[test]
fn up_and_down_choose_a_row_and_the_player_stands_still_at_the_list() {
    let mut world = rich(1000);
    at_the_computer(&mut world);
    tap(&mut world, &[A, DOWN]);
    assert_eq!(world.crew[0].shop, Some(1));
    tap(&mut world, &vec![DOWN; Item::ALL.len() - 1]);
    assert_eq!(world.crew[0].shop, Some(0), "down from the last row is the first");
    tap(&mut world, &[UP]);
    assert_eq!(world.crew[0].shop, Some(Item::ALL.len() as u32 - 1), "up from the first is the last");
    // An arrow held moves one row, and walks nowhere.
    let from = world.player(0).pos;
    fly(&mut world, 40, |_| UP);
    assert_eq!(world.crew[0].shop, Some(Item::ALL.len() as u32 - 2));
    assert!((world.player(0).pos - from).length() < 0.5, "{:?}", world.player(0).pos);
}

/// The text of seat 0's picture tagged `hud` with `id`, each with where it is.
fn hud_text(world: &World, id: u32) -> Vec<(Vec2, String)> {
    let mut list = DrawList::new();
    world.draw(&mut list);
    let texts = list.tagged("hud").filter_map(|command| match &command.op {
        Op::Text { pos, text, .. } if command.tag.is_some_and(|tag| tag.id == id) => {
            Some((*pos, text.clone()))
        }
        _ => None,
    });
    texts.collect()
}

#[test]
fn a_list_of_any_length_shows_a_window_that_holds_the_chosen_row() {
    for rows in 1..=40 {
        for shown in 1..=14 {
            let mut before = window(0, rows, shown);
            assert_eq!(before.start, 0, "{rows} rows, {shown} shown");
            for chosen in 0..rows {
                let now = window(chosen, rows, shown);
                let what = format!("row {chosen} of {rows}, {shown} shown: {now:?}");
                assert_eq!(now.len(), shown.min(rows), "{what}");
                assert!(now.end <= rows && now.contains(&chosen), "{what}");
                // A row down moves the window a row at most, and never back.
                assert!(now.start == before.start || now.start == before.start + 1, "{what}");
                before = now;
            }
            assert_eq!(before.end, rows, "the last row's window ends the list");
        }
    }
    // A list that fits is all on the screen, and one of none shows none.
    assert_eq!(window(3, 6, 10), 0..6);
    assert_eq!(window(0, 0, 10), 0..0);
}

#[test]
fn the_list_scrolls_with_the_chosen_row_and_marks_where_it_goes_on() {
    let mut world = rich(1000);
    at_the_computer(&mut world);
    tap(&mut world, &[A]);
    let count = Item::ALL.len();
    assert!(count > SHOP_ROWS, "the shop sells more than the screen holds");
    let mut tops = Vec::new();
    for chosen in 0..count {
        assert_eq!(world.crew[0].shop, Some(chosen as u32));
        let rows = world.shop_rows(0).expect("the list is open");
        assert_eq!(rows.len(), count, "every row is told, on the screen or not");
        let shown = world.shop_window(0).expect("the list is open");
        assert_eq!(shown, window(chosen, count, SHOP_ROWS));
        // What is drawn is the window's rows, in order, the chosen one among
        // them, one under another above the hint bar.
        let drawn = hud_text(&world, 6);
        let lines: Vec<&str> = drawn.iter().map(|(_, line)| line.as_str()).collect();
        assert_eq!(lines, &rows[shown.clone()], "row {chosen}");
        let marked: Vec<&&str> = lines.iter().filter(|line| line.starts_with('>')).collect();
        assert_eq!(marked, [&rows[chosen].as_str()], "row {chosen}");
        for pair in drawn.windows(2) {
            assert_eq!(pair[1].0.y - pair[0].0.y, 21.0, "row {chosen}");
        }
        let (first, last) = (drawn[0].0.y, drawn[drawn.len() - 1].0.y);
        assert!(last + 16.0 < BAR.band.y, "row {chosen}: {last}");
        // The marks: how many rows are above the window, and how many below.
        let marks = hud_text(&world, 8);
        let mut wanted = Vec::new();
        if shown.start > 0 {
            wanted.push(format!("{} MORE", shown.start));
        }
        if shown.end < count {
            wanted.push(format!("{} MORE", count - shown.end));
        }
        let told: Vec<String> = marks.iter().map(|(_, line)| line.clone()).collect();
        assert_eq!(told, wanted, "row {chosen}");
        for (at, _) in &marks {
            assert!(at.y + 8.0 <= first || at.y >= last + 16.0, "row {chosen}: {at:?}");
        }
        // The lines under the list stay where they are, above the hint bar.
        let under = hud_text(&world, 7);
        assert_eq!(under.len(), 2, "row {chosen}");
        assert!(under.iter().all(|(at, _)| at.y >= last + 16.0 && at.y + 8.0 < BAR.band.y));
        tops.push(shown.start);
        tap(&mut world, &[DOWN]);
    }
    // The chosen row stays about the middle, but near the list's two ends.
    let last = Item::ALL.len() - SHOP_ROWS;
    let wanted: Vec<usize> = (0..Item::ALL.len()).map(|row| row.saturating_sub(5).min(last)).collect();
    assert_eq!(tops, wanted);
    // Down from the last row is the first, and the list is at its top again;
    // up from the first is the last, and it is at its end.
    assert_eq!(world.shop_window(0), Some(0..SHOP_ROWS));
    tap(&mut world, &[UP]);
    assert_eq!(world.shop_window(0), Some(count - SHOP_ROWS..count));
    // Shut, there is no window and nothing of the list is drawn.
    tap(&mut world, &[B]);
    assert!(world.shop_window(0).is_none());
    assert!(hud_text(&world, 6).is_empty() && hud_text(&world, 8).is_empty());
}

#[test]
fn buying_spends_the_runs_money_and_too_little_buys_nothing() {
    let mut world = rich(1000);
    at_the_computer(&mut world);
    let events = tap(&mut world, &[A, A]);
    assert!(has(&events, |event| *event == Event::Bought { seat: 0, item: Item::Anchor }));
    assert_eq!(world.money, 700);
    assert_eq!(world.on_its_way(), 1);
    // The heavy anchor costs more than is left: its row buys nothing.
    let events = tap(&mut world, &[DOWN, A]);
    assert!(!has(&events, |event| matches!(event, Event::Bought { .. })), "{events:?}");
    assert_eq!(world.money, 700);
    assert_eq!(world.shop_status(0).as_deref(), Some("NOT ENOUGH MONEY."));
    assert_eq!(world.refusal(Item::Grenade), None);
    assert!(world.done.bought);
}

#[test]
fn the_helicopter_sets_the_crate_down_on_the_square_and_it_opens() {
    let mut world = rich(1000);
    at_the_computer(&mut world);
    let mut events = tap(&mut world, &[A, A, B]);
    assert!(has(&events, |event| *event == Event::SupplyInbound { items: 1 }), "{events:?}");
    // It comes from out at sea off the starboard side with the crate slung
    // under it.
    let hook = world.supply_hook().expect("the helicopter is out");
    assert!(hook.y > DECK_WIDTH / 2.0 + 500.0, "{hook:?}");
    assert!(world.physics.body(CRATE).is_some());
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("heli").count() >= 4 && list.tagged("crate").count() == 1);
    assert_eq!(list.tagged("sling").count(), 1);

    // The crate is on the deck, on the square, before it is let go.
    let mut let_go = None;
    for _ in 0..900 {
        events.extend(fly(&mut world, 1, |_| Input::NONE));
        let away = (world.supply.as_ref()).is_some_and(|supply| supply.haul == Haul::Away);
        if away && let_go.is_none() {
            let_go = world.physics.body(CRATE).map(|body| body.pos);
        }
        if has(&events, |event| matches!(event, Event::Delivered { .. })) {
            break;
        }
    }
    let let_go = let_go.expect("the crate was let go");
    assert!((let_go - PAD_AT).ground().length() < 16.0, "{let_go:?}");
    assert!(let_go.z < 12.0, "it stood on the deck: {let_go:?}");
    assert!(has(&events, |event| *event == Event::Delivered { items: 1 }), "{events:?}");
    assert!(world.physics.body(CRATE).is_none() && world.on_its_way() == 0);
    let (id, anchor) = good(&world, Item::Anchor);
    assert!((anchor - PAD_AT).ground().length() < 16.0 && anchor.z < 4.0, "{anchor:?}");
    assert_eq!(world.name(id), "ANCHOR");
    // The helicopter flies off the way it came and is gone.
    fly(&mut world, 300, |_| Input::NONE);
    assert!(world.supply.is_none() && world.physics.body(SUPPLY).is_none());
    assert!(world.done.delivered);
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert_eq!(list.tagged("anchor").count(), 4, "the solid and the three bars of its shadow");
    assert_eq!(list.tagged("heli").count(), 0);
}

#[test]
fn what_is_bought_while_it_flies_in_comes_in_the_same_crate() {
    let mut world = rich(3000);
    at_the_computer(&mut world);
    let mut events = tap(&mut world, &[A, A, DOWN, A, DOWN, A, DOWN, A, B]);
    events.extend(until_delivered(&mut world));
    let trips = events.iter().filter(|(_, event)| matches!(event, Event::SupplyInbound { .. }));
    assert_eq!(trips.count(), 1, "{events:?}");
    assert!(has(&events, |event| *event == Event::Delivered { items: 4 }), "{events:?}");
    assert_eq!(world.money, 3000 - 300 - 800 - 150 - 250);
    // Each stands on the deck about the square, apart from the others.
    let places: Vec<Vec3> = Item::ALL[..4].iter().map(|item| good(&world, *item).1).collect();
    for (index, place) in places.iter().enumerate() {
        assert!((*place - PAD_AT).ground().length() < 50.0 && place.z < 8.0, "{place:?}");
        for other in &places[..index] {
            assert!((*place - *other).ground().length() > 20.0, "{places:?}");
        }
    }
    // What is bought after it has set down waits for its next trip.
    fly(&mut world, 30, |_| Input::NONE);
    let events = tap(&mut world, &[A, DOWN, DOWN, A, B]);
    assert!(has(&events, |event| *event == Event::Bought { seat: 0, item: Item::Grenade }));
    assert_eq!(world.orders, [Item::Grenade]);
    let mut events = fly(&mut world, 400, |_| Input::NONE);
    events.extend(until_delivered(&mut world));
    assert!(has(&events, |event| *event == Event::SupplyInbound { items: 1 }), "{events:?}");
    assert_eq!(world.goods.len(), 5);
}

#[test]
fn the_deck_waits_at_the_button_before_each_round_and_the_shop_shuts_for_the_round() {
    let mut world = rich(0);
    stand_at(&mut world, BUTTON_AT + vec3(-14.0, -10.0, 0.0));
    let events = tap(&mut world, &[A]);
    assert!(has(&events, |event| *event == Event::Started { seat: 0 }), "{events:?}");
    // The computer is dark while the run goes: a does not open it.
    stand_at(&mut world, COMPUTER_AT + vec3(8.0, -18.0, 0.0));
    assert!(!world.can_shop(0));
    tap(&mut world, &[A]);
    assert!(world.crew[0].shop.is_none());
    // No one ties, the plane is lost, and the deck waits again for round 2.
    let events = fly(&mut world, 1400, |_| Input::NONE);
    assert!(has(&events, |event| *event == Event::Lost), "{events:?}");
    assert_eq!((world.phase, world.round, world.lost), (Phase::Waiting, 2, 1));
    let incoming = events.iter().filter(|(_, event)| matches!(event, Event::Incoming { .. }));
    assert_eq!(incoming.count(), 1, "the second plane waits for the button");
    assert_eq!(world.banner(0).as_deref(), Some("ROUND 2 NEXT: SHOP OR PRESS THE BUTTON"));
    assert!(world.can_shop(0));
    // The button calls the next plane.
    stand_at(&mut world, BUTTON_AT + vec3(-14.0, -10.0, 0.0));
    assert_eq!(BAR.line(&world.hints(0), Device::Keyboard), "Z next plane  LMB shoot");
    tap(&mut world, &[A]);
    assert_eq!(world.phase, Phase::Prep);
}

#[test]
fn a_teammate_who_presses_the_button_shuts_the_list() {
    let mut world = rich(1000);
    let two = |first: Input, second: Input| {
        let mut inputs = [Input::AWAY; SEATS];
        (inputs[0], inputs[1]) = (first, second);
        inputs
    };
    let mut events = Vec::new();
    world.step_players(&two(Input::NONE, Input::NONE), &mut events);
    world.physics.place(PLAYER, COMPUTER_AT + vec3(8.0, -18.0, 10.0), Turn3::NONE);
    let button = BUTTON_AT + vec3(-14.0, -10.0, 10.0);
    world.physics.place(landho::player_id(1), button, Turn3::NONE);
    world.step_players(&two(Input::NONE, Input::NONE), &mut events);
    world.step_players(&two(A, Input::NONE), &mut events);
    assert_eq!(world.crew[0].shop, Some(0));
    world.step_players(&two(Input::NONE, A), &mut events);
    assert!(events.contains(&Event::Started { seat: 1 }), "{events:?}");
    assert!(world.crew[0].shop.is_none());
    world.check_invariants().expect("the list is shut");
}

#[test]
fn an_anchor_tied_across_to_the_plane_is_dragged_and_stops_it() {
    let mut world = rich(1000);
    at_the_computer(&mut world);
    tap(&mut world, &[A, DOWN, A, B]);
    until_delivered(&mut world);
    let (anchor, from) = good(&world, Item::HeavyAnchor);
    assert!(world.is_anchor(anchor));
    // The button, then back beside the anchor, clear of the plane's wings.
    stand_at(&mut world, BUTTON_AT + vec3(-14.0, -10.0, 0.0));
    tap(&mut world, &[A]);
    stand_at(&mut world, vec3(from.x - 10.0, from.y - 44.0, 0.0));
    // A plunger in the anchor, and its line tied across to the plane as it
    // rolls by.
    aim_at(&mut world, from + vec3(0.0, 0.0, 14.0));
    let events = fly(&mut world, 30, |world| {
        if world.crew[0].plunger == Plunger::Held { Input::NONE.holding(FIRE) } else { Input::NONE }
    });
    assert!(has(&events, |event| *event == Event::Stuck { seat: 0, to: anchor }), "{events:?}");
    let mut tied = false;
    let events = fly(&mut world, 1500, |world| {
        let Some(plane) = world.plane().map(|plane| plane.pos) else {
            return Input::NONE;
        };
        if tied || world.phase != Phase::Catch || plane.x < from.x - 120.0 {
            return Input::NONE;
        }
        aim_at(world, plane);
        tied = true;
        Input::NONE.holding(TIE)
    });
    let across = Event::TiedAcross {
        seat: 0,
        from: anchor,
        to: PLANE,
    };
    assert!(has(&events, |event| *event == across), "{events:?}");
    assert!(has(&events, |event| matches!(event, Event::Caught { .. })), "{events:?}");
    let dragged = (good(&world, Item::HeavyAnchor).1 - from).length();
    assert!(dragged > 30.0, "the plane dragged the anchor {dragged} units");
    // It is still the crew's when the next round waits, and its line is cut.
    assert_eq!(world.phase, Phase::Waiting);
    assert!(world.is_anchor(anchor) && world.ties.is_empty());
}

#[test]
fn a_grenade_is_taken_by_walking_over_it_thrown_and_goes_off() {
    let mut world = rich(1000);
    at_the_computer(&mut world);
    tap(&mut world, &[A, DOWN, DOWN, A, B]);
    until_delivered(&mut world);
    let (grenade, lies) = good(&world, Item::Grenade);
    assert_eq!(world.name(grenade), "GRENADE");
    assert_eq!(world.crew[0].grenades, 0);
    // Walked over, it is in their pocket, and the hint and the HUD say so.
    world.physics.place(PLAYER, vec3(lies.x - 6.0, lies.y, 10.0), Turn3::NONE);
    let events = fly(&mut world, 3, |_| Input::NONE);
    assert!(has(&events, |event| *event == Event::PickedUp { seat: 0 }), "{events:?}");
    assert_eq!((world.crew[0].grenades, world.goods.len()), (1, 0));
    assert!(BAR.line(&world.hints(0), Device::Keyboard).ends_with("G  throw"));
    assert!(BAR.line(&world.hints(0), Device::Pad).ends_with("RB throw"));
    // Thrown toward the stern, it flies, lies, and goes off when its fuse has
    // burned.
    world.crew[0].heading = std::f32::consts::PI;
    world.crew[0].tilt = 0.0;
    let fuse = world.tuning.grenade_fuse;
    let events = fly(&mut world, 1, |_| Input::NONE.holding(THROW));
    assert!(has(&events, |event| *event == Event::Threw { seat: 0 }), "{events:?}");
    assert_eq!(world.crew[0].grenades, 0);
    let thrown = world.goods[0];
    assert_eq!((thrown.item, thrown.fuse), (Item::Grenade, fuse - 1));
    let from = world.player(0).pos;
    let events = fly(&mut world, fuse - 2, |_| Input::NONE);
    assert!(!has(&events, |event| matches!(event, Event::Pulse { .. })));
    assert!(!has(&events, |event| matches!(event, Event::PickedUp { .. })), "a lit one is left");
    let landed = world.physics.body(thrown.id).expect("it lies on the deck").pos;
    assert!(from.x - landed.x > 60.0, "it was thrown {} units", from.x - landed.x);
    let events = fly(&mut world, 2, |_| Input::NONE);
    assert!(has(&events, |event| matches!(event, Event::Pulse { .. })), "{events:?}");
    assert!(world.goods.is_empty() && world.done.threw && world.done.pulsed);
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert!(list.tagged("blast").count() > 8, "the pulse is drawn");
    // A throw with an empty pocket throws nothing.
    fly(&mut world, 30, |_| Input::NONE);
    let events = fly(&mut world, 1, |_| Input::NONE.holding(THROW));
    assert!(events.is_empty() && world.goods.is_empty(), "{events:?}");
}

#[test]
fn a_pulse_slows_the_plane_ahead_of_it_and_throws_the_crew_beside_it() {
    // A fuse of one frame: the grenade goes off in the hand of a player who
    // stands ahead of the rolling plane, beside its path.
    let tuning = Tuning {
        grenade_fuse: 1,
        ..Tuning::at_once()
    };
    let mut world = World::new(1, tuning.clone());
    world.crew[0].grenades = 1;
    let rolling = tuning.prep_frames + tuning.approach_frames(1) + 30;
    fly(&mut world, rolling, |_| Input::NONE);
    let plane = *world.plane().expect("the plane rolls");
    assert!(plane.vel.x > 150.0, "{:?}", plane.vel);
    world.physics.place(PLAYER, vec3(plane.pos.x + 90.0, 50.0, 10.0), Turn3::NONE);
    world.crew[0].heading = -std::f32::consts::FRAC_PI_2;
    let events = fly(&mut world, 2, |world| {
        if world.crew[0].grenades > 0 { Input::NONE.holding(THROW) } else { Input::NONE }
    });
    assert!(has(&events, |event| matches!(event, Event::Pulse { pushed } if *pushed >= 2)), "{events:?}");
    assert!(has(&events, |event| *event == Event::Blasted { seat: 0 }), "{events:?}");
    assert!(world.crew[0].limp > 0);
    let after = world.plane().expect("the plane rolls").vel;
    assert!(after.x < plane.vel.x - 10.0, "{:?} from {:?}", after, plane.vel);
    // The player is thrown away from it, across the deck.
    let thrown = world.player(0).vel;
    assert!(thrown.y > 100.0, "{thrown:?}");
}

#[test]
fn a_run_that_ends_takes_what_it_bought_with_its_money() {
    let mut world = rich(1000);
    at_the_computer(&mut world);
    tap(&mut world, &[A, A, DOWN, DOWN, A, UP, A, B]);
    until_delivered(&mut world);
    let (_, lies) = good(&world, Item::Grenade);
    world.physics.place(PLAYER, vec3(lies.x - 6.0, lies.y, 10.0), Turn3::NONE);
    fly(&mut world, 3, |_| Input::NONE);
    assert_eq!((world.crew[0].grenades, world.goods.len()), (1, 1));
    // One more bought, which is on its way as the run's last plane is lost.
    stand_at(&mut world, COMPUTER_AT + vec3(8.0, -18.0, 0.0));
    tap(&mut world, &[A, A, B]);
    stand_at(&mut world, BUTTON_AT + vec3(-14.0, -10.0, 0.0));
    tap(&mut world, &[A]);
    world.lost = LIVES - 1;
    let events = fly(&mut world, 1500, |_| Input::NONE);
    assert!(has(&events, |event| matches!(event, Event::RunOver { .. })), "{events:?}");
    assert_eq!((world.phase, world.round, world.money), (Phase::Waiting, 1, 1000));
    assert!(world.goods.is_empty() && world.orders.is_empty());
    assert_eq!(world.crew[0].grenades, 0);
    fly(&mut world, 300, |_| Input::NONE);
    assert!(world.supply.is_none() && world.physics.body(CRATE).is_none());
}

#[test]
fn the_shop_sells_no_more_than_the_deck_holds() {
    let tuning = Tuning {
        start_money: 100_000,
        grenade_price: 1,
        ..Tuning::default()
    };
    let mut world = World::new(1, tuning);
    at_the_computer(&mut world);
    tap(&mut world, &[A, DOWN, DOWN]);
    let buys = vec![A; GOODS as usize + 3];
    let events = tap(&mut world, &buys);
    let bought = events.iter().filter(|(_, event)| matches!(event, Event::Bought { .. }));
    assert_eq!(bought.count(), GOODS as usize);
    assert_eq!(world.room(), 0);
    assert_eq!(world.shop_status(0).as_deref(), Some("NO ROOM ON THE DECK FOR MORE."));
    // All of it comes, a crate at a time, and stays within what the deck
    // holds.
    tap(&mut world, &[B]);
    fly(&mut world, 6000, |_| Input::NONE);
    assert_eq!(world.goods.len(), GOODS as usize);
    assert!(world.supply.is_none() && world.orders.is_empty());
}

#[test]
fn the_computer_and_the_square_are_on_the_deck_and_the_reticle_names_the_shop() {
    let mut world = rich(0);
    assert!(world.physics.body(COMPUTER).is_some());
    assert_eq!(World::name_of(COMPUTER), "SHOP");
    let mut list = DrawList::new();
    world.draw(&mut list);
    assert_eq!(list.tagged("shop").count(), 5, "the paint, the post, the desk, the case, the glass");
    assert_eq!(list.tagged("pad").count(), 4);
    stand_at(&mut world, COMPUTER_AT + vec3(-60.0, -30.0, 0.0));
    aim_at(&mut world, COMPUTER_AT + vec3(0.0, 0.0, 12.0));
    assert_eq!(world.aim(0).map(|hit| hit.body), Some(COMPUTER));
}

#[test]
fn a_delivery_restored_at_any_frame_steps_as_the_run_did() {
    // The sling is cut before the physics steps, not after it: a cut left to
    // the next step is not in a saved state, and a state restored from that
    // frame stepped on to another hash.
    let mut world = rich(1000);
    at_the_computer(&mut world);
    tap(&mut world, &[A, A, B]);
    let mut delivered = false;
    for _ in 0..1200 {
        let text = snapshot_json(&world, u64::from(world.frame));
        let mut restored = restore::<World>(&text).expect("the state restores").state;
        let mut events = Vec::new();
        world.step(&Input::NONE, &mut events);
        restored.step(&Input::NONE, &mut Vec::new());
        assert_eq!(state_hash(&world), state_hash(&restored), "frame {}", world.frame - 1);
        delivered |= events.iter().any(|event| matches!(event, Event::Delivered { .. }));
        if delivered && world.supply.is_none() {
            return;
        }
    }
    panic!("the helicopter was not gone: delivered is {delivered}");
}

#[test]
fn a_slung_crate_knocked_into_the_sea_is_lost_with_what_was_in_it() {
    let mut world = rich(1000);
    at_the_computer(&mut world);
    tap(&mut world, &[A, A, B]);
    fly(&mut world, 120, |_| Input::NONE);
    assert!(world.physics.body(CRATE).is_some() && world.on_its_way() == 1);
    world.physics.place(CRATE, vec3(600.0, 400.0, -400.0), Turn3::NONE);
    // Every frame of it restored steps as the run did: the crate and its
    // sling go before the physics steps, as a sling let go does.
    let mut events = Vec::new();
    for _ in 0..60 {
        let text = snapshot_json(&world, u64::from(world.frame));
        let mut restored = restore::<World>(&text).expect("the state restores").state;
        restored.step(&Input::NONE, &mut Vec::new());
        events.extend(fly(&mut world, 1, |_| Input::NONE));
        assert_eq!(state_hash(&world), state_hash(&restored), "frame {}", world.frame - 1);
    }
    assert!(has(&events, |event| *event == Event::SupplyLost { items: 1 }), "{events:?}");
    assert!(world.physics.body(CRATE).is_none() && world.on_its_way() == 0);
    assert!(world.goods.is_empty() && world.money == 700);
    // The helicopter flies home with nothing, and the shop sells again.
    fly(&mut world, 600, |_| Input::NONE);
    assert!(world.supply.is_none() && world.physics.body(SUPPLY).is_none());
    assert!(!has(&events, |event| matches!(event, Event::Delivered { .. })));
}
