//! Parachutes. One the crew bought lies on the deck where its crate opened, a
//! pack, until a player on their feet walks over it: it is then in their
//! pocket. `chute` throws one the way they look, and it sticks to the first
//! thing the physics moves that it meets: the plane, a teammate, an anchor,
//! the crate, a link of a chain. One that meets the deck, or nothing, in its
//! flight lies where it lands, to be taken again.
//!
//! Stuck on, it is packed until what it is on goes faster than `chute_open`:
//! it then opens behind it, a canopy on its lines, and holds it back for the
//! rest of the round with a drag against the way it goes there, `chute_drag`
//! players' weight for each player on the deck at `chute_speed`, more by the
//! speed past it and less below it, to no less than `chute_least` of it. So
//! it is a wall of drag on a fast plane that eases as the plane slows and
//! holds it to a stop, several add up, and one on a
//! teammate tied to the plane is braking equipment. Each is used once: the
//! round's end takes every one stuck on.
//!
//! With the detonator ([`crate::detonator`]) one that sticks waits, packed,
//! on a channel of its thrower's, and opens at their click and not before.
//! And one opens over its own player in the air ([`crate::canopy`]).
//!
//! What sticks is no body: the pack's body is gone, and the chute is a place
//! on the body it is stuck to, where its drag is pushed.

use std::f32::consts::FRAC_PI_2;

use engine::prelude::*;
use physics::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    CHUTE, EYE, Event, Item, PLANE, PLAYER_RADIUS, VEST, World, draw_line, is_heli, is_plane,
    is_player, is_plunger,
};

/// The pack's body, a box with its middle on its place: as the `chute_pack`
/// solid is drawn.
pub const PACK_SIZE: Vec3 = vec3(6.0, 6.0, 10.0);
/// How much of its speed a throw adds upward, so it is lobbed.
const LOB: f32 = 0.3;
/// The frames from a throw in which it does not stick to a player, so it
/// leaves the thrower's hand.
const CLEAR_FRAMES: u32 = 8;
/// How large the canopy is drawn, of the `chute` solid's 64 across, and how
/// far up it trails from straight behind, as a share of behind.
pub const CANOPY_SCALE: f32 = 0.8;
const CANOPY_LIFT: f32 = 0.1;
/// The least height its lines meet at, so its skirt, 26 from its axis as
/// it is drawn, clears the deck.
const CANOPY_CLEAR: f32 = 28.0;
/// Below this share of `chute_open`'s speed, an open canopy is spent, drawn
/// as a heap of this size.
const SPENT: f32 = 0.2;
const SPENT_HEAP: Vec3 = vec3(26.0, 20.0, 3.0);
/// How far behind what it is stuck to a canopy's lines meet, on a riser.
const RISER: f32 = 12.0;

/// A parachute stuck to a body: the body, the place on it in the body's own
/// frame, whether it has opened, the way behind what it is on that it last
/// trailed, of length 1, and the force it held it back with in the last
/// step.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Chute {
    pub to: u32,
    pub at: Vec3,
    pub open: bool,
    pub behind: Vec3,
    pub pull: f32,
    /// The channel of the detonator it waits on, 1 to 3, and whose: it opens
    /// at their click, however fast it goes, or by its speed on none, 0.
    #[serde(default)]
    pub channel: u32,
    #[serde(default)]
    pub seat: u32,
}

/// The pack's body at `pos`, moving at `vel`.
pub(crate) fn pack_body(pos: Vec3, vel: Vec3) -> NewBody3 {
    NewBody3::dynamic(Shape3::Box { size: PACK_SIZE }, pos)
        .velocity(vel)
        .friction(1.0)
        .density(0.5)
        .damping(0.3, 6.0)
}

/// The turn that stands the `chute` solid, whose canopy is up its z from
/// where its lines meet, along `toward`.
pub fn canopy_turn(toward: Vec3) -> Turn3 {
    // `facing` lays +x along `toward`; a quarter turn about y first lays +z
    // along +x.
    crate::models::facing(toward) * Turn3::about(vec3(0.0, 1.0, 0.0), FRAC_PI_2)
}

impl World {
    /// A fresh `chute` by seat `seat`, on their feet with a parachute in
    /// their pocket: it leaves their hand the way they look, lobbed a little
    /// up, with the speed they move at, to stick to what it meets.
    pub(crate) fn throw_chute(&mut self, seat: usize, input: &Input, events: &mut Vec<Event>) {
        let held = input.held(CHUTE);
        let member = &mut self.crew[seat];
        let fresh = held && !member.held_chute;
        member.held_chute = held;
        if !fresh {
            return;
        }
        // In the air, it opens over them.
        if self.can_bail(seat) {
            self.bail(seat, events);
            return;
        }
        let member = &self.crew[seat];
        if member.limp > 0 || member.chutes == 0 {
            return;
        }
        let forward = Vec2::from_angle(member.heading);
        let clear = PLAYER_RADIUS + PACK_SIZE.y + 1.0;
        let player = self.player(seat);
        let from = player.pos + vec3(forward.x * clear, forward.y * clear, EYE);
        let speed = self.tuning.grenade_speed;
        let vel = player.vel + self.facing(seat) * speed + vec3(0.0, 0.0, speed * LOB);
        let flight = self.tuning.chute_flight.max(1);
        // With the detonator it waits on a channel of its thrower's once it
        // is stuck to something.
        let channel = self.free_channel(seat);
        if let Some(id) = self.add_good(Item::Parachute, from, vel, flight) {
            if self.detonator {
                self.set_on(id, seat, channel);
            }
            self.crew[seat].chutes -= 1;
            events.push(Event::ChuteThrown { seat: seat as u32 });
        }
    }

    /// Whether a thrown pack sticks to body `id`: a thing the physics moves,
    /// but a plunger, a helicopter's hook, another pack, or a player while it
    /// is still leaving the hand.
    fn takes_a_chute(&self, id: u32, flown: u32) -> bool {
        let Some(body) = self.physics.body(id) else {
            return false;
        };
        let pack = self
            .goods
            .iter()
            .any(|good| good.id == id && good.item == Item::Parachute);
        body.kind == BodyKind3::Dynamic
            && !is_plunger(id)
            && !is_heli(id)
            && !pack
            && !(is_player(id) && flown < CLEAR_FRAMES)
    }

    /// After the step: a pack in flight that touched a thing it sticks to is
    /// stuck there, packed; one whose flight is over lies where it is.
    pub(crate) fn stick_chutes(&mut self, hits: &[Hit3], events: &mut Vec<Event>) {
        let flight = self.tuning.chute_flight;
        let flying: Vec<(u32, u32)> = (self.goods.iter())
            .filter(|good| good.item == Item::Parachute && good.fuse > 0)
            .map(|good| (good.id, flight.saturating_sub(good.fuse)))
            .collect();
        for (id, flown) in flying {
            let met = hits.iter().find_map(|hit| match (hit.a, hit.b) {
                (one, other) | (other, one) if one == id && self.takes_a_chute(other, flown) => {
                    Some(other)
                }
                _ => None,
            });
            let (Some(other), Some(pack)) = (met, self.physics.body(id)) else {
                continue;
            };
            let to = if is_plane(other) { PLANE } else { other };
            let Some(body) = self.physics.body(to) else {
                continue;
            };
            let at = body.turn.inverse().apply(pack.pos - body.pos);
            let behind = vec3(-1.0, 0.0, 0.0);
            let (channel, seat) = (self.goods.iter().find(|good| good.id == id))
                .map_or((0, 0), |good| (good.channel, good.seat));
            self.remove_good(id, events);
            self.chutes.push(Chute {
                to,
                at,
                open: false,
                behind,
                pull: 0.0,
                channel,
                seat,
            });
            events.push(Event::ChuteStuck { to });
        }
    }

    /// Before the step: each chute stuck on opens once what it is on goes
    /// faster than `chute_open`, and an open one holds it back, against the
    /// way its place goes. One whose body is gone goes with it.
    pub(crate) fn drag_chutes(&mut self, events: &mut Vec<Event>) {
        if self.chutes.is_empty() {
            return;
        }
        let crew = self.crew_size().max(1) as f32;
        let tuning = &self.tuning;
        let most = tuning.chute_drag * self.weight() * crew;
        let (reference, opens) = (tuning.chute_speed.max(1.0), tuning.chute_open);
        let least = tuning.chute_least.max(0.0);
        let physics = &self.physics;
        self.chutes.retain(|chute| physics.body(chute.to).is_some());
        let mut pushes = Vec::new();
        for chute in &mut self.chutes {
            let Some(body) = self.physics.body(chute.to) else {
                continue;
            };
            let arm = body.turn.apply(chute.at);
            let spun = vec3(
                body.spin.y * arm.z - body.spin.z * arm.y,
                body.spin.z * arm.x - body.spin.x * arm.z,
                body.spin.x * arm.y - body.spin.y * arm.x,
            );
            let going = body.vel + spun;
            let speed = going.length();
            chute.pull = 0.0;
            if speed > 1.0 {
                chute.behind = going * (-1.0 / speed);
            }
            if !chute.open && chute.channel == 0 && speed > opens {
                chute.open = true;
                self.done.chute_opened = true;
                events.push(Event::ChuteOpened { on: chute.to });
            }
            if !chute.open || speed <= 1.0 {
                continue;
            }
            let drag = most * (speed / reference).max(least);
            chute.pull = drag;
            pushes.push((chute.to, chute.behind * drag, body.pos + arm));
        }
        for (to, force, at) in pushes {
            self.physics.force(to, force, Some(at));
        }
    }

    /// Every chute stuck to body `id` comes off and is gone: for a player
    /// put somewhere at once, or who leaves.
    pub(crate) fn shed_chutes(&mut self, id: u32) {
        self.chutes.retain(|chute| chute.to != id);
    }

    /// The invariants of the parachutes: each stuck on is on a body that is
    /// there and none is on the plane's wings, which hold one on the box; no
    /// more are stuck on than the deck holds; and each in flight is a pack
    /// with no more of its flight to go than a throw gives.
    pub(crate) fn check_chutes(&self) -> Result<(), String> {
        for chute in &self.chutes {
            if self.physics.body(chute.to).is_none() || chute.to == crate::WINGS {
                return Err(format!("{chute:?} is stuck to no body, or to the wings"));
            }
            let waits = !chute.open
                && self.detonator
                && chute.channel <= crate::detonator::CHANNELS
                && self.crew.get(chute.seat as usize).is_some_and(|member| member.here);
            if (chute.channel > 0 && !waits) || (chute.channel == 0 && chute.seat != 0) {
                return Err(format!("{chute:?} waits on a channel it may not"));
            }
            if !(chute.at.is_finite() && chute.behind.is_finite() && chute.pull.is_finite()) {
                return Err(format!("{chute:?} is not finite"));
            }
        }
        if self.chutes.len() > crate::GOODS as usize * crate::SEATS {
            return Err(format!("{} parachutes are stuck on", self.chutes.len()));
        }
        let flight = self.tuning.chute_flight.max(1);
        for good in &self.goods {
            if good.item == Item::Parachute && good.fuse > flight {
                return Err(format!("{good:?} has more flight than a throw gives"));
            }
        }
        Ok(())
    }

    /// Where a chute is now, on its body.
    pub fn chute_at(&self, chute: &Chute) -> Option<Vec3> {
        let body = self.physics.body(chute.to)?;
        Some(body.pos + body.turn.apply(chute.at))
    }

    /// Each chute stuck on: packed, the pack where it is stuck; open, its
    /// canopy trailing behind and a little above, on its lines.
    pub(crate) fn draw_chutes(&self, d: &mut DrawList) {
        for (index, chute) in self.chutes.iter().enumerate() {
            let (Some(at), Some(body)) = (self.chute_at(chute), self.physics.body(chute.to)) else {
                continue;
            };
            let id = index as u32;
            if chute.open {
                // On the plane its riser runs from where it is stuck to past
                // the tail, so the canopy trails clear of it.
                let riser = if chute.to == PLANE {
                    let back = body.turn.apply(vec3(-1.0, 0.0, 0.0));
                    let tail = self.flying().0.size.x / 2.0;
                    (tail + (at - body.pos).dot(back * -1.0)).max(0.0) + RISER
                } else {
                    RISER
                };
                let level = vec3(chute.behind.x, chute.behind.y, 0.0);
                let level = level * (1.0 / level.length().max(f32::MIN_POSITIVE));
                let mut load = at + level * riser;
                // Slowed to a crawl, it is spent: a heap of cloth on the deck
                // at the riser's end.
                if body.vel.length() < self.tuning.chute_open * SPENT {
                    load.z = SPENT_HEAP.z / 2.0;
                    draw_line(d, at, load, "chute", id);
                    d.block(load, SPENT_HEAP, VEST)
                        .turn(trig::atan2(chute.behind.y, chute.behind.x))
                        .tag("chute", id);
                    continue;
                }
                // Filled, it trails a little above level, its skirt clear of
                // the deck.
                load.z = load.z.max(CANOPY_CLEAR);
                draw_line(d, at, load, "chute", id);
                let trail = level + vec3(0.0, 0.0, CANOPY_LIFT);
                d.solid("chute", load)
                    .orient(canopy_turn(trail))
                    .scale(CANOPY_SCALE)
                    .tag("chute", id);
            } else {
                d.solid("chute_pack", at).orient(body.turn).tag("chute", id);
                crate::detonator::draw_channel(d, at, chute.seat, chute.channel, id);
            }
        }
    }
}
