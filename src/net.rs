//! The net: bought at the shop, it comes rolled up in the crate, and a
//! player on their feet who walks over it carries it. Beside a planted pole,
//! `a` ties one end of it there, and beside a second pole, the other: the
//! net is hung between the two, from the deck to the poles' tops. A plane
//! whose nose runs through it, hook or no hook, is caught in it, which
//! holds it back as several arresting wires would until it has paid out all
//! it has and tears. It is used once, and costs the plane a little; one
//! hung and never run into stays until the run ends. A pole pulled up takes
//! the net hung on it back to the player who pulled it, and a pole snapped
//! takes it with it.

use engine::prelude::*;

use physics::prelude::*;

use crate::{Event, World, draw_line};

/// What a net hung between two poles is: their ids.
pub type Hung = (u32, u32);

/// The size of a net rolled up, as it lies on the deck.
pub const ROLL: Vec3 = vec3(24.0, 8.0, 8.0);

/// A net rolled up at `pos`, moving at `vel`.
pub fn roll_body(pos: Vec3, vel: Vec3) -> NewBody3 {
    NewBody3::dynamic(Shape3::Box { size: ROLL }, pos)
        .velocity(vel)
        .density(0.1)
        .friction(0.8)
        .damping(0.1, 2.0)
}

impl World {
    /// Seat `seat`'s `a` beside a planted pole while they carry a net: the
    /// first pole takes its first end, and a second pole its other, which
    /// hangs it. Whether it did either.
    pub(crate) fn hang_net(&mut self, seat: usize, events: &mut Vec<Event>) -> bool {
        if self.crew[seat].nets == 0 {
            return false;
        }
        let Some(pole) = self.pole_near(seat) else {
            return false;
        };
        let who = seat as u32;
        match self.crew[seat].net_end {
            Some(first) if first == pole => false,
            Some(first) if self.is_pole(first) => {
                self.nets.push((first, pole));
                let member = &mut self.crew[seat];
                member.nets -= 1;
                member.net_end = None;
                self.done.net_hung = true;
                events.push(Event::NetHung { seat: who });
                true
            }
            _ => {
                self.crew[seat].net_end = Some(pole);
                events.push(Event::NetTied { seat: who });
                true
            }
        }
    }

    /// Pole `pole` is pulled up by seat `seat`: each net hung on it comes
    /// down and back to them, and so does a first end tied there.
    pub(crate) fn unhang(&mut self, seat: usize, pole: u32) {
        let before = self.nets.len();
        self.nets.retain(|(a, b)| *a != pole && *b != pole);
        let back = (before - self.nets.len()) as u32;
        let member = &mut self.crew[seat];
        member.nets += back;
        if member.net_end == Some(pole) {
            member.net_end = None;
        }
    }

    /// Every net hung between two poles that both still stand, the rest
    /// gone with the pole that went; and every first end tied to a pole
    /// that went let go.
    pub(crate) fn tend_nets(&mut self) {
        let standing: Vec<u32> = self.poles().map(|(id, _)| id).collect();
        self.nets.retain(|(a, b)| standing.contains(a) && standing.contains(b));
        for member in &mut self.crew {
            if member.net_end.is_some_and(|end| !standing.contains(&end)) {
                member.net_end = None;
            }
        }
    }

    /// Where net `net` hangs: each pole's foot.
    pub fn net_feet(&self, net: Hung) -> Option<(Vec3, Vec3)> {
        let foot = |id: u32| self.poles().find(|(pole, _)| *pole == id).map(|(_, foot)| foot);
        Some((foot(net.0)?, foot(net.1)?))
    }

    /// Each hung net: a mesh of rope from one pole to the other, from near
    /// the deck to near the poles' tops.
    pub(crate) fn draw_nets(&self, d: &mut DrawList) {
        let height = self.tuning.pole_height;
        for (index, net) in self.nets.iter().enumerate() {
            let Some((from, to)) = self.net_feet(*net) else {
                continue;
            };
            let id = index as u32 * 32;
            let up = |z: f32| vec3(0.0, 0.0, z);
            let rows = 4;
            for row in 0..rows {
                let z = 3.0 + (height - 7.0) * row as f32 / (rows - 1) as f32;
                draw_line(d, from + up(z), to + up(z), "net", id + row);
            }
            let across = (to - from).length();
            let columns = ((across / 18.0) as u32).clamp(2, 24);
            for column in 0..=columns {
                let at = from + (to - from) * (column as f32 / columns as f32);
                draw_line(d, at + up(3.0), at + up(height - 4.0), "net", id + rows + column);
            }
        }
    }
}
