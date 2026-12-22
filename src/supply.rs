//! The supply helicopter, and what it brings. What the crew buys at the shop
//! is on order; a helicopter flies in from the starboard side with a crate
//! slung under it on a line, comes down over the yellow square astern of the
//! island until the crate stands on the deck, lets it go and flies off the
//! way it came. The crate opens, and what was bought stands where it stood:
//! anchors, each a body the plane can drag, and grenades to walk over and
//! take ([`crate::grenade`]).
//!
//! As with the rescue's, the helicopter is drawn from the `heli` solid and
//! what is a body is only its hook, [`SUPPLY`], a ball the game flies. The
//! crate, [`CRATE`], is a body the physics moves, on a rope, [`SLING`], so it
//! swings under the hook and knocks over a player it meets. One helicopter
//! serves the crew: what is bought while it flies in goes in its crate, and
//! what is bought after waits for its next trip.

use std::f32::consts::TAU;

use engine::prelude::*;
use physics::prelude::*;
use serde::{Deserialize, Serialize};

use crate::detonator::draw_channel;
use crate::rescue::{ARRIVED, HOOK_RADIUS, SETTLED, SETTLED_SPEED, SLACK, toward};
use crate::{
    CRATE, Event, FALL_Z, GOOD_IDS, GOODS, Item, PAINT, PLANE_RED, SEATS, SLING, STEEL,
    SUPPLY, World, draw_line,
};

/// The middle of the yellow square the crate is set down on: astern of the
/// island, off the plane's path.
pub const PAD_AT: Vec3 = vec3(640.0, 104.0, 0.0);
const PAD_SIDE: f32 = 44.0;

/// The crate, a box of this side, and its density: it weighs about what a
/// player does.
pub const CRATE_SIDE: f32 = 18.0;

/// A box the crew piles up: a cube of this side, drawn as a small crate.
pub const BOX_SIDE: f32 = 12.0;
const CRATE_DENSITY: f32 = 0.25;

/// The most things one crate brings, and how far from its middle they stand
/// when it opens with more than one.
pub const CARGO: usize = 6;
const RING: f32 = 26.0;

/// The frames the helicopter waits over the square for its crate to hang
/// still, and comes down for, at most.
const STEADY_FRAMES: u32 = 180;
const LOWER_FRAMES: u32 = 600;
/// The frames in a row the sling must hang slack for the crate to be down on
/// something: as the hook starts down the crate falls after it, and its line
/// is slack for some 18 frames until it has caught up.
const SLACK_FRAMES: u32 = 30;
/// The air damps the crate's swing on its sling, against the hook, by this
/// much each second.
const SLING_DRAG: f32 = 4.0;

/// A player's mass when no player is on the deck to weigh: their capsule's
/// volume.
const PLAYER_MASS: f32 = 1309.0;

/// How large an anchor is drawn, and the corners of the hull its body is, as
/// `examples/models` builds the `anchor` solid, from its origin on the ground
/// under its crown: the crown's foot, the palms and the tips of the flukes,
/// the ends of the stock and the ring.
pub const ANCHOR_SCALE: f32 = 0.8;
pub const HEAVY_ANCHOR_SCALE: f32 = 1.5;
pub const ANCHOR_HULL: [Vec3; 24] = [
    vec3(-2.5, -1.7, 0.0),
    vec3(2.5, -1.7, 0.0),
    vec3(2.5, 1.7, 0.0),
    vec3(-2.5, 1.7, 0.0),
    vec3(-8.6, -3.2, 7.0),
    vec3(-8.6, 3.2, 7.0),
    vec3(8.6, -3.2, 7.0),
    vec3(8.6, 3.2, 7.0),
    vec3(-11.6, -3.2, 9.6),
    vec3(-11.6, 3.2, 9.6),
    vec3(11.6, -3.2, 9.6),
    vec3(11.6, 3.2, 9.6),
    vec3(-12.0, 0.0, 14.5),
    vec3(12.0, 0.0, 14.5),
    vec3(-0.9, -8.0, 19.6),
    vec3(0.9, -8.0, 19.6),
    vec3(-0.9, 8.0, 19.6),
    vec3(0.9, 8.0, 19.6),
    vec3(-0.9, -8.0, 21.4),
    vec3(0.9, 8.0, 21.4),
    vec3(-3.9, 0.0, 27.0),
    vec3(3.9, 0.0, 27.0),
    vec3(0.0, -0.8, 30.9),
    vec3(0.0, 0.8, 30.9),
];

/// A thing the crew bought, on the deck: its body's id, what it is, and for
/// a grenade that was thrown the frames its fuse has yet to burn, 0 for one
/// that lies unlit. For a set ramp, the frames until the plane's next touch
/// of it is a new pass over it ([`crate::ramp`]).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct Good {
    pub id: u32,
    pub item: Item,
    pub fuse: u32,
    /// For a pole, whether it stands planted in the deck, a fixed post,
    /// rather than lying to be carried ([`crate::pole`]); for a ramp, whether
    /// it is set on the deck ([`crate::ramp`]).
    #[serde(default)]
    pub planted: bool,
    /// The detonator's channel it waits on, 1 to 3, and the seat whose
    /// click sets it off; 0 and seat 0 for what waits on none
    /// ([`crate::detonator`]).
    #[serde(default)]
    pub channel: u32,
    #[serde(default)]
    pub seat: u32,
    /// Whether a fan on a channel has had its click this round and blows.
    #[serde(default)]
    pub running: bool,
}

/// Where a delivery is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Haul {
    /// Flying in with the crate slung under it.
    Inbound,
    /// Over the square, until the crate hangs still under it.
    Hover,
    /// Coming down until the crate stands on the deck.
    Lower,
    /// Down, its line to be cut before the next step: a joint is cut before
    /// the physics steps, not after, so no frame ends with the cut still to
    /// be taken in, which a state restored from that frame would not know.
    LetGo,
    /// The crate is let go; it flies off the way it came, and is gone.
    Away,
}

/// The supply helicopter: where its delivery is, where it came from and flies
/// off to, the way it faces, what its crate holds, the frames until the crate
/// it set down opens, the frames it has been at this part of the trip, the
/// frames in a row its sling has hung slack, and whether its crate, still
/// slung, is to be taken away before the next step, lost to the sea or to a
/// run that ended.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Supply {
    pub haul: Haul,
    pub home: Vec3,
    pub heading: f32,
    pub cargo: Vec<Item>,
    pub open_in: u32,
    pub frames: u32,
    pub slack: u32,
    pub scrap: bool,
}

impl Item {
    /// How large the `anchor` solid is drawn for it, if it is an anchor.
    pub fn anchor_scale(self) -> Option<f32> {
        match self {
            Item::Anchor => Some(ANCHOR_SCALE),
            Item::HeavyAnchor => Some(HEAVY_ANCHOR_SCALE),
            Item::Grenade
            | Item::Parachute
            | Item::Cable
            | Item::Pole
            | Item::Fan
            | Item::RingRow
            | Item::Boxes
            | Item::Net
            | Item::Detonator
            | Item::Ramp
            | Item::Harpoon
            | Item::Winch
            | Item::Foam
            | Item::Chain
            | Item::Band
            | Item::Ship => None,
        }
    }
}

impl World {
    /// A player's mass, which an anchor's and a grenade's pulse are told in.
    pub fn player_mass(&self) -> f32 {
        let mass = self.weight() / self.tuning.gravity.max(f32::MIN_POSITIVE);
        if mass > 0.0 { mass } else { PLAYER_MASS }
    }

    /// Whether body `id` is an anchor on the deck.
    pub fn is_anchor(&self, id: u32) -> bool {
        (self.goods.iter()).any(|good| good.id == id && good.item.anchor_scale().is_some())
    }

    /// Where the supply helicopter's hook is, while it is out.
    pub fn supply_hook(&self) -> Option<Vec3> {
        self.physics.body(SUPPLY).map(|hook| hook.pos)
    }

    /// Takes body `id` away, and every plunger stuck to it is back in its
    /// gun and every line tied across to it forgotten, as its joints go with
    /// it.
    pub(crate) fn take_away(&mut self, id: u32, events: &mut Vec<Event>) {
        for seat in 0..SEATS {
            if self.crew[seat].plunger.stuck_to() == Some(id) {
                self.drop_plunger(seat);
                events.push(Event::Dropped { seat: seat as u32 });
            }
        }
        self.physics.remove(id);
        let physics = &self.physics;
        self.ties.retain(|tie| physics.joint(*tie).is_some());
        self.shed_chutes(id);
    }

    /// An `item` stands still on the deck at `at`, as a crate that opens
    /// there leaves it: its body's id, or none if the deck holds no more.
    pub fn set_down(&mut self, item: Item, at: Vec3) -> Option<u32> {
        let up = if item == Item::Fan { 0.0 } else { 8.0 };
        self.add_good(item, at + vec3(0.0, 0.0, up), Vec3::ZERO, 0)
    }

    /// A thing the crew bought as a body at `pos`, moving at `vel`: an
    /// anchor's origin, on the ground under its crown, or a grenade's middle,
    /// with `fuse` frames to burn if it is lit. None when the deck holds all
    /// it may.
    pub(crate) fn add_good(&mut self, item: Item, pos: Vec3, vel: Vec3, fuse: u32) -> Option<u32> {
        let id = GOOD_IDS.clone().find(|id| !self.goods.iter().any(|good| good.id == *id))?;
        let tuning = &self.tuning;
        match item.anchor_scale() {
            Some(scale) => {
                let players = match item {
                    Item::HeavyAnchor => tuning.heavy_anchor_mass,
                    _ => tuning.anchor_mass,
                };
                let friction = tuning.anchor_friction;
                let wanted = players.max(0.01) * self.player_mass();
                let points: Vec<Vec3> = ANCHOR_HULL.iter().map(|point| *point * scale).collect();
                let body = |density: f32| {
                    NewBody3::dynamic(Shape3::Hull { points: points.clone() }, pos)
                        .velocity(vel)
                        .density(density)
                        .friction(friction)
                        .damping(0.1, 3.0)
                };
                // Its mass is told in players, so its density is by its
                // hull's volume, which the physics works out.
                self.physics.add(id, body(1.0));
                let volume = self.physics.mass(id).unwrap_or(1.0).max(f32::MIN_POSITIVE);
                self.physics.remove(id);
                self.physics.add(id, body((wanted / volume).max(f32::MIN_POSITIVE)));
            }
            None if item == Item::Parachute => {
                self.physics.add(id, crate::chute::pack_body(pos, vel))
            }
            None if item == Item::Pole => {
                let height = tuning.pole_height;
                self.physics.add(id, crate::pole::pole_lying(pos, vel, height))
            }
            None if item == Item::Boxes => {
                let mass = tuning.box_mass.max(0.01) * self.player_mass();
                let density = mass / (BOX_SIDE * BOX_SIDE * BOX_SIDE);
                let body = NewBody3::dynamic(Shape3::cube(BOX_SIDE), pos)
                    .velocity(vel)
                    .density(density.max(f32::MIN_POSITIVE))
                    .friction(0.7)
                    .damping(0.05, 1.0);
                self.physics.add(id, body)
            }
            None if item == Item::Net => self.physics.add(id, crate::net::roll_body(pos, vel)),
            None if item == Item::Fan => {
                let body = crate::fan::fan_body(pos, tuning.fan_mass * self.player_mass());
                self.physics.add(id, body)
            }
            None if item == Item::Ramp => {
                self.physics.add(id, crate::ramp::ramp_lying(pos, Turn3::NONE, vel))
            }
            None => self.physics.add(id, crate::grenade::grenade_body(pos, vel)),
        }
        self.goods.push(Good {
            id,
            item,
            fuse,
            planted: false,
            channel: 0,
            running: false,
            seat: 0,
        });
        Some(id)
    }

    /// Good `id` gone from the deck, and what held it let go.
    pub(crate) fn remove_good(&mut self, id: u32, events: &mut Vec<Event>) {
        self.take_away(id, events);
        self.goods.retain(|good| good.id != id);
    }

    /// A run is over: what it bought goes with its money. The things on the
    /// deck, what is on order, the grenades in the crew's pockets and the
    /// crate under the helicopter, which turns for home.
    pub(crate) fn clear_supplies(&mut self, events: &mut Vec<Event>) {
        for good in std::mem::take(&mut self.goods) {
            self.take_away(good.id, events);
        }
        self.orders.clear();
        for member in &mut self.crew {
            member.grenades = 0;
            member.chutes = 0;
            member.poles = 0;
            member.nets = 0;
            member.net_end = None;
            member.ramps = 0;
        }
        self.nets.clear();
        self.chutes.clear();
        // A crate still slung goes before the next step, as its sling does.
        let slung = self.physics.joint(SLING).is_some();
        if self.supply.is_some() && !slung {
            self.take_away(CRATE, events);
        }
        if let Some(supply) = &mut self.supply {
            supply.cargo.clear();
            supply.open_in = 0;
            if slung {
                supply.scrap = true;
            } else {
                supply.haul = Haul::Away;
            }
        }
    }

    /// After the step: a thing the crew bought that is below the deck's edge
    /// is in the sea, and lost.
    pub(crate) fn tend_goods(&mut self, events: &mut Vec<Event>) {
        let sunk: Vec<Good> = (self.goods.iter())
            .filter(|good| self.physics.body(good.id).is_none_or(|body| body.pos.z < FALL_Z))
            .copied()
            .collect();
        for good in sunk {
            self.remove_good(good.id, events);
            events.push(Event::Sunk { item: good.item });
        }
    }

    /// Before the step: a crate to be taken away goes, a sling to be let go
    /// is cut, and else the air damps the crate's swing on it, as it moves
    /// against the hook.
    pub(crate) fn steady_sling(&mut self, events: &mut Vec<Event>) {
        if self.physics.joint(SLING).is_none() {
            return;
        }
        if let Some(supply) = &mut self.supply {
            if supply.scrap {
                supply.scrap = false;
                supply.haul = Haul::Away;
                supply.open_in = 0;
                self.take_away(CRATE, events);
                return;
            }
            if supply.haul == Haul::LetGo {
                self.physics.unjoin(SLING);
                supply.haul = Haul::Away;
                supply.open_in = self.tuning.supply_open.max(1);
                return;
            }
        }
        let (Some(body), Some(hook), Some(mass)) = (
            self.physics.body(CRATE),
            self.physics.body(SUPPLY),
            self.physics.mass(CRATE),
        ) else {
            return;
        };
        let against = (body.vel - hook.vel).ground();
        let drag = vec3(against.x, against.y, 0.0) * (-SLING_DRAG * mass);
        self.physics.force(CRATE, drag, None);
    }

    /// The helicopter sets out with what is on order, as much as a crate
    /// holds, slung under its hook: from out at sea off the starboard side,
    /// level with the square.
    fn dispatch(&mut self, events: &mut Vec<Event>) {
        let tuning = &self.tuning;
        let home = vec3(
            self.ship.pad_at().x,
            self.ship.width() / 2.0 + tuning.heli_from,
            tuning.heli_height,
        );
        let sling = tuning.supply_sling.max(1.0);
        let top = home - vec3(0.0, 0.0, sling);
        let middle = top - vec3(0.0, 0.0, CRATE_SIDE / 2.0);
        let hook = NewBody3::moving(
            Shape3::Ball {
                radius: HOOK_RADIUS,
            },
            home,
        );
        let crate_ = NewBody3::dynamic(Shape3::cube(CRATE_SIDE), middle)
            .density(CRATE_DENSITY)
            .friction(0.8)
            .damping(0.1, 2.0);
        self.physics.add(SUPPLY, hook);
        self.physics.add(CRATE, crate_);
        self.physics.join(SLING, NewJoint3::rope(CRATE, top, Some(SUPPLY), home, sling));
        let count = self.orders.len().min(CARGO);
        let cargo: Vec<Item> = self.orders.drain(..count).collect();
        events.push(Event::SupplyInbound {
            items: cargo.len() as u32,
        });
        self.supply = Some(Supply {
            haul: Haul::Inbound,
            home,
            heading: vec2(0.0, -1.0).angle(),
            cargo,
            open_in: 0,
            frames: 0,
            slack: 0,
            scrap: false,
        });
    }

    /// The crate opens where it stands: it is gone, and each thing it held
    /// stands there, one in its place or several in a ring about it.
    fn open_crate(&mut self, cargo: Vec<Item>, events: &mut Vec<Event>) {
        let Some(body) = self.physics.body(CRATE) else {
            return;
        };
        let ground = body.pos - vec3(0.0, 0.0, CRATE_SIDE / 2.0 - 0.5);
        self.take_away(CRATE, events);
        let count = cargo.len();
        let mut stood = 0;
        for (index, item) in cargo.into_iter().enumerate() {
            // A spool is cable for the crew's store, and no body.
            if item == Item::Cable {
                self.cable += self.tuning.cable_spool;
                stood += 1;
                continue;
            }
            // A stack of boxes is a little pile of them: two rows of two on
            // the deck and one on top, and so on.
            if item == Item::Boxes {
                let spoke = Vec2::from_angle(TAU * index as f32 / count.max(1) as f32) * RING;
                let at = ground + vec3(spoke.x, spoke.y, 0.0);
                for one in 0..self.tuning.box_stack {
                    let layer = one / 4;
                    let (across, along) = ((one % 2) as f32 - 0.5, ((one / 2) % 2) as f32 - 0.5);
                    let spread = if layer == 0 { BOX_SIDE + 1.0 } else { 0.0 };
                    let place = at
                        + vec3(across * spread, along * spread, BOX_SIDE * (layer as f32 + 0.5) + 0.2);
                    if self.add_good(Item::Boxes, place, Vec3::ZERO, 0).is_some() {
                        stood += 1;
                    }
                }
                continue;
            }
            let out = if count > 1 {
                let spoke = Vec2::from_angle(TAU * index as f32 / count as f32) * RING;
                vec3(spoke.x, spoke.y, 0.0)
            } else {
                Vec3::ZERO
            };
            let lift = match item {
                Item::Grenade => crate::grenade::GRENADE_RADIUS,
                Item::Parachute => crate::chute::PACK_SIZE.z / 2.0,
                Item::Pole => crate::pole::POLE_SIDE / 2.0,
                Item::Net => crate::net::ROLL.z / 2.0,
                _ => 0.0,
            };
            let pos = ground + out + vec3(0.0, 0.0, lift);
            if self.add_good(item, pos, Vec3::ZERO, 0).is_some() {
                stood += 1;
            }
        }
        self.done.delivered = true;
        events.push(Event::Delivered { items: stood });
    }

    /// After the step: the supply helicopter flies one step of its delivery,
    /// or sets out when something is on order and it is not out.
    pub(crate) fn fly_supply(&mut self, events: &mut Vec<Event>) {
        let Some(mut supply) = self.supply.take() else {
            if !self.orders.is_empty() {
                self.dispatch(events);
            }
            return;
        };
        let Some(hook) = self.supply_hook() else {
            return;
        };
        supply.frames += 1;
        // What is bought while it flies in goes in its crate.
        while supply.haul == Haul::Inbound && supply.cargo.len() < CARGO && !self.orders.is_empty()
        {
            supply.cargo.push(self.orders.remove(0));
        }
        let crate_ = self.physics.body(CRATE).map(|body| (body.pos, body.turn, body.vel));
        if !supply.scrap && crate_.is_some_and(|(pos, _, _)| pos.z < FALL_Z) {
            // Its crate is in the sea, pulled or knocked there.
            events.push(Event::SupplyLost {
                items: supply.cargo.len() as u32,
            });
            supply.cargo.clear();
            supply.open_in = 0;
            if self.physics.joint(SLING).is_some() {
                supply.scrap = true;
            } else {
                self.take_away(CRATE, events);
                supply.haul = Haul::Away;
            }
        }
        let tuning = &self.tuning;
        let sling = tuning.supply_sling.max(1.0);
        let pad = self.ship.pad_at();
        let over = vec3(pad.x, pad.y, tuning.heli_height);
        let (target, speed) = match supply.haul {
            Haul::Inbound | Haul::Hover => (over, tuning.heli_speed),
            // Down to where the crate stands on the deck with its sling
            // slack.
            Haul::Lower | Haul::LetGo => (
                vec3(pad.x, pad.y, CRATE_SIDE + sling - SLACK * 2.0),
                tuning.winch_speed,
            ),
            Haul::Away => (supply.home, tuning.heli_speed),
        };
        let next = toward(hook, target, speed);
        let moved = (next - hook).ground();
        if moved.length() > 0.5 {
            supply.heading = moved.angle();
        }
        self.physics.move_to(SUPPLY, next, Turn3::NONE);
        let there = (next - target).length() < ARRIVED;
        match supply.haul {
            Haul::Inbound => {
                if there {
                    supply.haul = Haul::Hover;
                    supply.frames = 0;
                }
            }
            Haul::Hover => {
                // The crate hangs still under the hook, or has had its time
                // to.
                let steady = crate_.is_none_or(|(pos, _, vel)| {
                    let hook_vel = self.physics.body(SUPPLY).map_or(Vec3::ZERO, |hook| hook.vel);
                    let under = (pos - hook).ground().length();
                    under < SETTLED && (vel - hook_vel).length() < SETTLED_SPEED
                });
                if steady || supply.frames > STEADY_FRAMES {
                    supply.haul = Haul::Lower;
                    supply.frames = 0;
                }
            }
            Haul::Lower => {
                let slack = crate_.is_some_and(|(pos, turn, _)| {
                    let top = pos + turn.apply(vec3(0.0, 0.0, CRATE_SIDE / 2.0));
                    (hook - top).length() < sling - SLACK
                });
                supply.slack = if slack { supply.slack + 1 } else { 0 };
                if supply.slack >= SLACK_FRAMES || there || supply.frames > LOWER_FRAMES {
                    supply.haul = Haul::LetGo;
                }
            }
            Haul::LetGo => {}
            Haul::Away => {
                if supply.open_in > 0 {
                    supply.open_in -= 1;
                    if supply.open_in == 0 {
                        self.open_crate(std::mem::take(&mut supply.cargo), events);
                    }
                }
                if there {
                    self.open_crate(std::mem::take(&mut supply.cargo), events);
                    self.take_away(CRATE, events);
                    self.physics.remove(SUPPLY);
                    return;
                }
            }
        }
        self.supply = Some(supply);
    }

    /// The yellow square the crate is set down on: four strips of paint.
    pub(crate) fn draw_pad(&self, d: &mut DrawList) {
        let half = PAD_SIDE / 2.0;
        let strips = [
            (vec3(0.0, -half, 0.0), vec3(PAD_SIDE, 3.0, 0.3)),
            (vec3(0.0, half, 0.0), vec3(PAD_SIDE, 3.0, 0.3)),
            (vec3(-half, 0.0, 0.0), vec3(3.0, PAD_SIDE, 0.3)),
            (vec3(half, 0.0, 0.0), vec3(3.0, PAD_SIDE, 0.3)),
        ];
        for (index, (from, size)) in strips.into_iter().enumerate() {
            d.block(self.ship.pad_at() + from + vec3(0.0, 0.0, 0.15), size, PAINT)
                .tag("pad", index as u32);
        }
    }

    /// Everything the crew bought, as its body lies: each anchor, and each
    /// grenade, with a red light on a lit one that blinks faster as its fuse
    /// burns down.
    pub(crate) fn draw_goods(&self, d: &mut DrawList) {
        for good in &self.goods {
            let Some(body) = self.physics.body(good.id) else {
                continue;
            };
            match good.item.anchor_scale() {
                Some(scale) => {
                    // The anchor's solid has many faces and a crew stands
                    // close to it, so it casts no shadow: three bars inside
                    // its shank, its stock and its arms cast one for it (the
                    // rule the planes keep, in `models`).
                    let bars = [
                        (vec3(0.0, 0.0, 13.0), vec3(2.2, 2.2, 21.0)),
                        (vec3(0.0, 0.0, 20.5), vec3(1.4, 15.6, 1.4)),
                        (vec3(0.0, 0.0, 3.2), vec3(15.0, 1.6, 1.4)),
                    ];
                    for (middle, size) in bars {
                        d.block(body.pos + body.turn.apply(middle * scale), size * scale, STEEL)
                            .orient(body.turn)
                            .tag("anchor", good.id);
                    }
                    d.solid("anchor", body.pos)
                        .orient(body.turn)
                        .scale(scale)
                        .no_shadow()
                        .tag("anchor", good.id);
                }
                None if good.item == Item::Pole => self.draw_pole(d, good.id, good.planted),
                None if good.item == Item::Boxes => {
                    let foot = body.pos - body.turn.apply(vec3(0.0, 0.0, BOX_SIDE / 2.0));
                    d.solid("crate", foot)
                        .orient(body.turn)
                        .scale(BOX_SIDE / CRATE_SIDE)
                        .tag("box", good.id);
                }
                None if good.item == Item::Fan => {
                    self.draw_fan_good(d, good);
                    let top = body.pos + vec3(0.0, 0.0, crate::fan::FAN_SIZE.z / 2.0);
                    draw_channel(d, top, good.seat, good.channel, good.id);
                }
                None if good.item == Item::Ramp => self.draw_ramp(d, good.id),
                None if good.item == Item::Net => {
                    d.block(body.pos, crate::net::ROLL, crate::ROPE)
                        .orient(body.turn)
                        .tag("net", good.id);
                }
                None if good.item == Item::Parachute => {
                    d.solid("chute_pack", body.pos)
                        .orient(body.turn)
                        .tag("chute_pack", good.id);
                }
                None => {
                    d.solid("grenade", body.pos)
                        .orient(body.turn)
                        .tag("grenade", good.id);
                    let beat = if good.fuse < 45 { 4 } else { 10 };
                    if good.fuse > 0 && (good.fuse / beat) % 2 == 0 {
                        d.block(body.pos + vec3(0.0, 0.0, 6.5), vec3(3.0, 3.0, 3.0), PLANE_RED)
                            .no_shadow()
                            .tag("grenade", good.id);
                    }
                    draw_channel(d, body.pos, good.seat, good.channel, good.id);
                }
            }
        }
    }

    /// The supply helicopter, its crate and the sling between them; and the
    /// crate alone once it is set down, until it opens.
    pub(crate) fn draw_supply(&self, d: &mut DrawList) {
        if let (Some(supply), Some(hook)) = (&self.supply, self.supply_hook()) {
            crate::rescue::draw_heli_at(d, hook, supply.heading, self.frame, SUPPLY);
        }
        if let Some(body) = self.physics.body(CRATE) {
            let foot = body.pos - body.turn.apply(vec3(0.0, 0.0, CRATE_SIDE / 2.0));
            d.solid("crate", foot).orient(body.turn).tag("crate", CRATE);
        }
        if let Some(line) = self.physics.joint(SLING) {
            draw_line(d, line.from, line.to, "sling", line.id);
        }
    }

    /// The invariants of the shop, the supply helicopter and what it brought:
    /// every thing on the deck is a body with an id of its own, and no body
    /// has such an id that is not listed; the helicopter's hook is there when
    /// it is out and only then, its crate only while it is out, and its sling
    /// until it lets the crate go and only then; and the deck holds no
    /// more than it may.
    pub(crate) fn check_supplies(&self) -> Result<(), String> {
        for (index, good) in self.goods.iter().enumerate() {
            let twice = self.goods[..index].iter().any(|other| other.id == good.id);
            if twice || !GOOD_IDS.contains(&good.id) || self.physics.body(good.id).is_none() {
                return Err(format!("{good:?} is listed twice, or has no body of its own"));
            }
            // Only an unlit grenade, a fan or a parachute in its flight is on
            // a channel, of a player on the deck, and what is on none is no
            // one's.
            let may = match good.item {
                Item::Grenade => good.fuse == 0,
                Item::Parachute => good.fuse > 0,
                Item::Fan => true,
                _ => false,
            };
            let waits = may
                && good.channel <= crate::detonator::CHANNELS
                && self.crew.get(good.seat as usize).is_some_and(|member| member.here);
            if good.running && good.channel == 0 {
                return Err(format!("{good:?} runs on no channel"));
            }
            if (good.channel > 0 && !(waits && self.detonator)) || (good.channel == 0 && good.seat != 0)
            {
                return Err(format!("{good:?} waits on a channel it may not"));
            }
        }
        let bodies = GOOD_IDS.filter(|id| self.physics.body(*id).is_some()).count();
        if bodies != self.goods.len() || self.goods.len() > GOODS as usize {
            return Err(format!(
                "{} things on the deck and {bodies} of their bodies",
                self.goods.len()
            ));
        }
        let hook = self.physics.body(SUPPLY).is_some();
        if hook != self.supply.is_some() {
            return Err(format!(
                "the supply helicopter is {:?} and its hook is there is {hook}",
                self.supply
            ));
        }
        let slung = (self.supply.as_ref())
            .is_some_and(|supply| supply.haul != Haul::Away);
        let (sling, crate_) = (
            self.physics.joint(SLING).is_some(),
            self.physics.body(CRATE).is_some(),
        );
        if sling != slung || (slung && !crate_) || (crate_ && self.supply.is_none()) {
            return Err(format!(
                "the supply helicopter is {:?}, its sling is there is {sling} and its crate \
                 {crate_}",
                self.supply
            ));
        }
        Ok(())
    }
}
