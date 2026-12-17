//! The player as drawn (decision 2 in docs/design.md): a figure of six boxes,
//! a vest, a helmet, two arms and two legs. Standing, it is drawn as one piece
//! turned the way the player faces. Limp, it is a ragdoll: the vest follows the
//! capsule that lies and tumbles in the state, and the helmet, the arms and the
//! legs hang from it on joints and flop, in a world of their own with the deck
//! and the island to land on. That world is a decoration, the engine's `Decor`
//! (its A171): the state hands it the capsule's pose each tick and draws it,
//! and reads nothing of it. What lines pull on and the plane hits is still the
//! capsule.

use engine::prelude::*;
use physics::prelude::*;

use crate::{DARK, DECK_BOX, ISLAND_BOX, PAINT, UNITS_PER_METER, VEST};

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
