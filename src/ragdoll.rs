//! The player as drawn (decision 2 in docs/design.md): a figure of six boxes,
//! a vest, a helmet, two arms and two legs. Standing, it is turned the way the
//! player faces and walks as the capsule moves: the legs stride and the arms
//! swing by its [`Gait`], it leans the way it goes and hops between steps.
//! Limp, it is a ragdoll: the vest follows the
//! capsule that lies and tumbles in the state, and the helmet, the arms and the
//! legs hang from it on joints and flop, in a world of their own with the deck
//! and the island to land on. That world is a decoration, the engine's `Decor`
//! (its A171): the state hands it the capsule's pose each tick and draws it,
//! and reads nothing of it. The gait is a decoration too. What lines pull on
//! and the plane hits is still the capsule.

use std::f32::consts::TAU;

use engine::prelude::*;
use engine::trig::sin_cos;
use physics::prelude::*;

use crate::{Tuning, DARK, DECK_BOX, ISLAND_BOX, PAINT, UNITS_PER_METER, VEST};

/// A part of the figure: its body's id in the ragdoll's world, where its
/// middle is in the capsule's own frame (x the way it faces, z up, the
/// capsule's middle at 0), its size, its color, and its tag in the draw list.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Part {
    pub id: u32,
    pub at: Vec3,
    pub size: Vec3,
    pub color: Color,
    pub tag: &'static str,
}

const TORSO: u32 = 1;
const HEAD: u32 = 2;
/// The arms' bodies, which hang free.
pub const ARMS: [u32; 2] = [3, 4];
const LEGS: [u32; 2] = [5, 6];
const DECK: u32 = 10;
const ISLAND: u32 = 11;

/// The figure, standing in a capsule 20 high. Each part leaves a gap of half a
/// unit to the vest, so a part that swings on a hinge does not start inside it.
pub const PARTS: [Part; 6] = [
    Part {
        id: TORSO,
        at: vec3(0.0, 0.0, 0.0),
        size: vec3(6.0, 9.0, 9.0),
        color: VEST,
        tag: "player",
    },
    Part {
        id: HEAD,
        at: vec3(0.0, 0.0, 7.5),
        size: vec3(6.0, 6.0, 5.0),
        color: PAINT,
        tag: "player",
    },
    Part {
        id: ARMS[0],
        at: vec3(0.0, -6.25, 0.5),
        size: vec3(2.5, 2.5, 8.0),
        color: VEST,
        tag: "arm",
    },
    Part {
        id: ARMS[1],
        at: vec3(0.0, 6.25, 0.5),
        size: vec3(2.5, 2.5, 8.0),
        color: VEST,
        tag: "arm",
    },
    Part {
        id: LEGS[0],
        at: vec3(0.0, -2.25, -7.25),
        size: vec3(3.0, 3.0, 5.0),
        color: DARK,
        tag: "leg",
    },
    Part {
        id: LEGS[1],
        at: vec3(0.0, 2.25, -7.25),
        size: vec3(3.0, 3.0, 5.0),
        color: DARK,
        tag: "leg",
    },
];

/// Where the head nods and the legs swing, about the figure's own y, and how
/// far each way, radians; and where the arms hang free from the shoulders.
const NECK: Vec3 = vec3(0.0, 0.0, 4.75);
const NOD: (f32, f32) = (-0.7, 0.7);
const HIPS: [Vec3; 2] = [vec3(0.0, -2.25, -4.75), vec3(0.0, 2.25, -4.75)];
const STRIDE: (f32, f32) = (-1.4, 1.4);
const SHOULDERS: [Vec3; 2] = [vec3(0.0, -5.75, 4.0), vec3(0.0, 5.75, 4.0)];

/// How high the soles are when the figure stands, in the capsule's frame.
const SOLES: f32 = -9.75;
/// The share of the way to the pace it walks at that the gait takes each tick,
/// the most the legs turn through their cycle in one tick, radians, so a
/// figure dragged fast does not look to stride backward, and how far the legs
/// part and the arms lift when it steps sideways, as a share of the swing.
const EASE: f32 = 0.25;
const MOST_TURN: f32 = 1.2;
const PART: f32 = 0.5;
const LIFT: f32 = 0.3;

/// How the standing figure walks: where the legs are in their cycle, radians,
/// and its pace, the way the capsule goes over the deck in the figure's own
/// frame (x ahead, y to its side) as a share of the walking speed, eased. It
/// is a decoration: the state hands it the capsule's velocity each tick, and
/// nothing reads it but the drawing.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Gait {
    pub phase: f32,
    pub pace: Vec2,
}

impl Gait {
    /// Standing still.
    pub const STILL: Gait = Gait {
        phase: 0.0,
        pace: Vec2::ZERO,
    };

    /// One tick: the legs turn by the ground covered, a cycle each
    /// `tuning.stride`, and the pace eases to `going`, the capsule's velocity
    /// over the deck in the figure's frame.
    pub fn step(&mut self, going: Vec2, tuning: &Tuning) {
        let speed = going.length();
        let turn = speed * DT / tuning.stride.max(1.0) * TAU;
        self.phase = (self.phase + turn.min(MOST_TURN)).rem_euclid(TAU);
        let share = speed / tuning.walk_speed.max(1.0);
        let wanted = if share > 1.0 { going / speed } else { going / tuning.walk_speed.max(1.0) };
        self.pace = self.pace + (wanted - self.pace) * EASE;
    }

    /// The legs' swing now, −1 to 1, and how far the figure is between two
    /// steps, 0 with its legs apart to 1 as they pass.
    fn stride(&self) -> (f32, f32) {
        let (sin, cos) = sin_cos(self.phase);
        (sin, cos * cos)
    }
}

/// The figure standing at `pos`, turned by `turn`, as `gait` has it walking:
/// each part with where its middle is and how it is turned. The legs stride
/// about the hips and the arms swing about the shoulders, each arm against
/// its side's leg; going sideways the legs part and close and the arms lift.
/// The whole of it leans about its soles the way it goes, and is set down so
/// its lowest sole is on the deck with its legs apart, and hops as they pass.
pub fn standing(pos: Vec3, turn: Turn3, gait: &Gait, tuning: &Tuning) -> [(Part, Vec3, Turn3); 6] {
    let (swing, between) = gait.stride();
    let (ahead, aside) = (gait.pace.x * swing, gait.pace.y.abs() * (1.0 - between));
    let pace = gait.pace.length();
    let lean = if pace > 1e-4 {
        Turn3::about(vec3(-gait.pace.y, gait.pace.x, 0.0), tuning.walk_lean * pace)
    } else {
        Turn3::NONE
    };
    let soles = vec3(0.0, 0.0, SOLES);
    let along = vec3(0.0, 1.0, 0.0);
    let across = vec3(1.0, 0.0, 0.0);
    let posed = PARTS.map(|part| {
        // A part on the figure's +y side steps and lifts out toward +y.
        let out = part.at.y.signum();
        let limb = |pivots: [Vec3; 2], ids: [u32; 2], most: f32, lift: f32| {
            let index = usize::from(part.id == ids[1]);
            // The first of a pair swings back as the second swings ahead.
            let side = if index == 0 { 1.0 } else { -1.0 };
            let swung = Turn3::about(across, out * most * lift * aside)
                * Turn3::about(along, side * most * ahead);
            (pivots[index], swung)
        };
        let (pivot, swung) = if LEGS.contains(&part.id) {
            limb(HIPS, LEGS, tuning.leg_swing, PART)
        } else if ARMS.contains(&part.id) {
            limb(SHOULDERS, [ARMS[1], ARMS[0]], tuning.arm_swing, LIFT)
        } else {
            (part.at, Turn3::NONE)
        };
        let at = pivot + swung.apply(part.at - pivot);
        (part, soles + lean.apply(at - soles), lean * swung)
    });
    let lowest = posed
        .iter()
        .filter(|(part, ..)| LEGS.contains(&part.id))
        .map(|(part, at, turned)| lowest_corner(*at, part.size, *turned))
        .fold(f32::INFINITY, f32::min);
    let up = vec3(0.0, 0.0, SOLES - lowest + tuning.walk_hop * pace * between);
    posed.map(|(part, at, turned)| (part, pos + turn.apply(at + up), turn * turned))
}

/// How low the lowest corner of a box is, its middle at `at`, turned.
fn lowest_corner(at: Vec3, size: Vec3, turn: Turn3) -> f32 {
    let mut lowest = f32::INFINITY;
    for corner in 0..8u32 {
        let sign = |bit: u32| if corner >> bit & 1 == 0 { -0.5 } else { 0.5 };
        let corner = vec3(size.x * sign(0), size.y * sign(1), size.z * sign(2));
        lowest = lowest.min(at.z + turn.apply(corner).z);
    }
    lowest
}

/// The capsule as the state has it: where its middle is, its turn, and its
/// velocity.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pose {
    pub pos: Vec3,
    pub turn: Turn3,
    pub vel: Vec3,
}

/// The ragdoll of a player lying limp.
pub struct Ragdoll {
    physics: Physics3,
    /// The step the limp it was laid for began at.
    pub laid_for: u32,
}

impl Ragdoll {
    /// The figure as it stands in `pose`, each limb moving with it, the vest
    /// a body that follows the capsule and the rest hung from it.
    pub fn laid(gravity: f32, limp_at: u32, pose: Pose) -> Ragdoll {
        let mut physics = Physics3::new(UNITS_PER_METER, vec3(0.0, 0.0, -gravity));
        for (id, (center, size)) in [(DECK, DECK_BOX), (ISLAND, ISLAND_BOX)] {
            physics.add(id, NewBody3::fixed(Shape3::Box { size }, center));
        }
        let place = |at: Vec3| pose.pos + pose.turn.apply(at);
        for part in PARTS {
            let shape = Shape3::Box { size: part.size };
            let body = if part.id == TORSO {
                NewBody3::moving(shape, place(part.at))
            } else {
                NewBody3::dynamic(shape, place(part.at))
                    .velocity(pose.vel)
                    .damping(0.3, 1.5)
                    .friction(0.6)
            };
            physics.add(part.id, body.turn(pose.turn));
        }
        let across = pose.turn.apply(vec3(0.0, 1.0, 0.0));
        physics.hinge(HEAD, Some(TORSO), place(NECK), across, Some(NOD));
        for (leg, hip) in LEGS.into_iter().zip(HIPS) {
            physics.hinge(leg, Some(TORSO), place(hip), across, Some(STRIDE));
        }
        for (index, (arm, shoulder)) in ARMS.into_iter().zip(SHOULDERS).enumerate() {
            physics.join(index as u32, NewJoint3::ball(arm, Some(TORSO), place(shoulder)));
        }
        Ragdoll {
            physics,
            laid_for: limp_at,
        }
    }

    /// One tick: the vest goes where the capsule is, and the rest follows.
    pub fn follow(&mut self, pose: Pose) {
        let at = pose.pos + pose.turn.apply(PARTS[0].at);
        self.physics.move_to(TORSO, at, pose.turn);
        self.physics.step();
    }

    /// Each part with where it is and how it is turned.
    pub fn parts(&self) -> impl Iterator<Item = (Part, Vec3, Turn3)> + '_ {
        PARTS.into_iter().filter_map(|part| {
            let body = self.physics.body(part.id)?;
            Some((part, body.pos, body.turn))
        })
    }

    /// Where a part is in the vest's own frame: how far a limb has swung.
    pub fn seen_from_torso(&self, id: u32) -> Option<Vec3> {
        let torso = self.physics.body(TORSO)?;
        let part = self.physics.body(id)?;
        Some(torso.turn.inverse().apply(part.pos - torso.pos))
    }
}
