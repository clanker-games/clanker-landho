//! The button by the island that starts a run. With `start = "deck"` in
//! `tuning.toml`, the game the player ships, a run does not start by itself:
//! the crew stands about the deck with no plane coming until one of them
//! walks to the button on its post at the island's foot and presses `a`. The
//! round's prep then counts down and the first plane comes in. A run that
//! ends, its third plane lost, waits at the button again.

use engine::prelude::*;
use physics::prelude::*;

use crate::{BUTTON, DARK, Event, PAINT, PLANE_RED, Phase, World};

/// Where the button's post stands on the deck, on the deck's side of the
/// island, and its size.
pub const BUTTON_AT: Vec3 = vec3(730.0, 90.0, 0.0);
pub const BUTTON_SIZE: Vec3 = vec3(10.0, 10.0, 18.0);

/// The post, a fixed box the crew bumps into and a plunger sticks to.
pub fn button_body(at: Vec3, friction: f32) -> NewBody3 {
    let middle = at + vec3(0.0, 0.0, BUTTON_SIZE.z / 2.0);
    NewBody3::fixed(Shape3::Box { size: BUTTON_SIZE }, middle).friction(friction)
}

impl World {
    /// Whether this world waits at the button for a run to start: the
    /// tuning's `start` is `deck`.
    pub fn waits(&self) -> bool {
        self.tuning.start == "deck"
    }

    /// Whether seat `seat` can press the button now: no run is going, and they
    /// stand on their feet within reach of it.
    pub fn can_press(&self, seat: usize) -> bool {
        let Some(member) = self.crew.get(seat) else {
            return false;
        };
        if self.phase != Phase::Waiting || !member.here || member.limp > 0 {
            return false;
        }
        let gap = (self.player(seat).pos - self.ship.button_at()).ground().length();
        gap <= self.tuning.button_reach
    }

    /// Seat `seat` presses the button: the run's first round begins its prep.
    pub(crate) fn press(&mut self, seat: usize, events: &mut Vec<Event>) {
        self.enter(Phase::Prep);
        self.done.started = true;
        events.push(Event::Started { seat: seat as u32 });
    }

    /// The button: a yellow square painted on the deck, a dark post and a red
    /// cap on it, which stands up while it waits to be pressed and is down
    /// while a run goes.
    pub(crate) fn draw_button(&self, d: &mut DrawList) {
        let at = self.ship.button_at();
        d.block(at + vec3(0.0, 0.0, 0.15), vec3(26.0, 26.0, 0.3), PAINT)
            .tag("button", BUTTON);
        let size = BUTTON_SIZE;
        d.block(at + vec3(0.0, 0.0, size.z / 2.0), size, DARK)
            .tag("button", BUTTON);
        let up = if self.phase == Phase::Waiting { 1.5 } else { 0.3 };
        d.block(
            at + vec3(0.0, 0.0, size.z + up),
            vec3(8.0, 8.0, 3.0),
            PLANE_RED,
        )
        .tag("button", BUTTON);
    }
}
