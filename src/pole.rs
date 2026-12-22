//! Poles: a steel post the crew buys, carries and plants in the deck, to tie
//! lines to higher up than a ring in the deck, and anywhere on it. The
//! supply helicopter brings one lying in its crate; a player on their feet
//! who walks over it carries it, and `a`, where it does nothing else,
//! plants it upright just ahead of them. A planted pole is a fixed body: a
//! plunger clips onto it and holds as on a ring, at whatever height it hit,
//! and `a` beside it pulls it up again to plant elsewhere.
//!
//! A line tied across between two posts, a pole or a ring each end, is a
//! wire ([`crate::Wire`]): low, as from ring to ring, the plane's hook snags
//! it; strung higher than the hook passes, it is a barricade that the
//! plane's nose or wings run into. A pole in the plane's way snaps.

use engine::prelude::*;
use physics::prelude::*;

use crate::{
    DARK, Event, Item, PAINT, PLANE, PLAYER_RADIUS, Phase,
    STEEL, World,
};

/// A pole's side, and how far from the deck's edges and the things on it a
/// pole may be planted.
pub const POLE_SIDE: f32 = 4.0;
const CLEAR: f32 = 10.0;

/// A pole lying on the deck, or thrown down from a crate, its length along x.
pub fn pole_lying(pos: Vec3, vel: Vec3, height: f32) -> NewBody3 {
    let size = vec3(height.max(POLE_SIDE), POLE_SIDE, POLE_SIDE);
    NewBody3::dynamic(Shape3::Box { size }, pos)
        .velocity(vel)
        .density(0.5)
        .friction(0.8)
        .damping(0.1, 2.0)
}

/// A pole planted upright with its foot at `foot` on the deck: a fixed post.
pub fn pole_standing(foot: Vec3, height: f32) -> NewBody3 {
    let size = vec3(POLE_SIDE, POLE_SIDE, height.max(POLE_SIDE));
    let middle = vec3(foot.x, foot.y, size.z / 2.0);
    NewBody3::fixed(Shape3::Box { size }, middle).friction(0.5)
}

impl World {
    /// Whether body `id` is a pole planted in the deck.
    pub fn is_pole(&self, id: u32) -> bool {
        (self.goods.iter()).any(|good| good.id == id && good.item == Item::Pole && good.planted)
    }

    /// Whether body `id` is a post a line holds fast on and a wire may run
    /// between: a ring in the deck, a planted pole or the winch.
    pub fn is_post(&self, id: u32) -> bool {
        crate::is_ring(id) || self.is_pole(id) || self.is_winch(id) || self.is_mast(id)
    }

    /// The planted poles, each its body's id and its foot on the deck.
    pub fn poles(&self) -> impl Iterator<Item = (u32, Vec3)> + '_ {
        (self.goods.iter())
            .filter(|good| good.item == Item::Pole && good.planted)
            .filter_map(|good| {
                let body = self.physics.body(good.id)?;
                Some((good.id, vec3(body.pos.x, body.pos.y, 0.0)))
            })
    }

    /// The planted pole seat `seat` stands beside, within `pole_reach`, the
    /// nearest, if they are on their feet.
    pub fn pole_near(&self, seat: usize) -> Option<u32> {
        let member = self.crew.get(seat)?;
        if !member.here || member.limp > 0 {
            return None;
        }
        let at = self.player(seat).pos.ground();
        let reach = self.tuning.pole_reach;
        (self.poles())
            .map(|(id, foot)| (id, (foot.ground() - at).length()))
            .filter(|(_, gap)| *gap <= reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }

    /// Where seat `seat` would plant a pole now: just ahead of their feet,
    /// if they carry one, stand on the deck and that place is on it, clear
    /// of its edges, the island, the button, the shop, the yellow square,
    /// the rings and every other pole.
    pub fn plant_spot(&self, seat: usize) -> Option<Vec3> {
        let member = self.crew.get(seat)?;
        if !member.here || member.limp > 0 || member.poles == 0 || member.rescuing() {
            return None;
        }
        let player = self.player(seat);
        if player.pos.z < 0.0 {
            return None;
        }
        let ahead = Vec2::from_angle(member.heading) * (PLAYER_RADIUS + POLE_SIDE / 2.0 + 4.0);
        let spot = vec3(player.pos.x + ahead.x, player.pos.y + ahead.y, 0.0);
        let ship = self.ship;
        let on_deck = (CLEAR..=ship.length() - CLEAR).contains(&spot.x)
            && spot.y.abs() <= ship.width() / 2.0 - CLEAR;
        let (island, size) = ship.island_box();
        let by_island = (spot.x - island.x).abs() <= size.x / 2.0 + CLEAR
            && (spot.y - island.y).abs() <= size.y / 2.0 + CLEAR;
        let near = |at: Vec3, gap: f32| (at - spot).ground().length() < gap;
        let crowded = near(ship.button_at(), 2.0 * CLEAR)
            || near(ship.computer_at(), 2.0 * CLEAR)
            || near(ship.pad_at(), 3.0 * CLEAR)
            || self.rings().iter().any(|(_, at, _)| near(*at, CLEAR))
            || self.poles().any(|(_, foot)| near(foot, CLEAR));
        (on_deck && !by_island && !crowded).then_some(spot)
    }

    /// Seat `seat`'s `a` where it does nothing else: beside a planted pole it
    /// pulls it up, and every line on it goes; else a pole they carry is
    /// planted ahead of them. Whether it did either.
    pub(crate) fn work_pole(&mut self, seat: usize, events: &mut Vec<Event>) -> bool {
        let who = seat as u32;
        if let Some(id) = self.pole_near(seat) {
            self.unhang(seat, id);
            self.remove_good(id, events);
            self.crew[seat].poles += 1;
            events.push(Event::PulledUp { seat: who });
            return true;
        }
        let Some(spot) = self.plant_spot(seat) else {
            return false;
        };
        let height = self.tuning.pole_height;
        let Some(id) = self.add_good(Item::Pole, spot, Vec3::ZERO, 0) else {
            return false;
        };
        // `add_good` lays a pole down, as a crate opens it: stood up here.
        self.physics.remove(id);
        self.physics.add(id, pole_standing(spot, height));
        if let Some(good) = self.goods.iter_mut().find(|good| good.id == id) {
            good.planted = true;
        }
        self.crew[seat].poles -= 1;
        self.done.planted = true;
        events.push(Event::Planted { seat: who });
        true
    }

    /// Before the step, in a catch: a planted pole that the plane's box or
    /// wings will meet within the step snaps, before the physics stops the
    /// plane dead on it, and costs the plane `pole_hit` of its value. Read
    /// in the plane's own frame, where it will be after the step.
    pub(crate) fn snap_poles(&mut self, events: &mut Vec<Event>) {
        if self.phase != Phase::Catch {
            return;
        }
        let Some(plane) = self.physics.body(PLANE).copied() else {
            return;
        };
        let model = self.flying().0;
        let next = plane.pos + plane.vel * (2.0 * DT);
        let back = plane.turn.inverse();
        let (mut low, mut high) = (model.size * -0.5, model.size * 0.5);
        for point in model.wing_points() {
            low = vec3(low.x.min(point.x), low.y.min(point.y), low.z.min(point.z));
            high = vec3(high.x.max(point.x), high.y.max(point.y), high.z.max(point.z));
        }
        let margin = POLE_SIDE / 2.0 + 1.0;
        let height = self.tuning.pole_height;
        let snapped: Vec<u32> = (self.poles())
            .filter(|(_, foot)| {
                // The pole's foot and top in the plane's frame: it is met if
                // the box round the plane, its wings and all, reaches it.
                [0.0, height / 2.0, height].iter().any(|z| {
                    let local = back.apply(vec3(foot.x, foot.y, *z) - next);
                    local.x >= low.x - margin
                        && local.x <= high.x + margin
                        && local.y >= low.y - margin
                        && local.y <= high.y + margin
                        && local.z >= low.z - margin
                        && local.z <= high.z + margin
                })
            })
            .map(|(id, _)| id)
            .collect();
        for id in snapped {
            self.remove_good(id, events);
            self.damage = (self.damage + self.tuning.pole_hit).min(1.0);
            events.push(Event::PoleSnapped);
        }
    }

    /// A pole, planted or lying: a steel post with a yellow band and a ring
    /// at its top, on a dark foot plate when it stands.
    pub(crate) fn draw_pole(&self, d: &mut DrawList, id: u32, planted: bool) {
        let Some(body) = self.physics.body(id) else {
            return;
        };
        let height = self.tuning.pole_height.max(POLE_SIDE);
        // Along the pole from its foot, in its body's frame: up z standing,
        // along x lying.
        let (turn, up) = if planted {
            (body.turn, vec3(0.0, 0.0, 1.0))
        } else {
            (body.turn, vec3(1.0, 0.0, 0.0))
        };
        let foot = body.pos - body.turn.apply(up * (height / 2.0));
        let along = |at: f32| foot + turn.apply(up * at);
        let post = if planted {
            vec3(POLE_SIDE, POLE_SIDE, height)
        } else {
            vec3(height, POLE_SIDE, POLE_SIDE)
        };
        d.block(body.pos, post * 0.8, STEEL).orient(turn).tag("pole", id);
        let band = if planted {
            vec3(POLE_SIDE, POLE_SIDE, 5.0)
        } else {
            vec3(5.0, POLE_SIDE, POLE_SIDE)
        };
        d.block(along(height - 7.0), band, PAINT).orient(turn).tag("pole", id);
        let ring = if planted {
            vec3(1.0, 7.0, 6.0)
        } else {
            vec3(6.0, 7.0, 1.0)
        };
        d.block(along(height - 1.5), ring, PAINT)
            .orient(turn)
            .no_shadow()
            .tag("pole", id);
        if planted {
            d.block(foot + vec3(0.0, 0.0, 0.6), vec3(10.0, 10.0, 1.2), DARK)
                .tag("pole", id);
        }
    }
}
