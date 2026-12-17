//! The rope that is drawn (decision 1 in docs/design.md): a chain of small
//! balls on rope joints between the line's two ends, in a world of its own
//! with the deck to lie on. It is a decoration, the engine's `Decor` (its
//! A171): the state hands it the line's two ends each tick and draws it, and
//! reads nothing of it. What pulls is the one rope joint in the state.

use engine::prelude::*;
use physics::prelude::*;

use crate::{DECK_BOX, UNITS_PER_METER};

/// The links of the rope that is drawn, and the side of the cube each is
/// drawn as.
pub const ROPE_LINKS: u32 = 12;
pub const ROPE_SIDE: f32 = 2.0;

/// The ids of the rope's own world: the deck, the two ends, then the links.
const ROPE_DECK: u32 = 0;
const ROPE_ENDS: [u32; 2] = [1, 2];
const ROPE_FIRST_LINK: u32 = 10;

/// The rope that is drawn.
pub struct Rope {
    physics: Physics3,
    /// The tick the line it was laid for was tied at.
    pub laid_for: u32,
}

impl Rope {
    /// A rope laid straight between the two ends, a little longer than the
    /// line, so it is never stretched between them.
    pub fn laid(gravity: f32, length: f32, tied_at: u32, ends: (Vec3, Vec3)) -> Rope {
        let mut physics = Physics3::new(UNITS_PER_METER, vec3(0.0, 0.0, -gravity));
        let (center, size) = DECK_BOX;
        physics.add(ROPE_DECK, NewBody3::fixed(Shape3::Box { size }, center));
        let knot = Shape3::Ball { radius: 0.5 };
        physics.add(ROPE_ENDS[0], NewBody3::moving(knot.clone(), ends.0));
        physics.add(ROPE_ENDS[1], NewBody3::moving(knot, ends.1));
        let link = Shape3::Ball {
            radius: ROPE_SIDE / 2.0,
        };
        let place = |index: u32| {
            let share = (index + 1) as f32 / (ROPE_LINKS + 1) as f32;
            ends.0 + (ends.1 - ends.0) * share
        };
        for index in 0..ROPE_LINKS {
            let body = NewBody3::dynamic(link.clone(), place(index)).damping(1.5, 1.5);
            physics.add(ROPE_FIRST_LINK + index, body);
        }
        let piece = length * 1.1 / (ROPE_LINKS + 1) as f32;
        for index in 0..=ROPE_LINKS {
            let (a, at_a) = match index.checked_sub(1) {
                Some(before) => (ROPE_FIRST_LINK + before, place(before)),
                None => (ROPE_ENDS[0], ends.0),
            };
            let (b, at_b) = if index < ROPE_LINKS {
                (ROPE_FIRST_LINK + index, place(index))
            } else {
                (ROPE_ENDS[1], ends.1)
            };
            physics.join(index, NewJoint3::rope(b, at_b, Some(a), at_a, piece));
        }
        Rope {
            physics,
            laid_for: tied_at,
        }
    }

    /// One tick: the two ends go where the line's are, and the links follow.
    pub fn follow(&mut self, ends: (Vec3, Vec3)) {
        self.physics.move_to(ROPE_ENDS[0], ends.0, Turn3::NONE);
        self.physics.move_to(ROPE_ENDS[1], ends.1, Turn3::NONE);
        self.physics.step();
    }

    /// Where each link is, from the player's end.
    pub fn links(&self) -> impl Iterator<Item = Vec3> {
        (self.physics.bodies())
            .filter(|body| body.id >= ROPE_FIRST_LINK)
            .map(|body| body.pos)
    }
}
