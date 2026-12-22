//! The deck fan: bought at the shop and set down by the supply helicopter
//! facing the stern, it blows on everything in a cone in front of it, as far
//! as `fan_reach`, less the farther off: the plane, players, and the things
//! the crew bought. Down the deck it slows a plane, sideways it pushes one
//! toward a side, and a player who walks into it is pushed back. A player on
//! their feet beside it turns it with `a` to blow the way they face; it is a
//! body the physics moves, so it can be shoved and dragged too.

use std::f32::consts::PI;

use engine::prelude::*;
use physics::prelude::*;

use crate::models::{FAN_BLADES_AT, FAN_FRAMES, spin};
use crate::{CRATE, Event, Good, Item, PLANE, Phase, World, player_id};

/// The box a fan's body is, round its foot, its yoke and its shroud, and its
/// middle's height over its origin on the ground.
pub const FAN_SIZE: Vec3 = vec3(14.0, 30.0, 30.0);

/// The most a fan speeds up what it blows on, but the plane, in gravities.
pub const MOST_PUSH: f32 = 3.0;

/// A fan with its origin, on the ground under it, at `foot`, weighing
/// `mass`, facing the stern.
pub fn fan_body(foot: Vec3, mass: f32) -> NewBody3 {
    let volume = FAN_SIZE.x * FAN_SIZE.y * FAN_SIZE.z;
    let middle = foot + vec3(0.0, 0.0, FAN_SIZE.z / 2.0);
    NewBody3::dynamic(Shape3::Box { size: FAN_SIZE }, middle)
        .turn(Turn3::about_z(PI))
        .density((mass / volume).max(f32::MIN_POSITIVE))
        .friction(1.2)
        .damping(0.1, 3.0)
}

impl Good {
    /// Whether a fan blows: it does on no channel, and on one once its click
    /// has come.
    pub fn blows(&self) -> bool {
        self.channel == 0 || self.running
    }
}

impl World {
    /// Every fan on the deck: its body's id, where its middle is and the way
    /// it blows, seen from above.
    pub fn fans(&self) -> impl Iterator<Item = (u32, Vec3, Vec2)> + '_ {
        (self.goods.iter())
            .filter(|good| good.item == Item::Fan)
            .filter_map(|good| {
                let body = self.physics.body(good.id)?;
                let toward = body.turn.apply(vec3(1.0, 0.0, 0.0)).ground();
                let length = toward.length();
                (length > 0.01).then(|| (good.id, body.pos, toward * (1.0 / length)))
            })
    }

    /// The fan seat `seat` stands beside, within `fan_reach_turn`, if they
    /// are on their feet.
    pub fn fan_near(&self, seat: usize) -> Option<u32> {
        let member = self.crew.get(seat)?;
        if !member.here || member.limp > 0 {
            return None;
        }
        let at = self.player(seat).pos.ground();
        (self.fans())
            .map(|(id, pos, _)| (id, (pos.ground() - at).length()))
            .filter(|(_, gap)| *gap <= self.tuning.fan_turn_reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }

    /// Seat `seat`'s `a` beside a fan: it is turned, upright, to blow the way
    /// they face. Whether there was one.
    pub(crate) fn aim_fan(&mut self, seat: usize, events: &mut Vec<Event>) -> bool {
        let Some(id) = self.fan_near(seat) else {
            return false;
        };
        let Some(body) = self.physics.body(id) else {
            return false;
        };
        let foot = vec3(body.pos.x, body.pos.y, FAN_SIZE.z / 2.0 + 0.5);
        let heading = self.crew[seat].heading;
        self.physics.place(id, foot, Turn3::about_z(heading));
        self.physics.set_velocity(id, Vec3::ZERO);
        events.push(Event::FanTurned { seat: seat as u32 });
        true
    }

    /// Before the step: each fan pushes on what is in the cone in front of
    /// it, within `fan_cone` of the way it blows and `fan_reach` of it, the
    /// most at the fan and nothing at its reach. The plane by its nearest
    /// end, `fan_brake` players' weight for each player on the deck, as the
    /// plane is scaled; anything else, a player, a thing the crew bought or
    /// the crate, `fan_push` players' weight, but never more than gives it
    /// [`MOST_PUSH`] times gravity, so a light thing blows away and is not
    /// shot off, and a heavy one hardly moves.
    pub(crate) fn blow_fans(&mut self) {
        if self.hangar() {
            return;
        }
        let still = |id: u32| self.goods.iter().any(|good| good.id == id && !good.blows());
        let fans: Vec<(u32, Vec3, Vec2)> = self.fans().filter(|(id, _, _)| !still(*id)).collect();
        if fans.is_empty() {
            return;
        }
        let tuning = &self.tuning;
        let weight = self.weight();
        let crew = self.crew_size().max(1) as f32;
        let (reach, cone) = (tuning.fan_reach.max(1.0), trig::cos(tuning.fan_cone));
        let mut targets: Vec<(u32, f32, f32)> = Vec::new();
        if self.phase == Phase::Catch && self.plane().is_some() {
            let half = self.flying().0.size.x / 2.0;
            targets.push((PLANE, half, tuning.fan_brake * weight * crew));
        }
        for seat in self.seats() {
            targets.push((player_id(seat), 0.0, tuning.fan_push * weight));
        }
        for good in &self.goods {
            if good.item != Item::Fan && !good.planted {
                targets.push((good.id, 0.0, tuning.fan_push * weight));
            }
        }
        if self.physics.body(CRATE).is_some() && self.physics.joint(crate::SLING).is_none() {
            targets.push((CRATE, 0.0, tuning.fan_push * weight));
        }
        let mut pushes = Vec::new();
        for (_, from, toward) in fans {
            for &(id, half, most) in &targets {
                let Some(body) = self.physics.body(id) else {
                    continue;
                };
                let gap = (body.pos - from).ground();
                let far = gap.length();
                if far < 0.5 {
                    continue;
                }
                if gap.dot(toward) / far < cone {
                    continue;
                }
                let near = (far - half).max(0.0);
                if near >= reach || body.pos.z < -20.0 {
                    continue;
                }
                let share = 1.0 - near / reach;
                let mut push = most * share;
                if id != PLANE {
                    let mass = self.physics.mass(id).unwrap_or(0.0);
                    push = push.min(mass * self.tuning.gravity * MOST_PUSH);
                }
                let push = toward * push;
                pushes.push((id, vec3(push.x, push.y, 0.0)));
            }
        }
        for (id, push) in pushes {
            self.physics.force(id, push, None);
        }
    }

    /// A fan as its body stands, its blades turning.
    pub(crate) fn draw_fan_good(&self, d: &mut DrawList, good: &Good) {
        let id = good.id;
        let Some(body) = self.physics.body(id) else {
            return;
        };
        let foot = body.pos - body.turn.apply(vec3(0.0, 0.0, FAN_SIZE.z / 2.0));
        // One that waits on a channel is still.
        let frame = if good.blows() { self.frame } else { 0 };
        let spin = spin(frame + id * 3, FAN_FRAMES);
        d.solid("fan", foot).orient(body.turn).tag("fan", id);
        d.solid("fan_blades", foot + body.turn.apply(FAN_BLADES_AT))
            .orient(body.turn * Turn3::about(vec3(1.0, 0.0, 0.0), spin))
            .tag("fan", id);
    }
}
