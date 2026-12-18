//! The crew's tools (docs/design.md, "The tools"): the plunger, an anchor, a
//! fan and its blades, and a pulse grenade.

use crate::build::{P, Solid, round, turned};

pub fn plunger() -> Solid {
    let mut s = Solid::new(
        "plunger",
        "The gun's plunger, 11 long: its origin the middle of its cup's mouth,\n\
         which faces +x, its handle back along -x.",
    );
    s.loft(
        &[
            round(0, [0.0, 0.0, 0.0], 3.2, 6, 0.0),
            round(0, [-1.6, 0.0, 0.0], 2.6, 6, 0.0),
            round(0, [-3.0, 0.0, 0.0], 1.0, 6, 0.0),
        ],
        'r',
    );
    s.beam([-2.6, 0.0, 0.0], [-11.0, 0.0, 0.0], 1.1, 1.1, '3');
    s
}

pub fn anchor() -> Solid {
    let mut s = Solid::new(
        "anchor",
        "An anchor, 30 tall and 24 across its arms, standing on its crown: its\n\
         origin on the ground under it, a line ties to its ring at (0, 0, 27).\n\
         Draw it larger for one that two must drag.",
    );
    // The shank, the stock across it, and the ring at its top.
    s.beam([0.0, 0.0, 2.0], [0.0, 0.0, 24.0], 2.6, 2.6, 'c');
    s.beam([0.0, -8.0, 20.5], [0.0, 8.0, 20.5], 1.8, 1.8, 'b');
    let ring: Vec<Vec<P>> = (0..6)
        .map(|side| {
            let square: Vec<P> = vec![[2.3, -0.8, 0.0], [3.9, -0.8, 0.0], [3.9, 0.8, 0.0], [2.3, 0.8, 0.0]];
            turned(&square, 1, side as f32 / 6.0)
                .iter()
                .map(|p| [p[0], p[1], p[2] + 27.0])
                .collect()
        })
        .collect();
    s.hoop(&ring, 'b');
    // The crown, the two arms and their flukes.
    s.block([0.0, 0.0, 1.6], [5.0, 3.4, 3.2], 'c');
    for side in [-1.0, 1.0] {
        s.beam([1.0 * side, 0.0, 2.2], [8.0 * side, 0.0, 4.5], 2.2, 2.2, 'c');
        s.beam([7.4 * side, 0.0, 4.0], [11.0 * side, 0.0, 9.0], 2.0, 2.0, 'c');
        let palm: Vec<P> = vec![
            [8.6 * side, -3.2, 7.0],
            [8.6 * side, 3.2, 7.0],
            [11.6 * side, 3.2, 9.6],
            [11.6 * side, -3.2, 9.6],
        ];
        s.tip(&palm, [12.0 * side, 0.0, 14.5], &['d']);
        s.tip(&palm, [9.4 * side, 0.0, 9.4], &['d']);
    }
    s
}

pub fn fan() -> Solid {
    let mut s = Solid::new(
        "fan",
        "A deck fan, 30 across and 31 tall, which blows toward +x: its origin on\n\
         the ground under it. Its blades, fan_blades, turn at (0, 0, 17).",
    );
    // The foot, the two posts of its yoke and the motor.
    s.block([0.0, 0.0, 1.0], [14.0, 34.0, 2.0], 'c');
    for side in [-1.0, 1.0] {
        s.block([0.0, 15.6 * side, 9.0], [3.0, 1.6, 14.4], 'c');
    }
    s.loft(&[round(0, [-5.0, 0.0, 17.0], 3.0, 6, 0.0), round(0, [-0.6, 0.0, 17.0], 3.6, 6, 0.0)], 'a');
    // The shroud, a yellow hoop round the blades, and the guard's two bars
    // behind them.
    let shroud: Vec<Vec<P>> = (0..8)
        .map(|side| {
            let square: Vec<P> = vec![[-3.5, 12.6, 0.0], [3.5, 12.6, 0.0], [3.5, 14.6, 0.0], [-3.5, 14.6, 0.0]];
            turned(&square, 0, (side as f32 + 0.5) / 8.0)
                .iter()
                .map(|p| [p[0], p[1], p[2] + 17.0])
                .collect()
        })
        .collect();
    s.hoop(&shroud, 'h');
    s.beam([-3.0, -12.8, 17.0], [-3.0, 12.8, 17.0], 1.0, 1.0, 'b');
    s.beam([-3.0, 0.0, 4.2], [-3.0, 0.0, 29.8], 1.0, 1.0, 'b');
    s
}

pub fn fan_blades() -> Solid {
    let mut s = Solid::new(
        "fan_blades",
        "The fan's four blades, 23 across, turning about x through their origin.",
    );
    s.loft(&[round(0, [-0.4, 0.0, 0.0], 2.2, 6, 0.0), round(0, [2.2, 0.0, 0.0], 1.6, 6, 0.0)], 'a');
    for blade in 0..4 {
        // A wide paddle up z, tilted to bite the air.
        let ring = |z: f32, half: f32| -> Vec<P> {
            let flat: Vec<P> = vec![[-0.4, -half, 0.0], [0.4, -half, 0.0], [0.4, half, 0.0], [-0.4, half, 0.0]];
            turned(&flat, 2, 0.07).iter().map(|p| [p[0] + 0.8, p[1], z]).collect()
        };
        let rings: Vec<Vec<P>> = [ring(1.2, 1.4), ring(6.0, 3.6), ring(11.5, 4.2)]
            .iter()
            .map(|ring| turned(ring, 0, blade as f32 / 4.0))
            .collect();
        s.loft(&rings, 'd');
    }
    s
}

pub fn grenade() -> Solid {
    let mut s = Solid::new(
        "grenade",
        "A pulse grenade, 7 across and 9 tall with its cap: its origin its middle.",
    );
    // A ball of two rings and two points, a pale band round its middle, and
    // the cap with its lever.
    let low = round(2, [0.0, 0.0, -1.7], 3.1, 6, 0.0);
    let high = round(2, [0.0, 0.0, 1.7], 3.1, 6, 0.0);
    s.tip(&low, [0.0, 0.0, -3.6], &['m']);
    s.tip(&high, [0.0, 0.0, 3.6], &['m']);
    for side in 0..6 {
        let next = (side + 1) % 6;
        s.quad(low[side], low[next], high[next], high[side], 'm');
    }
    s.loft(&[round(2, [0.0, 0.0, -0.7], 3.6, 6, 0.0), round(2, [0.0, 0.0, 0.7], 3.6, 6, 0.0)], 'j');
    s.block([0.0, 0.0, 4.0], [2.0, 2.0, 1.8], 'c');
    s.beam([0.6, 0.0, 4.8], [3.4, 0.0, 2.4], 1.2, 0.6, 'r');
    s
}

pub const ABOUT: &str = "The crew's tools: the plunger, an anchor, a fan and a pulse grenade, each a\n\
    solid of a scene (the engine's guide, \"Scenes\").";

pub fn solids() -> Vec<Solid> {
    vec![plunger(), anchor(), fan(), fan_blades(), grenade()]
}
