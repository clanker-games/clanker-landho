//! What goes wrong with a plane before it lands, and what its pilot says
//! about it.
//!
//! The turboprop comes in on fire: while it burns its damage grows, `burns`
//! of it a second, on the deck, and foam under it or a pulse near it puts the
//! fire out. The cargo plane's hook is bent: each wire it rolls over it
//! misses with the chance `hook_slip`, and the wire lies there still. Either
//! is a number of the plane's own table in `tuning.toml`, so any plane may
//! have either.
//!
//! The pilot calls each plane in as it shows on the horizon, says a second
//! thing half way in, and in the catch remarks on what the crew does to it,
//! each thing once a round.

use engine::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::PlaneModel;
use crate::{DARK, Event, PAINT, PLANE, PLANE_RED, Phase, STEEL, VEST, World};

/// The frames a remark stays up, and the least one does before the next.
const SAID_FOR: u32 = 130;
const SAID_LEAST: u32 = 50;

/// A thing the pilot remarks on in the catch, said once a round.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Remark {
    Tied,
    Snagged,
    Slipped,
    Barricade,
    Net,
    Harpoon,
    Winch,
    Chute,
    Ramp,
    Pulse,
    FireOut,
    Wing,
    Parted,
}

impl Remark {
    /// What the pilot says, in the width of the picture.
    pub fn line(self) -> &'static str {
        match self {
            Remark::Tied => "SOMEONE IS TIED TO US. ADVISE.",
            Remark::Snagged => "THAT WAS A WIRE. MUCH OBLIGED.",
            Remark::Slipped => "OUR HOOK DECLINED THAT ONE.",
            Remark::Barricade => "WE HAVE HIT A FENCE. CONTINUING.",
            Remark::Net => "WE ARE IN A NET. UNDERSTOOD.",
            Remark::Harpoon => "WE HAVE BEEN HARPOONED. NOTED.",
            Remark::Winch => "ARE WE BEING WOUND IN. CONFIRM.",
            Remark::Chute => "A PARACHUTE IS OPEN. NOT OURS.",
            Remark::Ramp => "THAT WAS A RAMP. WHY A RAMP.",
            Remark::Pulse => "MILD TURBULENCE ON THE DECK.",
            Remark::FireOut => "FIRE IS OUT. COFFEE RESUMES.",
            Remark::Wing => "WE NO LONGER NEED THAT WING.",
            Remark::Parted => "THE LINE HAS LEFT US. PITY.",
        }
    }

    /// The remark `event` draws, if it draws one.
    fn on(event: &Event) -> Option<Remark> {
        match *event {
            Event::Tied { .. } => Some(Remark::Tied),
            Event::Snagged { .. } => Some(Remark::Snagged),
            Event::HookSlipped { .. } => Some(Remark::Slipped),
            Event::Barricaded { .. } => Some(Remark::Barricade),
            Event::Netted { .. } => Some(Remark::Net),
            Event::Harpooned { .. } => Some(Remark::Harpoon),
            Event::OnTheDrum => Some(Remark::Winch),
            Event::ChuteOpened { on: PLANE } => Some(Remark::Chute),
            Event::Ramped => Some(Remark::Ramp),
            Event::Pulse { .. } => Some(Remark::Pulse),
            Event::FireOut => Some(Remark::FireOut),
            Event::Crumpled => Some(Remark::Wing),
            Event::Parted { .. } => Some(Remark::Parted),
            _ => None,
        }
    }
}

/// What the pilot has said this round, the last of it last, and the frame
/// they said that.
#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Radio {
    pub said: Vec<Remark>,
    pub at: u32,
}

/// What the pilot calls as `model` shows on the horizon, deadpan.
pub fn call(model: &PlaneModel) -> &'static str {
    match model.name {
        "trainer" => "INCOMING: PROP TRAINER. A STUDENT.",
        "fighter" => "INCOMING: PROP FIGHTER. IN A HURRY.",
        "interceptor" => "INCOMING: INTERCEPTOR. TERRIBLY SORRY.",
        "turboprop" => "INCOMING: REGIONAL TURBOPROP. ROUTINE.",
        "cargo" => "INCOMING: CARGO PLANE. FULLY LOADED.",
        "bomber" => "INCOMING: BOMBER. ALL HANDS.",
        "airliner" => "INCOMING: AIRLINER. RUNNING LATE.",
        "jumbo" => "INCOMING: JUMBO JET. GOOD LUCK.",
        "pusher" => "INCOMING: PUSHER. NEW TECHNOLOGY.",
        "hopper" => "INCOMING: MONOPLANE. A LITTLE SEASICK.",
        "triplane" => "INCOMING: TRIPLANE. ONE WING SPARE.",
        "racer" => "INCOMING: RACER. CURRENTLY WINNING.",
        "heavy" => "INCOMING: HEAVY BOMBER. AN OLD ONE.",
        _ => "INCOMING: BIPLANE. ROUTINE.",
    }
}

impl World {
    /// The pilot's second line, half way in: what is wrong with the plane,
    /// or a word about it.
    pub fn second_call(&self) -> &'static str {
        let (model, numbers) = self.flying();
        if numbers.burns > 0.0 {
            return "CORRECTION. IT APPEARS TO BE ON FIRE.";
        }
        if numbers.hook_slip > 0.0 {
            return "OUR HOOK IS BENT. IT MAY NOT CATCH.";
        }
        match model.name {
            "trainer" => "THE INSTRUCTOR IS NOT LOOKING.",
            "fighter" => "ALSO OUT OF FUEL. SAVES WEIGHT.",
            "interceptor" => "WE HAVE NO HOOK. AWFULLY SORRY.",
            "bomber" => "WE WILL NEED ALL OF THE DECK.",
            "airliner" => "THERE IS NO HOOK. SEATBELTS ON.",
            "jumbo" => "WE WERE TOLD THIS WAS AN AIRPORT.",
            "pusher" => "THE PILOT IS LYING DOWN.",
            "hopper" => "IT IS MISSING SOME OF ITS TAIL.",
            "triplane" => "STILL COUNTING THE WINGS.",
            "racer" => "IT DOES NOT KNOW THE RACE IS OVER.",
            "heavy" => "MOST OF THE ENGINES ARE FINE.",
            _ => "CORRECTION. STILL A BIPLANE.",
        }
    }

    /// The pilot's line now: a call on the approach, a remark in the catch.
    pub(crate) fn pilot_says(&self) -> Option<&'static str> {
        match self.phase {
            Phase::Approach if self.phase_frames * 2 < self.tuning.approach_frames(self.round) => {
                Some(call(&self.flying().0))
            }
            Phase::Approach => Some(self.second_call()),
            Phase::Catch => (self.radio.said.last())
                .filter(|_| self.frame.saturating_sub(self.radio.at) < SAID_FOR)
                .map(|remark| remark.line()),
            _ => None,
        }
    }

    /// The plane of the round comes in: burning, if it does.
    pub(crate) fn brief(&mut self) {
        self.radio = Radio::default();
        self.burning = self.flying().1.burns > 0.0;
    }

    /// The hook has met a wire: whether it misses it, by its own chance.
    pub(crate) fn hook_slips(&mut self) -> bool {
        let slip = self.flying().1.hook_slip;
        slip > 0.0 && self.rng.chance(slip)
    }

    /// After the step, in a catch: the fire eats at the plane, or is put out
    /// by foam under it or a pulse that reached it.
    pub(crate) fn burn(&mut self, events: &mut Vec<Event>) {
        if !self.burning || self.phase != Phase::Catch {
            return;
        }
        let Some(plane) = self.plane().map(|plane| plane.pos) else {
            return;
        };
        let reach = self.tuning.pulse_reach + self.flying().0.size.x / 2.0;
        let blown = (self.blasts.iter())
            .any(|blast| blast.frame == self.frame && (blast.at - plane).length() < reach);
        if blown || self.foam_under_plane() > 0 {
            self.burning = false;
            self.done.fire_out = true;
            events.push(Event::FireOut);
            return;
        }
        self.damage = (self.damage + self.flying().1.burns * DT).min(1.0);
    }

    /// The pilot remarks on what happened in the step, `events`: the first
    /// thing of it not said yet this round, once the last has been up a
    /// while.
    pub(crate) fn remark(&mut self, events: &[Event]) {
        if self.phase != Phase::Catch {
            return;
        }
        let quiet = self.radio.said.is_empty()
            || self.frame.saturating_sub(self.radio.at) >= SAID_LEAST;
        let new = (events.iter().filter_map(Remark::on)).find(|it| !self.radio.said.contains(it));
        if let Some(remark) = new.filter(|_| quiet) {
            self.radio.said.push(remark);
            self.radio.at = self.frame;
        }
    }

    /// The fire on the plane: flames licking back from its first engine and
    /// smoke behind them, by the frame.
    pub(crate) fn draw_fire(&self, d: &mut DrawList) {
        let Some(plane) = self.plane().filter(|_| self.burning) else {
            return;
        };
        let model = self.flying().0;
        let Some(engine) = model.props.first() else {
            return;
        };
        for puff in 0..10u32 {
            // Each goes back and up from the engine as it ages, over 40
            // frames, one after another.
            let age = ((self.frame + puff * 4) % 40) as f32 / 40.0;
            let sway = trig::sin((puff * 5) as f32) * 6.0 * age;
            let at = *engine + vec3(-8.0 - 58.0 * age, sway, 4.0 + 16.0 * age);
            let (color, side) = match age {
                age if age < 0.2 => (PAINT, 7.0),
                age if age < 0.4 => (VEST, 9.0),
                age if age < 0.55 => (PLANE_RED, 8.0),
                age if age < 0.75 => (DARK, 9.0 + 6.0 * age),
                _ => (STEEL, 9.0 + 8.0 * age),
            };
            d.block(plane.pos + plane.turn.apply(at), vec3(side, side, side), color)
                .turn(puff as f32 + 3.0 * age)
                .no_shadow()
                .tag("fire", puff);
        }
    }
}
