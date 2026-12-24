//! A player on their feet stands: their body, a capsule nothing draws, stays
//! straight and at its height however lines tug and walls rub them. One that
//! tipped rolled along the deck under a figure drawn standing, which rose and
//! fell with it as if afloat (the owner's "floating on water", 2026-12-23).

use engine::prelude::*;
use landho::{PLAYER, PLAYER_HEIGHT, SEATS, Tuning, World};

/// The least of straight up a body points, and it at its height or over it.
fn stands(world: &World, seat: usize) {
    let player = world.player(seat);
    let up = player.turn.apply(vec3(0.0, 0.0, 1.0)).z;
    assert!(up > 0.999, "frame {}: seat {seat} is tipped, {up} of up", world.frame);
    let over = world.ship.over_deck(player.pos) && player.pos.z > 0.0;
    let low = PLAYER_HEIGHT / 2.0 - 0.6;
    assert!(!over || player.pos.z > low, "frame {}: seat {seat} is sunk to {}", world.frame, player.pos.z);
}

#[test]
fn a_player_who_is_spun_stays_on_their_feet() {
    let mut world = World::new(1, Tuning::default());
    let mut inputs = [Input::AWAY; SEATS];
    inputs[0] = Input::NONE;
    // A little aslant, as a tug leaves them after a while of rounding.
    world.physics.set_spin(PLAYER, vec3(0.05, 0.0, 9.0));
    for _ in 0..900 {
        world.step_players(&inputs, &mut Vec::new());
        stands(&world, 0);
    }
    assert!((world.player(0).pos.z - PLAYER_HEIGHT / 2.0).abs() < 0.1);
}

#[test]
fn a_crew_of_two_at_play_is_never_tipped_while_standing() {
    // Two who walk, shoot, reel and tie by chance. Each seed tipped a player
    // on their feet before they were held straight: the first at frame 1087,
    // the second at 2407.
    for (seed, frames) in [(7, 1400), (4003, 2700)] {
        let mut tuning = if seed % 2 == 0 { Tuning::at_once() } else { Tuning::default() };
        tuning.start_money = 9000;
        let mut world = World::new(seed, tuning);
        let mut rng = Rng::new(seed ^ 77);
        let mut moves: [Vec<Input>; 2] = [Vec::new(), Vec::new()];
        for _ in 0..frames {
            let mut inputs = [Input::AWAY; SEATS];
            for (seat, moves) in moves.iter_mut().enumerate() {
                if moves.is_empty()
                    && let Some(next) = world.next_move(&mut rng)
                {
                    let script = next.script();
                    moves.extend((0..script.len()).rev().map(|at| script.input_at(at)));
                }
                inputs[seat] = moves.pop().unwrap_or(Input::NONE);
            }
            world.step_players(&inputs, &mut Vec::new());
            for seat in 0..2 {
                if world.here(seat) && world.crew[seat].limp == 0 {
                    stands(&world, seat);
                }
            }
            world.check_invariants().unwrap_or_else(|problem| panic!("seed {seed}: {problem}"));
        }
    }
}
