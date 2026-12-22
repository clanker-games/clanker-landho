//! The detonator: bought once at the shop, it is the crew's for the run, a
//! clicker in each player's hand. With it a grenade thrown has no fuse. It
//! lies where it lands and waits on one of its thrower's three channels, 1,
//! 2 or 3, and each click, the action `detonate`, sets off the next channel
//! in order that has something on it: the first click of a round channel 1,
//! the next 2, then 3, and round to 1 again.
//!
//! A thing set down takes the channel of its player's with the fewest things
//! on it, the lowest of those, so three grenades thrown are on 1, 2 and 3.
//! `a` beside a grenade sets it to that player's next channel up, and past 3
//! to none, where it lies to be taken again; one that waits on a channel is
//! not taken by walking over it.
//!
//! Two more things wait on a channel ([`crate::Good::channel`]). A parachute
//! thrown with the detonator takes one as a grenade does, stays packed on
//! what it sticks to however fast that goes, and opens at the click. A fan
//! blows from the start, as it does without a detonator, until `b` beside it
//! sets it on a channel: it is then still until its click, blows until the
//! round's end, and waits again at the next round.

use engine::prelude::*;

use crate::ragdoll::HELMETS;
use crate::{DETONATE, Event, Item, Plunger, World};

/// The channels each player's detonator has.
pub const CHANNELS: u32 = 3;

/// The lights of a thing at `at` that waits on seat `seat`'s channel
/// `channel`: as many as the channel, one over the other, in the helmet's
/// color of the player whose click it waits for.
pub(crate) fn draw_channel(d: &mut DrawList, at: Vec3, seat: u32, channel: u32, id: u32) {
    let helmet = HELMETS[seat as usize % HELMETS.len()];
    for light in 0..channel {
        let up = 6.5 + 3.5 * light as f32;
        d.block(at + vec3(0.0, 0.0, up), vec3(2.5, 2.5, 2.5), helmet)
            .no_shadow()
            .tag("channel", id);
    }
}

impl World {
    /// The grenades and still fans that wait on seat `seat`'s channel
    /// `channel`, by their bodies' ids: a parachute in flight waits on
    /// nothing yet.
    pub fn armed(&self, seat: usize, channel: u32) -> impl Iterator<Item = u32> + '_ {
        (self.goods.iter())
            .filter(move |good| channel > 0 && good.channel == channel && good.seat == seat as u32)
            .filter(|good| good.item != Item::Parachute && !good.running)
            .map(|good| good.id)
    }

    /// The packed parachutes stuck to something that wait on seat `seat`'s
    /// channel `channel`, by their place in [`World::chutes`].
    pub fn packed(&self, seat: usize, channel: u32) -> impl Iterator<Item = usize> + '_ {
        (self.chutes.iter().enumerate())
            .filter(move |(_, chute)| {
                channel > 0 && chute.channel == channel && chute.seat == seat as u32
            })
            .map(|(index, _)| index)
    }

    /// How many things are on seat `seat`'s channel `channel`, waiting or
    /// not.
    fn load_on(&self, seat: usize, channel: u32) -> usize {
        let goods = (self.goods.iter())
            .filter(|good| good.channel == channel && good.seat == seat as u32);
        goods.count() + self.packed(seat, channel).count()
    }

    /// The channel a thing seat `seat` sets down now takes: of their three,
    /// the one with the fewest things on it, the lowest of those.
    pub fn free_channel(&self, seat: usize) -> u32 {
        (1..=CHANNELS)
            .min_by_key(|channel| self.load_on(seat, *channel))
            .unwrap_or(1)
    }

    /// The channel seat `seat`'s next click sets off: the first after the
    /// last they called this round, round from 3 to 1, that has something on
    /// it. None with no detonator, or nothing of theirs on any.
    pub fn next_channel(&self, seat: usize) -> Option<u32> {
        let member = self.crew.get(seat)?;
        if !self.detonator || !member.here {
            return None;
        }
        (0..CHANNELS)
            .map(|step| (member.called + step) % CHANNELS + 1)
            .find(|channel| {
                self.armed(seat, *channel).next().is_some()
                    || self.packed(seat, *channel).next().is_some()
            })
    }

    /// Thing `id` waits on seat `seat`'s channel `channel`, or with 0 on
    /// none, and is no one's.
    pub(crate) fn set_on(&mut self, id: u32, seat: usize, channel: u32) {
        if let Some(good) = self.goods.iter_mut().find(|good| good.id == id) {
            good.channel = channel.min(CHANNELS);
            good.seat = if good.channel > 0 { seat as u32 } else { 0 };
            good.running = false;
        }
    }

    /// Everything of seat `seat`'s is off its channels: they left, and it
    /// lies to be taken.
    pub(crate) fn disarm(&mut self, seat: usize) {
        for good in &mut self.goods {
            if good.channel > 0 && good.seat == seat as u32 {
                good.channel = 0;
                good.seat = 0;
                good.running = false;
            }
        }
        for chute in &mut self.chutes {
            if chute.channel > 0 && chute.seat == seat as u32 {
                chute.channel = 0;
                chute.seat = 0;
            }
        }
    }

    /// Whether seat `seat`'s `b` sets a fan's channel: they stand by one,
    /// their plunger in its gun, and the crew has the detonator.
    pub fn can_wire_fan(&self, seat: usize) -> bool {
        self.detonator && self.crew[seat].plunger == Plunger::Held && self.fan_near(seat).is_some()
    }

    /// Seat `seat`'s `b` beside a fan: it waits on their next channel up, as
    /// `a` sets a grenade's, and past the last it blows on its own again.
    pub(crate) fn set_fan_channel(&mut self, seat: usize, events: &mut Vec<Event>) {
        if self.can_wire_fan(seat)
            && let Some(id) = self.fan_near(seat)
        {
            self.channel_up(id, seat, events);
        }
    }

    /// The grenade seat `seat` stands beside, within `channel_reach`, the
    /// nearest, whose channel `a` would set: they are on their feet and the
    /// crew has the detonator.
    pub fn channel_near(&self, seat: usize) -> Option<u32> {
        let member = self.crew.get(seat)?;
        if !self.detonator || !member.here || member.limp > 0 {
            return None;
        }
        let at = self.player(seat).pos.ground();
        let reach = self.tuning.channel_reach;
        (self.goods.iter())
            .filter(|good| good.item == Item::Grenade && good.fuse == 0)
            .filter_map(|good| {
                let body = self.physics.body(good.id)?;
                Some((good.id, (body.pos.ground() - at).length()))
            })
            .filter(|(_, gap)| *gap <= reach)
            .min_by(|a, b| a.1.total_cmp(&b.1))
            .map(|(id, _)| id)
    }

    /// Seat `seat`'s `a` beside a grenade: it waits on their next channel
    /// up, the first for one that waited on none or was another player's,
    /// and past the last on none. Whether there was one.
    pub(crate) fn set_channel(&mut self, seat: usize, events: &mut Vec<Event>) -> bool {
        let Some(id) = self.channel_near(seat) else {
            return false;
        };
        self.channel_up(id, seat, events);
        true
    }

    /// Thing `id` goes to seat `seat`'s next channel up.
    fn channel_up(&mut self, id: u32, seat: usize, events: &mut Vec<Event>) {
        let Some(good) = self.goods.iter().find(|good| good.id == id) else {
            return;
        };
        let theirs = good.channel > 0 && good.seat == seat as u32;
        let channel = if theirs { good.channel + 1 } else { 1 };
        let channel = if channel > CHANNELS { 0 } else { channel };
        self.set_on(id, seat, channel);
        events.push(Event::Channel {
            seat: seat as u32,
            channel,
        });
    }

    /// A fresh `detonate` by seat `seat`, on their feet or off them: the
    /// next channel of theirs with something on it is called: every grenade
    /// on it goes off where it lies, every parachute opens and every fan
    /// starts.
    pub(crate) fn detonate(&mut self, seat: usize, input: &Input, events: &mut Vec<Event>) {
        let held = input.held(DETONATE);
        let member = &mut self.crew[seat];
        let fresh = held && !member.held_detonate;
        member.held_detonate = held;
        if !fresh {
            return;
        }
        let Some(channel) = self.next_channel(seat) else {
            return;
        };
        let called: Vec<(u32, Option<Vec3>)> = (self.armed(seat, channel))
            .map(|id| (id, self.physics.body(id).map(|body| body.pos)))
            .collect();
        self.crew[seat].called = channel;
        self.done.detonated = true;
        events.push(Event::Detonated {
            seat: seat as u32,
            channel,
        });
        for index in self.packed(seat, channel).collect::<Vec<_>>() {
            let chute = &mut self.chutes[index];
            (chute.open, chute.channel, chute.seat) = (true, 0, 0);
            self.done.chute_opened = true;
            events.push(Event::ChuteOpened { on: chute.to });
        }
        for (id, at) in called {
            let fan = |good: &&mut crate::Good| good.id == id && good.item == Item::Fan;
            if let Some(fan) = self.goods.iter_mut().find(fan) {
                fan.running = true;
                continue;
            }
            self.remove_good(id, events);
            if let Some(at) = at {
                self.pulse(at, events);
            }
        }
    }
}
