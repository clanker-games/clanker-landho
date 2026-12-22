//! The rescue: a player who falls in the sea is not put back on the deck at
//! once. They float, and the sea carries them clear of the ship's side, while
//! a helicopter flies in from out at sea. It hovers over them, winches them up
//! on a line, climbs, carries them over the deck dangling under it, lowers
//! them onto their start and lets go, and flies off the way it came.
//!
//! The helicopter is drawn from the `heli` solid; what is a body is only its
//! hook, a small ball the game flies, [`heli_id`], with a rope to the player,
//! [`winch_id`], so the player swings under it as the physics has it. Each
//! seat has a helicopter of its own: two players in the sea are two rescues.

use engine::prelude::*;
use physics::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::{ROTOR_AT, ROTOR_FRAMES, SLING_AT, TAIL_ROTOR_AT, spin};
use crate::ship::Ship;
use crate::{
    Event, FALL_Z, HULL, Member, PLAYER_HEIGHT, Plunger, SEA_LEVEL,
    World, draw_line, heli_id, player_id, winch_id,
};

/// The helicopter's hook, a ball.
pub const HOOK_RADIUS: f32 = 1.0;

/// How near its mark the helicopter must be to be there.
pub(crate) const ARRIVED: f32 = 2.0;
/// How much shorter than its line the gap to the player must be for the line
/// to have gone slack: the player is down on something.
pub(crate) const SLACK: f32 = 3.0;
/// The helicopter slows over the last of its way, closing this share of the
/// gap each second at most, so it settles on its mark and does not overshoot.
const EASE: f32 = 6.0;

/// The sea under a swimmer: each unit under its top lifts them by this much a
/// second squared more than gravity, and it damps their going up and down and
/// along by these, each second. At the top they weigh nothing, so they float
/// half under.
const BUOYANCY: f32 = 30.0;
const SINK_DRAG: f32 = 6.0;
const SWIM_DRAG: f32 = 2.0;

/// The air damps the swing of a player on the winch line, against the hook,
/// by this much each second; and the winch lets them down only once they hang
/// within `SETTLED` units of under the hook, swinging slower than
/// `SETTLED_SPEED` against it, so they come down on their mark.
pub(crate) const SWING_DRAG: f32 = 2.5;
pub(crate) const SETTLED: f32 = 6.0;
pub(crate) const SETTLED_SPEED: f32 = 20.0;

/// Where a rescue is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Lift {
    /// Flying in to hover over the player in the sea.
    Inbound,
    /// Hovering, winching them up.
    Hoist,
    /// Climbing, then carrying them over the deck to their start.
    Carry,
    /// Coming down over it and paying out the line until they are on the
    /// deck.
    Lower,
    /// They are back; it flies off the way it came, and is gone.
    Away,
}

/// A seat's helicopter: where its rescue is, where it came from and flies off
/// to, the way it faces, and its winch line's length while it is out.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Heli {
    pub lift: Lift,
    pub home: Vec3,
    pub heading: f32,
    pub line: f32,
}

impl Member {
    /// Whether the player is in the sea or on the helicopter's line, and not
    /// yet back on the deck.
    pub fn rescuing(&self) -> bool {
        self.heli.is_some_and(|heli| heli.lift != Lift::Away)
    }
}

/// The way out to sea from the ship's nearest side at `at`, level and of
/// length 1, and how far out from that side `at` is, seen from above:
/// negative under the deck.
pub fn off_the_ship(ship: Ship, at: Vec3) -> (Vec3, f32) {
    let (length, half) = (ship.length(), ship.width() / 2.0);
    let near = vec3(at.x.clamp(0.0, length), at.y.clamp(-half, half), at.z);
    let gap = (at - near).ground();
    let far = gap.length();
    if far > 0.0 {
        return (vec3(gap.x / far, gap.y / far, 0.0), far);
    }
    let to_side = half - at.y.abs();
    let to_end = at.x.min(length - at.x);
    if to_side <= to_end {
        (vec3(0.0, at.y.signum(), 0.0), -to_side)
    } else {
        let end = if at.x < length / 2.0 { -1.0 } else { 1.0 };
        (vec3(end, 0.0, 0.0), -to_end)
    }
}

/// From `from` toward `to` by one step at `speed` at most, slowing over the
/// last of the way.
pub(crate) fn toward(from: Vec3, to: Vec3, speed: f32) -> Vec3 {
    let gap = to - from;
    let far = gap.length();
    let step = speed.min(far * EASE) * DT;
    if far <= ARRIVED / 2.0 || step >= far {
        return to;
    }
    from + gap * (step / far)
}

/// A helicopter whose hook is at `hook`, facing `heading`, its rotors as they
/// have turned by step `frame`, tagged `heli` and `id`: a seat's own, or the
/// one that brings the crew's supplies.
///
/// The helicopter's solid has 296 triangles, and a camera may look up at it
/// close, so it casts no shadow: a box inside its cabin casts one for it (the
/// rule the planes keep, in `models`).
pub(crate) fn draw_heli_at(d: &mut DrawList, hook: Vec3, heading: f32, frame: u32, id: u32) {
    let rotor = spin(frame, ROTOR_FRAMES);
    let turn = Turn3::about_z(heading);
    let origin = hook - SLING_AT;
    d.block(origin + turn.apply(vec3(-8.0, 0.0, 19.0)), vec3(26.0, 16.0, 20.0), HULL)
        .orient(turn)
        .tag("heli", id);
    d.solid("heli", origin).orient(turn).no_shadow().tag("heli", id);
    d.solid("rotor", origin + turn.apply(ROTOR_AT))
        .orient(turn * Turn3::about_z(rotor))
        .tag("heli", id);
    d.solid("tail_rotor", origin + turn.apply(TAIL_ROTOR_AT))
        .orient(turn * Turn3::about(vec3(0.0, 1.0, 0.0), rotor))
        .no_shadow()
        .tag("heli", id);
}

impl World {
    /// Seat `seat`'s helicopter's hook, while there is one.
    pub fn heli_hook(&self, seat: usize) -> Option<Vec3> {
        self.physics.body(heli_id(seat)).map(|hook| hook.pos)
    }

    /// Seat `seat`'s player below the deck's edge is in the sea: every line on
    /// them is let go, they go limp, and a helicopter is called, or the one
    /// flying off from their last rescue turns back.
    pub(crate) fn overboard(&mut self, seat: usize, events: &mut Vec<Event>) {
        if self.crew[seat].rescuing() || self.player(seat).pos.z >= FALL_Z {
            return;
        }
        if self.crew[seat].tied {
            self.let_go(seat);
        }
        if self.crew[seat].plunger != Plunger::Held {
            self.drop_plunger(seat);
        }
        self.free(seat, events);
        self.crew[seat].canopy = 0;
        if self.crew[seat].limp == 0 {
            self.go_limp(seat);
        }
        let at = self.player(seat).pos;
        let heli = match self.crew[seat].heli {
            Some(heli) => Heli {
                lift: Lift::Inbound,
                ..heli
            },
            None => {
                let (out, _) = off_the_ship(self.ship, at);
                let tuning = &self.tuning;
                let home = vec3(at.x, at.y, 0.0) + out * tuning.heli_from
                    + vec3(0.0, 0.0, tuning.heli_height);
                let hook = NewBody3::moving(
                    Shape3::Ball {
                        radius: HOOK_RADIUS,
                    },
                    home,
                );
                self.physics.add(heli_id(seat), hook);
                Heli {
                    lift: Lift::Inbound,
                    home,
                    heading: (out * -1.0).ground().angle(),
                    line: 0.0,
                }
            }
        };
        self.crew[seat].heli = Some(heli);
        self.done.fell = true;
        events.push(Event::Fell { seat: seat as u32 });
    }

    /// Before the step: the sea holds up seat `seat`'s player where they are
    /// under its top, damps them, and carries them out from the ship's side
    /// until they are clear of it.
    pub(crate) fn swim(&mut self, seat: usize) {
        let id = player_id(seat);
        let (Some(body), Some(mass)) = (self.physics.body(id), self.physics.mass(id)) else {
            return;
        };
        let (pos, vel) = (body.pos, body.vel);
        let depth = SEA_LEVEL - pos.z;
        if depth <= 0.0 {
            return;
        }
        let tuning = &self.tuning;
        let lift = tuning.gravity + BUOYANCY * depth - SINK_DRAG * vel.z;
        let mut push = vec3(-vel.x * SWIM_DRAG, -vel.y * SWIM_DRAG, lift);
        let (out, off) = off_the_ship(self.ship, pos);
        if off < tuning.sea_clear {
            push = push + out * tuning.sea_current;
        }
        self.physics.force(id, push * mass, None);
    }

    /// Before the step: the air damps the swing of seat `seat`'s player on
    /// their winch line, as they move against its hook.
    pub(crate) fn swing(&mut self, seat: usize) {
        if !self.crew[seat]
            .heli
            .is_some_and(|heli| matches!(heli.lift, Lift::Hoist | Lift::Carry | Lift::Lower))
        {
            return;
        }
        let id = player_id(seat);
        let (Some(body), Some(hook), Some(mass)) = (
            self.physics.body(id),
            self.physics.body(heli_id(seat)),
            self.physics.mass(id),
        ) else {
            return;
        };
        let against = (body.vel - hook.vel).ground();
        let drag = vec3(against.x, against.y, 0.0) * (-SWING_DRAG * mass);
        self.physics.force(id, drag, None);
    }

    /// Seat `seat`'s winch line, `length` long, from the player to the hook
    /// as the two stand now.
    fn winch(&mut self, seat: usize, length: f32) {
        let (Some(hook), player) = (self.heli_hook(seat), self.player(seat).pos) else {
            return;
        };
        self.physics.unjoin(winch_id(seat));
        let line = NewJoint3::rope(player_id(seat), player, Some(heli_id(seat)), hook, length);
        self.physics.join(winch_id(seat), line);
    }

    /// After the step: seat `seat`'s helicopter flies one step of its rescue
    /// toward its mark, and what it does there.
    pub(crate) fn fly_heli(&mut self, seat: usize, events: &mut Vec<Event>) {
        let (Some(mut heli), Some(hook)) = (self.crew[seat].heli, self.heli_hook(seat)) else {
            return;
        };
        if self.crew[seat].rescuing() {
            // The winch line is the only line on them.
            self.free(seat, events);
        }
        let player = self.player(seat).pos;
        let tuning = &self.tuning;
        let drop = self.ship.spots()[seat];
        let carry = tuning.heli_height;
        let climbing = hook.z < carry - ARRIVED;
        let target = match heli.lift {
            Lift::Inbound => vec3(player.x, player.y, SEA_LEVEL + tuning.heli_hover),
            Lift::Hoist => hook,
            Lift::Carry if climbing => vec3(hook.x, hook.y, carry),
            Lift::Carry => vec3(drop.x, drop.y, carry),
            Lift::Lower => vec3(drop.x, drop.y, tuning.heli_hover),
            Lift::Away => heli.home,
        };
        let next = toward(hook, target, tuning.heli_speed);
        let moved = (next - hook).ground();
        if moved.length() > 0.5 {
            heli.heading = moved.angle();
        }
        self.physics.move_to(heli_id(seat), next, Turn3::NONE);
        let there = (next - target).length() < ARRIVED;
        let who = seat as u32;
        match heli.lift {
            Lift::Inbound => {
                let clear = off_the_ship(self.ship, player).1 >= tuning.sea_clear - 1.0;
                let afloat = player.z < SEA_LEVEL + PLAYER_HEIGHT;
                if there && clear && afloat {
                    heli.line = (hook - player).length() + 1.0;
                    heli.lift = Lift::Hoist;
                    self.winch(seat, heli.line);
                    events.push(Event::Winched { seat: who });
                }
            }
            Lift::Hoist => {
                heli.line = (heli.line - tuning.winch_speed * DT).max(tuning.winch_short);
                if heli.line <= tuning.winch_short {
                    heli.lift = Lift::Carry;
                }
                self.winch(seat, heli.line);
            }
            Lift::Carry => {
                if there && !climbing {
                    heli.lift = Lift::Lower;
                }
            }
            Lift::Lower => {
                let (Some(hook_body), Some(body)) =
                    (self.physics.body(heli_id(seat)), self.physics.body(player_id(seat)))
                else {
                    return;
                };
                let under = (body.pos - hook_body.pos).ground().length();
                let swinging = (body.vel - hook_body.vel).length();
                let settled = under < SETTLED && swinging < SETTLED_SPEED;
                let lowering = heli.line > tuning.winch_short;
                if there && (settled || lowering) {
                    let slack = (hook - player).length() < heli.line - SLACK;
                    let out = heli.line > tuning.heli_hover + 40.0;
                    if slack || out {
                        self.physics.unjoin(winch_id(seat));
                        heli.lift = Lift::Away;
                        let lie = self.tuning.rescue_lie.max(1);
                        self.crew[seat].limp = lie;
                        self.done.rescued = true;
                        events.push(Event::Rescued { seat: who });
                    } else {
                        heli.line += tuning.winch_speed * DT;
                        self.winch(seat, heli.line);
                    }
                }
            }
            Lift::Away => {
                if there {
                    self.physics.remove(heli_id(seat));
                    self.crew[seat].heli = None;
                    return;
                }
            }
        }
        self.crew[seat].heli = Some(heli);
    }

    /// Seat `seat`'s helicopter and its line gone, for a player who leaves or
    /// comes on afresh.
    pub(crate) fn remove_heli(&mut self, seat: usize) {
        self.physics.remove(heli_id(seat));
        if let Some(member) = self.crew.get_mut(seat) {
            member.heli = None;
        }
    }

    /// The line in the middle of the screen of seat `seat` while they are
    /// being fetched from the sea.
    pub fn rescue_banner(&self, seat: usize) -> Option<&'static str> {
        let heli = self.crew.get(seat)?.heli?;
        match heli.lift {
            Lift::Inbound => Some("MAN OVERBOARD! HELP IS COMING."),
            Lift::Hoist | Lift::Carry | Lift::Lower => Some("HANG ON. BACK TO THE SHIP."),
            Lift::Away => None,
        }
    }

    /// Every seat's helicopter, its rotors turning, and its winch line.
    pub(crate) fn draw_helis(&self, d: &mut DrawList) {
        for seat in self.seats() {
            let (Some(heli), Some(hook)) = (self.crew[seat].heli, self.heli_hook(seat)) else {
                continue;
            };
            draw_heli_at(d, hook, heli.heading, self.frame, heli_id(seat));
            if let Some(line) = self.physics.joint(winch_id(seat)) {
                draw_line(d, line.from, line.to, "winch", line.id);
            }
        }
    }

    /// The invariants of seat `seat`'s rescue: its hook is there when it has
    /// a helicopter and only then, its winch line while it holds them and
    /// only then, and a player being fetched lies limp.
    pub(crate) fn check_rescue(&self, seat: usize, member: &Member) -> Result<(), String> {
        let hook = self.physics.body(heli_id(seat)).is_some();
        if hook != member.heli.is_some() {
            return Err(format!(
                "seat {seat}'s helicopter is {:?} and its hook is there is {hook}",
                member.heli
            ));
        }
        let holds = member
            .heli
            .is_some_and(|heli| matches!(heli.lift, Lift::Hoist | Lift::Carry | Lift::Lower));
        let line = self.physics.joint(winch_id(seat)).is_some();
        if line != holds {
            return Err(format!(
                "seat {seat}'s helicopter is {:?} and its winch line is there is {line}",
                member.heli
            ));
        }
        if member.rescuing() && (member.limp == 0 || !member.here) {
            return Err(format!(
                "seat {seat} is being rescued, here {} and limp for {}",
                member.here, member.limp
            ));
        }
        Ok(())
    }
}
