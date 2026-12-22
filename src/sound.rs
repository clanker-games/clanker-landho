//! The sounds: what each event plays in a seat's window, and the sounds that
//! last, the voices a seat hears in a state (the engine's A113), each at the
//! level and to the side its place gives it. The sounds themselves are
//! `assets/sounds.toml`, where each is as loud as its `energy` there.
//!
//! An event's sound has no place: it plays in the middle at its own level,
//! in every seat's window alike, but for what only its own player need hear,
//! a plunger that missed or came off, a grenade picked up. The engine places
//! a sound by its x and y in the world, and a camera that turns has its left
//! and right elsewhere.
//!
//! A voice has one, which the game works out itself, from the seat's head
//! and the way its view faces ([`heard`]): the plane's engine comes up from
//! astern, and a helicopter is heard on the side it flies in from.

use engine::prelude::*;

use crate::{DECK, Event, ISLAND, Phase, Plunger, SEA_LEVEL, SEATS, World, player_id};
use crate::{plunger_line_id, rescue::Lift};

/// How far each voice carries, in units: at the head it is at its level, and
/// this far away or farther it is silent.
pub const ENGINE_REACH: f32 = 1600.0;
pub const ROTOR_REACH: f32 = 1400.0;
pub const SCRAPE_REACH: f32 = 500.0;
pub const STEPS_REACH: f32 = 400.0;
pub const REEL_REACH: f32 = 300.0;

/// The most a voice is turned to one side, of 1, one ear alone.
pub const PAN: f32 = 0.8;

/// The sea's level on the deck, of what it is to a player afloat in it.
pub const SEA_ON_DECK: f32 = 0.6;

/// The plane's engine at a standstill plays this much slower than at its
/// landing speed, and is this share of its level as it ticks over.
pub const ENGINE_IDLE_PITCH: f32 = 0.6;
pub const ENGINE_IDLE: f32 = 0.3;

/// A limp player sliding at this speed, units a second, scrapes at the full
/// level; and the least share of a voice's level worth naming it for.
pub const SCRAPE_SPEED: f32 = 160.0;
pub const QUIET: f32 = 0.05;

/// The steps' level, the least share of a walk that is one, and the range of
/// their pace: a player hauled along on their feet scurries.
pub const STEPS_LEVEL: f32 = 0.8;
pub const STEPS_FROM: f32 = 0.3;
pub const STEPS_PACE: (f32, f32) = (0.6, 2.0);

pub const REEL_LEVEL: f32 = 0.8;

/// The sound an event plays in seat `seat`'s window, by its name in
/// `assets/sounds.toml`, or None.
pub fn of(event: &Event, seat: u32) -> Option<&'static str> {
    let own = |who: u32| who == seat;
    match *event {
        Event::Incoming { .. } => Some("incoming"),
        Event::Touchdown => Some("touchdown"),
        Event::Joined { .. } => Some("joined"),
        Event::Tied { .. } => Some("tie"),
        Event::Cut { .. } => Some("let_go"),
        Event::Limp { .. } => Some("yank"),
        Event::Knocked { .. } => Some("knocked"),
        Event::Tripped { .. } => Some("tripped"),
        Event::Shot { .. } | Event::ShotAcross { .. } => Some("shot"),
        Event::Stuck { .. } => Some("stick"),
        // An arresting wire snagged thrums taut as a line tied across does,
        // and one that parts whips back as a missed shot does.
        Event::TiedAcross { .. } | Event::Snagged { .. } => Some("tie_across"),
        Event::Parted { .. } => Some("reel_back"),
        // Only the player whose plunger it is hears it come back.
        Event::Missed { seat: who } => own(who).then_some("reel_back"),
        Event::Planted { .. } | Event::RampSet { .. } => Some("set_down"),
        Event::PulledUp { seat: who }
        | Event::FanTurned { seat: who }
        | Event::RampLifted { seat: who }
        | Event::Channel { seat: who, .. }
        | Event::NetTied { seat: who } => own(who).then_some("clip"),
        Event::NetHung { .. } => Some("set_down"),
        Event::PoleSnapped | Event::RampKnocked => Some("knocked"),
        // The ship's bell for a crew come aboard the supercarrier; a new run
        // back on the carrier has the horn of the last one's end.
        Event::Moved { ship } => (ship != crate::Ship::Carrier).then_some("incoming"),
        // A barricade thrums taut as a wire snagged does.
        Event::Barricaded { .. } | Event::Netted { .. } => Some("tie_across"),
        // No cable to tie across with: the gun clicks empty, to its player.
        Event::NoCable { seat: who } => own(who).then_some("reel_back"),
        Event::Dropped { seat: who } => own(who).then_some("unstick"),
        // A line torn off under strain is everyone's to hear.
        Event::Popped { .. } => Some("unstick"),
        Event::Started { .. } => Some("button"),
        // The detonator's click is its player's to hear; the pulse it sets
        // off is everyone's.
        Event::Detonated { seat: who, .. } => own(who).then_some("button"),
        // A plane's wheels on a ramp thump as a touchdown does.
        Event::Ramped => Some("touchdown"),
        Event::Fitted { .. } => Some("set_down"),
        Event::HarpoonShot { .. } => Some("shot"),
        Event::Harpooned { .. } => Some("stick"),
        Event::HarpoonMissed { .. } => Some("reel_back"),
        Event::OnTheDrum => Some("tie_across"),
        Event::Foaming { .. } => Some("chute_open"),
        Event::Slipped { .. } => Some("tripped"),
        // The bent hook skips off the wire; the fire goes out with a hiss.
        Event::HookSlipped { .. } => Some("clip"),
        Event::FireOut => Some("chute_open"),
        Event::Switched { seat: who, .. } => own(who).then_some("clip"),
        // A rope's strands part one by one; a line that snaps cracks.
        Event::Frayed => Some("unstick"),
        Event::Snapped { .. } => Some("yank"),
        Event::Bailed { .. } => Some("chute_open"),
        Event::Saved { .. } => Some("set_down"),
        Event::Fell { .. } => Some("splash"),
        Event::Winched { .. } => Some("clip"),
        Event::Rescued { .. } => Some("set_down"),
        Event::Bought { .. } => Some("bought"),
        Event::Delivered { .. } => Some("crate_open"),
        Event::SupplyLost { .. } | Event::Sunk { .. } => Some("splash"),
        Event::PickedUp { seat: who } => own(who).then_some("clip"),
        Event::Threw { .. } => Some("throw"),
        Event::Pulse { .. } => Some("pulse"),
        Event::Blasted { .. } => Some("knocked"),
        // A wing crumpled on the island is a blow, as a knock is.
        Event::Crumpled => Some("knocked"),
        Event::ChuteThrown { .. } => Some("throw"),
        Event::ChuteStuck { .. } => Some("stick"),
        Event::ChuteOpened { .. } => Some("chute_open"),
        Event::Caught { .. } => Some("paid"),
        Event::Lost => Some("plane_lost"),
        Event::RunOver { .. } => Some("run_over"),
        // The supply helicopter is heard coming by its rotor.
        Event::Left { .. } | Event::Stood { .. } | Event::SupplyInbound { .. } => None,
    }
}

/// How seat `seat` hears a thing at `at` whose sound carries `reach` units:
/// its level, 1 at the player's head and 0 at `reach` or past it, falling as
/// the engine's placed sounds do, little at first and most past half way; and
/// its side, from -1, the left ear, to 1, by how far to the right of the way
/// the view faces it lies.
pub fn heard(world: &World, seat: usize, at: Vec3, reach: f32) -> (f32, f32) {
    let gap = at - world.head(seat);
    let far = gap.length();
    let share = (far / reach.max(1.0)).clamp(0.0, 1.0);
    let level = 1.0 - share * share * (3.0 - 2.0 * share);
    let forward = Vec2::from_angle(world.crew[seat].heading);
    let across = gap.y * forward.x - gap.x * forward.y;
    let pan = if far > 1.0 { across / far * PAN } else { 0.0 };
    (level, pan.clamp(-1.0, 1.0))
}

/// Whether a body stands or lies on the ship: it touches the deck or the
/// island.
fn on_the_ship(world: &World, id: u32) -> bool {
    (world.physics.touching(id).iter()).any(|touch| touch.other == DECK || touch.other == ISLAND)
}

/// The voices seat `seat` hears in this state, in an order that holds from
/// frame to frame: the sea, the plane's engine, then each seat's helicopter
/// and the supply helicopter, each limp player scraping along the deck, each
/// player's steps and each gun's reel, by seat.
pub fn voices(world: &World, seat: usize, voices: &mut Voices) {
    let seat = seat.min(SEATS - 1);
    // The sea, louder the nearer the head is to it.
    let wet = (world.head(seat).z / SEA_LEVEL).clamp(0.0, 1.0);
    voices.play("sea").level(SEA_ON_DECK + (1.0 - SEA_ON_DECK) * wet);

    // The engine, by how fast the plane goes: it dies as the plane is
    // stopped, as its propeller does.
    if let Some(plane) = world.plane() {
        let share = match world.phase {
            Phase::Approach => 1.0,
            _ => (plane.vel.length() / world.flying().1.speed.max(1.0)).clamp(0.0, 1.0),
        };
        let running = (share * 8.0).min(1.0) * (ENGINE_IDLE + (1.0 - ENGINE_IDLE) * share);
        let (level, pan) = heard(world, seat, plane.pos, ENGINE_REACH);
        if level * running > QUIET {
            voices
                .play("engine")
                .level(level * running)
                .pitch(ENGINE_IDLE_PITCH + (1.0 - ENGINE_IDLE_PITCH) * share)
                .pan(pan);
        }
    }

    // A plane on fire roars and crackles over its engine.
    if let Some(plane) = world.plane().filter(|_| world.burning) {
        let (level, pan) = heard(world, seat, plane.pos, ENGINE_REACH);
        if level > QUIET {
            voices.play("fire").level(level).pan(pan);
        }
    }

    for crew in world.seats() {
        let Some(hook) = world.heli_hook(crew) else {
            continue;
        };
        let (level, pan) = heard(world, seat, hook, ROTOR_REACH);
        if level > QUIET {
            // Climbing away with no one on its line, it works a little less.
            let away = world.crew[crew].heli.is_some_and(|heli| heli.lift == Lift::Away);
            let pitch = if away { 0.94 } else { 1.0 };
            voices.play("rotor").level(level).pitch(pitch).pan(pan);
        }
    }

    if let Some(hook) = world.supply_hook() {
        let (level, pan) = heard(world, seat, hook, ROTOR_REACH);
        if level > QUIET {
            voices.play("rotor").level(level).pan(pan);
        }
    }

    for crew in world.seats() {
        let member = &world.crew[crew];
        if member.limp == 0 || member.rescuing() || !on_the_ship(world, player_id(crew)) {
            continue;
        }
        let player = world.player(crew);
        let share = (player.vel.ground().length() / SCRAPE_SPEED).min(1.0);
        let (level, pan) = heard(world, seat, player.pos, SCRAPE_REACH);
        if level * share > QUIET {
            voices
                .play("scrape")
                .level(level * share)
                .pitch(0.8 + 0.4 * share)
                .pan(pan);
        }
    }

    for crew in world.seats() {
        if world.crew[crew].limp > 0 || !on_the_ship(world, player_id(crew)) {
            continue;
        }
        let player = world.player(crew);
        let pace = player.vel.ground().length() / world.tuning.walk_speed.max(1.0);
        let (level, pan) = heard(world, seat, player.pos, STEPS_REACH);
        if pace >= STEPS_FROM && level > QUIET {
            voices
                .play("steps")
                .level(level * STEPS_LEVEL * pace.min(1.0))
                .pitch(pace.clamp(STEPS_PACE.0, STEPS_PACE.1))
                .pan(pan);
        }
    }

    for crew in world.seats() {
        let member = &world.crew[crew];
        let reeling = member.held_click
            && member.limp == 0
            && matches!(member.plunger, Plunger::Stuck { .. });
        let Some(line) = world.physics.joint(plunger_line_id(crew)) else {
            continue;
        };
        if !reeling || (line.to - line.from).length() <= world.tuning.reel_min {
            continue;
        }
        let (level, pan) = heard(world, seat, world.player(crew).pos, REEL_REACH);
        if level > QUIET {
            voices.play("reel").level(level * REEL_LEVEL).pan(pan);
        }
    }
}
