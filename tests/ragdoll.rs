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
    let world = World::new(1, Tuning::default());
    assert_eq!(figure(&world), (2, 2, 2));
}

#[test]
fn lying_limp_the_limbs_flop_and_the_state_never_reads_them() {
    let mut world = World::new(1, Tuning::default());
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
