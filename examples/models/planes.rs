//! The planes of a run's first three rounds (docs/design.md, "A run") and
//! their propellers. Each faces +x with its origin at the middle of the box
//! its body is, which `src/models.rs` has, its wheels on that box's floor.

use crate::build::{P, Solid, cabin, hull, moved, plate, round, turned, wing};

/// A wheel on its side at `at`, its axle along y.
fn wheel(solid: &mut Solid, at: P, radius: f32, wide: f32) {
    let [x, y, z] = at;
    solid.loft(
        &[
            round(1, [x, y - wide / 2.0, z], radius, 6, 0.0),
            round(1, [x, y + wide / 2.0, z], radius, 6, 0.0),
        ],
        'a',
    );
}

/// A wing, or a tailplane, from tip to tip: `(y, lead, chord, z)` at each
/// ring from the left tip to the right.
fn wings(solid: &mut Solid, rings: &[(f32, f32, f32, f32)], thick: f32, key: char) {
    let rings: Vec<Vec<P>> = (rings.iter())
        .map(|&(y, lead, chord, z)| wing(y, lead, chord, z, thick))
        .collect();
    solid.loft(&rings, key);
}

/// A wing as its shadow has it: a sheet through its middle from tip to tip,
/// a little inside its edges, so the wing drawn hides it.
fn sheet(solid: &mut Solid, rings: &[(f32, f32, f32, f32)]) {
    let edge = |&(y, lead, chord, z): &(f32, f32, f32, f32), tip: f32| -> [P; 2] {
        [[lead - chord * 0.06, y * tip, z], [lead - chord * 0.94, y * tip, z]]
    };
    for pair in rings.windows(2) {
        // The tips are drawn in a little, the root not.
        let inset = |ring: &(f32, f32, f32, f32)| if ring.0 == 0.0 { 1.0 } else { 0.98 };
        let (a, b) = (edge(&pair[0], inset(&pair[0])), edge(&pair[1], inset(&pair[1])));
        solid.quad(a[0], b[0], b[1], a[1], 'a');
    }
}

/// What casts a plane's shadow: a body of four sides inside its fuselage, a
/// sheet inside each wing and its tailplane, and one inside its fin. The
/// plane as drawn has hundreds of faces and casts none, since a shadow costs
/// by the faces of what casts it.
fn shadow(
    name: &'static str,
    note: &'static str,
    body: &[(f32, f32, f32, f32)],
    wings: &[&[(f32, f32, f32, f32)]],
    fin: &[(f32, f32)],
) -> Solid {
    let mut s = Solid::new(name, note);
    let rings: Vec<Vec<P>> = (body.iter())
        .map(|&(x, half, low, high)| cabin(x, half, half, low, high))
        .collect();
    s.loft(&rings, 'a');
    for rings in wings {
        sheet(&mut s, rings);
    }
    // The fin's sheet, drawn in from its edge.
    let count = fin.len() as f32;
    let middle = fin.iter().fold((0.0, 0.0), |sum, at| (sum.0 + at.0 / count, sum.1 + at.1 / count));
    let inside: Vec<(f32, f32)> = (fin.iter())
        .map(|at| (middle.0 + (at.0 - middle.0) * 0.9, middle.1 + (at.1 - middle.1) * 0.9))
        .collect();
    s.cap(&plate(&inside, 0.0), 'a');
    s
}

/// A fin, a plate standing on the middle line, `thick` across.
fn fin(solid: &mut Solid, outline: &[(f32, f32)], thick: f32, key: char) {
    solid.loft(&[plate(outline, -thick / 2.0), plate(outline, thick / 2.0)], key);
}

/// The landing hook: an arm from the belly down to `hook`, and its tip.
fn hook(solid: &mut Solid, from: P, hook: P) {
    solid.beam(from, hook, 1.6, 1.6, 'a');
    solid.block(hook, [3.4, 3.4, 3.4], 'a');
}

const BIPLANE_LOWER: [(f32, f32, f32, f32); 3] =
    [(-36.0, 22.0, 15.0, -2.5), (0.0, 24.0, 18.0, -4.5), (36.0, 22.0, 15.0, -2.5)];
const BIPLANE_UPPER: [(f32, f32, f32, f32); 2] = [(-40.0, 28.0, 19.0, 17.5), (40.0, 28.0, 19.0, 17.5)];
const BIPLANE_TAIL: [(f32, f32, f32, f32); 3] =
    [(-17.0, -37.0, 8.0, 6.5), (0.0, -31.0, 15.0, 6.5), (17.0, -37.0, 8.0, 6.5)];
const BIPLANE_FIN: [(f32, f32); 4] = [(-30.0, 7.5), (-40.0, 21.0), (-47.5, 21.0), (-47.5, 3.0)];

pub fn biplane_shadow() -> Solid {
    shadow(
        "biplane_shadow",
        "What casts the biplane's shadow, drawn inside it at the same place: open\n\
         sheets, never seen.",
        &[(38.0, 4.5, -3.0, 7.0), (14.0, 5.5, -4.0, 9.0), (-10.0, 5.0, -3.5, 8.5), (-44.0, 1.0, 3.0, 7.0)],
        &[&BIPLANE_LOWER, &BIPLANE_UPPER, &BIPLANE_TAIL],
        &BIPLANE_FIN,
    )
}

pub fn biplane() -> Solid {
    let mut s = Solid::new(
        "biplane",
        "Round 1's biplane, in a box 96 by 24 by 24: its origin the box's middle,\n\
         its wheels at -12, its hook at (-46, 0, -8), its propeller, prop2, at\n\
         (46, 0, 2). Its wings reach 40 each way, past the box.",
    );
    // The fuselage, from the nose to the tail post.
    s.loft(
        &[
            hull(40.0, 7.0, -5.0, 9.0, 3.0),
            hull(14.0, 8.0, -6.0, 11.0, 3.0),
            hull(-10.0, 7.5, -5.5, 10.5, 3.0),
            hull(-46.0, 1.5, 2.0, 8.0, 1.0),
        ],
        'r',
    );
    // The cowl round the engine.
    s.loft(
        &[
            round(0, [39.0, 0.0, 2.0], 8.6, 8, 0.5),
            round(0, [44.0, 0.0, 2.0], 8.6, 8, 0.5),
            round(0, [46.0, 0.0, 2.0], 6.4, 8, 0.5),
        ],
        'c',
    );
    // The lower wing, its tips a little raised, and the upper, level and ahead.
    wings(&mut s, &BIPLANE_LOWER, 2.6, 'r');
    wings(&mut s, &BIPLANE_UPPER, 2.6, 's');
    // The struts between the wings, and from the fuselage up to the upper.
    for side in [-1.0, 1.0] {
        let y = 27.0 * side;
        s.beam([19.0, y, -2.5], [23.0, y, 17.0], 1.4, 1.4, '2');
        s.beam([10.0, y, -2.5], [14.0, y, 17.0], 1.4, 1.4, '2');
        s.beam([22.0, 5.5 * side, 9.5], [24.0, 6.5 * side, 17.0], 1.2, 1.2, '2');
    }
    // The tail.
    wings(&mut s, &BIPLANE_TAIL, 1.6, 'r');
    fin(&mut s, &BIPLANE_FIN, 1.6, 's');
    // The wheels, their legs and the axle.
    for side in [-1.0, 1.0] {
        wheel(&mut s, [22.0, 11.0 * side, -7.0], 5.0, 3.0);
        s.beam([24.0, 5.0 * side, -4.0], [22.0, 8.8 * side, -7.0], 1.4, 1.4, 'b');
    }
    s.beam([22.0, -9.4, -7.0], [22.0, 9.4, -7.0], 1.2, 1.2, 'b');
    hook(&mut s, [-38.0, 0.0, 1.0], [-46.0, 0.0, -8.0]);
    // The cockpit: a dark well, a windshield and the pilot's leather helmet.
    s.block([2.0, 0.0, 10.7], [11.0, 9.0, 1.2], 'a');
    s.loft(&[cabin(9.5, 4.5, 3.5, 10.5, 15.0), cabin(8.3, 4.5, 3.5, 10.5, 15.0)], 'n');
    s.block([1.0, 0.0, 13.2], [5.0, 5.0, 5.0], '1');
    s
}

const TRAINER_WING: [(f32, f32, f32, f32); 3] =
    [(-48.0, 17.0, 14.0, -1.5), (0.0, 23.0, 25.0, -7.0), (48.0, 17.0, 14.0, -1.5)];
const TRAINER_TAIL: [(f32, f32, f32, f32); 3] =
    [(-19.0, -44.0, 9.0, 6.0), (0.0, -38.0, 16.0, 6.0), (19.0, -44.0, 9.0, 6.0)];
const TRAINER_FIN: [(f32, f32); 4] = [(-36.0, 7.5), (-46.0, 24.0), (-55.5, 24.0), (-55.5, 3.0)];

pub fn trainer_shadow() -> Solid {
    shadow(
        "trainer_shadow",
        "What casts the trainer's shadow, drawn inside it at the same place: open\n\
         sheets, never seen.",
        &[(43.0, 5.0, -3.5, 7.0), (20.0, 6.0, -5.0, 9.5), (-14.0, 5.0, -4.5, 8.5), (-52.0, 1.0, 3.0, 6.0)],
        &[&TRAINER_WING, &TRAINER_TAIL],
        &TRAINER_FIN,
    )
}

pub fn trainer() -> Solid {
    let mut s = Solid::new(
        "trainer",
        "Round 2's prop trainer, in a box 112 by 28 by 28: its origin the box's\n\
         middle, its wheels at -14, its hook at (-54, 0, -9), its propeller,\n\
         prop2, at (53, 0, 1.5). Its wing reaches 48 each way.",
    );
    s.loft(
        &[
            hull(45.0, 8.0, -6.0, 9.0, 3.5),
            hull(20.0, 9.0, -8.0, 11.0, 3.5),
            hull(-14.0, 8.0, -7.0, 10.0, 3.5),
            hull(-54.0, 1.5, 2.0, 7.0, 1.0),
        ],
        'h',
    );
    s.loft(
        &[
            round(0, [44.0, 0.0, 1.5], 9.6, 8, 0.5),
            round(0, [50.0, 0.0, 1.5], 9.6, 8, 0.5),
            round(0, [53.0, 0.0, 1.5], 7.0, 8, 0.5),
        ],
        'c',
    );
    // The long canopy over two seats, and the frame between them.
    s.loft(
        &[
            cabin(27.0, 5.5, 5.0, 10.0, 10.6),
            cabin(20.0, 5.5, 4.0, 10.0, 17.5),
            cabin(-8.0, 5.5, 4.0, 9.8, 17.5),
            cabin(-19.0, 5.0, 4.5, 9.6, 10.2),
        ],
        'n',
    );
    s.loft(&[cabin(7.0, 5.8, 4.3, 10.0, 17.8), cabin(5.0, 5.8, 4.3, 10.0, 17.8)], 'g');
    wings(&mut s, &TRAINER_WING, 3.2, 'h');
    wings(&mut s, &TRAINER_TAIL, 1.8, 'h');
    fin(&mut s, &TRAINER_FIN, 1.8, 'r');
    // Fixed wheels in spats under the wing, and a tail wheel.
    for side in [-1.0, 1.0] {
        let y = 17.0 * side;
        wheel(&mut s, [18.0, y, -9.0], 5.0, 3.0);
        s.loft(
            &[
                cabin(24.0, 2.4, 2.4, -8.0, -4.0).iter().map(|p| [p[0], p[1] + y, p[2]]).collect(),
                cabin(11.0, 2.4, 2.4, -6.5, -4.0).iter().map(|p| [p[0], p[1] + y, p[2]]).collect(),
            ],
            'g',
        );
    }
    wheel(&mut s, [-47.0, 0.0, -11.5], 2.5, 2.0);
    s.beam([-45.0, 0.0, 1.0], [-47.0, 0.0, -11.0], 1.2, 1.2, 'b');
    hook(&mut s, [-42.0, 0.0, 0.0], [-54.0, 0.0, -9.0]);
    s
}

const FIGHTER_WING: [(f32, f32, f32, f32); 3] =
    [(-56.0, 20.0, 12.0, 0.0), (0.0, 31.0, 32.0, -7.0), (56.0, 20.0, 12.0, 0.0)];
const FIGHTER_TAIL: [(f32, f32, f32, f32); 3] =
    [(-21.0, -51.0, 9.0, 5.0), (0.0, -44.0, 17.0, 5.0), (21.0, -51.0, 9.0, 5.0)];
const FIGHTER_FIN: [(f32, f32); 4] = [(-41.0, 7.0), (-51.0, 26.0), (-62.5, 26.0), (-62.5, 2.5)];

pub fn fighter_shadow() -> Solid {
    shadow(
        "fighter_shadow",
        "What casts the fighter's shadow, drawn inside it at the same place: open\n\
         sheets, never seen.",
        &[(51.0, 4.5, -4.0, 6.5), (30.0, 6.0, -5.0, 8.0), (-6.0, 5.0, -4.5, 8.5), (-59.0, 1.0, 2.0, 5.0)],
        &[&FIGHTER_WING, &FIGHTER_TAIL],
        &FIGHTER_FIN,
    )
}

pub fn fighter() -> Solid {
    let mut s = Solid::new(
        "fighter",
        "Round 3's prop fighter, in a box 128 by 28 by 30: its origin the box's\n\
         middle, its wheels at -15, its hook at (-61, 0, -10), its propeller,\n\
         prop3, at (60, 0, 1). Its wing reaches 56 each way.",
    );
    s.loft(
        &[
            hull(53.0, 7.5, -6.5, 8.5, 3.5),
            hull(30.0, 9.0, -8.0, 10.0, 3.5),
            hull(-6.0, 8.0, -7.0, 10.0, 3.5),
            hull(-61.0, 1.5, 1.0, 6.0, 1.0),
        ],
        'm',
    );
    // A yellow ring round the nose.
    s.loft(
        &[
            round(0, [52.0, 0.0, 1.0], 9.4, 8, 0.5),
            round(0, [57.0, 0.0, 1.0], 9.0, 8, 0.5),
            round(0, [60.0, 0.0, 1.0], 6.0, 8, 0.5),
        ],
        'h',
    );
    // A bubble of a canopy.
    s.loft(
        &[
            cabin(24.0, 4.5, 4.0, 9.6, 10.2),
            cabin(15.0, 5.0, 3.5, 9.8, 17.5),
            cabin(2.0, 5.0, 3.5, 9.8, 17.0),
            cabin(-14.0, 4.0, 3.0, 9.6, 10.4),
        ],
        'o',
    );
    wings(&mut s, &FIGHTER_WING, 3.2, 'm');
    // Yellow tips over the wing's ends.
    for side in [-1.0, 1.0] {
        wings(
            &mut s,
            &[(50.0 * side, 21.5, 14.6, -0.7), (56.6 * side, 20.3, 12.6, 0.1)],
            3.8,
            'h',
        );
    }
    wings(&mut s, &FIGHTER_TAIL, 1.8, 'm');
    fin(&mut s, &FIGHTER_FIN, 1.8, 'm');
    for side in [-1.0, 1.0] {
        let y = 19.0 * side;
        wheel(&mut s, [26.0, y, -10.0], 5.0, 3.0);
        s.beam([26.0, y - 2.6 * side, -4.5], [26.0, y - 2.6 * side, -10.0], 1.6, 1.6, 'b');
    }
    wheel(&mut s, [-53.0, 0.0, -12.5], 2.5, 2.0);
    s.beam([-51.0, 0.0, 0.5], [-53.0, 0.0, -12.0], 1.2, 1.2, 'b');
    hook(&mut s, [-47.0, 0.0, -0.5], [-61.0, 0.0, -10.0]);
    s
}

/// A propeller of `blades`, turning about x through its origin, the middle of
/// its hub's back.
fn prop(name: &'static str, note: &'static str, blades: usize, reach: f32) -> Solid {
    let mut s = Solid::new(name, note);
    let hub = round(0, [-0.6, 0.0, 0.0], 2.6, 6, 0.0);
    let front = round(0, [1.6, 0.0, 0.0], 2.2, 6, 0.0);
    s.loft(&[hub, front.clone()], 'a');
    // The spinner is a cone over the hub's front, set a hair wider so the two
    // share no edge.
    let skirt = round(0, [1.6, 0.0, 0.0], 2.4, 6, 0.5);
    s.tip(&skirt, [5.0, 0.0, 0.0], &['a']);
    s.cap(&skirt, 'a');
    // A blade up z, twisted toward its root, then turned round to its place.
    let ring = |z: f32, wide: f32, twist: f32| {
        let flat: Vec<P> = vec![
            [-0.45, -wide / 2.0, 0.0],
            [0.45, -wide / 2.0, 0.0],
            [0.45, wide / 2.0, 0.0],
            [-0.45, wide / 2.0, 0.0],
        ];
        moved(&turned(&flat, 2, twist), [0.5, 0.0, z])
    };
    for blade in 0..blades {
        let turn = blade as f32 / blades as f32;
        let rings: Vec<Vec<P>> = [
            ring(1.5, 2.2, 0.1),
            ring(reach * 0.55, 4.4, 0.05),
            ring(reach, 2.6, 0.02),
        ]
        .iter()
        .map(|ring| turned(ring, 0, turn))
        .collect();
        s.loft(&rings, '1');
    }
    s
}

pub fn prop2() -> Solid {
    prop(
        "prop2",
        "A wooden propeller of two blades, 27 across, turning about x through\n\
         its origin, the back of its hub.",
        2,
        13.5,
    )
}

pub fn prop3() -> Solid {
    prop(
        "prop3",
        "A propeller of three blades, 30 across, turning about x through its\n\
         origin, the back of its hub.",
        3,
        15.0,
    )
}

pub const ABOUT: &str = "The planes a run starts with and their propellers, each a solid of a scene\n\
    (the engine's guide, \"Scenes\"): one key a part, shaded by the scene's light.\n\
    A plane is drawn with no shadow of its own, and NAME_shadow, a few sheets\n\
    inside it, casts for it.";

pub fn solids() -> Vec<Solid> {
    vec![
        biplane(),
        biplane_shadow(),
        trainer(),
        trainer_shadow(),
        fighter(),
        fighter_shadow(),
        prop2(),
        prop3(),
    ]
}
