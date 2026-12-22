//! A parachute that saves its player. `chute` on one's feet throws it at
//! things; off one's feet in the air, flung by a plane or over the deck's
//! edge, it opens over the player who has one in their pocket. The canopy
//! lifts them once as it fills, brakes the way they fly, and lets them down
//! slowly; the arrows glide them the way the view faces, and with none held
//! they drift toward the deck. Down on the deck they stand at once. Down in
//! the sea they are fetched as anyone is. It is used once.

use engine::prelude::*;

use crate::chute::{CANOPY_SCALE, canopy_turn};
use crate::{Event, PLAYER_HEIGHT, World, draw_line, player_id};

/// How high over the deck a flung player is before a canopy has room to
/// open.
const ROOM: f32 = 20.0;
/// The frames after it opens in which touching something does not land it.
const FILLING: u32 = 15;
/// The share of gravity it falls by until it has its speed down.
const FLOAT: f32 = 0.5;
/// How far over the player's middle its lines meet.
const RISER: f32 = 14.0;

impl World {
    /// Whether seat `seat`'s `chute` opens over them: they have one, are in
    /// the air, touching nothing, and off their feet or past the deck's edge.
    pub fn can_bail(&self, seat: usize) -> bool {
        let Some(member) = self.crew.get(seat) else {
            return false;
        };
        if !member.here || member.rescuing() || member.canopy > 0 || member.chutes == 0 {
            return false;
        }
        let at = self.player(seat).pos;
        let over = self.ship.over_deck(at);
        let clear = if over { member.limp > 0 && at.z > ROOM } else { at.z > crate::FALL_Z };
        clear && self.physics.touching(player_id(seat)).is_empty()
    }

    /// A parachute from seat `seat`'s pocket opens over them.
    pub(crate) fn bail(&mut self, seat: usize, events: &mut Vec<Event>) {
        if self.crew[seat].limp == 0 {
            self.go_limp(seat);
        }
        let id = player_id(seat);
        let vel = self.player(seat).vel;
        let up = vel.z.max(self.tuning.save_lift);
        self.physics.set_velocity(id, vec3(vel.x, vel.y, up));
        self.physics.set_spin(id, Vec3::ZERO);
        self.crew[seat].chutes -= 1;
        self.crew[seat].canopy = 1;
        events.push(Event::Bailed { seat: seat as u32 });
    }

    /// Before the step: seat `seat`'s canopy, if one is over them, holds them
    /// up and glides them by the arrows, or toward the deck with none held.
    pub(crate) fn glide(&mut self, seat: usize, input: &Input) {
        if self.crew[seat].canopy == 0 || self.crew[seat].rescuing() {
            return;
        }
        let id = player_id(seat);
        let Some(mass) = self.physics.mass(id) else {
            return;
        };
        self.crew[seat].canopy = self.crew[seat].canopy.saturating_add(1);
        let tuning = &self.tuning;
        let player = self.player(seat);
        let (at, vel) = (player.pos, player.vel);
        let (ahead, aside) = (-input.axis_y(), input.axis_x());
        let forward = Vec2::from_angle(self.crew[seat].heading);
        let steer = forward * ahead + vec2(-forward.y, forward.x) * aside;
        let wanted = if steer.length() > 0.01 {
            steer * (tuning.save_glide / steer.length())
        } else {
            // Well inboard of the edge, so they do not come down on it.
            let side = self.ship.width() / 2.0 - 20.0;
            let home = vec2(at.x.clamp(20.0, self.ship.length() - 20.0), at.y.clamp(-side, side));
            let gap = home - at.ground();
            gap * (tuning.save_glide * 0.6 / gap.length().max(tuning.save_glide * 0.6))
        };
        let change = wanted - vel.ground();
        let most = tuning.save_brake;
        let level = change * (most / (change.length() / DT).max(most) / DT);
        let fall = -tuning.save_fall;
        let up = if vel.z < fall {
            tuning.gravity + ((fall - vel.z) / DT).min(tuning.gravity * 4.0)
        } else {
            // It falls slower and slower toward its speed.
            tuning.gravity * (1.0 - FLOAT * ((vel.z - fall) / tuning.save_fall).min(1.0))
        };
        self.physics.force(id, vec3(level.x, level.y, up) * mass, None);
    }

    /// After the step: seat `seat` has come down under their canopy. On
    /// something, they stand on it; in the sea it is gone, and they are
    /// fetched.
    pub(crate) fn land(&mut self, seat: usize, events: &mut Vec<Event>) {
        let member = &self.crew[seat];
        if member.canopy == 0 {
            return;
        }
        let at = self.player(seat).pos;
        let down = !self.physics.touching(player_id(seat)).is_empty() && at.z > 0.0;
        if member.canopy > FILLING && down {
            self.crew[seat].canopy = 0;
            self.stand(seat, vec3(at.x, at.y, at.z.max(PLAYER_HEIGHT / 2.0)));
            self.done.saved = true;
            events.push(Event::Saved { seat: seat as u32 });
        }
    }

    /// Each canopy over its player, on its lines.
    pub(crate) fn draw_canopies(&self, d: &mut DrawList) {
        for seat in self.seats() {
            if self.crew[seat].canopy == 0 {
                continue;
            }
            let id = player_id(seat);
            let player = self.player(seat);
            let load = player.pos + vec3(0.0, 0.0, RISER);
            // It leans back against the way they glide.
            let lean = player.vel.ground() * -0.002;
            draw_line(d, player.pos, load, "canopy", id);
            d.solid("chute", load)
                .orient(canopy_turn(vec3(lean.x, lean.y, 1.0)))
                .scale(CANOPY_SCALE)
                .tag("canopy", id);
        }
    }
}
