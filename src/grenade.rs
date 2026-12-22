//! Pulse grenades. One the crew bought lies on the deck where its crate
//! opened, a body like any other, until a player on their feet walks over it:
//! it is then in their pocket. `throw` throws one the way they look, its fuse
//! lit, and when the fuse has burned it goes off: a pulse that pushes every
//! body near it away, the harder the nearer, the plane, an anchor, a chain and
//! the crew alike, and throws a player it pushes hard off their feet.
//!
//! A pulse gives a thing a speed, the more the lighter it is: one player's
//! weight at its middle gets `pulse_push`, a plane of ten a tenth of that, and
//! no thing more than `pulse_fling`. So set off ahead of a rolling plane it
//! slows it, and jolts it, which costs; set off by the crew it sends them in
//! the sea.

use std::f32::consts::TAU;

use engine::prelude::*;
use physics::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    EYE, Event, HUD_INK, Item, PAINT, PLANE, PLAYER_HEIGHT, PLAYER_RADIUS, THROW, WINGS, World,
    is_plunger, seat_of,
};

/// A grenade, a ball.
pub const GRENADE_RADIUS: f32 = 3.6;
/// How much of its speed a throw adds upward, so it is lobbed.
const LOB: f32 = 0.35;
/// How much a pulse lifts what it pushes, as a share of its push outward.
const LIFT: f32 = 0.35;
/// The frames a pulse is drawn for, a ring that grows.
pub const BLAST_FRAMES: u32 = 14;

/// A pulse that went off at `at` in step `frame`, to draw.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Blast {
    pub at: Vec3,
    pub frame: u32,
}

/// A grenade's body with its middle at `pos`, moving at `vel`. Its spin is
/// damped hard, so one thrown comes to rest a little past where it lands and
/// does not roll the length of the deck into the sea.
pub(crate) fn grenade_body(pos: Vec3, vel: Vec3) -> NewBody3 {
    NewBody3::dynamic(
        Shape3::Ball {
            radius: GRENADE_RADIUS,
        },
        pos,
    )
    .velocity(vel)
    .friction(1.0)
    .restitution(0.2)
    .damping(0.3, 10.0)
}

impl World {
    /// A fresh `throw` by seat `seat`, on their feet with a grenade in their
    /// pocket: it leaves their hand the way they look, lobbed a little up,
    /// with the speed they move at, and its fuse is lit.
    pub(crate) fn throw(&mut self, seat: usize, input: &Input, events: &mut Vec<Event>) {
        let held = input.held(THROW);
        let member = &mut self.crew[seat];
        let fresh = held && !member.held_throw;
        member.held_throw = held;
        if !fresh || member.limp > 0 || member.grenades == 0 {
            return;
        }
        let forward = Vec2::from_angle(member.heading);
        let clear = PLAYER_RADIUS + GRENADE_RADIUS + 1.0;
        let player = self.player(seat);
        let from = player.pos + vec3(forward.x * clear, forward.y * clear, EYE);
        let speed = self.tuning.grenade_speed;
        let vel = player.vel + self.facing(seat) * speed + vec3(0.0, 0.0, speed * LOB);
        // With the detonator it has no fuse, and waits on a channel of its
        // thrower's for their click.
        let fuse = if self.detonator { 0 } else { self.tuning.grenade_fuse.max(1) };
        let channel = self.free_channel(seat);
        if let Some(id) = self.add_good(Item::Grenade, from, vel, fuse) {
            if self.detonator {
                self.set_on(id, seat, channel);
            }
            self.crew[seat].grenades -= 1;
            self.done.threw = true;
            events.push(Event::Threw { seat: seat as u32 });
        }
    }

    /// After the step: seat `seat`, on their feet, takes every unlit grenade
    /// they stand over.
    pub(crate) fn gather(&mut self, seat: usize, events: &mut Vec<Event>) {
        let member = &self.crew[seat];
        if !member.here || member.limp > 0 {
            return;
        }
        let at = self.player(seat).pos;
        let reach = self.tuning.pickup_reach;
        let taken: Vec<u32> = (self.goods.iter())
            .filter(|good| match good.item {
                // A grenade that waits on a channel lies where it was set.
                Item::Grenade | Item::Parachute => good.fuse == 0 && good.channel == 0,
                Item::Pole | Item::Ramp => !good.planted,
                Item::Net => true,
                _ => false,
            })
            .filter(|good| {
                self.physics.body(good.id).is_some_and(|body| {
                    // A pole lying is taken anywhere along its length.
                    let middle = match good.item {
                        Item::Pole => {
                            let along = body.turn.apply(vec3(1.0, 0.0, 0.0));
                            let half = self.tuning.pole_height / 2.0;
                            body.pos + along * (at - body.pos).dot(along).clamp(-half, half)
                        }
                        _ => body.pos,
                    };
                    // A ramp is taken anywhere on it.
                    let reach = if good.item == Item::Ramp { reach + 12.0 } else { reach };
                    let level = (middle - at).ground().length();
                    level <= reach && (middle.z - at.z).abs() <= PLAYER_HEIGHT
                })
            })
            .map(|good| good.id)
            .collect();
        for id in taken {
            let item = self
                .goods
                .iter()
                .find(|good| good.id == id)
                .map(|good| good.item);
            self.remove_good(id, events);
            match item {
                Some(Item::Parachute) => self.crew[seat].chutes += 1,
                Some(Item::Pole) => self.crew[seat].poles += 1,
                Some(Item::Net) => self.crew[seat].nets += 1,
                Some(Item::Ramp) => self.crew[seat].ramps += 1,
                _ => self.crew[seat].grenades += 1,
            }
            events.push(Event::PickedUp { seat: seat as u32 });
        }
    }

    /// After the step: each lit grenade's fuse burns a frame, and one burned
    /// down goes off where it is.
    pub(crate) fn burn_fuses(&mut self, events: &mut Vec<Event>) {
        let frame = self.frame;
        self.blasts.retain(|blast| frame.saturating_sub(blast.frame) <= BLAST_FRAMES);
        let mut spent = Vec::new();
        for good in &mut self.goods {
            if good.fuse > 0 {
                good.fuse -= 1;
                // A parachute's is its flight, after which it lies where it
                // is, on no channel, to be taken; a grenade's goes off.
                if good.fuse == 0 && good.item == Item::Parachute {
                    (good.channel, good.seat) = (0, 0);
                }
                if good.fuse == 0 && good.item == Item::Grenade {
                    spent.push(good.id);
                }
            }
        }
        for id in spent {
            let at = self.physics.body(id).map(|body| body.pos);
            self.remove_good(id, events);
            if let Some(at) = at {
                self.pulse(at, events);
            }
        }
    }

    /// A pulse at `at`: every body the physics moves within its reach, but a
    /// plunger, is pushed away from it and a little up, by a speed that
    /// falls to nothing at the reach's end and is less for a heavier thing.
    /// A player on their feet it pushes at a knock's speed or more goes limp.
    pub(crate) fn pulse(&mut self, at: Vec3, events: &mut Vec<Event>) {
        let (reach, fling) = (self.tuning.pulse_reach, self.tuning.pulse_fling);
        let push = self.tuning.pulse_push * self.player_mass();
        let knock = self.tuning.knock_speed;
        // The plane is its box and its wings, welded: pushed as one, at the
        // box.
        let plane = self.plane_mass();
        let near: Vec<(u32, Vec3)> = (self.physics.bodies())
            .filter(|body| body.kind == BodyKind3::Dynamic)
            .filter(|body| body.id != WINGS && !is_plunger(body.id))
            .map(|body| (body.id, body.pos))
            .collect();
        let mut pushed = 0;
        for (id, pos) in near {
            let gap = pos - at;
            let far = gap.length();
            let mass = if id == PLANE { plane } else { self.physics.mass(id) };
            let Some(mass) = mass.filter(|mass| *mass > 0.0) else {
                continue;
            };
            if far >= reach || reach <= 0.0 {
                continue;
            }
            let out = if far > 0.01 {
                gap * (1.0 / far)
            } else {
                vec3(0.0, 0.0, 1.0)
            };
            let way = out + vec3(0.0, 0.0, LIFT);
            let way = way * (1.0 / way.length().max(f32::MIN_POSITIVE));
            let speed = (push / mass).min(fling) * (1.0 - far / reach);
            self.physics.push(id, way * (speed * mass));
            pushed += 1;
            if let Some((seat, 0)) = seat_of(id)
                && speed >= knock
                && self.crew[seat].here
                && self.crew[seat].limp == 0
            {
                self.go_limp(seat);
                events.push(Event::Blasted { seat: seat as u32 });
            }
        }
        self.blasts.push(Blast {
            at,
            frame: self.frame,
        });
        self.done.pulsed = true;
        events.push(Event::Pulse { pushed });
    }

    /// Each pulse of the last frames: a flash at its middle that shrinks and
    /// a ring of sparks that grows to its reach.
    pub(crate) fn draw_blasts(&self, d: &mut DrawList) {
        const SPARKS: u32 = 16;
        for (index, blast) in self.blasts.iter().enumerate() {
            let age = self.frame.saturating_sub(blast.frame);
            if age > BLAST_FRAMES {
                continue;
            }
            let grown = (age as f32 + 1.0) / (BLAST_FRAMES as f32 + 1.0);
            let radius = self.tuning.pulse_reach * 0.7 * grown;
            let side = 2.0 + 7.0 * (1.0 - grown);
            let id = index as u32;
            let flash = 4.0 + 20.0 * (1.0 - grown);
            d.block(blast.at, vec3(flash, flash, flash), HUD_INK)
                .no_shadow()
                .tag("blast", id);
            for spark in 0..SPARKS {
                let angle = TAU * spark as f32 / SPARKS as f32;
                let spoke = Vec2::from_angle(angle) * radius;
                d.block(
                    blast.at + vec3(spoke.x, spoke.y, 2.0 + 10.0 * grown),
                    vec3(side, side, side),
                    PAINT,
                )
                .turn(angle)
                .no_shadow()
                .tag("blast", id);
            }
        }
    }
}
