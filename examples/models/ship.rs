//! The carrier's island, the rings set in its deck that lines are tied to,
//! and what a crew fits a ship with (docs/design.md, "Ships"): a winch post, a
//! mounted harpoon and a ramp.

use crate::build::{P, Solid, cabin, hull, round, turned};

pub fn island() -> Solid {
    let mut s = Solid::new(
        "island",
        "The carrier's island, drawn over its body, a box 120 by 40 by 120: its\n\
         origin the box's middle, the deck at -60. Its bridge, funnel and mast\n\
         stand on the box, up to 132. Its radar, radar, turns at (14, 0, 132).",
    );
    // The body, exactly the box a plane hits, and a yellow band at its foot.
    s.block([0.0, 0.0, 0.0], [120.0, 40.0, 120.0], 'c');
    s.block([0.0, 0.0, -57.5], [120.8, 40.8, 5.0], 'h');
    // The flight control's windows, a band of dark glass under the roof.
    s.block([0.0, 0.0, 44.0], [120.8, 40.8, 9.0], 'k');
    // The bridge on the roof, toward the bow, with its own windows and roof.
    s.block([18.0, 0.0, 72.0], [58.0, 30.0, 24.0], 'c');
    s.block([18.0, 0.0, 76.0], [58.8, 30.8, 7.0], 'k');
    s.block([18.0, 0.0, 85.0], [62.0, 34.0, 2.0], 'b');
    // The funnel, aft, raked, with a red band round its top.
    s.banded(
        &[
            hull(0.0, 9.0, -9.0, 9.0, 4.0).iter().map(|p| funnel(*p, 60.0, -34.0)).collect(),
            hull(0.0, 8.0, -8.0, 8.0, 3.5).iter().map(|p| funnel(*p, 92.0, -38.0)).collect(),
            hull(0.0, 8.4, -8.4, 8.4, 3.7).iter().map(|p| funnel(*p, 92.0, -38.0)).collect(),
            hull(0.0, 8.2, -8.2, 8.2, 3.6).iter().map(|p| funnel(*p, 99.0, -39.0)).collect(),
        ],
        &['b', 'r', 'r'],
    );
    // The mast on the bridge and its yard.
    s.beam([14.0, 0.0, 86.0], [14.0, 0.0, 132.0], 2.6, 2.6, 'b');
    s.beam([14.0, -13.0, 114.0], [14.0, 13.0, 114.0], 1.4, 1.4, 'b');
    s
}

/// A funnel's ring: a [`hull`] ring, made across x at 0, laid level at height
/// `z` round x = `x`.
fn funnel(at: P, z: f32, x: f32) -> P {
    [x + at[2], at[1], z]
}

pub fn radar() -> Solid {
    let mut s = Solid::new(
        "radar",
        "The island's radar, a bar 26 wide, turning about z through its origin,\n\
         the top of the mast.",
    );
    s.block([0.0, 0.0, 1.0], [3.0, 3.0, 2.0], 'a');
    // The dish, a bar bent a little toward what it looks at.
    for side in [-1.0, 1.0] {
        let near: Vec<P> = vec![[-0.8, 0.0, 2.0], [0.8, 0.0, 2.0], [0.8, 0.0, 8.0], [-0.8, 0.0, 8.0]];
        let far: Vec<P> = near.iter().map(|p| [p[0] + 2.4, 13.0 * side, p[2]]).collect();
        let near: Vec<P> = near.iter().map(|p| [p[0], 0.2 * side, p[2]]).collect();
        s.loft(&[near, far], 'e');
    }
    s
}

pub fn bollard() -> Solid {
    let mut s = Solid::new(
        "bollard",
        "A winch post that lines are led round, 12 across and 13 tall: its\n\
         origin on the ground under it.",
    );
    s.loft(&[round(2, [0.0, 0.0, 0.0], 6.4, 8, 0.5), round(2, [0.0, 0.0, 1.6], 5.6, 8, 0.5)], 'b');
    s.loft(&[round(2, [0.0, 0.0, 1.0], 3.6, 8, 0.5), round(2, [0.0, 0.0, 10.4], 3.2, 8, 0.5)], 'h');
    s.loft(
        &[
            round(2, [0.0, 0.0, 10.0], 4.0, 8, 0.5),
            round(2, [0.0, 0.0, 11.4], 5.2, 8, 0.5),
            round(2, [0.0, 0.0, 13.0], 4.4, 8, 0.5),
        ],
        'b',
    );
    s.beam([0.0, -6.5, 6.6], [0.0, 6.5, 6.6], 1.6, 1.6, 'b');
    s
}

pub fn deck_ring() -> Solid {
    let mut s = Solid::new(
        "deck_ring",
        "A ring set in the deck by its edge that lines are tied to, 10 long and\n\
         8 tall on a plate 6 across: its origin on the deck under its middle,\n\
         its eye looking across the deck, along y.",
    );
    // The plate bolted to the deck, the lug on it, and the ring standing up
    // from the lug.
    s.block([0.0, 0.0, 0.5], [10.0, 6.0, 1.0], 'c');
    s.block([0.0, 0.0, 1.5], [3.2, 2.4, 1.2], 'b');
    let ring: Vec<Vec<P>> = (0..8)
        .map(|side| {
            let square: Vec<P> = vec![[2.6, -0.9, 0.0], [4.0, -0.9, 0.0], [4.0, 0.9, 0.0], [2.6, 0.9, 0.0]];
            turned(&square, 1, side as f32 / 8.0)
                .iter()
                .map(|p| [p[0], p[1], p[2] + 4.3])
                .collect()
        })
        .collect();
    s.hoop(&ring, 'h');
    s
}

pub fn harpoon_base() -> Solid {
    let mut s = Solid::new(
        "harpoon_base",
        "The mounted harpoon's pedestal, 14 across and 9 tall: its origin on the\n\
         ground under it. The gun, harpoon, turns at (0, 0, 9).",
    );
    s.loft(&[round(2, [0.0, 0.0, 0.0], 7.0, 8, 0.5), round(2, [0.0, 0.0, 1.6], 6.4, 8, 0.5)], 'b');
    s.loft(&[round(2, [0.0, 0.0, 1.2], 4.6, 8, 0.5), round(2, [0.0, 0.0, 9.0], 3.2, 8, 0.5)], 'c');
    s
}

pub fn harpoon() -> Solid {
    let mut s = Solid::new(
        "harpoon",
        "The mounted harpoon's gun, 40 long, which shoots toward +x: its origin\n\
         its pivot, on the pedestal's top.",
    );
    // The cradle, the barrel, the grips, and the spear with its red head.
    s.loft(&[cabin(-5.0, 3.4, 2.6, 0.0, 4.0), cabin(6.0, 3.4, 2.6, 0.0, 4.0)], 'b');
    s.loft(
        &[
            round(0, [-9.0, 0.0, 5.0], 2.0, 6, 0.0),
            round(0, [-6.0, 0.0, 5.0], 2.8, 6, 0.0),
            round(0, [13.0, 0.0, 5.0], 2.4, 6, 0.0),
        ],
        'c',
    );
    s.beam([-10.0, -4.6, 6.0], [-10.0, 4.6, 6.0], 1.4, 1.4, 'a');
    s.beam([-10.0, 0.0, 5.0], [-8.0, 0.0, 5.0], 1.2, 1.2, 'a');
    s.beam([12.0, 0.0, 5.0], [24.0, 0.0, 5.0], 1.0, 1.0, 'e');
    let barb = round(0, [23.0, 0.0, 5.0], 2.6, 4, 0.0);
    s.tip(&barb, [30.0, 0.0, 5.0], &['r']);
    s.tip(&barb, [21.5, 0.0, 5.0], &['r']);
    s
}

pub fn foam_cannon() -> Solid {
    let mut s = Solid::new(
        "foam_cannon",
        "The foam cannon's gun, 34 long, which sprays toward +x: its origin its\n\
         pivot, on the harpoon's pedestal's top.",
    );
    // The red tank behind, the barrel with its flared mouth, and the grips.
    s.loft(
        &[
            round(0, [-14.0, 0.0, 5.0], 3.4, 8, 0.5),
            round(0, [-12.0, 0.0, 5.0], 5.0, 8, 0.5),
            round(0, [0.0, 0.0, 5.0], 5.0, 8, 0.5),
            round(0, [2.0, 0.0, 5.0], 3.4, 8, 0.5),
        ],
        'r',
    );
    s.loft(
        &[
            round(0, [1.0, 0.0, 5.0], 2.2, 8, 0.5),
            round(0, [14.0, 0.0, 5.0], 2.2, 8, 0.5),
            round(0, [20.0, 0.0, 5.0], 4.4, 8, 0.5),
        ],
        'd',
    );
    s.beam([-13.0, -6.0, 8.0], [-13.0, 6.0, 8.0], 1.4, 1.4, 'a');
    s.block([-5.0, 0.0, 0.8], [6.0, 4.0, 1.6], 'b');
    s
}

pub fn ramp() -> Solid {
    let mut s = Solid::new(
        "ramp",
        "A ramp that jolts a plane's wheels, 44 long, 30 wide and 8 tall, rising\n\
         toward +x: its origin on the ground under its middle.",
    );
    let wedge = |y: f32, grow: f32| -> Vec<P> {
        vec![[-22.0 - grow, y, 0.0], [20.0 + grow, y, 0.0], [20.0 + grow, y, 8.0 + grow]]
    };
    s.loft(&[wedge(-13.0, 0.0), wedge(13.0, 0.0)], 'h');
    // A steel cheek on each side.
    for side in [-1.0, 1.0] {
        s.loft(&[wedge(13.2 * side, 0.6), wedge(15.0 * side, 0.6)], 'c');
    }
    s
}

pub const ABOUT: &str = "The carrier's island and its radar, a ring set in its deck, and what a crew\n\
    fits a ship with: a winch post, a mounted harpoon, a foam cannon and a ramp, each a solid\n\
    of a scene (the engine's guide, \"Scenes\").";

pub fn solids() -> Vec<Solid> {
    vec![island(), radar(), bollard(), deck_ring(), harpoon_base(), harpoon(), foam_cannon(), ramp()]
}
