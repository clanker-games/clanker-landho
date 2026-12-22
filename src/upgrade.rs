//! The ship's upgrades and the mounts they stand on. The shop sells each
//! once, and it is the crew's for the run: a mounted harpoon, a winch post
//! and a foam cannon. A ship has a few mounts, fewer than there are upgrades,
//! so a crew decides what to leave below, and where each stands matters: by
//! the stern a harpoon has the length of the deck to stop a plane in and
//! little time to aim, by the bow the other way about. A thing bought is
//! fitted to the first free mount; beside a mount, while the deck waits at
//! the button, `a` changes what stands on it.
//!
//! - **The harpoon.** Beside it in a round, `fire` shoots its spear the way
//!   the player looks. In the rolling plane it holds whatever pulls it, no
//!   hook needed, on a line that pays out against a brake. A miss is wound
//!   back and loaded again, which takes a while.
//! - **The winch post.** A line tied across from it to the plane runs round
//!   the drum: it pays out against a brake as an arresting wire does, for
//!   much longer, and a player who holds `a` beside it cranks it, which
//!   brakes harder and winds the plane back in. A line from it to anything
//!   else is wound in.
//! - **The foam cannon.** Beside it in a round, `fire` held sprays foam where
//!   the player looks, as long as the round's tank lasts. A plane that rolls
//!   through foam is slowed by it, and a player who runs through it slips.

use engine::prelude::*;
use physics::prelude::*;
use serde::{Deserialize, Serialize};

use crate::{
    DARK, Event, FALL_Z, HORIZON, Material, PAINT, PLANE, Phase, Plunger, STEEL, Wire, World,
    draw_cable, is_line, is_plane, is_player, models, player_id, seat_of,
};

/// A thing that stands on a mount.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Upgrade {
    Harpoon,
    Winch,
    Foam,
}

impl Upgrade {
    pub const ALL: [Upgrade; 3] = [Upgrade::Harpoon, Upgrade::Winch, Upgrade::Foam];

    /// Its name under the reticle and on the hint bar.
    pub fn name(self) -> &'static str {
        match self {
            Upgrade::Harpoon => "HARPOON",
            Upgrade::Winch => "WINCH",
            Upgrade::Foam => "FOAM CANNON",
        }
    }
}

/// The most mounts a ship has, and the ids of the bodies on them.
pub const MOUNTS: usize = 3;
const FIRST_MOUNT: u32 = 70;

/// The body on mount `slot`.
pub const fn mount_id(slot: usize) -> u32 {
    FIRST_MOUNT + slot as u32
}

/// The mount body `id` stands on, if it is one's.
pub fn mount_of(id: u32) -> Option<usize> {
    let slot = id.checked_sub(FIRST_MOUNT)? as usize;
    (slot < MOUNTS).then_some(slot)
}

/// The box round what stands on a mount, which a player bumps into and a
/// plunger sticks to: lower than any plane's wing that reaches so far out.
pub const MOUNT_SIZE: Vec3 = vec3(11.0, 11.0, 13.0);
/// Where a harpoon's spear and a cannon's foam leave from, over the deck.
const NOZZLE: f32 = 14.0;
/// Where the winch's line leaves its drum, over the deck.
const DRUM: f32 = 6.6;

/// The most patches of foam on the deck, how far apart two are laid, and how
/// wide one grows.
pub const PATCHES: usize = 48;
const PATCH_APART: f32 = 13.0;
const PATCH_FROM: f32 = 7.0;
const PATCH_MOST: f32 = 18.0;
/// The patches under a plane that brake it as hard as foam can.
const PATCHES_FULL: f32 = 5.0;
/// The frames in a row a player runs through foam before they slip.
const SLIP_FRAMES: u32 = 10;

/// A harpoon's spear in flight: the mount it left, who shot it, and where it
/// is and goes. It is no body: it meets what is on its way each step.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Bolt {
    pub slot: usize,
    pub seat: u32,
    pub pos: Vec3,
    pub vel: Vec3,
    pub frames: u32,
}

/// Foam on the deck: its middle, and how far from it it reaches.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Patch {
    pub at: Vec2,
    pub reach: f32,
}

/// The crew's upgrades: what they own, what stands on each mount of the
/// ship, and what of a round there is of each.
#[derive(Clone, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Fittings {
    /// What the crew has bought this run, in the order they did.
    pub owned: Vec<Upgrade>,
    /// What stands on each mount, by the ship's [`crate::Ship::mounts`].
    pub fitted: Vec<Option<Upgrade>>,
    /// The harpoon's spear in flight, and the frames until it is loaded.
    pub bolt: Option<Bolt>,
    pub reload: u32,
    /// The frames of foam left in the round's tank, and the foam laid.
    pub tank: u32,
    pub patches: Vec<Patch>,
    /// For each seat, the frames in a row they have run through foam.
    pub slipping: Vec<u32>,
    /// Where the cannon's foam lands now, while it sprays, to draw.
    pub spray: Option<Vec3>,
}

impl World {
    /// The mount `upgrade` stands on.
    pub fn mount_with(&self, upgrade: Upgrade) -> Option<usize> {
        self.fittings.fitted.iter().position(|on| *on == Some(upgrade))
    }

    /// Whether body `id` is the winch, which a line holds to.
    pub fn is_winch(&self, id: u32) -> bool {
        mount_of(id).is_some_and(|slot| self.on_mount(slot) == Some(Upgrade::Winch))
    }

    /// What stands on mount `slot`.
    pub fn on_mount(&self, slot: usize) -> Option<Upgrade> {
        self.fittings.fitted.get(slot).copied().flatten()
    }

    /// The mount seat `seat` stands beside on their feet, the nearest within
    /// `mount_reach`.
    pub fn mount_near(&self, seat: usize) -> Option<usize> {
        let member = self.crew.get(seat)?;
        if !member.here || member.limp > 0 || member.rescuing() || self.hangar() {
            return None;
        }
        let at = self.player(seat).pos;
        if at.z < 0.0 {
            return None;
        }
        (self.ship.mounts().iter().enumerate())
            .map(|(slot, mount)| (slot, (mount.ground() - at.ground()).length()))
            .filter(|(_, gap)| *gap <= self.tuning.mount_reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(slot, _)| slot)
    }

    /// Whether seat `seat` works `upgrade` now: a round is on and they stand
    /// beside its mount.
    pub fn works(&self, seat: usize, upgrade: Upgrade) -> bool {
        self.phase != Phase::Waiting
            && self.mount_near(seat).is_some_and(|slot| self.on_mount(slot) == Some(upgrade))
    }

    /// Whether seat `seat`'s `fire` works a mount and not their own gun: they
    /// stand by a harpoon or a foam cannon in a round, their plunger in its
    /// gun.
    pub fn mans(&self, seat: usize) -> Option<Upgrade> {
        if self.crew[seat].plunger != Plunger::Held {
            return None;
        }
        [Upgrade::Harpoon, Upgrade::Foam].into_iter().find(|upgrade| self.works(seat, *upgrade))
    }

    /// Whether the harpoon can shoot: loaded, no spear out, and none in the
    /// plane.
    pub fn harpoon_ready(&self) -> bool {
        self.fittings.reload == 0
            && self.fittings.bolt.is_none()
            && !self.wires.iter().any(|wire| wire.mount == Some(Upgrade::Harpoon))
    }

    /// Whether seat `seat` holds `a` on the winch's crank in a round.
    pub fn cranks(&self, seat: usize) -> bool {
        self.crew[seat].held_a && !self.crew[seat].tied && self.works(seat, Upgrade::Winch)
    }

    /// What `a` would put on mount `slot` next: each thing the crew owns that
    /// stands on no other mount, in their order, and then nothing.
    pub fn next_fitting(&self, slot: usize) -> Option<Upgrade> {
        let now = self.on_mount(slot);
        let free: Vec<Upgrade> = (self.fittings.owned.iter().copied())
            .filter(|upgrade| self.mount_with(*upgrade).is_none_or(|on| on == slot))
            .collect();
        match now.and_then(|now| free.iter().position(|upgrade| *upgrade == now)) {
            Some(place) => free.get(place + 1).copied(),
            None => free.first().copied(),
        }
    }

    /// Whether seat `seat`'s `a` changes what stands on a mount: the deck
    /// waits, they stand by one, and the crew has something for it.
    pub fn can_fit(&self, seat: usize) -> Option<usize> {
        let slot = self.mount_near(seat)?;
        let some = self.on_mount(slot).is_some() || self.next_fitting(slot).is_some();
        (self.phase == Phase::Waiting && some).then_some(slot)
    }

    /// Seat `seat`'s `a` beside a mount while the deck waits. Whether it
    /// changed what stands there.
    pub(crate) fn refit(&mut self, seat: usize, events: &mut Vec<Event>) -> bool {
        let Some(slot) = self.can_fit(seat) else {
            return false;
        };
        let next = self.next_fitting(slot);
        self.fit(slot, next, events);
        events.push(Event::Fitted { seat: seat as u32, slot: slot as u32, upgrade: next });
        true
    }

    /// `upgrade`, or nothing, stands on mount `slot`: what held the last
    /// thing there lets go.
    pub(crate) fn fit(&mut self, slot: usize, upgrade: Option<Upgrade>, events: &mut Vec<Event>) {
        let mounts = self.ship.mounts();
        let Some(at) = mounts.get(slot).copied() else {
            return;
        };
        self.take_away(mount_id(slot), events);
        self.fittings.fitted.resize(mounts.len(), None);
        self.fittings.fitted[slot] = upgrade;
        if upgrade.is_some() {
            let middle = at + vec3(0.0, 0.0, MOUNT_SIZE.z / 2.0);
            let body = NewBody3::fixed(Shape3::Box { size: MOUNT_SIZE }, middle).friction(0.5);
            self.physics.add(mount_id(slot), body);
        }
    }

    /// The crew owns `upgrade`, bought at the shop: it stands on the first
    /// free mount, or waits below if there is none.
    pub(crate) fn own(&mut self, upgrade: Upgrade, events: &mut Vec<Event>) {
        if !self.fittings.owned.contains(&upgrade) {
            self.fittings.owned.push(upgrade);
        }
        self.fit_free(events);
    }

    /// The crew has `upgrade` as if it bought it, to begin a world with.
    pub fn fit_out(&mut self, upgrade: Upgrade) {
        self.own(upgrade, &mut Vec::new());
    }

    /// Each thing the crew owns that stands on no mount put on the first free
    /// one, while there is one.
    fn fit_free(&mut self, events: &mut Vec<Event>) {
        for upgrade in self.fittings.owned.clone() {
            if self.mount_with(upgrade).is_some() {
                continue;
            }
            let free = (0..self.ship.mounts().len()).find(|slot| self.on_mount(*slot).is_none());
            if let Some(slot) = free {
                self.fit(slot, Some(upgrade), events);
            }
        }
    }

    /// Whatever stood on the last ship's mounts stands on this one's, as many
    /// as it has, and more where it has more.
    pub(crate) fn move_fittings(&mut self, events: &mut Vec<Event>) {
        let before = std::mem::take(&mut self.fittings.fitted);
        for slot in 0..MOUNTS {
            self.take_away(mount_id(slot), events);
        }
        self.clear_round();
        for slot in 0..self.ship.mounts().len() {
            self.fit(slot, before.get(slot).copied().flatten(), events);
        }
        self.fit_free(events);
    }

    /// A run is over: the crew owns nothing again.
    pub(crate) fn clear_fittings(&mut self, events: &mut Vec<Event>) {
        self.fittings.owned.clear();
        for slot in 0..self.ship.mounts().len() {
            self.fit(slot, None, events);
        }
        self.clear_round();
    }

    /// A round's spear, foam and tank as they begin.
    pub(crate) fn clear_round(&mut self) {
        let fittings = &mut self.fittings;
        fittings.bolt = None;
        fittings.reload = 0;
        fittings.tank = self.tuning.foam_tank;
        fittings.patches.clear();
        fittings.slipping = vec![0; crate::SEATS];
        fittings.spray = None;
    }

    /// Where mount `slot`'s spear or foam leaves from.
    fn nozzle(&self, slot: usize) -> Option<Vec3> {
        Some(*self.ship.mounts().get(slot)? + vec3(0.0, 0.0, NOZZLE))
    }

    /// Where seat `seat`'s mounted gun is aimed: what the middle of their
    /// picture looks at, however far, or `range` along it.
    fn sighted(&self, seat: usize, range: f32) -> Vec3 {
        let (eye, facing) = (self.eye(seat), self.facing(seat));
        let far = eye + facing * range;
        (self.physics.ray(eye, far, Some(player_id(seat)))).map_or(far, |hit| hit.at)
    }

    /// Seat `seat`'s `fire` at the mount they man: the harpoon shoots on a
    /// fresh one, the foam cannon sprays while it is held.
    pub(crate) fn man(
        &mut self,
        seat: usize,
        upgrade: Upgrade,
        (held, fresh): (bool, bool),
        events: &mut Vec<Event>,
    ) {
        let Some(slot) = self.mount_with(upgrade) else {
            return;
        };
        let Some(from) = self.nozzle(slot) else {
            return;
        };
        match upgrade {
            Upgrade::Harpoon if fresh && self.harpoon_ready() => {
                let speed = self.tuning.harpoon_speed.max(1.0);
                let gap = self.sighted(seat, self.tuning.harpoon_range) - from;
                let time = (gap.length() / speed).max(DT);
                let lift = vec3(0.0, 0.0, 0.5 * self.tuning.gravity * time);
                self.fittings.bolt = Some(Bolt {
                    slot,
                    seat: seat as u32,
                    pos: from,
                    vel: gap * (1.0 / time) + lift,
                    frames: 0,
                });
                events.push(Event::HarpoonShot { seat: seat as u32 });
            }
            Upgrade::Foam if held && self.fittings.tank > 0 => {
                self.fittings.tank -= 1;
                let range = self.tuning.foam_range;
                let aim = self.sighted(seat, range * 2.0) - from;
                let far = aim.length().min(range);
                let toward = aim * (1.0 / aim.length().max(0.01));
                let end = from + toward * (far + 4.0);
                let hit = self.physics.ray(from, end, Some(mount_id(slot)));
                let at = hit.map_or(end, |hit| hit.at);
                self.fittings.spray = Some(at);
                self.lay_foam(at);
                if fresh {
                    events.push(Event::Foaming { seat: seat as u32 });
                }
            }
            _ => {}
        }
    }

    /// Foam comes down on the deck under `at`: more on a patch that is there,
    /// or a new one, the oldest gone past [`PATCHES`].
    fn lay_foam(&mut self, at: Vec3) {
        if !self.ship.over_deck(at) {
            return;
        }
        let at = at.ground();
        let patches = &mut self.fittings.patches;
        match patches.iter_mut().find(|patch| (patch.at - at).length() < PATCH_APART) {
            Some(patch) => patch.reach = (patch.reach + 0.6).min(PATCH_MOST),
            None => {
                if patches.len() >= PATCHES {
                    patches.remove(0);
                }
                patches.push(Patch { at, reach: PATCH_FROM });
            }
        }
        self.done.foamed = true;
    }

    /// The patches of foam under the plane's body, seen from above.
    pub fn foam_under_plane(&self) -> usize {
        let Some(plane) = self.plane() else {
            return 0;
        };
        let size = self.flying().0.size;
        if plane.pos.z > size.z {
            return 0;
        }
        let back = plane.turn.inverse();
        (self.fittings.patches.iter())
            .filter(|patch| {
                let local = back.apply(vec3(patch.at.x, patch.at.y, plane.pos.z) - plane.pos);
                local.x.abs() <= size.x / 2.0 + patch.reach && local.y.abs() <= size.y / 2.0 + patch.reach
            })
            .count()
    }

    /// Before the step: foam under the rolling plane holds it back,
    /// `foam_brake` players' weight for each player on the deck under
    /// [`PATCHES_FULL`] patches, less under fewer and as it slows to a stop.
    fn foam_brakes(&mut self) {
        if self.phase != Phase::Catch || self.fittings.patches.is_empty() {
            return;
        }
        let under = self.foam_under_plane() as f32;
        let Some(plane) = self.plane() else {
            return;
        };
        let vel = vec3(plane.vel.x, plane.vel.y, 0.0);
        let speed = vel.length();
        if under == 0.0 || speed < 1.0 {
            return;
        }
        let crew = self.crew_size().max(1) as f32;
        let most = self.tuning.foam_brake * self.weight() * crew;
        let brake = most * (under / PATCHES_FULL).min(1.0) * (speed / 40.0).min(1.0);
        self.physics.force(PLANE, vel * (-brake / speed), None);
    }

    /// Before the step: a line from the winch to the plane, once it rolls, is
    /// on the drum, a [`Wire`] of its own kind, and the drum's crank winds in
    /// a line to anything else.
    fn work_winch(&mut self, events: &mut Vec<Event>) {
        let Some(slot) = self.mount_with(Upgrade::Winch) else {
            return;
        };
        let id = mount_id(slot);
        let drum = self.ship.mounts()[slot] + vec3(0.0, 0.0, DRUM);
        let cranked = (0..self.crew.len()).any(|seat| self.crew[seat].here && self.cranks(seat));
        let lines: Vec<Joint3> = (self.tie_lines())
            .filter(|tie| is_line(tie) && (tie.a == id || tie.b == Some(id)))
            .copied()
            .collect();
        for tie in lines {
            let (other, end) = if tie.a == id { (tie.b, tie.to) } else { (Some(tie.a), tie.from) };
            let Some(other) = other else {
                continue;
            };
            let far = (end - drum).length();
            if is_plane(other) {
                let Some(plane) = self.plane().filter(|_| self.phase == Phase::Catch) else {
                    continue;
                };
                let grip = plane.turn.inverse().apply(end - plane.pos);
                let held = self.on_the_hook(end);
                self.physics.unjoin(tie.id);
                self.ties.retain(|id| *id != tie.id);
                self.wires.push(Wire::from_mount(Upgrade::Winch, id, drum, grip, far, held));
                events.push(Event::OnTheDrum);
                continue;
            }
            let mut strand = self.strand(tie.id);
            if strand.material == Material::Band {
                // A band is wound shorter at rest, and pulls by itself.
                if cranked {
                    let shorter = strand.rest - self.tuning.winch_wind * DT;
                    strand.rest = shorter.max(self.tuning.reel_min);
                    self.set_strand(strand);
                }
                continue;
            }
            // Wound in from its end, as a gun's reel does its line.
            let JointKind3::Rope { length } = tie.kind else {
                continue;
            };
            let shorter = (length.min(far + 1.0) - self.tuning.winch_wind * DT)
                .max(self.tuning.reel_min + MOUNT_SIZE.x);
            if cranked && shorter < length {
                self.physics.unjoin(tie.id);
                self.physics.join(tie.id, NewJoint3::rope(id, drum, Some(other), end, shorter));
            }
        }
    }

    /// Before the step: the round's upgrades at work, but the wires they hold
    /// the plane by, which [`World::brake_wires`] pulls on.
    pub(crate) fn work_mounts(&mut self, events: &mut Vec<Event>) {
        self.work_winch(events);
        self.foam_brakes();
    }

    /// After the step: the harpoon's spear flies a step, and sticks in the
    /// rolling plane, knocks over a player or falls; a player who has run
    /// through foam too long slips.
    pub(crate) fn tend_mounts(&mut self, events: &mut Vec<Event>) {
        self.fittings.reload = self.fittings.reload.saturating_sub(1);
        if let Some(bolt) = self.fittings.bolt.take() {
            self.fly_bolt(bolt, events);
        }
        if self.fittings.patches.is_empty() {
            return;
        }
        for seat in self.seats().collect::<Vec<_>>() {
            let player = self.player(seat);
            let (at, speed) = (player.pos, player.vel.ground().length());
            let in_foam = at.z < crate::PLAYER_HEIGHT
                && (self.fittings.patches.iter())
                    .any(|patch| (patch.at - at.ground()).length() <= patch.reach);
            let runs = in_foam && self.crew[seat].limp == 0 && speed > self.tuning.slip_speed;
            let slipping = &mut self.fittings.slipping[seat];
            *slipping = if runs { *slipping + 1 } else { 0 };
            if *slipping >= SLIP_FRAMES {
                *slipping = 0;
                self.go_limp(seat);
                self.done.slipped = true;
                events.push(Event::Slipped { seat: seat as u32 });
            }
        }
    }

    /// One step of the spear `bolt`'s flight.
    fn fly_bolt(&mut self, mut bolt: Bolt, events: &mut Vec<Event>) {
        bolt.frames += 1;
        let next = bolt.pos + bolt.vel * DT;
        let hit = self.physics.ray(bolt.pos, next, Some(mount_id(bolt.slot)));
        let shooter = player_id(bolt.seat as usize);
        match hit.filter(|hit| hit.body != shooter) {
            Some(hit) if is_plane(hit.body) && self.phase == Phase::Catch => {
                let (Some(plane), Some(from)) = (self.plane(), self.nozzle(bolt.slot)) else {
                    return;
                };
                // A spear in a wing runs through to the frame, so it swings
                // the plane round and does not spin it off the side.
                let mut grip = plane.turn.inverse().apply(hit.at - plane.pos);
                grip.y *= 0.2;
                let far = (hit.at - from).length();
                let id = mount_id(bolt.slot);
                self.wires.push(Wire::from_mount(Upgrade::Harpoon, id, from, grip, far, true));
                self.damage = (self.damage + self.tuning.harpoon_hit).min(1.0);
                self.done.harpooned = true;
                events.push(Event::Harpooned { seat: bolt.seat });
            }
            Some(hit) => {
                if is_player(hit.body)
                    && let Some((seat, _)) = seat_of(hit.body)
                    && self.crew[seat].limp == 0
                {
                    self.go_limp(seat);
                    self.physics.set_velocity(hit.body, bolt.vel * 0.25);
                    events.push(Event::Knocked { seat: seat as u32 });
                }
                self.fittings.reload = self.tuning.harpoon_reload;
                events.push(Event::HarpoonMissed { seat: bolt.seat });
            }
            None if bolt.frames > 120 || next.z < FALL_Z => {
                self.fittings.reload = self.tuning.harpoon_reload;
                events.push(Event::HarpoonMissed { seat: bolt.seat });
            }
            None => {
                bolt.pos = next;
                bolt.vel.z -= self.tuning.gravity * DT;
                self.fittings.bolt = Some(bolt);
            }
        }
    }

    /// What `fire` or `a` does for seat `seat` at a mount in a round, for the
    /// hint bar.
    pub(crate) fn mount_hint(&self, seat: usize) -> Option<Hint> {
        if self.works(seat, Upgrade::Winch) && !self.crew[seat].tied {
            let line = self.wires.iter().any(|wire| wire.mount == Some(Upgrade::Winch))
                || (self.mount_with(Upgrade::Winch))
                    .is_some_and(|slot| self.lines_on(mount_id(slot)).next().is_some());
            return Some(if line {
                Hint::key("hold {a}", "crank the winch")
            } else {
                Hint::note("tie a line from the winch to the plane")
            });
        }
        match self.mans(seat)? {
            Upgrade::Harpoon if self.harpoon_ready() => Some(Hint::key("{fire}", "harpoon the plane")),
            Upgrade::Harpoon if self.fittings.reload > 0 => Some(Hint::note("loading the harpoon")),
            Upgrade::Foam if self.fittings.tank > 0 => Some(Hint::key("hold {fire}", "spray foam")),
            Upgrade::Foam => Some(Hint::note("the foam is all gone")),
            _ => None,
        }
    }

    /// The way the gun on mount `slot` points: where the player who mans it
    /// looks, or astern.
    fn mount_aim(&self, slot: usize) -> Vec3 {
        (self.seats())
            .find(|seat| self.phase != Phase::Waiting && self.mount_near(*seat) == Some(slot))
            .map_or(vec3(-1.0, 0.0, 0.15), |seat| self.facing(seat))
    }

    /// Each mount, a plate in the deck with as many yellow studs as its
    /// number, and what stands on it; the foam, and the spear on its line.
    pub(crate) fn draw_mounts(&self, d: &mut DrawList) {
        for (slot, at) in self.ship.mounts().into_iter().enumerate() {
            let id = mount_id(slot);
            d.block(at + vec3(0.0, 0.0, 0.2), vec3(24.0, 24.0, 0.4), DARK).tag("mount", id);
            for stud in 0..=slot {
                let x = (stud as f32 - slot as f32 / 2.0) * 6.0;
                d.block(at + vec3(x, 9.0, 0.5), vec3(3.0, 3.0, 0.4), PAINT)
                    .no_shadow()
                    .tag("mount", id);
            }
            match self.on_mount(slot) {
                Some(Upgrade::Harpoon) => models::draw_harpoon(d, at, self.mount_aim(slot), id),
                Some(Upgrade::Winch) => {
                    let turn: f32 = (self.wires.iter())
                        .filter(|wire| wire.mount == Some(Upgrade::Winch))
                        .map(|wire| wire.length / 5.0)
                        .sum();
                    d.solid("bollard", at).turn(turn).tag("winch", id);
                }
                Some(Upgrade::Foam) => {
                    models::draw_foam_cannon(d, at, self.mount_aim(slot), id);
                }
                None => {}
            }
        }
        for (index, patch) in self.fittings.patches.iter().enumerate() {
            let side = patch.reach * 1.5;
            d.block(vec3(patch.at.x, patch.at.y, 0.6), vec3(side, side, 1.2), HORIZON)
                .turn(index as f32 * 0.7)
                .no_shadow()
                .tag("foam", index as u32);
        }
        if let (Some(at), Some(from)) = (
            self.fittings.spray,
            self.mount_with(Upgrade::Foam).and_then(|slot| self.nozzle(slot)),
        ) {
            // The jet: puffs along it that run with the frames.
            for puff in 0..9u32 {
                let share = ((puff * 4 + self.frame * 3) % 36) as f32 / 36.0;
                let side = 1.5 + 4.5 * share;
                let arch = vec3(0.0, 0.0, 10.0 * share * (1.0 - share));
                d.block(from + (at - from) * share + arch, vec3(side, side, side), HORIZON)
                    .no_shadow()
                    .tag("foam_jet", puff);
            }
        }
        if let Some(bolt) = self.fittings.bolt {
            if let Some(from) = self.nozzle(bolt.slot) {
                draw_cable(d, from, bolt.pos, "bolt", 1);
            }
            d.block(bolt.pos, vec3(18.0, 1.2, 1.2), STEEL)
                .orient(crate::along(bolt.vel))
                .tag("bolt", 0);
        }
    }

    /// The invariants of the mounts: one thing on each at most, each of them
    /// owned and on one mount alone, its body there and only then; and no
    /// more foam than there may be.
    pub(crate) fn check_fittings(&self) -> Result<(), String> {
        let fittings = &self.fittings;
        if fittings.fitted.len() > self.ship.mounts().len() {
            return Err(format!("{:?} on {} mounts", fittings.fitted, self.ship.mounts().len()));
        }
        for slot in 0..MOUNTS {
            let on = self.on_mount(slot);
            let body = self.physics.body(mount_id(slot)).is_some();
            let owned = on.is_none_or(|on| {
                fittings.owned.contains(&on) && self.mount_with(on) == Some(slot)
            });
            if !owned || body != on.is_some() {
                return Err(format!("mount {slot} has {on:?}, owned {owned}, its body {body}"));
            }
        }
        if fittings.patches.len() > PATCHES {
            return Err(format!("{} patches of foam", fittings.patches.len()));
        }
        Ok(())
    }

    /// Whether any foam reaches `at`, seen from above.
    pub fn foamed(&self, at: Vec3) -> bool {
        (self.fittings.patches.iter()).any(|patch| (patch.at - at.ground()).length() <= patch.reach)
    }
}
