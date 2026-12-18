//! The player as drawn (decision 2): a figure standing, and lying limp a
//! ragdoll whose limbs flop over the capsule, which is a decoration the state
//! never reads.

use engine::prelude::*;
use landho::ragdoll::{ARMS, PARTS};
use landho::{Event, Tuning, World};

/// The commands drawn with each of the figure's tags.
fn figure(world: &World) -> (usize, usize, usize) {
    let mut list = DrawList::new();
    world.draw(&mut list);
    let count = |tag| list.tagged(tag).count();
    (count("player"), count("arm"), count("leg"))
}

#[test]
fn a_standing_player_is_drawn_as_a_figure_of_six_parts() {
    let world = World::new(1, Tuning::at_once());
    assert_eq!(figure(&world), (2, 2, 2));
}

#[test]
fn lying_limp_the_limbs_flop_and_the_state_never_reads_them() {
    let mut world = World::new(1, Tuning::at_once());
    let mut events = Vec::new();
    let (mut swung, mut limp_frames, mut drawn) = (0.0f32, 0, true);
    for frame in 0..560u32 {
        let input = Input {
            a: frame == 430,
            ..Input::NONE
        };
        world.step(&input, &mut events);
        if world.crew[0].limp == 0 {
            continue;
        }
        limp_frames += 1;
        drawn &= figure(&world) == (2, 2, 2);
        // How far the arm has swung from where it hangs standing, seen from
        // the vest.
        let hangs = PARTS[2].at;
        world.crew[0].ragdoll.show(&mut swung, |ragdoll, swung: &mut f32| {
            assert_eq!(ragdoll.laid_for, world.crew[0].limp_at);
            if let Some(at) = ragdoll.seen_from_torso(ARMS[0]) {
                *swung = swung.max((at - hangs).length());
            }
        });
    }
    assert!(events.contains(&Event::Limp { seat: 0 }) && limp_frames > 30, "{events:?}");
    assert!(drawn, "a part of the figure was not drawn while limp");
    assert!(swung > 3.0, "the arm swung only {swung} units");

    // A state restored, from a save or a snapshot, starts with no decoration,
    // and draws the figure as the capsule lies until its next step lays one.
    let mut restored = world.clone();
    restored.crew[0].ragdoll = Decor::new();
    restored.crew[0].limp = restored.crew[0].limp.max(1);
    assert!(restored.crew[0].ragdoll.stepped().is_none());
    assert_eq!(figure(&restored), (2, 2, 2));
}

/// Seat 0's figure, each part's middle seen from the capsule's: how far ahead
/// it is the way the player faces, how far to their side, and how far up; and
/// how low the lowest corner of the two legs is above the deck.
fn posed(world: &World) -> ([Vec3; 6], f32) {
    let (player, turn) = (world.player(0).pos, world.player_turn(0));
    let mut soles = f32::INFINITY;
    let seen = world.figure(0).map(|(part, pos, turned)| {
        if part.tag == "leg" {
            for corner in 0..8u32 {
                let half = |bit: u32, side: f32| if corner >> bit & 1 == 0 { -side / 2.0 } else { side / 2.0 };
                let corner = vec3(half(0, part.size.x), half(1, part.size.y), half(2, part.size.z));
                soles = soles.min(pos.z + turned.apply(corner).z);
            }
        }
        turn.inverse().apply(pos - player)
    });
    (seen, soles)
}

/// How far a figure is from the one that stands still, at most, of any part.
fn off_rest(seen: &[Vec3; 6]) -> f32 {
    let gaps = seen.iter().zip(PARTS).map(|(at, part)| (*at - part.at).length());
    gaps.fold(0.0, f32::max)
}

#[test]
fn a_player_who_walks_strides_swings_their_arms_and_leans_and_stands_still_after() {
    let mut world = World::new(1, Tuning::at_once());
    let mut events = Vec::new();
    assert!(off_rest(&posed(&world).0) < 1e-3, "the figure does not start still");

    // Walking ahead: each leg is ahead of the hips in its turn, the arm of a
    // side is behind when its leg is ahead, and the helmet leans out ahead.
    let hop = world.tuning.walk_hop;
    let (mut ahead, mut behind, mut against, mut lean) = ([0.0f32; 2], [0.0f32; 2], true, 0.0f32);
    let (mut lowest, mut highest) = (f32::INFINITY, f32::NEG_INFINITY);
    for frame in 0..90u32 {
        world.step(&Input { up: true, ..Input::NONE }, &mut events);
        let (seen, soles) = posed(&world);
        // PARTS has the arms at 2 and 3 and the legs at 4 and 5, a side each.
        for side in 0..2 {
            ahead[side] = ahead[side].max(seen[4 + side].x);
            behind[side] = behind[side].min(seen[4 + side].x);
        }
        // The lean moves both of a pair alike, so each pair is read as how
        // far its first is ahead of its second.
        let (arms, legs) = (seen[2].x - seen[3].x, seen[4].x - seen[5].x);
        against &= legs.abs() < 0.5 || arms * legs < 0.0;
        if frame >= 20 {
            lean = lean.max(seen[1].x);
        }
        (lowest, highest) = (lowest.min(soles), highest.max(soles));
    }
    assert!(world.player(0).pos.x < landho::START.x - 60.0, "the player did not walk");
    assert!(ahead.iter().all(|leg| *leg > 1.0), "a leg never swung ahead: {ahead:?}");
    assert!(behind.iter().all(|leg| *leg < -1.0), "a leg never swung behind: {behind:?}");
    assert!(against, "an arm swung with its side's leg");
    assert!(lean > 0.5, "the helmet leans only {lean} ahead");
    // The soles stay on the deck but for the hop between two steps.
    assert!(lowest > -0.3 && highest < 0.3 + hop, "the soles went from {lowest} to {highest}");

    // Standing still again, the figure is back as it stands.
    for _ in 0..40 {
        world.step(&Input::NONE, &mut events);
    }
    let (seen, _) = posed(&world);
    assert!(off_rest(&seen) < 0.1, "still, the figure is {} off", off_rest(&seen));

    // A state restored has no gait yet, and draws the figure standing.
    let mut restored = world.clone();
    restored.crew[0].gait = Decor::new();
    assert!(off_rest(&posed(&restored).0) < 1e-3);
    assert_eq!(figure(&restored), (2, 2, 2));
}

#[test]
fn stepping_sideways_the_legs_part_and_close_and_never_cross() {
    let mut world = World::new(1, Tuning::at_once());
    let mut events = Vec::new();
    let apart = PARTS[5].at.y - PARTS[4].at.y;
    let (mut widest, mut narrowest, mut ahead) = (0.0f32, f32::INFINITY, 0.0f32);
    for _ in 0..90 {
        world.step(&Input { right: true, ..Input::NONE }, &mut events);
        let (seen, soles) = posed(&world);
        widest = widest.max(seen[5].y - seen[4].y);
        narrowest = narrowest.min(seen[5].y - seen[4].y);
        ahead = ahead.max(seen[4].x.abs()).max(seen[5].x.abs());
        assert!(soles > -0.3, "a sole is {soles} under the deck");
    }
    assert!(widest > apart + 1.0, "the legs parted only to {widest}, from {apart}");
    assert!(narrowest > apart - 0.6, "the legs closed to {narrowest}, from {apart}");
    assert!(ahead < 0.5, "a leg swung {ahead} ahead in a step to the side");
}
