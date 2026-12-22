//! The planes of a run (docs/design.md, "A run") and their propellers, each
//! shaped and marked so that it is no real type ("Planes of no real type, as
//! built"). Each faces +x with its origin at the middle of the box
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
    fins: &[(f32, &[(f32, f32)])],
) -> Solid {
    let mut s = Solid::new(name, note);
    let rings: Vec<Vec<P>> = (body.iter())
        .map(|&(x, half, low, high)| cabin(x, half, half, low, high))
        .collect();
    s.loft(&rings, 'a');
    for rings in wings {
        sheet(&mut s, rings);
    }
    // Each fin's sheet, drawn in from its edge.
    for &(y, fin) in fins {
        let count = fin.len() as f32;
        let middle = fin.iter().fold((0.0, 0.0), |sum, at| (sum.0 + at.0 / count, sum.1 + at.1 / count));
        let inside: Vec<(f32, f32)> = (fin.iter())
            .map(|at| (middle.0 + (at.0 - middle.0) * 0.9, middle.1 + (at.1 - middle.1) * 0.9))
            .collect();
        s.cap(&plate(&inside, y), 'a');
    }
    s
}

/// A fin, a plate standing on the middle line, `thick` across.
fn fin(solid: &mut Solid, outline: &[(f32, f32)], thick: f32, key: char) {
    fin_at(solid, outline, 0.0, thick, key);
}

/// A fin standing at `y`, for a plane of two.
fn fin_at(solid: &mut Solid, outline: &[(f32, f32)], y: f32, thick: f32, key: char) {
    solid.loft(&[plate(outline, y - thick / 2.0), plate(outline, y + thick / 2.0)], key);
}

/// An engine's nacelle under a wing, along x from `front` back to `back`,
/// round `radius` about its middle line at `(y, z)`, in `key` with its cowl's
/// lip in `lip`, narrowing toward its back.
fn nacelle(solid: &mut Solid, (y, z): (f32, f32), (front, back): (f32, f32), radius: f32, (key, lip): (char, char)) {
    let ring = |x: f32, r: f32| round(0, [x, y, z], r, 6, 0.5);
    solid.banded(
        &[ring(front, radius * 0.8), ring(front - 3.0, radius), ring(back, radius * 0.6)],
        &[lip, key],
    );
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
/// One of its two fins, which stand on the ends of its tailplane.
const BIPLANE_FIN: [(f32, f32); 4] = [(-35.0, 2.0), (-40.0, 15.5), (-47.5, 15.5), (-47.5, 2.0)];
const BIPLANE_FIN_Y: f32 = 16.0;

pub fn biplane_shadow() -> Solid {
    shadow(
        "biplane_shadow",
        "What casts the biplane's shadow, drawn inside it at the same place: open\n\
         sheets, never seen.",
        &[(38.0, 4.5, -3.0, 7.0), (14.0, 5.5, -4.0, 9.0), (-10.0, 5.0, -3.5, 8.5), (-44.0, 1.0, 3.0, 7.0)],
        &[&BIPLANE_LOWER, &BIPLANE_UPPER, &BIPLANE_TAIL],
        &[(-BIPLANE_FIN_Y, &BIPLANE_FIN), (BIPLANE_FIN_Y, &BIPLANE_FIN)],
    )
}

pub fn biplane() -> Solid {
    let mut s = Solid::new(
        "biplane",
        "Round 1's biplane, in a box 96 by 24 by 24: its origin the box's middle,\n\
         its wheels at -12, its hook at (-46, 0, -8), its propeller, prop2, at\n\
         (46, 0, 2). Its wings reach 40 each way, past the box, and its tail has\n\
         two fins.",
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
    for side in [-1.0, 1.0] {
        fin_at(&mut s, &BIPLANE_FIN, BIPLANE_FIN_Y * side, 1.6, 's');
    }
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
    [(-19.0, -46.0, 9.0, 23.5), (0.0, -42.0, 14.0, 23.5), (19.0, -46.0, 9.0, 23.5)];
const TRAINER_FIN: [(f32, f32); 4] = [(-36.0, 7.5), (-46.0, 24.0), (-55.5, 24.0), (-55.5, 3.0)];

pub fn trainer_shadow() -> Solid {
    shadow(
        "trainer_shadow",
        "What casts the trainer's shadow, drawn inside it at the same place: open\n\
         sheets, never seen.",
        &[(43.0, 5.0, -3.5, 7.0), (20.0, 6.0, -5.0, 9.5), (-14.0, 5.0, -4.5, 8.5), (-52.0, 1.0, 3.0, 6.0)],
        &[&TRAINER_WING, &TRAINER_TAIL],
        &[(0.0, &TRAINER_FIN)],
    )
}

pub fn trainer() -> Solid {
    let mut s = Solid::new(
        "trainer",
        "Round 2's prop trainer, in a box 112 by 28 by 28: its origin the box's\n\
         middle, its wheels at -14, its hook at (-54, 0, -9), its propeller,\n\
         prop2, at (53, 0, 1.5). Its wing reaches 48 each way, and its tail is\n\
         a T.",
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
/// A small fin on each end of its tailplane, beside the tall one.
const FIGHTER_TIP_FIN: [(f32, f32); 4] = [(-49.0, 0.5), (-54.0, 13.0), (-61.0, 13.0), (-61.0, 0.5)];
const FIGHTER_TIP_FIN_Y: f32 = 20.0;
const FIGHTER_FIN: [(f32, f32); 4] = [(-41.0, 7.0), (-51.0, 26.0), (-62.5, 26.0), (-62.5, 2.5)];

pub fn fighter_shadow() -> Solid {
    shadow(
        "fighter_shadow",
        "What casts the fighter's shadow, drawn inside it at the same place: open\n\
         sheets, never seen.",
        &[(51.0, 4.5, -4.0, 6.5), (30.0, 6.0, -5.0, 8.0), (-6.0, 5.0, -4.5, 8.5), (-59.0, 1.0, 2.0, 5.0)],
        &[&FIGHTER_WING, &FIGHTER_TAIL],
        &[(0.0, &FIGHTER_FIN), (-FIGHTER_TIP_FIN_Y, &FIGHTER_TIP_FIN), (FIGHTER_TIP_FIN_Y, &FIGHTER_TIP_FIN)],
    )
}

pub fn fighter() -> Solid {
    let mut s = Solid::new(
        "fighter",
        "Round 3's prop fighter, in a box 128 by 28 by 30: its origin the box's\n\
         middle, its wheels at -15, its hook at (-61, 0, -10), its propeller,\n\
         prop3, at (60, 0, 1). Its wing reaches 56 each way, and its tail has\n\
         three fins.",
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
        fin_at(&mut s, &FIGHTER_TIP_FIN, FIGHTER_TIP_FIN_Y * side, 1.4, 'h');
    }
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

/// The interceptor's wing, its edges a little bowed and its tips cut square:
/// `(y, lead, chord, z)`, rising a little to the tips.
const INTERCEPTOR_WING: [(f32, f32, f32, f32); 9] = [
    (-54.0, 17.0, 13.0, -1.1),
    (-48.0, 18.5, 16.5, -1.7),
    (-38.0, 20.0, 20.5, -2.6),
    (-22.0, 21.5, 25.5, -4.0),
    (0.0, 22.0, 30.0, -6.0),
    (22.0, 21.5, 25.5, -4.0),
    (38.0, 20.0, 20.5, -2.6),
    (48.0, 18.5, 16.5, -1.7),
    (54.0, 17.0, 13.0, -1.1),
];
/// Coarser, for its shadow: chords between these lie inside its bowed edges.
const INTERCEPTOR_WING_SHADOW: [(f32, f32, f32, f32); 5] = [
    INTERCEPTOR_WING[0],
    INTERCEPTOR_WING[2],
    INTERCEPTOR_WING[4],
    INTERCEPTOR_WING[6],
    INTERCEPTOR_WING[8],
];
const INTERCEPTOR_TAIL: [(f32, f32, f32, f32); 5] = [
    (-18.0, -43.5, 8.0, 4.0),
    (-11.0, -41.7, 11.1, 4.0),
    (0.0, -40.8, 14.0, 4.0),
    (11.0, -41.7, 11.1, 4.0),
    (18.0, -43.5, 8.0, 4.0),
];
const INTERCEPTOR_TAIL_SHADOW: [(f32, f32, f32, f32); 3] = [INTERCEPTOR_TAIL[0], INTERCEPTOR_TAIL[2], INTERCEPTOR_TAIL[4]];
/// A square fin, its rudder past the tail post.
const INTERCEPTOR_FIN: [(f32, f32); 4] = [(-36.0, 6.0), (-47.0, 21.0), (-55.5, 21.0), (-55.5, 3.0)];
/// Its fuselage's cuts, `(x, half, low, high, cut)` as [`hull`] takes them,
/// from the cowl back to the tail post.
const INTERCEPTOR_BODY: [(f32, f32, f32, f32, f32); 6] = [
    (46.0, 4.5, -3.5, 6.0, 1.8),
    (30.0, 6.0, -6.0, 7.5, 2.5),
    (12.0, 7.0, -7.0, 9.0, 3.0),
    (-14.0, 6.0, -6.0, 8.5, 3.0),
    (-32.0, 3.5, -2.5, 7.5, 2.0),
    (-52.0, 1.0, 1.5, 6.0, 0.5),
];

/// The interceptor's fuselage cut at `x`, between two of its cuts: `(half, low,
/// high, cut)`.
fn interceptor_body_at(x: f32) -> (f32, f32, f32, f32) {
    let after = INTERCEPTOR_BODY.iter().position(|cut| cut.0 <= x).unwrap_or(INTERCEPTOR_BODY.len() - 1).max(1);
    let (a, b) = (INTERCEPTOR_BODY[after - 1], INTERCEPTOR_BODY[after]);
    let t = ((a.0 - x) / (a.0 - b.0)).clamp(0.0, 1.0);
    let mix = |p: f32, q: f32| p + (q - p) * t;
    (mix(a.1, b.1), mix(a.2, b.2), mix(a.3, b.3), mix(a.4, b.4))
}

pub fn interceptor_shadow() -> Solid {
    shadow(
        "interceptor_shadow",
        "What casts the interceptor's shadow, drawn inside it at the same place: open\n\
         sheets, never seen.",
        &[(44.0, 3.5, -2.5, 5.0), (12.0, 5.5, -5.5, 8.0), (-50.0, 0.8, 2.0, 5.5)],
        &[&INTERCEPTOR_WING_SHADOW, &INTERCEPTOR_TAIL_SHADOW],
        &[(0.0, &INTERCEPTOR_FIN)],
    )
}

pub fn interceptor() -> Solid {
    let mut s = Solid::new(
        "interceptor",
        "Round 4's interceptor, a small fighter of no real type, in a box 104 by 26\n\
         by 28: its origin the box's middle, its wheels at -14, no hook, its\n\
         tail's tie at (-51, 0, -9), its propeller, prop3, at (52, 0, 1.5). Its square-\n\
         tipped wing reaches 54 each way. Its marks, radiator and exhausts are\n\
         interceptor_trim, drawn over it.",
    );
    // The fuselage in a camouflage of grey and earth over a pale belly:
    // round each cut the belly, its chamfer, the right side, its chamfer,
    // the spine, and the left the same way back.
    let rings: Vec<Vec<P>> = (INTERCEPTOR_BODY.iter())
        .map(|&(x, half, low, high, cut)| hull(x, half, low, high, cut))
        .collect();
    s.patched(
        &rings,
        &[
            &['e', 'e', '2', '2', 'c', 'c', 'c', 'e'],
            &['e', 'e', 'c', '2', '2', '2', '2', 'e'],
            &['e', 'e', '2', 'c', 'c', '2', 'c', 'e'],
            &['e', 'e', 'c', '2', '2', 'c', '2', 'e'],
            &['e', 'e', '2', 'c', 'c', 'c', '2', 'e'],
        ],
        'c',
    );
    // An orange spinner ahead of the cowl.
    s.loft(&[round(0, [45.0, 0.0, 1.5], 4.4, 6, 0.5), round(0, [52.0, 0.0, 1.5], 2.4, 6, 0.5)], 'w');
    // A small bubble of a canopy over the wing's root.
    s.loft(
        &[
            cabin(15.0, 3.6, 2.6, 8.4, 9.0),
            cabin(8.0, 4.4, 3.0, 8.6, 14.0),
            cabin(-4.0, 4.4, 3.0, 8.5, 13.5),
            cabin(-14.0, 3.2, 2.4, 8.2, 8.8),
        ],
        'o',
    );
    // The wing, its top in patches of the two and its underside pale: round
    // each cut the leading edge's top, the top twice, then the underside.
    let wing_rings: Vec<Vec<P>> = (INTERCEPTOR_WING.iter())
        .map(|&(y, lead, chord, z)| wing(y, lead, chord, z, 3.0))
        .collect();
    let (earth, grey): (&[char], &[char]) = (&['2', '2', '2', 'e', 'e', 'e'], &['c', 'c', 'c', 'e', 'e', 'e']);
    s.patched(&wing_rings, &[grey, earth, grey, earth, grey, grey, earth, grey], 'e');
    // The tail: the tailplane and an orange fin.
    wings(&mut s, &INTERCEPTOR_TAIL, 1.6, 'c');
    fin(&mut s, &INTERCEPTOR_FIN, 1.6, 'w');
    // Narrow wheels splayed out from under the wing's root, and a tail wheel.
    for side in [-1.0, 1.0] {
        wheel(&mut s, [16.0, 13.0 * side, -10.0], 4.0, 2.4);
        s.beam([17.0, 7.5 * side, -6.0], [16.0, 11.5 * side, -10.0], 1.4, 1.4, 'b');
    }
    wheel(&mut s, [-46.0, 0.0, -12.2], 1.8, 1.4);
    s.beam([-45.0, 0.0, 1.0], [-46.0, 0.0, -11.5], 1.0, 1.0, 'b');
    s
}

/// What is painted on the interceptor and stands proud of it, drawn over it
/// with no shadow: its mark, which is no air force's, cream in orange in a
/// dark rim, on each side and each wing's top, a radiator under its chin and
/// the exhaust stacks along the cowl.
pub fn interceptor_trim() -> Solid {
    let mut s = Solid::new(
        "interceptor_trim",
        "The interceptor's markings, drawn over it at the same place: its marks, its\n\
         radiator and its exhaust stacks.",
    );
    // A mark on each side of the fuselage, behind the cockpit, standing a
    // little off its side.
    let (x, radius) = (-6.0, 3.6);
    let side = [x - radius, x, x + radius].map(|at| interceptor_body_at(at).0).into_iter().fold(0.0, f32::max);
    let (_, low, high, _) = interceptor_body_at(x);
    let z = (low + high) / 2.0;
    for way in [-1.0, 1.0] {
        s.roundel(
            [x, (side + 0.3) * way, z],
            ([1.0, 0.0, 0.0], [0.0, 0.0, -way]),
            0.8,
            &[radius, 2.7, 1.3],
            &['b', 'w', 'j'],
        );
    }
    // One on the top of each wing, tilted with it.
    for way in [-1.0f32, 1.0] {
        let (outer, inner) = (INTERCEPTOR_WING[2], INTERCEPTOR_WING[3]);
        let y = 32.0;
        let t = (y - inner.0.abs()) / (outer.0.abs() - inner.0.abs());
        let mix = |p: f32, q: f32| p + (q - p) * t;
        let (lead, chord, mid) = (mix(inner.1, outer.1), mix(inner.2, outer.2), mix(inner.3, outer.3));
        let slope = (outer.3 - inner.3) / (outer.0.abs() - inner.0.abs());
        let along = 1.0 / (1.0 + slope * slope).sqrt();
        s.roundel(
            [lead - chord * 0.45, y * way, mid + 1.6],
            ([1.0, 0.0, 0.0], [0.0, along, slope * along * way]),
            0.8,
            &[5.0, 3.8, 1.8],
            &['b', 'w', 'j'],
        );
    }
    // One radiator, under the chin.
    s.block([34.0, 0.0, -6.5], [14.0, 6.0, 4.0], 'd');
    // Three exhaust stacks down each side of the cowl, as one dark strip.
    for way in [-1.0, 1.0] {
        let (half, _, _, _) = interceptor_body_at(36.0);
        s.block([36.0, (half + 0.2) * way, 3.0], [12.0, 1.4, 1.4], 'a');
    }
    s
}

const TURBOPROP_WING: [(f32, f32, f32, f32); 5] = [
    (-88.0, 20.0, 14.0, 16.5),
    (-30.0, 26.0, 22.0, 17.0),
    (0.0, 27.0, 24.0, 17.0),
    (30.0, 26.0, 22.0, 17.0),
    (88.0, 20.0, 14.0, 16.5),
];
const TURBOPROP_TAIL: [(f32, f32, f32, f32); 3] =
    [(-30.0, -73.0, 11.0, 40.0), (0.0, -60.0, 20.0, 10.0), (30.0, -73.0, 11.0, 40.0)];
/// Where each of the turboprop's propellers is, from the box's middle.
const TURBOPROP_ENGINES: [f32; 2] = [-30.0, 30.0];

pub fn turboprop_shadow() -> Solid {
    shadow(
        "turboprop_shadow",
        "What casts the turboprop's shadow, drawn inside it at the same place: open\n\
         sheets, never seen.",
        &[(76.0, 7.0, -8.0, 7.0), (50.0, 12.0, -10.0, 10.0), (-28.0, 12.0, -10.0, 10.0), (-80.0, 1.5, 7.0, 11.0)],
        &[&TURBOPROP_WING, &TURBOPROP_TAIL],
        &[],
    )
}

pub fn turboprop() -> Solid {
    let mut s = Solid::new(
        "turboprop",
        "Round 5's regional turboprop, in a box 168 by 30 by 36: its origin the\n\
         box's middle, its wheels at -18, its hook at (-82, 0, -14), a propeller,\n\
         prop4, at (40, -30, 12) and at (40, 30, 12). Its high wing reaches 88\n\
         each way, over the crew's heads, and its tail is a V.",
    );
    // The fuselage, white, its nose dark, its tail swept up.
    s.banded(
        &[
            hull(84.0, 4.0, -5.0, 5.0, 1.5),
            hull(74.0, 10.0, -10.0, 10.0, 3.0),
            hull(56.0, 14.0, -13.0, 13.0, 4.0),
            hull(-30.0, 14.0, -13.0, 13.0, 4.0),
            hull(-66.0, 8.0, -3.0, 12.0, 2.5),
            hull(-84.0, 2.0, 7.0, 12.0, 1.0),
        ],
        &['a', 'e', 'e', 'e', 'e'],
    );
    // The windshield, and a blue band of windows down each side.
    s.loft(&[cabin(73.0, 10.5, 7.0, 5.0, 9.0), cabin(65.0, 12.5, 9.0, 6.0, 12.0)], 'a');
    for side in [-1.0, 1.0] {
        s.block([12.0, 13.9 * side, 4.0], [100.0, 0.8, 4.0], 'm');
    }
    // The high wing on the roof, and an engine under each half.
    wings(&mut s, &TURBOPROP_WING, 3.4, 'd');
    for y in TURBOPROP_ENGINES {
        nacelle(&mut s, (y, 12.0), (40.0, 0.0), 5.0, ('d', 'm'));
    }
    // The tail, a V of two blue halves and no fin.
    wings(&mut s, &TURBOPROP_TAIL, 3.0, 'm');
    // The main wheels in a pod on each side, and the nose wheel.
    for side in [-1.0, 1.0] {
        let y = 13.0 * side;
        s.loft(
            &[
                cabin(12.0, 2.5, 2.5, -14.0, -9.0).iter().map(|p| [p[0], p[1] + y, p[2]]).collect(),
                cabin(-12.0, 2.5, 2.5, -14.0, -9.0).iter().map(|p| [p[0], p[1] + y, p[2]]).collect(),
            ],
            'c',
        );
        wheel(&mut s, [0.0, y + 1.6 * side, -13.5], 4.5, 3.0);
    }
    wheel(&mut s, [62.0, 0.0, -15.0], 3.0, 2.4);
    s.beam([62.0, 0.0, -9.0], [62.0, 0.0, -14.0], 1.4, 1.4, 'b');
    hook(&mut s, [-60.0, 0.0, -4.0], [-82.0, 0.0, -14.0]);
    s
}

const CARGO_WING: [(f32, f32, f32, f32); 5] = [
    (-100.0, 18.0, 16.0, 21.0),
    (-40.0, 26.0, 30.0, 22.0),
    (0.0, 28.0, 34.0, 22.0),
    (40.0, 26.0, 30.0, 22.0),
    (100.0, 18.0, 16.0, 21.0),
];
const CARGO_TAIL: [(f32, f32, f32, f32); 2] = [(-36.0, -80.0, 19.0, 16.0), (36.0, -80.0, 19.0, 16.0)];
/// One of its two fins, which stand halfway out on its tailplane.
const CARGO_FIN: [(f32, f32); 4] = [(-76.0, 13.0), (-90.0, 50.0), (-103.0, 50.0), (-103.0, 13.0)];
const CARGO_FIN_Y: f32 = 19.0;
const CARGO_ENGINES: [f32; 4] = [-74.0, -36.0, 36.0, 74.0];

pub fn cargo_shadow() -> Solid {
    shadow(
        "cargo_shadow",
        "What casts the cargo plane's shadow, drawn inside it at the same place:\n\
         open sheets, never seen.",
        &[(96.0, 12.0, -14.0, 12.0), (60.0, 18.0, -15.0, 14.0), (-28.0, 18.0, -15.0, 14.0), (-100.0, 2.5, 13.0, 17.0)],
        &[&CARGO_WING, &CARGO_TAIL],
        &[(-CARGO_FIN_Y, &CARGO_FIN), (CARGO_FIN_Y, &CARGO_FIN)],
    )
}

pub fn cargo() -> Solid {
    let mut s = Solid::new(
        "cargo",
        "Round 6's cargo plane, in a box 212 by 40 by 46: its origin the box's\n\
         middle, its wheels at -23, its hook at (-103, 0, -16), four propellers,\n\
         prop4, at x 52 and z 17. Its high wing reaches 100 each way, just\n\
         clear of the island when it rolls down the middle, and its tail has two\n\
         fins.",
    );
    // A fat body, tan, with a dark radome and its tail swept up over the ramp.
    s.banded(
        &[
            hull(106.0, 8.0, -9.0, 7.0, 3.0),
            hull(94.0, 17.0, -18.0, 14.0, 5.0),
            hull(62.0, 20.0, -20.0, 19.0, 6.0),
            hull(-30.0, 20.0, -20.0, 19.0, 6.0),
            hull(-72.0, 13.0, -4.0, 18.0, 4.0),
            hull(-106.0, 3.0, 12.0, 18.0, 1.0),
        ],
        &['a', '3', '3', '3', '3'],
    );
    s.loft(&[cabin(93.0, 15.0, 11.0, 9.0, 15.0), cabin(84.0, 17.0, 13.0, 10.0, 18.5)], 'a');
    wings(&mut s, &CARGO_WING, 4.0, '3');
    for y in CARGO_ENGINES {
        nacelle(&mut s, (y, 17.0), (50.0, 14.0), 5.5, ('2', '1'));
    }
    for side in [-1.0, 1.0] {
        fin_at(&mut s, &CARGO_FIN, CARGO_FIN_Y * side, 2.6, '2');
    }
    wings(&mut s, &CARGO_TAIL, 2.2, '3');
    // A pod of main wheels on each side, and the nose wheel tucked under the
    // body.
    for side in [-1.0, 1.0] {
        s.block([0.0, 20.0 * side, -13.0], [52.0, 5.0, 12.0], '2');
        wheel(&mut s, [0.0, 21.0 * side, -17.5], 5.5, 4.0);
    }
    wheel(&mut s, [84.0, 0.0, -19.5], 3.5, 3.0);
    hook(&mut s, [-78.0, 0.0, -3.0], [-103.0, 0.0, -16.0]);
    s
}

const BOMBER_WING: [(f32, f32, f32, f32); 5] = [
    (-128.0, 16.0, 14.0, 13.0),
    (-60.0, 30.0, 32.0, 12.0),
    (0.0, 34.0, 40.0, 12.0),
    (60.0, 30.0, 32.0, 12.0),
    (128.0, 16.0, 14.0, 13.0),
];
const BOMBER_TAIL: [(f32, f32, f32, f32); 3] =
    [(-42.0, -94.0, 16.0, 10.0), (0.0, -86.0, 26.0, 10.0), (42.0, -94.0, 16.0, 10.0)];
const BOMBER_FIN: [(f32, f32); 4] = [(-94.0, 4.0), (-100.0, 34.0), (-112.0, 34.0), (-112.0, -2.0)];
const BOMBER_FIN_Y: f32 = 40.0;
/// The tall one between them, on the body.
const BOMBER_MIDDLE_FIN: [(f32, f32); 4] = [(-78.0, 13.0), (-98.0, 46.0), (-113.0, 46.0), (-113.0, 8.0)];
const BOMBER_ENGINES: [f32; 4] = [-84.0, -42.0, 42.0, 84.0];

pub fn bomber_shadow() -> Solid {
    shadow(
        "bomber_shadow",
        "What casts the bomber's shadow, drawn inside it at the same place: open\n\
         sheets, never seen.",
        &[(108.0, 11.0, -10.0, 10.0), (70.0, 16.0, -15.0, 15.0), (-40.0, 15.0, -13.0, 15.0), (-112.0, 2.0, 5.0, 11.0)],
        &[&BOMBER_WING, &BOMBER_TAIL],
        &[(-BOMBER_FIN_Y, &BOMBER_FIN), (BOMBER_FIN_Y, &BOMBER_FIN), (0.0, &BOMBER_MIDDLE_FIN)],
    )
}

pub fn bomber() -> Solid {
    let mut s = Solid::new(
        "bomber",
        "Round 7's bomber, in a box 236 by 40 by 42: its origin the box's middle,\n\
         its wheels at -21, its hook at (-113, 0, -12), four propellers, prop4,\n\
         at x 62 and z 8. Its wing reaches 128 each way, over the crew's heads\n\
         and not over the island, and its tail has three fins.",
    );
    // A silver body with a glass nose.
    s.banded(
        &[
            hull(118.0, 6.0, -6.0, 6.0, 2.0),
            hull(104.0, 15.0, -14.0, 14.0, 4.0),
            hull(70.0, 19.0, -17.0, 17.0, 5.0),
            hull(-40.0, 18.0, -15.0, 17.0, 5.0),
            hull(-90.0, 10.0, -6.0, 14.0, 3.0),
            hull(-116.0, 3.0, 4.0, 12.0, 1.0),
        ],
        &['o', 'd', 'd', 'd', 'd'],
    );
    // The flight deck's windows.
    s.loft(&[cabin(92.0, 13.0, 9.0, 12.0, 17.0), cabin(80.0, 15.0, 11.0, 13.0, 19.5)], 'a');
    wings(&mut s, &BOMBER_WING, 5.0, 'd');
    // The inner engines' cowls are red, and carry the main wheels.
    for y in BOMBER_ENGINES {
        if y.abs() < 60.0 {
            nacelle(&mut s, (y, 8.0), (60.0, 18.0), 6.0, ('b', 'r'));
        } else {
            let ring = |x: f32, r: f32| round(0, [x, y, 8.0], r, 6, 0.5);
            s.loft(&[ring(60.0, 5.5), ring(24.0, 4.0)], 'b');
        }
    }
    // The tailplane, a fin at each of its ends and a tall one between, red.
    wings(&mut s, &BOMBER_TAIL, 2.2, 'd');
    fin(&mut s, &BOMBER_MIDDLE_FIN, 2.6, 'r');
    for side in [-1.0, 1.0] {
        fin_at(&mut s, &BOMBER_FIN, BOMBER_FIN_Y * side, 2.4, 'r');
    }
    // A wheel under each inner engine, and the nose wheel.
    for y in [-42.0, 42.0] {
        wheel(&mut s, [30.0, y, -15.5], 5.5, 4.0);
        s.beam([30.0, y, 2.0], [30.0, y, -14.0], 2.0, 2.0, 'b');
    }
    wheel(&mut s, [96.0, 0.0, -17.5], 3.5, 3.0);
    hook(&mut s, [-92.0, 0.0, -4.0], [-113.0, 0.0, -12.0]);
    s
}

const AIRLINER_WING: [(f32, f32, f32, f32); 5] = [
    (-150.0, -40.0, 16.0, 4.0),
    (-56.0, 18.0, 46.0, -2.0),
    (0.0, 44.0, 66.0, -4.0),
    (56.0, 18.0, 46.0, -2.0),
    (150.0, -40.0, 16.0, 4.0),
];
const AIRLINER_TAIL: [(f32, f32, f32, f32); 3] =
    [(-46.0, -134.0, 13.0, 66.0), (0.0, -122.0, 26.0, 66.0), (46.0, -134.0, 13.0, 66.0)];
const AIRLINER_FIN: [(f32, f32); 4] = [(-98.0, 18.0), (-132.0, 66.0), (-146.0, 66.0), (-150.0, 16.0)];
/// Where each of the airliner's two jet engines is across, and its height.
const AIRLINER_ENGINES: [f32; 2] = [-60.0, 60.0];
const AIRLINER_ENGINE_Z: f32 = -13.0;

pub fn airliner_shadow() -> Solid {
    shadow(
        "airliner_shadow",
        "What casts the airliner's shadow, drawn inside it at the same place: open\n\
         sheets, never seen.",
        &[(136.0, 11.0, -12.0, 10.0), (110.0, 18.0, -15.0, 15.0), (-68.0, 18.0, -15.0, 15.0), (-146.0, 2.0, 11.0, 17.0)],
        &[&AIRLINER_WING, &AIRLINER_TAIL],
        &[(0.0, &AIRLINER_FIN)],
    )
}

/// A fuselage's ring of eight with a window band: its sides 3 and 5, over
/// each wall, in `band`, the rest in `skin`.
const fn walls(skin: char, band: char) -> [char; 8] {
    [skin, skin, skin, band, skin, band, skin, skin]
}

pub fn airliner() -> Solid {
    let mut s = Solid::new(
        "airliner",
        "Round 8's twin-jet airliner, the supercarrier's first plane, in a box 300\n\
         by 44 by 56: its origin the box's middle, its wheels at -28, no hook, its\n\
         tail's tie at (-148, 0, -20), a fan, jet_fan, in each engine's mouth at (50, -60, -13)\n\
         and (50, 60, -13). Its swept wing reaches 150 each way, over the crew's\n\
         heads, with an engine slung under each half, and its tail is a red T.",
    );
    // A long white body, a window band down each side and a dark nose.
    let band = walls('e', 'm');
    s.patched(
        &[
            hull(150.0, 4.0, -6.0, 6.0, 1.5),
            hull(138.0, 14.0, -16.0, 14.0, 4.0),
            hull(116.0, 20.0, -20.0, 20.0, 6.0),
            hull(-70.0, 20.0, -20.0, 20.0, 6.0),
            hull(-124.0, 11.0, -4.0, 19.0, 3.0),
            hull(-150.0, 3.0, 10.0, 18.0, 1.0),
        ],
        &[&['a'], &['e'], &band, &['e'], &['e']],
        'e',
    );
    s.loft(&[cabin(137.0, 13.0, 8.0, 4.0, 10.0), cabin(126.0, 16.5, 11.0, 6.0, 15.0)], 'a');
    wings(&mut s, &AIRLINER_WING, 5.0, 'd');
    for y in AIRLINER_ENGINES {
        nacelle(&mut s, (y, AIRLINER_ENGINE_Z), (54.0, 14.0), 8.0, ('e', 'c'));
        s.block([32.0, y, -4.5], [22.0, 2.0, 6.0], 'd');
    }
    fin(&mut s, &AIRLINER_FIN, 3.0, 'r');
    wings(&mut s, &AIRLINER_TAIL, 2.4, 'e');
    // Two wide wheels under the wing's root, and the nose wheel.
    for side in [-1.0, 1.0] {
        wheel(&mut s, [-4.0, 16.0 * side, -23.5], 4.5, 7.0);
        s.beam([-4.0, 16.0 * side, -12.0], [-4.0, 16.0 * side, -22.0], 2.0, 2.0, 'b');
    }
    wheel(&mut s, [118.0, 0.0, -24.5], 3.5, 3.0);
    s.beam([118.0, 0.0, -16.0], [118.0, 0.0, -23.0], 1.6, 1.6, 'b');
    s
}

const JUMBO_WING: [(f32, f32, f32, f32); 5] = [
    (-190.0, -70.0, 20.0, 6.0),
    (-68.0, 8.0, 58.0, -2.0),
    (0.0, 52.0, 84.0, -4.0),
    (68.0, 8.0, 58.0, -2.0),
    (190.0, -70.0, 20.0, 6.0),
];
const JUMBO_TAIL: [(f32, f32, f32, f32); 3] =
    [(-64.0, -152.0, 18.0, 12.0), (0.0, -130.0, 40.0, 10.0), (64.0, -152.0, 18.0, 12.0)];
const JUMBO_FIN: [(f32, f32); 4] = [(-120.0, 20.0), (-160.0, 82.0), (-176.0, 82.0), (-180.0, 18.0)];
/// Where each of the jumbo's four engines is across, how far ahead its mouth
/// is, and its height.
const JUMBO_ENGINES: [(f32, f32); 4] = [(-124.0, 4.0), (-64.0, 42.0), (64.0, 42.0), (124.0, 4.0)];
const JUMBO_ENGINE_Z: f32 = -16.0;

pub fn jumbo_shadow() -> Solid {
    shadow(
        "jumbo_shadow",
        "What casts the jumbo's shadow, drawn inside it at the same place: open\n\
         sheets, never seen.",
        &[(160.0, 14.0, -16.0, 10.0), (128.0, 24.0, -17.0, 14.0), (-90.0, 24.0, -17.0, 14.0), (-176.0, 2.0, 13.0, 21.0)],
        &[&JUMBO_WING, &JUMBO_TAIL],
        &[(0.0, &JUMBO_FIN)],
    )
}

pub fn jumbo() -> Solid {
    let mut s = Solid::new(
        "jumbo",
        "Round 9's jumbo jet, the largest plane, in a box 360 by 56 by 68: its\n\
         origin the box's middle, its wheels at -34, no hook, its tail's tie at (-178, 0, -24),\n\
         a fan, jet_fan, in each of its four engines' mouths, at z -16. Its swept\n\
         wing reaches 190 each way, wider than the carrier's deck, and it has\n\
         two humps, one behind the nose and one behind the wing's root.",
    );
    let band = walls('e', 'm');
    s.patched(
        &[
            hull(180.0, 5.0, -8.0, 6.0, 2.0),
            hull(164.0, 18.0, -22.0, 18.0, 5.0),
            hull(136.0, 26.0, -26.0, 32.0, 8.0),
            hull(80.0, 26.0, -26.0, 32.0, 8.0),
            hull(42.0, 26.0, -26.0, 22.0, 7.0),
            hull(0.0, 26.0, -26.0, 34.0, 8.0),
            hull(-52.0, 26.0, -26.0, 34.0, 8.0),
            hull(-96.0, 26.0, -26.0, 22.0, 7.0),
            hull(-150.0, 14.0, -6.0, 22.0, 3.0),
            hull(-180.0, 3.0, 12.0, 22.0, 1.0),
        ],
        &[&['a'], &['e'], &band, &['e'], &['e'], &band, &['e'], &['e'], &['e']],
        'e',
    );
    s.loft(&[cabin(163.0, 12.0, 8.0, 14.0, 21.5), cabin(150.0, 16.0, 11.0, 20.0, 29.5)], 'a');
    wings(&mut s, &JUMBO_WING, 6.0, 'd');
    for (y, mouth) in JUMBO_ENGINES {
        nacelle(&mut s, (y, JUMBO_ENGINE_Z), (mouth + 2.0, mouth - 36.0), 8.0, ('e', 'c'));
    }
    fin(&mut s, &JUMBO_FIN, 3.2, 'm');
    wings(&mut s, &JUMBO_TAIL, 2.8, 'e');
    // Two broad bogies under the body, and the nose wheel.
    for side in [-1.0, 1.0] {
        wheel(&mut s, [-6.0, 20.0 * side, -29.0], 5.0, 12.0);
    }
    wheel(&mut s, [140.0, 0.0, -30.0], 4.0, 4.0);
    s
}

const PUSHER_LOWER: [(f32, f32, f32, f32); 2] = [(-44.0, 24.0, 18.0, -5.0), (44.0, 24.0, 18.0, -5.0)];
const PUSHER_UPPER: [(f32, f32, f32, f32); 2] = [(-44.0, 24.0, 18.0, 13.0), (44.0, 24.0, 18.0, 13.0)];
const PUSHER_CANARD: [(f32, f32, f32, f32); 2] = [(-17.0, 46.0, 11.0, 0.0), (17.0, 46.0, 11.0, 0.0)];
/// One of its two rudders.
const PUSHER_FIN: [(f32, f32); 4] = [(-35.0, -4.0), (-36.0, 13.0), (-46.0, 13.0), (-46.0, -4.0)];
const PUSHER_FIN_Y: f32 = 5.0;

pub fn pusher_shadow() -> Solid {
    shadow(
        "pusher_shadow",
        "What casts the pusher's shadow, drawn inside it at the same place: open\n\
         sheets, never seen.",
        &[(18.0, 2.5, -3.5, 0.5), (10.0, 2.5, -3.5, 0.5)],
        &[&PUSHER_LOWER, &PUSHER_UPPER, &PUSHER_CANARD],
        &[(-PUSHER_FIN_Y, &PUSHER_FIN), (PUSHER_FIN_Y, &PUSHER_FIN)],
    )
}

pub fn pusher() -> Solid {
    let mut s = Solid::new(
        "pusher",
        "The pusher, after the first planes and none of them: an open frame in a\n\
         box 92 by 22 by 24, its origin the box's middle, its skids at -12, its\n\
         hook at (-44, 0, -7), a propeller, prop2, behind its wings at\n\
         (1, -17, 4) and (1, 17, 4), and its small wing in front. Its wings\n\
         reach 44 each way.",
    );
    wings(&mut s, &PUSHER_LOWER, 1.8, 'j');
    wings(&mut s, &PUSHER_UPPER, 1.8, 'j');
    // The struts between the wings.
    for y in [-40.0, -14.0, 14.0, 40.0] {
        for x in [20.0, 9.0] {
            s.beam([x, y, -5.0], [x, y, 13.0], 1.2, 1.2, '2');
        }
    }
    // The skids, and what holds the small wing out ahead of them.
    for side in [-1.0, 1.0] {
        s.beam([-6.0, 9.0 * side, -11.3], [34.0, 9.0 * side, -11.3], 1.4, 1.4, '1');
        s.beam([12.0, 9.0 * side, -11.0], [12.0, 9.0 * side, -5.0], 1.1, 1.1, '2');
        s.beam([33.0, 9.0 * side, -11.0], [41.0, 7.0 * side, 0.0], 1.1, 1.1, '2');
        s.beam([21.0, 7.0 * side, 12.5], [41.0, 7.5 * side, 0.6], 1.1, 1.1, '2');
        // The booms back to the rudders.
        s.beam([8.0, 7.0 * side, -5.0], [-40.0, 5.0 * side, -2.0], 1.1, 1.1, '2');
        s.beam([8.0, 7.0 * side, 13.0], [-40.0, 5.0 * side, 9.0], 1.1, 1.1, '2');
        fin_at(&mut s, &PUSHER_FIN, PUSHER_FIN_Y * side, 1.2, 'w');
    }
    wings(&mut s, &PUSHER_CANARD, 1.6, 'w');
    // A bar between the rudders, and the hook under it.
    s.beam([-38.0, -4.6, -3.0], [-38.0, 4.6, -3.0], 1.1, 1.1, '2');
    s.beam([-38.0, 0.0, -3.0], [-44.0, 0.0, -7.0], 1.6, 1.6, 'a');
    // The engine in the middle, and the pilot lying flat beside it.
    s.block([14.0, 0.0, -1.5], [9.0, 6.0, 5.0], 'b');
    s.block([13.0, -7.5, -2.4], [15.0, 5.0, 3.4], 'm');
    s.block([22.8, -7.5, -1.2], [4.2, 4.2, 4.2], '1');
    s
}

const HOPPER_WING: [(f32, f32, f32, f32); 3] = [(-42.0, 25.0, 15.0, 7.0), (0.0, 28.0, 20.0, 5.0), (42.0, 25.0, 15.0, 7.0)];
const HOPPER_TAIL: [(f32, f32, f32, f32); 3] = [(-16.0, -33.0, 9.0, 3.5), (0.0, -30.0, 13.0, 3.5), (16.0, -33.0, 9.0, 3.5)];
const HOPPER_FIN: [(f32, f32); 4] = [(-38.0, 0.0), (-40.0, 15.0), (-47.0, 15.0), (-47.0, 0.0)];

pub fn hopper_shadow() -> Solid {
    shadow(
        "hopper_shadow",
        "What casts the hopper's shadow, drawn inside it at the same place: open\n\
         sheets, never seen.",
        &[(38.0, 4.0, -3.0, 5.0), (20.0, 4.5, -4.0, 6.0), (-3.0, 3.5, -3.0, 5.0)],
        &[&HOPPER_WING, &HOPPER_TAIL],
        &[(0.0, &HOPPER_FIN)],
    )
}

pub fn hopper() -> Solid {
    let mut s = Solid::new(
        "hopper",
        "The hopper, a monoplane after the first to cross a sea and none of them,\n\
         in a box 92 by 20 by 26: its origin the box's middle, its wheels at -13,\n\
         its hook at (-44, 0, -8), its propeller, prop2, at (46, 0, 1). Its\n\
         one wing reaches 42 each way, and its tail is a bare frame.",
    );
    s.loft(&[hull(41.0, 6.0, -5.0, 7.0, 2.0), hull(20.0, 6.5, -6.0, 8.0, 2.0), hull(-4.0, 5.0, -5.0, 7.0, 2.0)], 'n');
    s.loft(&[round(0, [40.0, 0.0, 1.0], 7.4, 8, 0.5), round(0, [46.0, 0.0, 1.0], 5.6, 8, 0.5)], 'c');
    // The bare frame behind it: four rails in to the tail, and a square of
    // bars between them.
    for side in [-1.0, 1.0] {
        s.beam([-3.0, 4.0 * side, 5.5], [-46.0, 1.3 * side, 4.5], 1.1, 1.1, '3');
        s.beam([-3.0, 4.0 * side, -3.5], [-46.0, 1.3 * side, 1.0], 1.1, 1.1, '3');
        s.beam([-22.0, 2.8 * side, -1.6], [-22.0, 2.8 * side, 5.0], 0.9, 0.9, '3');
        // The posts over the cockpit, leaning together.
        s.beam([17.0, 4.0 * side, 7.0], [17.0, 0.9 * side, 19.0], 1.1, 1.1, '2');
        wheel(&mut s, [24.0, 12.0 * side, -7.5], 5.5, 2.4);
        s.beam([25.0, 4.5 * side, -4.0], [24.0, 10.4 * side, -7.5], 1.3, 1.3, 'b');
    }
    s.beam([-22.0, -2.6, 5.05], [-22.0, 2.6, 5.05], 0.9, 0.9, '3');
    s.beam([-22.0, -2.6, -1.5], [-22.0, 2.6, -1.5], 0.9, 0.9, '3');
    s.beam([24.0, -10.6, -7.5], [24.0, 10.6, -7.5], 1.1, 1.1, 'b');
    wings(&mut s, &HOPPER_WING, 2.0, 'j');
    wings(&mut s, &HOPPER_TAIL, 1.4, 'j');
    fin(&mut s, &HOPPER_FIN, 1.4, 'n');
    hook(&mut s, [-35.0, 0.0, 1.0], [-44.0, 0.0, -8.0]);
    // The pilot, more out of it than in.
    s.block([3.0, 0.0, 9.4], [5.0, 6.0, 5.0], '0');
    s.block([3.0, 0.0, 14.2], [4.4, 4.4, 4.4], '2');
    s
}

const TRIPLANE_LOWER: [(f32, f32, f32, f32); 2] = [(-30.0, 20.0, 14.0, -6.5), (30.0, 20.0, 14.0, -6.5)];
/// The middle wing is the longest, where a real one's is not.
const TRIPLANE_MIDDLE: [(f32, f32, f32, f32); 2] = [(-41.0, 22.0, 14.0, 4.5), (41.0, 22.0, 14.0, 4.5)];
const TRIPLANE_UPPER: [(f32, f32, f32, f32); 2] = [(-34.0, 25.0, 15.0, 17.5), (34.0, 25.0, 15.0, 17.5)];
const TRIPLANE_TAIL: [(f32, f32, f32, f32); 3] = [(-15.0, -33.0, 9.0, 5.0), (0.0, -29.0, 14.0, 5.0), (15.0, -33.0, 9.0, 5.0)];
const TRIPLANE_FIN: [(f32, f32); 4] = [(-29.0, 6.0), (-37.0, 19.0), (-45.0, 19.0), (-45.0, 2.0)];

pub fn triplane_shadow() -> Solid {
    shadow(
        "triplane_shadow",
        "What casts the triplane's shadow, drawn inside it at the same place: open\n\
         sheets, never seen.",
        &[(36.0, 4.5, -3.5, 6.5), (14.0, 5.5, -4.5, 8.0), (-10.0, 4.5, -3.5, 7.5), (-41.0, 1.0, 2.5, 5.5)],
        &[&TRIPLANE_LOWER, &TRIPLANE_MIDDLE, &TRIPLANE_UPPER, &TRIPLANE_TAIL],
        &[(0.0, &TRIPLANE_FIN)],
    )
}

pub fn triplane() -> Solid {
    let mut s = Solid::new(
        "triplane",
        "The triplane, a stubby fighter of no real type, in a box 88 by 22 by 28:\n\
         its origin the box's middle, its wheels at -14, its hook at\n\
         (-42, 0, -9), its propeller, prop2, at (44, 0, 1.5). The middle of its\n\
         three wings is the longest and reaches 41 each way.",
    );
    s.loft(
        &[
            hull(38.0, 7.0, -5.5, 8.5, 3.0),
            hull(14.0, 7.5, -6.5, 10.0, 3.0),
            hull(-10.0, 6.5, -5.5, 9.5, 3.0),
            hull(-43.0, 1.5, 1.5, 6.5, 1.0),
        ],
        'n',
    );
    s.loft(&[round(0, [37.0, 0.0, 1.5], 8.2, 8, 0.5), round(0, [44.0, 0.0, 1.5], 7.0, 8, 0.5)], 'h');
    wings(&mut s, &TRIPLANE_LOWER, 2.4, 'n');
    wings(&mut s, &TRIPLANE_MIDDLE, 2.4, 'j');
    wings(&mut s, &TRIPLANE_UPPER, 2.4, 'n');
    for side in [-1.0, 1.0] {
        // One broad strut a side through all three, and a short one inside.
        s.beam([14.0, 26.0 * side, -6.5], [17.0, 26.0 * side, 17.5], 1.4, 4.0, '2');
        s.beam([18.0, 5.0 * side, 8.0], [18.0, 6.0 * side, 17.0], 1.2, 1.2, '2');
        wheel(&mut s, [20.0, 10.5 * side, -9.0], 5.0, 2.6);
        s.beam([21.0, 5.0 * side, -5.0], [20.0, 8.6 * side, -9.0], 1.4, 1.4, 'b');
    }
    s.beam([20.0, -9.4, -9.0], [20.0, 9.4, -9.0], 1.2, 1.2, 'b');
    wings(&mut s, &TRIPLANE_TAIL, 1.6, 'j');
    fin(&mut s, &TRIPLANE_FIN, 1.6, 'h');
    hook(&mut s, [-33.0, 0.0, 0.0], [-42.0, 0.0, -9.0]);
    s.block([0.0, 0.0, 9.6], [10.0, 8.0, 1.2], 'a');
    s.block([-1.0, 0.0, 12.4], [5.0, 5.0, 5.0], '1');
    s
}

const RACER_WING: [(f32, f32, f32, f32); 3] = [(-50.0, 13.0, 13.0, -1.0), (0.0, 25.0, 27.0, -7.0), (50.0, 13.0, 13.0, -1.0)];
const RACER_TAIL: [(f32, f32, f32, f32); 3] = [(-19.0, -46.0, 9.0, 4.5), (0.0, -41.0, 14.0, 4.5), (19.0, -46.0, 9.0, 4.5)];
const RACER_FIN: [(f32, f32); 4] = [(-37.0, 7.0), (-51.0, 25.0), (-57.0, 25.0), (-57.0, 2.0)];

pub fn racer_shadow() -> Solid {
    shadow(
        "racer_shadow",
        "What casts the racer's shadow, drawn inside it at the same place: open\n\
         sheets, never seen.",
        &[(45.0, 3.5, -3.5, 5.5), (24.0, 5.5, -5.5, 7.0), (-8.0, 5.0, -4.5, 7.5), (-53.0, 1.0, 2.0, 5.0)],
        &[&RACER_WING, &RACER_TAIL],
        &[(0.0, &RACER_FIN)],
    )
}

pub fn racer() -> Solid {
    let mut s = Solid::new(
        "racer",
        "The racer, a long-nosed fighter of no real type sold off to race, in a\n\
         box 112 by 26 by 28: its origin the box's middle, its wheels at -14, its\n\
         hook at (-54, 0, -9), its propeller, prop3, at (55, 0, 1.5). Its wing\n\
         reaches 50 each way, and its scoop is on its back.",
    );
    // Cream, with an orange nose and an orange stripe behind the cockpit.
    s.banded(
        &[
            hull(48.0, 5.0, -4.0, 7.0, 2.0),
            hull(34.0, 6.5, -6.0, 8.0, 2.5),
            hull(18.0, 7.5, -7.5, 9.0, 3.0),
            hull(-14.0, 6.5, -6.0, 9.0, 3.0),
            hull(-24.0, 5.0, -4.0, 8.2, 2.5),
            hull(-55.0, 1.5, 1.0, 6.0, 1.0),
        ],
        &['w', 'j', 'j', 'w', 'j'],
    );
    s.loft(&[round(0, [47.0, 0.0, 1.5], 4.9, 6, 0.5), round(0, [55.0, 0.0, 1.5], 2.4, 6, 0.5)], 'b');
    s.loft(&[cabin(17.0, 4.2, 3.2, 8.4, 9.2), cabin(9.0, 4.8, 3.2, 8.6, 15.5), cabin(-4.0, 4.4, 3.0, 8.4, 14.5)], 'o');
    // The scoop, on its back where a real one's is under its belly.
    s.loft(&[cabin(-6.5, 3.4, 2.6, 8.2, 14.0), cabin(-28.0, 2.2, 1.4, 7.4, 8.6)], 'b');
    wings(&mut s, &RACER_WING, 3.0, 'j');
    for side in [-1.0, 1.0] {
        wings(&mut s, &[(43.0 * side, 15.0, 15.8, -1.8), (50.6 * side, 13.2, 13.4, -0.9)], 3.6, 'w');
        let y = 18.0 * side;
        wheel(&mut s, [19.0, y, -9.0], 5.0, 3.0);
        s.beam([19.0, y - 2.6 * side, -4.0], [19.0, y - 2.6 * side, -9.0], 1.6, 1.6, 'b');
    }
    wings(&mut s, &RACER_TAIL, 1.8, 'j');
    fin(&mut s, &RACER_FIN, 1.8, 'w');
    hook(&mut s, [-42.0, 0.0, 0.0], [-54.0, 0.0, -9.0]);
    s
}

const HEAVY_WING: [(f32, f32, f32, f32); 5] = [
    (-99.0, 18.0, 17.0, 13.0),
    (-54.0, 28.0, 30.0, 11.5),
    (0.0, 32.0, 37.0, 11.0),
    (54.0, 28.0, 30.0, 11.5),
    (99.0, 18.0, 17.0, 13.0),
];
/// Halfway up its fin.
const HEAVY_TAIL: [(f32, f32, f32, f32); 3] = [(-39.0, -90.0, 16.0, 30.0), (0.0, -83.0, 24.0, 28.0), (39.0, -90.0, 16.0, 30.0)];
const HEAVY_FIN: [(f32, f32); 4] = [(-62.0, 14.0), (-90.0, 50.0), (-107.0, 50.0), (-107.0, 6.0)];
const HEAVY_ENGINES: [f32; 4] = [-74.0, -38.0, 38.0, 74.0];

pub fn heavy_shadow() -> Solid {
    shadow(
        "heavy_shadow",
        "What casts the heavy bomber's shadow, drawn inside it at the same place:\n\
         open sheets, never seen.",
        &[(100.0, 10.0, -9.0, 9.0), (64.0, 14.0, -14.0, 14.0), (-36.0, 13.0, -12.0, 14.0), (-106.0, 2.0, 4.0, 10.0)],
        &[&HEAVY_WING, &HEAVY_TAIL],
        &[(0.0, &HEAVY_FIN)],
    )
}

pub fn heavy() -> Solid {
    let mut s = Solid::new(
        "heavy",
        "The heavy bomber, an old one of no real type, in a box 222 by 40 by 44:\n\
         its origin the box's middle, its wheels at -22, its hook at\n\
         (-107, 0, -13), four propellers, prop4, at x 56 and z 8. Its wing\n\
         reaches 99 each way, over the crew's heads and clear of the island\n\
         when it rolls down the middle, and its tailplane is\n\
         halfway up its fin.",
    );
    // An earth-brown body with a glass nose.
    s.banded(
        &[
            hull(111.0, 6.0, -6.0, 6.0, 2.0),
            hull(98.0, 14.0, -13.0, 13.0, 4.0),
            hull(64.0, 17.0, -16.0, 16.0, 5.0),
            hull(-36.0, 16.0, -14.0, 16.0, 5.0),
            hull(-84.0, 9.0, -5.0, 14.0, 3.0),
            hull(-109.0, 3.0, 3.0, 11.0, 1.0),
        ],
        &['o', '2', '2', '2', '2'],
    );
    s.loft(&[cabin(84.0, 12.0, 8.0, 12.0, 17.0), cabin(72.0, 14.0, 10.0, 13.0, 20.5)], 'a');
    wings(&mut s, &HEAVY_WING, 5.0, '2');
    for y in HEAVY_ENGINES {
        let ring = |x: f32, r: f32| round(0, [x, y, 8.0], r, 6, 0.5);
        if y.abs() < 60.0 {
            s.banded(&[ring(56.0, 4.6), ring(53.0, 5.8), ring(18.0, 3.6)], &['h', 'b']);
        } else {
            s.loft(&[ring(56.0, 5.4), ring(22.0, 3.8)], 'b');
        }
    }
    wings(&mut s, &HEAVY_TAIL, 2.2, '2');
    fin(&mut s, &HEAVY_FIN, 2.6, 'h');
    // One glass turret on its back.
    s.loft(&[round(2, [10.0, 0.0, 15.5], 6.5, 6, 0.0), round(2, [10.0, 0.0, 21.0], 3.8, 6, 0.0)], 'o');
    for y in [-38.0, 38.0] {
        wheel(&mut s, [30.0, y, -16.5], 5.5, 4.0);
        s.beam([30.0, y, 3.0], [30.0, y, -15.0], 2.0, 2.0, 'b');
    }
    wheel(&mut s, [90.0, 0.0, -18.5], 3.5, 3.0);
    hook(&mut s, [-86.0, 0.0, -3.0], [-107.0, 0.0, -13.0]);
    s
}

/// The fan in a jet engine's mouth: a hub and a ring of short blades,
/// turning about x.
pub fn jet_fan() -> Solid {
    prop(
        "jet_fan",
        "The fan in a jet engine's mouth, 13 across, eight short blades round a\n\
         hub, turning about x through its origin, the back of its hub.",
        8,
        6.5,
    )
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

pub fn prop4() -> Solid {
    prop(
        "prop4",
        "A propeller of four blades, 32 across, for an engine on a wing, turning\n\
         about x through its origin, the back of its hub.",
        4,
        16.0,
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
        interceptor(),
        interceptor_shadow(),
        interceptor_trim(),
        turboprop(),
        turboprop_shadow(),
        cargo(),
        cargo_shadow(),
        bomber(),
        bomber_shadow(),
        airliner(),
        airliner_shadow(),
        jumbo(),
        jumbo_shadow(),
        pusher(),
        pusher_shadow(),
        hopper(),
        hopper_shadow(),
        triplane(),
        triplane_shadow(),
        racer(),
        racer_shadow(),
        heavy(),
        heavy_shadow(),
        prop2(),
        prop3(),
        prop4(),
        jet_fan(),
    ]
}
