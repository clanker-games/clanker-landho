//! The ships. A run starts on the carrier, whose deck is 1,200 by 320; once
//! it has flown every plane of `run` in `tuning.toml`, it moves on to the
//! supercarrier, 1,800 by 520, for the larger planes of `big_run`, and stays
//! there until it ends. The supercarrier is the carrier made larger: the
//! same stern, the plane's path down the same middle line and the crew's
//! starts where they were, its deck longer toward the bow and wider each
//! way, its island, button, shop and yellow square moved out to starboard by
//! as much as the deck widened there, and more rings along its longer sides.
//! What the crew bought comes with them: it stands where it stood, which is
//! on the larger deck too.
//!
//! Or a crew takes the patrol boat, at the shop before a run's first round,
//! and the whole run is on it, for the small planes of `boat_run`, each
//! paying `boat_pay` times what it does. Its deck is 640 by 200. It has no
//! rings, and one mount. Its one fixed point is the mast, which stands where
//! the island does on the others and which any line holds fast to.

use std::f32::consts::PI;

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{BUTTON_AT, COMPUTER_AT, ISLAND_BOX, PAD_AT, RING_SPOTS, RING_STERN, RING_Y, SEATS, SPOTS};

/// A ship the run is on.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Ship {
    /// The carrier a run starts on.
    #[default]
    Carrier,
    /// The larger one a run moves on to, for the larger planes.
    Supercarrier,
    /// The patrol boat, a tiny deck and a mast.
    Patrol,
}

/// The first ring's body id; every ship's rings are ids from it, and no ship
/// has more than [`MOST_RINGS`].
pub const FIRST_RING: u32 = 20;
pub const MOST_RINGS: u32 = 40;

impl Ship {
    /// Its name, on the HUD and the banner.
    pub fn name(self) -> &'static str {
        match self {
            Ship::Carrier => "CARRIER",
            Ship::Supercarrier => "SUPERCARRIER",
            Ship::Patrol => "PATROL BOAT",
        }
    }

    /// The deck's length, from the stern at x 0 to the bow.
    pub fn length(self) -> f32 {
        match self {
            Ship::Carrier => 1200.0,
            Ship::Supercarrier => 1800.0,
            Ship::Patrol => 640.0,
        }
    }

    /// The deck's width, across the middle line at y 0.
    pub fn width(self) -> f32 {
        match self {
            Ship::Carrier => 320.0,
            Ship::Supercarrier => 520.0,
            Ship::Patrol => 200.0,
        }
    }

    /// How far out to starboard the island and what stands at its foot are
    /// from where they are on the carrier: as far as the deck widened.
    pub fn side(self) -> f32 {
        (self.width() - Ship::Carrier.width()) / 2.0
    }

    fn out(self, at: Vec3) -> Vec3 {
        at + vec3(0.0, self.side(), 0.0)
    }

    /// The deck's box, its middle and its size: its top at height 0.
    pub fn deck_box(self) -> (Vec3, Vec3) {
        (
            vec3(self.length() / 2.0, 0.0, -10.0),
            vec3(self.length(), self.width(), 20.0),
        )
    }

    /// The hull's box, under the deck and a little narrower.
    pub fn hull_box(self) -> (Vec3, Vec3) {
        (
            vec3(self.length() / 2.0, 0.0, -55.0),
            vec3(self.length() - 20.0, self.width() - 40.0, 70.0),
        )
    }

    /// The island's box; the patrol boat's mast.
    pub fn island_box(self) -> (Vec3, Vec3) {
        match self {
            Ship::Patrol => (vec3(400.0, 84.0, 48.0), vec3(8.0, 8.0, 96.0)),
            _ => (self.out(ISLAND_BOX.0), ISLAND_BOX.1),
        }
    }

    /// Where each seat's player starts: a crew of one's place, and the others
    /// beside the plane's path, clear of its wings.
    pub fn spots(self) -> [Vec3; SEATS] {
        match self {
            Ship::Patrol => SPOTS.map(|spot| spot - vec3(260.0, 0.0, 0.0)),
            _ => SPOTS,
        }
    }

    /// Where the button, the shop's computer and the yellow square stand.
    pub fn button_at(self) -> Vec3 {
        match self {
            Ship::Patrol => vec3(440.0, 84.0, 0.0),
            _ => self.out(BUTTON_AT),
        }
    }
    pub fn computer_at(self) -> Vec3 {
        match self {
            Ship::Patrol => vec3(476.0, 86.0, 0.0),
            _ => self.out(COMPUTER_AT),
        }
    }
    pub fn pad_at(self) -> Vec3 {
        match self {
            Ship::Patrol => vec3(560.0, 70.0, 0.0),
            _ => self.out(PAD_AT),
        }
    }

    /// Where the mounts for the ship's upgrades are, plates in the deck to
    /// port of the plane's path, from the stern forward: fewer than there are
    /// upgrades to stand on them ([`crate::upgrade`]).
    pub fn mounts(self) -> Vec<Vec3> {
        match self {
            Ship::Carrier => vec![vec3(270.0, -128.0, 0.0), vec3(790.0, -128.0, 0.0)],
            Ship::Supercarrier => {
                vec![vec3(290.0, -226.0, 0.0), vec3(1040.0, -226.0, 0.0)]
            }
            Ship::Patrol => vec![vec3(110.0, -84.0, 0.0)],
        }
    }

    /// The painted line along each side, its distance from the middle line.
    pub fn side_line(self) -> f32 {
        self.width() / 2.0 - 10.0
    }

    /// Where each ring stands: across the stern, and along each side between
    /// the painted line and the edge, none beside the island. The carrier's
    /// are [`RING_SPOTS`].
    pub fn ring_spots(self) -> Vec<Vec3> {
        match self {
            Ship::Carrier => RING_SPOTS.to_vec(),
            Ship::Patrol => Vec::new(),
            Ship::Supercarrier => {
                let mut spots: Vec<Vec3> = [-230.0, -170.0, -110.0, -50.0, 50.0, 110.0, 170.0, 230.0]
                    .iter()
                    .map(|y| vec3(RING_STERN, *y, 0.0))
                    .collect();
                let y = RING_Y + self.side();
                let (island, size) = self.island_box();
                for side in [-1.0, 1.0] {
                    for step in 0..14 {
                        let x = 100.0 + step as f32 * 125.0;
                        let by_island = side > 0.0 && (x - island.x).abs() < size.x / 2.0 + 20.0;
                        if !by_island {
                            spots.push(vec3(x, y * side, 0.0));
                        }
                    }
                }
                spots
            }
        }
    }

    /// Each ring's body id, where it stands and the turn of its length about
    /// the up axis: along the edge it stands by.
    pub fn rings(self) -> Vec<(u32, Vec3, f32)> {
        let turn = |at: Vec3| if at.x <= RING_STERN { PI / 2.0 } else { 0.0 };
        (FIRST_RING..)
            .zip(self.ring_spots())
            .map(|(id, at)| (id, at, turn(at)))
            .collect()
    }

    /// The rings by rows, in the order the shop puts them in: a pair across
    /// the deck at each place along its sides, from the stern forward, a
    /// lone ring where the island leaves room for one alone, and last the
    /// rings across the stern.
    pub fn ring_rows(self) -> Vec<Vec<(u32, Vec3, f32)>> {
        let rings = self.rings();
        let mut places: Vec<f32> = Vec::new();
        for (_, at, _) in &rings {
            if at.x > RING_STERN && !places.contains(&at.x) {
                places.push(at.x);
            }
        }
        places.sort_by(f32::total_cmp);
        let mut rows: Vec<Vec<(u32, Vec3, f32)>> = (places.iter())
            .map(|x| rings.iter().filter(|(_, at, _)| at.x == *x).copied().collect())
            .collect();
        rows.push(rings.iter().filter(|(_, at, _)| at.x <= RING_STERN).copied().collect());
        rows.retain(|row| !row.is_empty());
        rows
    }

    /// Whether `at`, seen from above, is over the deck.
    pub fn over_deck(self, at: Vec3) -> bool {
        (0.0..=self.length()).contains(&at.x) && at.y.abs() <= self.width() / 2.0
    }
}
