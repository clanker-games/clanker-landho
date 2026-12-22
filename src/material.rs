//! What a line is made of. Every gun shoots rope; chain and rubber band are
//! bought at the shop once each and are the crew's for the run, and then each
//! player switches their gun between them with the action `material`, at any
//! time. A line is what the gun was set to as its plunger was shot, and stays
//! it when it is tied across and when the plane runs into it.
//!
//! - **Rope** has a little slack and frays: held fast at both ends and pulled
//!   harder than `rope_holds`, it wears, its strands standing out, and then
//!   snaps. As an arresting wire it pays out long and gently.
//! - **Chain** has no slack and does not wear. As a wire it holds harder and
//!   for less far, so it stops a plane short, at more strain. Past
//!   `chain_holds`, or at the end of what it pays out, it snaps clean and the
//!   ends whip whoever stands by them off their feet.
//! - **Rubber band** stretches to `band_stretch` times its length and pulls
//!   back the harder the farther it is stretched. A plane that runs into one
//!   is slowed, stopped and shot back the way it came; a player on one is a
//!   stone in a sling. Stretched to its end it snaps, and whips as a chain
//!   does.
//!
//! What a line is, and how worn, is a [`Strand`] by the line's joint; a line
//! with none is new rope. A band's joint is a rope as long as it stretches,
//! and its pull a force of the game's own.

use engine::prelude::*;
use physics::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    DARK, Event, MATERIAL, ROPE, SEATS, STEEL, VEST, World, along, is_plane,
    player_id, plunger_line_id,
};

/// What a line is made of.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Material {
    #[default]
    Rope,
    Chain,
    Band,
}

impl Material {
    pub const ALL: [Material; 3] = [Material::Rope, Material::Chain, Material::Band];

    pub fn name(self) -> &'static str {
        match self {
            Material::Rope => "ROPE",
            Material::Chain => "CHAIN",
            Material::Band => "BAND",
        }
    }
}

/// What the line of joint `id` is made of; its length at rest, for a band;
/// and how worn it is, from 0 to 1 where it snaps.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Strand {
    pub id: u32,
    pub material: Material,
    pub rest: f32,
    pub wear: f32,
}

/// The wear at which a rope is seen and heard to fray.
pub const FRAYED: f32 = 0.35;
/// How near an end of a chain or a band that snaps knocks a player over, and
/// the speed it sends them off at.
const WHIP_REACH: f32 = 42.0;
const WHIP_SPEED: f32 = 110.0;

impl World {
    /// The materials the crew has, rope first.
    pub fn stock(&self) -> impl Iterator<Item = Material> + '_ {
        (Material::ALL.into_iter()).filter(|it| *it == Material::Rope || self.materials.contains(it))
    }

    /// A fresh `material` by seat `seat`: their gun is set to the next the
    /// crew has. The line that is out stays what it is.
    pub(crate) fn switch(&mut self, seat: usize, input: &Input, events: &mut Vec<Event>) {
        let held = input.held(MATERIAL);
        let fresh = held && !self.crew[seat].held_material;
        self.crew[seat].held_material = held;
        if !fresh {
            return;
        }
        let stock: Vec<Material> = self.stock().collect();
        let now = stock.iter().position(|it| *it == self.crew[seat].material).unwrap_or(0);
        let next = stock[(now + 1) % stock.len()];
        if next != self.crew[seat].material {
            self.crew[seat].material = next;
            events.push(Event::Switched { seat: seat as u32, material: next });
        }
    }

    /// What the line of joint `id` is made of, and how worn.
    pub fn strand(&self, id: u32) -> Strand {
        (self.strands.iter().find(|strand| strand.id == id).copied()).unwrap_or(Strand {
            id,
            material: Material::Rope,
            rest: 0.0,
            wear: 0.0,
        })
    }

    /// The line of joint `strand.id` is `strand` from now on.
    pub(crate) fn set_strand(&mut self, strand: Strand) {
        self.strands.retain(|old| old.id != strand.id);
        if strand.material != Material::Rope || strand.wear > 0.0 {
            self.strands.push(strand);
        }
    }

    /// The length of the joint and the length at rest of a line of
    /// `material` tied over `gap`.
    pub(crate) fn cut_to(&self, material: Material, gap: f32) -> (f32, f32) {
        let tuning = &self.tuning;
        match material {
            Material::Rope => (gap + tuning.plunger_slack, 0.0),
            Material::Chain => (gap + 0.5, 0.0),
            Material::Band => {
                let rest = gap.max(tuning.reel_min);
                (rest * tuning.band_stretch.max(1.1), rest)
            }
        }
    }

    /// Before the step: each stretched band pulls its two ends together, and
    /// one at the end of its stretch snaps.
    pub(crate) fn stretch_bands(&mut self, events: &mut Vec<Event>) {
        let physics = &self.physics;
        self.strands.retain(|strand| physics.joint(strand.id).is_some());
        let crew = self.crew_size().max(1) as f32;
        let mut pushes = Vec::new();
        let mut over = Vec::new();
        for strand in self.strands.iter().filter(|strand| strand.material == Material::Band) {
            let Some(line) = self.physics.joint(strand.id).copied() else {
                continue;
            };
            let JointKind3::Rope { length } = line.kind else {
                continue;
            };
            let gap = line.to - line.from;
            let far = gap.length();
            if far >= length - 1.0 {
                over.push(line);
                continue;
            }
            if far <= strand.rest {
                continue;
            }
            let toward = gap * (1.0 / far.max(0.01));
            let speed = |id: u32| self.physics.body(id).map_or(Vec3::ZERO, |body| body.vel);
            let parting = (line.b.map_or(Vec3::ZERO, speed) - speed(line.a)).dot(toward);
            // To the plane it pulls as the crew is many, as a wire does.
            let scale = if line.b.is_some_and(is_plane) || is_plane(line.a) { crew } else { 1.0 };
            let share = (far - strand.rest) / (length - strand.rest).max(1.0);
            let most = self.tuning.band_pull * self.weight() * scale;
            // A light thing on it is not shot off the ship.
            let lightest = [Some(line.a), line.b]
                .into_iter()
                .flatten()
                .filter(|id| self.physics.body(*id).is_some_and(|it| it.kind == BodyKind3::Dynamic))
                .filter_map(|id| self.physics.mass(id))
                .fold(f32::INFINITY, f32::min);
            let most = most.min(lightest * self.tuning.gravity * 6.0);
            let pull = (most * share * (1.0 + parting * 0.002)).clamp(0.0, most * 1.2);
            pushes.push((line.a, toward * pull, line.from));
            if let Some(b) = line.b {
                pushes.push((b, toward * -pull, line.to));
            }
        }
        for (id, force, at) in pushes {
            self.physics.force(id, force, Some(at));
        }
        for line in over {
            self.snap(line, Material::Band, events);
        }
    }

    /// After the step: a rope held fast at both ends that pulls harder than
    /// it holds wears, and one worn through snaps; so does a chain, at once,
    /// past what it holds.
    pub(crate) fn wear_lines(&mut self, events: &mut Vec<Event>) {
        let crew = self.crew_size().max(1) as f32;
        let each = (self.weight() * crew).max(f32::MIN_POSITIVE);
        let (rope, chain) = (self.tuning.rope_holds, self.tuning.chain_holds);
        let lines: Vec<Joint3> = (self.ties.iter().copied())
            .chain((0..SEATS).map(plunger_line_id))
            .filter_map(|id| self.physics.joint(id).copied())
            .collect();
        for line in lines {
            let mut strand = self.strand(line.id);
            let pull = line.pull / each;
            let holds = match strand.material {
                Material::Rope => rope,
                Material::Chain => chain,
                Material::Band => continue,
            };
            if pull <= holds {
                continue;
            }
            let before = strand.wear;
            // Twice what it holds wears it through in `rope_wears` seconds; a
            // chain has no such patience.
            let wears = match strand.material {
                Material::Rope => self.tuning.rope_wears.max(DT),
                _ => 0.1,
            };
            strand.wear += (pull / holds.max(0.1) - 1.0).min(2.0) * DT / wears;
            if strand.material == Material::Rope && before < FRAYED && strand.wear >= FRAYED {
                events.push(Event::Frayed);
            }
            if strand.wear >= 1.0 {
                self.snap(line, strand.material, events);
            } else {
                self.set_strand(strand);
            }
        }
    }

    /// The line `line` of `material` snaps: a tie is gone, a gun's plunger is
    /// back in it, and a chain's or a band's ends whip.
    fn snap(&mut self, line: Joint3, material: Material, events: &mut Vec<Event>) {
        match (0..SEATS).find(|seat| plunger_line_id(*seat) == line.id) {
            Some(seat) => self.drop_plunger(seat),
            None => {
                self.physics.unjoin(line.id);
                self.ties.retain(|tie| *tie != line.id);
            }
        }
        self.strands.retain(|strand| strand.id != line.id);
        self.done.snapped = true;
        events.push(Event::Snapped { material });
        if material != Material::Rope {
            self.whip(line.from, line.to, events);
        }
    }

    /// The two ends of a line that snapped between `from` and `to` fly back
    /// to where they are tied: a player on their feet by either goes down.
    pub(crate) fn whip(&mut self, from: Vec3, to: Vec3, events: &mut Vec<Event>) {
        for seat in self.seats().collect::<Vec<_>>() {
            let member = &self.crew[seat];
            if member.limp > 0 || member.rescuing() {
                continue;
            }
            let at = self.player(seat).pos;
            for (end, other) in [(from, to), (to, from)] {
                if (at - end).length() > WHIP_REACH {
                    continue;
                }
                let away = (end - other).ground();
                let away = away * (1.0 / away.length().max(0.01));
                self.go_limp(seat);
                let vel = vec3(away.x * WHIP_SPEED, away.y * WHIP_SPEED, WHIP_SPEED);
                self.physics.set_velocity(player_id(seat), vel);
                events.push(Event::Knocked { seat: seat as u32 });
                break;
            }
        }
    }

    /// Seat `seat` reels in a band: it is shorter at rest, and does the rest
    /// itself.
    pub(crate) fn reel_band(&mut self, seat: usize) {
        let mut strand = self.strand(plunger_line_id(seat));
        let shorter = strand.rest - self.tuning.reel_speed * DT;
        strand.rest = shorter.max(self.tuning.reel_min);
        self.set_strand(strand);
    }

    /// A run is over: the crew has rope alone.
    pub(crate) fn clear_materials(&mut self) {
        self.materials.clear();
        for member in &mut self.crew {
            (member.material, member.shot_with) = (Material::Rope, Material::Rope);
        }
    }

    /// How stretched the band of joint `id` is, 0 at rest to 1 at its end.
    fn stretch(&self, strand: &Strand) -> f32 {
        let Some(line) = self.physics.joint(strand.id) else {
            return 0.0;
        };
        let JointKind3::Rope { length } = line.kind else {
            return 0.0;
        };
        let far = (line.to - line.from).length();
        ((far - strand.rest) / (length - strand.rest).max(1.0)).clamp(0.0, 1.0)
    }

    /// The line of joint `line`, as what it is.
    pub(crate) fn draw_strand(&self, d: &mut DrawList, line: &Joint3, tag: &'static str) {
        let strand = self.strand(line.id);
        let worn = match strand.material {
            Material::Band => self.stretch(&strand),
            _ => strand.wear,
        };
        draw_material(d, (line.from, line.to), strand.material, worn, tag, line.id);
    }

    /// The invariants of the lines' materials: the crew owns what each gun is
    /// set to, each strand's line is there, listed once, and a rope is on the
    /// list only when worn.
    pub(crate) fn check_strands(&self) -> Result<(), String> {
        for (seat, member) in self.crew.iter().enumerate() {
            if !self.stock().any(|it| it == member.material) {
                return Err(format!("seat {seat}'s gun is set to {:?}, not the crew's", member.material));
            }
        }
        for (index, strand) in self.strands.iter().enumerate() {
            let twice = self.strands[..index].iter().any(|other| other.id == strand.id);
            let sound = strand.rest.is_finite() && (0.0..1.0).contains(&strand.wear);
            if twice || !sound {
                return Err(format!("{strand:?} is listed twice, or worn through"));
            }
        }
        Ok(())
    }
}

/// A line from `from` to `to` of `material`. `worn`, 0 to 1, is a rope's wear,
/// which stands its strands out, or a band's stretch, which thins it.
pub(crate) fn draw_material(
    d: &mut DrawList,
    (from, to): (Vec3, Vec3),
    material: Material,
    worn: f32,
    tag: &'static str,
    id: u32,
) {
    let gap = to - from;
    let (length, turn) = (gap.length().max(0.5), along(gap));
    let (side, color) = match material {
        Material::Rope => (0.8, ROPE),
        Material::Chain => (0.9, DARK),
        Material::Band => (2.2 - 1.4 * worn, VEST),
    };
    d.block(from + gap * 0.5, vec3(length, side, side), color).orient(turn).tag(tag, id);
    let bits = match material {
        Material::Rope if worn >= FRAYED => 5,
        Material::Chain => ((length / 9.0) as u32).clamp(1, 24),
        _ => 0,
    };
    for bit in 0..bits {
        let at = from + gap * ((bit as f32 + 0.5) / bits as f32);
        let block = match material {
            // Links, standing out of the line every other way.
            Material::Chain if bit % 2 == 0 => (vec3(4.0, 2.4, 0.9), STEEL, turn),
            Material::Chain => (vec3(4.0, 0.9, 2.4), STEEL, turn),
            // Strands that have parted.
            _ => {
                let lean = Turn3::about_z(if bit % 2 == 0 { 0.6 } else { -0.6 });
                (vec3(5.0 + 5.0 * worn, 0.5, 0.5), ROPE, turn * lean)
            }
        };
        d.block(at, block.0, block.1).orient(block.2).no_shadow().tag(tag, id);
    }
}
