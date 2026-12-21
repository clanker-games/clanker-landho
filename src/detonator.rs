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
//! not taken by walking over it. What a channel is set on is a field of the
//! thing ([`crate::Good::channel`]), so more than grenades may wait on one.

use engine::prelude::*;

use crate::{DETONATE, Event, Item, World};

/// The channels each player's detonator has.
pub const CHANNELS: u32 = 3;

impl World {
    /// The things that wait on seat `seat`'s channel `channel`, by their
    /// bodies' ids.
    pub fn armed(&self, seat: usize, channel: u32) -> impl Iterator<Item = u32> + '_ {
        (self.goods.iter())
            .filter(move |good| channel > 0 && good.channel == channel && good.seat == seat as u32)
            .map(|good| good.id)
    }

    /// The channel a thing seat `seat` sets down now takes: of their three,
    /// the one with the fewest things on it, the lowest of those.
    pub fn free_channel(&self, seat: usize) -> u32 {
        (1..=CHANNELS)
            .min_by_key(|channel| self.armed(seat, *channel).count())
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
            .find(|channel| self.armed(seat, *channel).next().is_some())
    }

    /// Thing `id` waits on seat `seat`'s channel `channel`, or with 0 on
    /// none, and is no one's.
    pub(crate) fn set_on(&mut self, id: u32, seat: usize, channel: u32) {
        if let Some(good) = self.goods.iter_mut().find(|good| good.id == id) {
            good.channel = channel.min(CHANNELS);
            good.seat = if good.channel > 0 { seat as u32 } else { 0 };
        }
    }

    /// Everything of seat `seat`'s is off its channels: they left, and it
    /// lies to be taken.
    pub(crate) fn disarm(&mut self, seat: usize) {
        for good in &mut self.goods {
            if good.channel > 0 && good.seat == seat as u32 {
                good.channel = 0;
                good.seat = 0;
            }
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
        let Some(good) = self.goods.iter().find(|good| good.id == id) else {
            return false;
        };
        let theirs = good.channel > 0 && good.seat == seat as u32;
        let channel = if theirs { good.channel + 1 } else { 1 };
        let channel = if channel > CHANNELS { 0 } else { channel };
        self.set_on(id, seat, channel);
        events.push(Event::Channel {
            seat: seat as u32,
            channel,
        });
        true
    }

    /// A fresh `detonate` by seat `seat`, on their feet or off them: the
    /// next channel of theirs with something on it is called, and every
    /// grenade on it goes off where it lies.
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
        for (id, at) in called {
            self.remove_good(id, events);
            if let Some(at) = at {
                self.pulse(at, events);
            }
        }
    }
}
