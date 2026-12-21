//! The ramp: a wedge the crew buys, carries and sets down on the deck, as a
//! pole is. The supply helicopter brings one lying in its crate; a player on
//! their feet who walks over it carries it, and `a`, where it does nothing
//! else, sets it down just ahead of them, rising the way they face. Set, it
//! is a fixed body, and `a` beside it lifts it again to set elsewhere.
//!
//! A plane that rolls up its slope is jolted: its wheels ride up and drop
//! off the high end, as the physics has it, and the jolt takes `ramp_slow` of
//! its speed and costs `ramp_hit` of its value, each ramp once a pass. A ramp
//! the plane meets from its side or its high end is no wall to stop it on:
//! it is knocked loose, to lie where it is shoved, and costs the same. A
//! player dragged over one is thrown.

use engine::prelude::*;
use physics::prelude::*;

use crate::{Event, Item, PLANE, PLAYER_RADIUS, Phase, WINGS, World};

/// The corners of the hull a ramp's body is, as `examples/models` builds the
/// `ramp` solid, from its origin on the ground under its middle: 42 long,
/// 30 wide with its cheeks, and 8 tall at its high end, toward +x.
pub const RAMP_HULL: [Vec3; 6] = [
    vec3(-22.0, -15.0, 0.0),
    vec3(20.0, -15.0, 0.0),
    vec3(20.0, -15.0, 8.0),
    vec3(-22.0, 15.0, 0.0),
    vec3(20.0, 15.0, 0.0),
    vec3(20.0, 15.0, 8.0),
];

/// A ramp lying loose weighs about what a player does, by this density.
const LYING_DENSITY: f32 = 0.25;
/// How far from the deck's edges and the things on it a ramp's middle may be
/// set.
const CLEAR: f32 = 26.0;
/// The frames after the plane last touched a set ramp in which its touch is
/// the same pass over it, and no new one.
const PASS_FRAMES: u32 = 45;
/// A ramp knocked loose is flung the way the plane goes at this share of its
/// speed, and aside and up this fast, units a second.
const FLING_CARRY: f32 = 1.15;
const FLING_ASIDE: f32 = 110.0;
const FLING_UP: f32 = 150.0;
/// The plane rides a ramp it meets going within this of the way it rises, as
/// the cosine of the angle between them; else it knocks it loose.
const RIDE: f32 = 0.7;

/// A ramp lying loose, as a crate opens it or the plane knocks it, with its
/// origin at `pos`.
pub fn ramp_lying(pos: Vec3, turn: Turn3, vel: Vec3) -> NewBody3 {
    let points = RAMP_HULL.to_vec();
    NewBody3::dynamic(Shape3::Hull { points }, pos)
        .turn(turn)
        .velocity(vel)
        .density(LYING_DENSITY)
        .friction(0.8)
        .damping(0.1, 2.0)
}

/// A ramp set on the deck with its origin at `foot`, rising toward
/// `heading`: a fixed wedge with no grip of its own, so the plane rolls on it
/// as on its wheels.
pub fn ramp_set(foot: Vec3, heading: f32) -> NewBody3 {
    let points = RAMP_HULL.to_vec();
    NewBody3::fixed(Shape3::Hull { points }, vec3(foot.x, foot.y, 0.0))
        .turn(Turn3::about_z(heading))
        .friction(0.0)
}

impl World {
    /// The ramps set on the deck: each its body's id, its origin and the way
    /// it rises, seen from above.
    pub fn ramps(&self) -> impl Iterator<Item = (u32, Vec3, Vec2)> + '_ {
        (self.goods.iter())
            .filter(|good| good.item == Item::Ramp && good.planted)
            .filter_map(|good| {
                let body = self.physics.body(good.id)?;
                let rise = body.turn.apply(vec3(1.0, 0.0, 0.0)).ground();
                Some((good.id, body.pos, rise))
            })
    }

    /// The set ramp seat `seat` stands beside, within `ramp_reach`, the
    /// nearest, if they are on their feet.
    pub fn ramp_near(&self, seat: usize) -> Option<u32> {
        let member = self.crew.get(seat)?;
        if !member.here || member.limp > 0 {
            return None;
        }
        let at = self.player(seat).pos.ground();
        (self.ramps())
            .map(|(id, foot, _)| (id, (foot.ground() - at).length()))
            .filter(|(_, gap)| *gap <= self.tuning.ramp_reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }

    /// Where seat `seat` would set a ramp down now: its middle just ahead of
    /// their feet, if they carry one, stand on the deck and that place is on
    /// it, clear of its edges, the island, the button, the shop, the yellow
    /// square and every other ramp.
    pub fn ramp_spot(&self, seat: usize) -> Option<Vec3> {
        let member = self.crew.get(seat)?;
        if !member.here || member.limp > 0 || member.ramps == 0 || member.rescuing() {
            return None;
        }
        let player = self.player(seat);
        if player.pos.z < 0.0 {
            return None;
        }
        let ahead = Vec2::from_angle(member.heading) * (PLAYER_RADIUS + 22.0 + 4.0);
        let spot = vec3(player.pos.x + ahead.x, player.pos.y + ahead.y, 0.0);
        let ship = self.ship;
        let on_deck = (CLEAR..=ship.length() - CLEAR).contains(&spot.x)
            && spot.y.abs() <= ship.width() / 2.0 - CLEAR;
        let (island, size) = ship.island_box();
        let by_island = (spot.x - island.x).abs() <= size.x / 2.0 + CLEAR
            && (spot.y - island.y).abs() <= size.y / 2.0 + CLEAR;
        let near = |at: Vec3, gap: f32| (at - spot).ground().length() < gap;
        let crowded = near(ship.button_at(), CLEAR + 10.0)
            || near(ship.computer_at(), CLEAR + 10.0)
            || near(ship.pad_at(), CLEAR + 20.0)
            || self.ramps().any(|(_, foot, _)| near(foot, 2.0 * CLEAR));
        (on_deck && !by_island && !crowded).then_some(spot)
    }

    /// Seat `seat`'s `a` beside a set ramp: they lift it, and carry it.
    /// Whether there was one.
    pub(crate) fn lift_ramp(&mut self, seat: usize, events: &mut Vec<Event>) -> bool {
        let Some(id) = self.ramp_near(seat) else {
            return false;
        };
        self.remove_good(id, events);
        self.crew[seat].ramps += 1;
        events.push(Event::RampLifted { seat: seat as u32 });
        true
    }

    /// Seat `seat`'s `a` where it does nothing else: a ramp they carry is
    /// set down ahead of them, rising the way they face. Whether it was.
    pub(crate) fn set_ramp(&mut self, seat: usize, events: &mut Vec<Event>) -> bool {
        let Some(spot) = self.ramp_spot(seat) else {
            return false;
        };
        let Some(id) = self.add_good(Item::Ramp, spot, Vec3::ZERO, 0) else {
            return false;
        };
        // `add_good` lays a ramp loose, as a crate opens it: set here.
        self.physics.remove(id);
        self.physics.add(id, ramp_set(spot, self.crew[seat].heading));
        if let Some(good) = self.goods.iter_mut().find(|good| good.id == id) {
            good.planted = true;
        }
        self.crew[seat].ramps -= 1;
        events.push(Event::RampSet { seat: seat as u32 });
        true
    }

    /// Before the step, in a catch: a set ramp that the rolling plane's box
    /// or wings will meet within the step from its side or its high end is
    /// knocked loose, before the physics stops the plane dead on it, and
    /// costs the plane `ramp_hit` of its value. Read in the plane's own
    /// frame, where it will be after the step, as a pole's snap is.
    pub(crate) fn knock_ramps(&mut self, events: &mut Vec<Event>) {
        if self.phase != Phase::Catch {
            return;
        }
        let Some(plane) = self.physics.body(PLANE).copied() else {
            return;
        };
        let going = plane.vel.ground();
        let speed = going.length();
        if speed < self.tuning.stop_speed {
            return;
        }
        let going = going * (1.0 / speed);
        let model = self.flying().0;
        let next = plane.pos + plane.vel * (2.0 * DT);
        let back = plane.turn.inverse();
        let (mut low, mut high) = (model.size * -0.5, model.size * 0.5);
        for point in model.wing_points() {
            low = vec3(low.x.min(point.x), low.y.min(point.y), low.z.min(point.z));
            high = vec3(high.x.max(point.x), high.y.max(point.y), high.z.max(point.z));
        }
        let margin = 1.0;
        let knocked: Vec<u32> = (self.ramps())
            .filter(|(_, _, rise)| rise.dot(going) < RIDE)
            .filter(|(id, _, _)| {
                let Some(ramp) = self.physics.body(*id) else {
                    return false;
                };
                RAMP_HULL.iter().any(|corner| {
                    let local = back.apply(ramp.pos + ramp.turn.apply(*corner) - next);
                    local.x >= low.x - margin
                        && local.x <= high.x + margin
                        && local.y >= low.y - margin
                        && local.y <= high.y + margin
                        && local.z >= low.z - margin
                        && local.z <= high.z + margin
                })
            })
            .map(|(id, _, _)| id)
            .collect();
        for id in knocked {
            let Some(ramp) = self.physics.body(id).copied() else {
                continue;
            };
            // Loose again, the body it was as a crate opened it, and flung
            // ahead of the plane, up and off its path to the side it was on,
            // as a knocked player is: clear of it, and not ploughed along
            // under its nose.
            self.take_away(id, events);
            let lifted = ramp.pos + vec3(0.0, 0.0, 0.5);
            let off = (ramp.pos - plane.pos).ground();
            let side = if off.x * going.y - off.y * going.x > 0.0 { -1.0 } else { 1.0 };
            let aside = vec2(-going.y, going.x) * (side * FLING_ASIDE);
            let flung = going * (speed * FLING_CARRY) + aside;
            let vel = vec3(flung.x, flung.y, FLING_UP);
            self.physics.add(id, ramp_lying(lifted, ramp.turn, vel));
            if let Some(good) = self.goods.iter_mut().find(|good| good.id == id) {
                good.planted = false;
                good.fuse = 0;
            }
            self.damage = (self.damage + self.tuning.ramp_hit).min(1.0);
            events.push(Event::RampKnocked);
        }
    }

    /// In a catch, after the step: the plane, its box or its wings, on a
    /// set ramp it was not on a moment ago has rolled onto it, and is
    /// jolted: `ramp_slow` of its speed along the deck is gone, and
    /// `ramp_hit` of its value.
    pub(crate) fn ride_ramps(&mut self, events: &mut Vec<Event>) {
        let touched: Vec<u32> = [PLANE, WINGS]
            .iter()
            .flat_map(|id| self.physics.touching(*id))
            .map(|touch| touch.other)
            .collect();
        let mut jolts = 0;
        for good in &mut self.goods {
            if good.item != Item::Ramp || !good.planted || !touched.contains(&good.id) {
                continue;
            }
            if good.fuse == 0 {
                jolts += 1;
            }
            good.fuse = PASS_FRAMES;
        }
        for _ in 0..jolts {
            let (Some(plane), Some(mass)) = (self.physics.body(PLANE), self.plane_mass()) else {
                break;
            };
            let along = plane.vel.ground();
            let slow = self.tuning.ramp_slow.clamp(0.0, 1.0);
            let jolt = vec3(along.x, along.y, 0.0) * (-slow * mass);
            self.physics.push(PLANE, jolt);
            self.damage = (self.damage + self.tuning.ramp_hit).min(1.0);
            self.done.ramped = true;
            events.push(Event::Ramped);
        }
    }

    /// A ramp as its body lies, loose or set.
    pub(crate) fn draw_ramp(&self, d: &mut DrawList, id: u32) {
        let Some(body) = self.physics.body(id) else {
            return;
        };
        d.solid("ramp", body.pos).orient(body.turn).tag("ramp", id);
    }
}
