//! The supply helicopter that brings what the crew buys (docs/design.md, "A
//! round"), its two rotors, the crate it slings and the parachute a crate or
//! a player comes down under.

use crate::build::{P, Solid, cabin, hull, moved, plate, round, turned};

pub fn heli() -> Solid {
    let mut s = Solid::new(
        "heli",
        "The supply helicopter, 140 long with its tail: its origin on the ground\n\
         under its mast, its skids at 0. Its rotor, rotor, turns at (0, 0, 43),\n\
         its tail rotor, tail_rotor, at (-97, 3, 37), and a load hangs from the\n\
         hook under its belly at (0, 0, 3).",
    );
    // The cabin: a glass nose, then the body.
    s.banded(
        &[
            hull(38.0, 6.0, 9.0, 17.0, 2.5),
            hull(27.0, 11.0, 6.0, 26.0, 4.0),
            hull(6.0, 13.0, 5.0, 33.0, 4.5),
            hull(-22.0, 12.0, 6.0, 33.0, 4.5),
            hull(-37.0, 5.0, 16.0, 29.0, 2.5),
        ],
        &['n', 'w', 'w', 'w'],
    );
    // The side windows, one pane through the cabin, and the door's sill.
    s.block([3.0, 0.0, 25.0], [18.0, 26.8, 8.0], 'n');
    s.block([3.0, 0.0, 12.0], [22.0, 26.6, 1.6], 'v');
    // The engine's hump and the mast.
    s.loft(
        &[cabin(12.0, 6.0, 4.0, 32.0, 36.0), cabin(-2.0, 7.0, 5.0, 32.0, 39.0), cabin(-24.0, 6.0, 4.0, 32.0, 36.0)],
        'c',
    );
    s.loft(&[round(2, [0.0, 0.0, 37.0], 2.2, 6, 0.0), round(2, [0.0, 0.0, 43.0], 1.6, 6, 0.0)], 'a');
    // The tail boom, a yellow band round it, the fin and the tailplane.
    s.loft(
        &[cabin(-35.0, 3.2, 3.2, 20.0, 28.0), cabin(-94.0, 1.6, 1.6, 27.0, 31.0)],
        'w',
    );
    s.block([-62.0, 0.0, 26.3], [6.0, 5.6, 6.6], 'h');
    let fin = [(-84.0, 27.0), (-95.0, 46.0), (-102.0, 46.0), (-99.0, 24.0)];
    s.loft(&[plate(&fin, -1.0), plate(&fin, 1.0)], 'w');
    s.block([-80.0, 0.0, 29.5], [8.0, 22.0, 1.2], 'w');
    // The skids, their curled toes and the struts up to the belly.
    for side in [-1.0, 1.0] {
        let y = 13.0 * side;
        s.beam([-24.0, y, 1.0], [27.0, y, 1.0], 2.0, 2.0, 'a');
        s.beam([26.0, y, 1.2], [34.0, y, 6.0], 1.8, 1.8, 'a');
        for x in [18.0, -14.0] {
            s.beam([x, y, 1.6], [x, 8.0 * side, 8.0], 1.5, 1.5, 'b');
        }
    }
    // The cargo hook.
    s.block([0.0, 0.0, 3.6], [2.4, 2.4, 3.2], 'a');
    s
}

/// A blade along x from the hub, level, turned about z to its place.
fn blade(solid: &mut Solid, turn: f32, from: f32, reach: f32, chord: f32, thick: f32, key: char) {
    let ring = |x: f32, chord: f32| -> Vec<P> {
        let (half, flat) = (chord / 2.0, thick / 2.0);
        vec![[x, -half, -flat], [x, half, -flat], [x, half, flat], [x, -half, flat]]
    };
    let rings: Vec<Vec<P>> = [ring(from, chord * 0.6), ring(from + 6.0, chord), ring(reach, chord)]
        .iter()
        .map(|ring| turned(ring, 2, turn))
        .collect();
    solid.loft(&rings, key);
}

pub fn rotor() -> Solid {
    let mut s = Solid::new(
        "rotor",
        "The helicopter's rotor of three blades, 136 across, turning about z\n\
         through its origin, the foot of its hub.",
    );
    s.loft(&[round(2, [0.0, 0.0, -0.5], 3.4, 6, 0.0), round(2, [0.0, 0.0, 2.5], 2.6, 6, 0.0)], 'a');
    for index in 0..3 {
        blade(&mut s, index as f32 / 3.0, 2.0, 68.0, 5.5, 0.8, 'b');
    }
    s
}

pub fn tail_rotor() -> Solid {
    let mut s = Solid::new(
        "tail_rotor",
        "The helicopter's tail rotor, 20 across, turning about y through its\n\
         origin.",
    );
    s.loft(&[round(1, [0.0, -0.8, 0.0], 1.6, 6, 0.0), round(1, [0.0, 1.2, 0.0], 1.6, 6, 0.0)], 'a');
    // Two blades along x and back, flat to y.
    let ring = |x: f32, half: f32| -> Vec<P> {
        vec![[x, -0.3, -half], [x, 0.3, -half], [x, 0.3, half], [x, -0.3, half]]
    };
    s.loft(&[ring(-10.0, 1.2), ring(-4.0, 1.8), ring(4.0, 1.8), ring(10.0, 1.2)], 'b');
    s
}

pub fn crate_() -> Solid {
    let mut s = Solid::new(
        "crate",
        "A supply crate, 18 each way, its origin on the ground under its middle.\n\
         A sling ties to its lid at (0, 0, 18).",
    );
    s.block([0.0, 0.0, 9.0], [16.0, 16.0, 15.0], '2');
    // The lid, the base, the corner posts and a yellow mark on each side.
    s.block([0.0, 0.0, 17.0], [18.0, 18.0, 2.0], '1');
    s.block([0.0, 0.0, 1.0], [18.0, 18.0, 2.0], '1');
    for (x, y) in [(-8.0, -8.0), (8.0, -8.0), (8.0, 8.0), (-8.0, 8.0)] {
        s.block([x, y, 9.0], [2.2, 2.2, 14.0], '1');
    }
    s.block([0.0, 0.0, 9.0], [16.6, 7.0, 6.0], 'h');
    s.block([0.0, 0.0, 9.0], [7.0, 16.6, 6.0], 'h');
    s
}

pub fn chute() -> Solid {
    let mut s = Solid::new(
        "chute",
        "An open parachute, 64 across: its origin where its lines meet, at the\n\
         load, its canopy from 44 to 64 above.",
    );
    // The canopy: eight gores, orange and white in turn, over a darker
    // underside.
    let skirt = round(2, [0.0, 0.0, 44.0], 32.0, 8, 0.0);
    let shoulder = round(2, [0.0, 0.0, 57.0], 21.0, 8, 0.0);
    let gores = ['w', 'e'];
    for side in 0..8 {
        let next = (side + 1) % 8;
        s.quad(skirt[side], skirt[next], shoulder[next], shoulder[side], gores[side % 2]);
    }
    s.tip(&shoulder, [0.0, 0.0, 64.0], &gores);
    // The underside rises to a point inside, so the canopy is a shell seen
    // from below and not a lid.
    s.tip(&skirt, [0.0, 0.0, 55.0], &['v']);
    // The lines, from every other corner of the skirt down to the load.
    for corner in moved(&round(2, [0.0, 0.0, 0.0], 31.0, 4, 0.5), [0.0, 0.0, 44.5]) {
        s.beam(corner, [corner[0] * 0.02, corner[1] * 0.02, 0.0], 0.6, 0.6, '3');
    }
    s
}

pub fn chute_pack() -> Solid {
    let mut s = Solid::new(
        "chute_pack",
        "A packed parachute, a pack 8 by 6 by 10 for a back: its origin its\n\
         middle, its straps toward +x.",
    );
    s.loft(&[hull(-3.0, 3.0, -5.0, 5.0, 1.2), hull(2.0, 3.0, -5.0, 5.0, 1.2)], 'w');
    // Two straps down the front, a flap over the top and the red handle.
    for y in [-1.7, 1.7] {
        s.block([2.3, y, 0.0], [0.8, 1.0, 9.0], 'a');
    }
    s.block([-0.5, 0.0, 4.6], [5.6, 5.0, 1.2], 'v');
    s.block([2.6, 2.6, 2.0], [0.8, 1.2, 2.0], 'r');
    s
}

pub const ABOUT: &str = "The supply helicopter, its rotors, the crate it slings and the parachutes,\n\
    each a solid of a scene (the engine's guide, \"Scenes\").";

pub fn solids() -> Vec<Solid> {
    vec![heli(), rotor(), tail_rotor(), crate_(), chute(), chute_pack()]
}
