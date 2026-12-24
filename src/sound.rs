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
use crate::{EYE, PLAYER_HEIGHT, Ship, Upgrade, plunger_line_id, rescue::Lift};

/// How far each voice carries, in units: at the head it is at its level, and
/// this far away or farther it is silent.
pub const ENGINE_REACH: f32 = 1600.0;
pub const ROTOR_REACH: f32 = 1400.0;
pub const SCRAPE_REACH: f32 = 500.0;
pub const STEPS_REACH: f32 = 400.0;
pub const REEL_REACH: f32 = 300.0;
pub const MOUNT_REACH: f32 = 500.0;
pub const WIRE_REACH: f32 = 600.0;
pub const FAN_REACH: f32 = 260.0;

/// The most a voice is turned to one side, of 1, one ear alone.
pub const PAN: f32 = 0.8;

/// The sea's level on the deck, of what it is to a player afloat in it.
pub const SEA_ON_DECK: f32 = 0.75;

/// The water at the hull, on the deck at its very edge, of what it is round a
/// swimmer; and how far in from the edge it is still heard.
pub const LAPS_ON_DECK: f32 = 0.5;
pub const LAPS_REACH: f32 = 60.0;

/// The sea over a player's head: how much of the sea above is left.
pub const SEA_ABOVE: f32 = 0.25;

/// While the deck waits a gull goes by, far off, every this many steps, for
/// the steps its cry lasts, and how loud.
pub const GULL_EVERY: u32 = 1500;
pub const GULL_LASTS: u32 = 132;
pub const GULL_LEVEL: f32 = 0.5;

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

/// A plane this fast, units a second, or faster has a wire that holds it
/// creak at its full level.
pub const WIRE_SPEED: f32 = 120.0;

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
        | Event::NetTied { seat: who } => own(who).then_some("clip"),
        Event::NetHung { .. } => Some("set_down"),
        Event::PoleSnapped | Event::RampKnocked => Some("wood_snap"),
        // The ship's bell for a crew come aboard the supercarrier; a new run
        // back on the carrier has the horn of the last one's end.
        Event::Moved { ship } => (ship != Ship::Carrier).then_some("incoming"),
        // A barricade thrums taut as a wire snagged does.
        Event::Barricaded { .. } | Event::Netted { .. } => Some("tie_across"),
        // No cable to tie across with: the gun clicks empty, to its player.
        Event::NoCable { seat: who } => own(who).then_some("empty"),
        Event::Dropped { seat: who } => own(who).then_some("unstick"),
        // A line torn off under strain is everyone's to hear.
        Event::Popped { .. } => Some("unstick"),
        Event::Started { .. } => Some("button"),
        // The detonator's click is its player's to hear, and the switches on
        // it and on the gun; the pulse it sets off is everyone's.
        Event::Detonated { seat: who, .. }
        | Event::Channel { seat: who, .. }
        | Event::Switched { seat: who, .. } => own(who).then_some("click"),
        // A plane's wheels on a ramp thump as a touchdown does.
        Event::Ramped => Some("touchdown"),
        Event::Fitted { .. } => Some("set_down"),
        Event::HarpoonShot { .. } => Some("harpoon"),
        Event::Harpooned { .. } => Some("stick"),
        Event::HarpoonMissed { .. } => Some("reel_back"),
        Event::OnTheDrum => Some("tie_across"),
        Event::Slipped { .. } => Some("slip"),
        // The bent hook skips off the wire; the fire goes out with a hiss.
        Event::HookSlipped { .. } => Some("clip"),
        Event::FireOut => Some("hiss"),
        // A rope's strands part one by one; a line that snaps cracks.
        Event::Frayed => Some("fray"),
        Event::Snapped { .. } => Some("snap"),
        Event::Bailed { .. } => Some("chute_open"),
        Event::Saved { .. } => Some("set_down"),
        Event::Fell { .. } => Some("splash"),
        Event::Winched { .. } => Some("clip"),
        Event::Rescued { .. } => Some("set_down"),
        Event::Chose { seat: who } => own(who).then_some("tick"),
        Event::Bought { .. } => Some("bought"),
        Event::Delivered { .. } => Some("crate_open"),
        Event::SupplyLost { .. } | Event::Sunk { .. } => Some("splash"),
        Event::PickedUp { seat: who } => own(who).then_some("clip"),
        Event::Threw { .. } => Some("throw"),
        Event::Pulse { .. } => Some("pulse"),
        Event::Blasted { .. } => Some("knocked"),
        Event::Crumpled => Some("crumple"),
        Event::ChuteThrown { .. } => Some("throw"),
        Event::ChuteStuck { .. } => Some("stick"),
        Event::ChuteOpened { .. } => Some("chute_open"),
        Event::Caught { .. } => Some("paid"),
        Event::Lost => Some("plane_lost"),
        Event::RunOver { .. } => Some("run_over"),
        // The supply helicopter is heard coming by its rotor, and the foam
        // cannon sprays for as long as it is held: both are voices.
        Event::Left { .. }
        | Event::Stood { .. }
        | Event::SupplyInbound { .. }
        | Event::Foaming { .. } => None,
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

/// The sound of the engines of the plane this round flies: a jet's, the
/// heavy planes' or a small plane's.
pub fn engine_of(world: &World) -> &'static str {
    let (model, numbers) = world.flying();
    if model.prop == "jet_fan" {
        "jet"
    } else if numbers.mass >= world.tuning.knock_overboard_mass {
        "engine_big"
    } else {
        "engine"
    }
}

/// How seat `seat` hears the water at the ship's hull: all of it in the sea,
/// `wet` 1, and on the deck a little of it within [`LAPS_REACH`] of a side,
/// from that side, and less the higher over it they are.
fn laps(world: &World, seat: usize, wet: f32) -> (f32, f32) {
    let head = world.head(seat);
    let half = world.ship.width() / 2.0;
    let near = (1.0 - (half - head.y.abs()).max(0.0) / LAPS_REACH).max(0.0);
    // The edge runs along the ship: the more the view does too, the more the
    // water is to one side.
    let side = head.y.signum() * Vec2::from_angle(world.crew[seat].heading).x * PAN;
    let standing = PLAYER_HEIGHT / 2.0 + EYE;
    let high = ((head.z - standing) / LAPS_REACH).clamp(0.0, 1.0);
    let on_deck = near * (1.0 - high) * LAPS_ON_DECK;
    (on_deck + (1.0 - on_deck) * wet, side * (1.0 - wet))
}

/// Whether a body stands or lies on the ship: it touches the deck or the
/// island.
fn on_the_ship(world: &World, id: u32) -> bool {
    (world.physics.touching(id).iter()).any(|touch| touch.other == DECK || touch.other == ISLAND)
}

/// The voices seat `seat` hears in this state, in an order that holds from
/// frame to frame: the sea, the water at the hull or over their head and a
/// gull, the plane's engine, its fire and the wires that hold it, then each
/// seat's helicopter and the supply helicopter, each fan, the foam cannon and
/// the winch, each limp player scraping along the deck, each player's steps
/// and each gun's reel, by seat.
pub fn voices(world: &World, seat: usize, voices: &mut Voices) {
    let seat = seat.min(SEATS - 1);
    // The sea, louder the nearer the head is to it, and dull over it.
    let head = world.head(seat);
    let wet = (head.z / SEA_LEVEL).clamp(0.0, 1.0);
    let under = head.z < SEA_LEVEL;
    let above = if under { SEA_ABOVE } else { 1.0 };
    voices.play("sea").level((SEA_ON_DECK + (1.0 - SEA_ON_DECK) * wet) * above);
    if under {
        voices.play("under");
    } else {
        // The water slaps the hull under the edge they stand by, and round
        // the head of a swimmer.
        let (level, pan) = laps(world, seat, wet);
        if level > QUIET {
            voices.play("laps").level(level).pan(pan);
        }
    }

    // While the deck waits, a gull now and then, each from its own side.
    let (gull, since) = (world.frame / GULL_EVERY, world.frame % GULL_EVERY);
    if world.phase == Phase::Waiting && gull > 0 && since < GULL_LASTS {
        let side = [-0.6, 0.35, 0.7, -0.3][(gull % 4) as usize];
        voices.play("gulls").level(GULL_LEVEL).pan(side).since(u64::from(since));
    }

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
                .play(engine_of(world))
                .level(level * running)
                .pitch(ENGINE_IDLE_PITCH + (1.0 - ENGINE_IDLE_PITCH) * share)
                .pan(pan);
        }
    }

    // A plane on fire roars and flutters over its engine.
    if let Some(plane) = world.plane().filter(|_| world.burning) {
        let (level, pan) = heard(world, seat, plane.pos, ENGINE_REACH);
        if level > QUIET {
            voices.play("fire").level(level).pan(pan);
        }
    }

    // The wires that hold it, one voice: they creak as the plane draws them
    // out, higher the nearer the first of them is to parting. A slack one
    // holds nothing yet.
    let drawn = (world.wires.iter())
        .filter(|wire| wire.pull > 0.0)
        .map(|wire| (wire.paid() / world.tuning.parts_at(wire).max(1.0)).min(1.0))
        .reduce(f32::max);
    if let (Some(plane), Some(drawn)) = (world.plane(), drawn) {
        let speed = (plane.vel.length() / WIRE_SPEED).min(1.0);
        let (level, pan) = heard(world, seat, plane.pos, WIRE_REACH);
        if level * speed > QUIET {
            voices.play("strain").level(level * speed).pitch(0.85 + 0.4 * drawn).pan(pan);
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

    // Each fan that blows, one on a channel only once it is clicked on. One
    // that is still or far off keeps its place in the order, at no level, or
    // those after it would trade places with it.
    for (id, pos, _) in world.fans() {
        let blows = world.goods.iter().any(|good| good.id == id && good.blows());
        let (level, pan) = heard(world, seat, pos, FAN_REACH);
        let level = if blows { level } else { 0.0 };
        voices.play("fan").level(level).pan(pan);
    }

    // The foam cannon while it sprays, and the winch while it is cranked.
    let worked = [
        ("foam", Upgrade::Foam, world.fittings.spray.is_some()),
        ("winch", Upgrade::Winch, world.seats().any(|crew| world.cranks(crew))),
    ];
    for (name, upgrade, working) in worked {
        let slot = world.mount_with(upgrade).filter(|_| working);
        let Some(at) = slot.and_then(|slot| world.ship.mounts().get(slot).copied()) else {
            continue;
        };
        let (level, pan) = heard(world, seat, at, MOUNT_REACH);
        if level > QUIET {
            voices.play(name).level(level).pan(pan);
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
