//! Land Ho!, its first milestone (decision 9 in docs/design.md): one deck, one
//! box of a plane, one player, a rope tied by walking up and pressing a
//! button, going limp, and a payout.
//!
//! A round: a short prep, then the plane comes in over the stern and touches
//! down rolling up the deck toward the bow. The player walks up to it and ties
//! a rope from themselves to its hook with `a`, and holds on: the rope's pull
//! is read, and a pull past what the player holds, lasting a few frames, lets
//! them go limp and be dragged (decision 2). The plane is caught when it is
//! still on the deck and pays for how little damage it took (decision 5); off
//! the deck it is lost and pays nothing, and three lost end the run (decision
//! 6). The mouse turns and tilts a camera behind the player's shoulder
//! (decision 3).
//!
//! The line is a rope joint in the state that carries the pull, and over it a
//! chain of links, also in the state, a little longer than the rope, so it
//! hangs, drapes on the deck, snags and trips a player it whips into
//! (decision 1).
//!
//! The plunger gun fires where the reticle in the middle of the picture
//! looks: a click shoots a plunger that sticks to what it hits and pays out a
//! line back to the player, holding the click reels it in, and `b` drops it
//! (the first two of the gun's uses in docs/design.md).
//!
//! The player is drawn as a figure of six boxes, and while they lie limp as a
//! ragdoll that flops over the capsule, a decoration, [`ragdoll::Ragdoll`]
//! (decision 2).
//!
//! The scene is drawn by its light (the engine's A170 and A175): a sun off the
//! starboard bow, [`LIGHT`], each face lit softly along its ramp, warm in the
//! light and cool in the shade, shadows of everything but the sea, a sky that
//! pales to the horizon and a haze that takes the far sea into it.
//!
//! Its tuning is `tuning.toml`, its palette `assets/palette.txt`, and its
//! tests are in `tests/`. `cargo sim` runs it headless; `cargo play` opens its
//! window.

pub mod ragdoll;

use std::cell::Cell;
use std::f32::consts::{PI, TAU};
use std::ops::Range;

use engine::prelude::*;
use physics::prelude::*;
use serde::{Deserialize, Serialize};

pub use ragdoll::{Pose, Ragdoll};

/// The canvas, which a scene wants larger than the default.
pub const CANVAS_SIZE: (u32, u32) = (640, 360);

/// A unit is a canvas pixel seen from above; a meter is 16 of them.
pub const UNITS_PER_METER: f32 = 16.0;

/// The scene's light (the engine's rules 44 and 51): the way to the sun,
/// its length the steps along a ramp a face square to it is lit by. It stands
/// off the starboard bow, behind a player who faces the stern, so what comes
/// in over the stern is lit on the side they see, and the island's shadow
/// lies across the deck.
pub const LIGHT: Vec3 = vec3(0.5, 0.7, 1.1);

/// The warm of the light and the cool of the shade (rule 52), each alpha the
/// most of its color, of 255.
/// The shade is a weak one, so a vest seen from its shaded side stays orange.
pub const WARM: Color = Color::rgba(255, 206, 140, 44);
pub const COOL: Color = Color::rgba(64, 86, 170, 36);

/// The sky overhead and at the horizon (rule 54). The haze is the horizon's
/// color, so the sea fades into the sky.
pub const SKY_TOP: Color = Color::hex(0x5f_9a_e0);
pub const HORIZON: Color = Color::hex(0xdc_e9_f1);

/// The colors, each the middle of a ramp of the palette but the HUD's ink.
pub const STEEL: Color = Color::hex(0x62_6a_76);
pub const HULL: Color = Color::hex(0x46_4c_57);
pub const PAINT: Color = Color::hex(0xd9_a2_1c);
pub const SEA: Color = Color::hex(0x21_63_a0);
pub const PLANE_RED: Color = Color::hex(0xc0_32_2e);
pub const VEST: Color = Color::hex(0xd0_70_1e);
pub const ROPE: Color = Color::hex(0x8f_6a_43);
pub const DARK: Color = Color::hex(0x2f_34_3d);
pub const HUD_INK: Color = Color::hex(0xfb_e6_9b);
pub const HUD_SHADE: Color = Color::hex(0x2f_34_3d);
pub const RETICLE_OFF: Color = Color::hex(0xae_b5_bf);

/// The ids of the bodies.
pub const DECK: u32 = 0;
pub const ISLAND: u32 = 1;
pub const PLAYER: u32 = 2;
pub const PLANE: u32 = 3;
pub const PLUNGER: u32 = 4;

/// The id of the joint that carries the pull: the rope from the player to
/// the plane.
pub const LINE: u32 = 1;
/// The plunger's line to the player, and the weld that sticks it.
pub const PLUNGER_LINE: u32 = 2;
pub const PLUNGER_STICK: u32 = 3;
/// The plunger, a ball.
pub const PLUNGER_RADIUS: f32 = 1.5;

/// The chain over the rope: its links, boxes along their length, the bodies
/// [`LINK_IDS`], and the ball joints that hold them, the first to the player
/// and the last to the plane's hook, the joints [`LINK_JOINT_IDS`].
pub const LINKS: u32 = 12;
pub const LINK_IDS: Range<u32> = 100..100 + LINKS;
pub const LINK_JOINT_IDS: Range<u32> = 10..10 + LINKS + 1;
pub const LINK_SIDE: f32 = 2.0;

/// The deck runs along x from the stern at 0 to the bow at
/// [`DECK_LENGTH`], its middle line at y = 0 and its top at z = 0.
pub const DECK_LENGTH: f32 = 1200.0;
pub const DECK_WIDTH: f32 = 320.0;
/// The deck and the island, each a fixed box by its middle and its size.
pub const DECK_BOX: (Vec3, Vec3) = (
    vec3(DECK_LENGTH / 2.0, 0.0, -10.0),
    vec3(DECK_LENGTH, DECK_WIDTH, 20.0),
);
pub const ISLAND_BOX: (Vec3, Vec3) = (vec3(760.0, 125.0, 60.0), vec3(120.0, 40.0, 120.0));
/// The hull under the deck and the sea, which are drawn and are no bodies.
pub const HULL_BOX: (Vec3, Vec3) = (
    vec3(DECK_LENGTH / 2.0, 0.0, -55.0),
    vec3(1180.0, 280.0, 70.0),
);
pub const SEA_LEVEL: f32 = -80.0;

/// The player, a capsule on its end, where it starts and the way it faces
/// then: toward the stern, where the plane comes from.
pub const PLAYER_RADIUS: f32 = 5.0;
pub const PLAYER_HEIGHT: f32 = 20.0;
pub const START: Vec3 = vec3(520.0, 44.0, PLAYER_HEIGHT / 2.0);
pub const START_HEADING: f32 = PI;
/// The head, which the camera turns about, above the capsule's middle.
pub const EYE: f32 = 8.0;

/// The plane: one box, where its hook is from its middle, and where its
/// middle is as it touches down.
pub const PLANE_SIZE: Vec3 = vec3(96.0, 24.0, 24.0);
pub const HOOK: Vec3 = vec3(-46.0, 0.0, -8.0);
pub const TOUCHDOWN: Vec3 = vec3(60.0, 0.0, PLANE_SIZE.z / 2.0);

/// Below this height a body is in the sea.
pub const FALL_Z: f32 = -60.0;

/// The planes a run may lose.
pub const LIVES: u32 = 3;

/// The HUD: its text scale, where its lines start, and the hint bar along the
/// bottom.
pub const TEXT_SCALE: u32 = 2;
pub const HUD_POS: Vec2 = vec2(12.0, 10.0);
pub const BAR: HintBar = HintBar {
    scale: TEXT_SCALE,
    max_glyphs: 39,
    ..HintBar::new(Rect::new(0.0, 336.0, 640.0, 24.0))
};

/// The numbers a person tunes while watching. `tuning.toml` is the only place
/// the values live. The frictions and the plane's mass are read as a body is
/// made: the plane's at each touchdown, the deck's and the player's at a
/// reset.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    pub gravity: f32,
    pub walk_speed: f32,
    pub walk_strength: f32,
    pub lean_speed: f32,
    pub sensitivity: f32,
    pub tilt_up: f32,
    pub tilt_down: f32,
    pub line_length: f32,
    pub chain_slack: f32,
    pub link_density: f32,
    pub link_friction: f32,
    pub trip_speed: f32,
    pub plunger_speed: f32,
    pub plunger_range: f32,
    pub plunger_frames: u32,
    pub plunger_slack: f32,
    pub reel_speed: f32,
    pub reel_min: f32,
    pub reel_strength: f32,
    pub reach: f32,
    pub ready_reach: f32,
    pub limp_pull: f32,
    pub limp_hold: u32,
    pub limp_frames: u32,
    pub yank_speed: f32,
    pub knock_speed: f32,
    pub plane_mass: f32,
    pub landing_speed: f32,
    pub plane_friction: f32,
    pub deck_friction: f32,
    pub crew_friction: f32,
    pub approach_distance: f32,
    pub approach_height: f32,
    pub prep_frames: u32,
    pub stop_speed: f32,
    pub stop_frames: u32,
    pub catch_frames: u32,
    pub results_frames: u32,
    pub plane_value: u32,
    pub jolt_free: f32,
    pub jolt_cost: f32,
    pub airframe: f32,
    pub strain_cost: f32,
    pub camera_back: f32,
    pub camera_up: f32,
    pub shoulder: f32,
    pub view_angle: f32,
    pub shadow_reach: f32,
    pub haze_from: f32,
    pub haze_full: f32,
    pub haze_most: u8,
}

impl Default for Tuning {
    /// The embedded `tuning.toml`. Panics if that file is not a complete tuning,
    /// which any test that makes a world would catch.
    fn default() -> Self {
        match parse_tuning(include_str!("../tuning.toml")) {
            Ok(tuning) => tuning,
            Err(error) => panic!("tuning.toml: {error}"),
        }
    }
}

impl Tuning {
    /// The frames the plane's approach takes, from where it shows to its
    /// touchdown, at its landing speed.
    pub fn approach_frames(&self) -> u32 {
        let seconds = self.approach_distance / self.landing_speed.max(1.0);
        ((seconds / DT).round() as u32).max(1)
    }
}

/// Where a round is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// No plane yet.
    Prep,
    /// The plane flies in over the stern, a body the game moves.
    Approach,
    /// The plane is on the deck, a body the physics moves.
    Catch,
    /// What the plane paid, shown for a while.
    Results,
}

/// Where the plunger is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Plunger {
    /// In the gun.
    Held,
    /// In flight since the step `since`, its line paying out.
    Flying { since: u32 },
    /// Stuck to body `to`, its line `length` long.
    Stuck { to: u32, length: f32 },
}

/// How a round ended.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Outcome {
    /// Still on the deck, or lost.
    pub caught: bool,
    /// From 0, none, to 1, a wreck.
    pub damage: f32,
    pub paid: u32,
}

/// What has happened in the run, for the goals of `sim fuzz` and `sim search`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct Done {
    pub tied: bool,
    pub limp: bool,
    pub knocked: bool,
    pub tripped: bool,
    pub shot: bool,
    pub stuck: bool,
    pub caught: bool,
    pub lost: bool,
}

/// A fact the game emits during a step.
///
/// As JSON: `{"type":"caught","damage":0.0,"paid":1000}`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// The plane of this round shows over the stern.
    Incoming { round: u32 },
    /// It is on the deck.
    Touchdown,
    /// The player tied the rope to the plane's hook.
    Tied,
    /// The player let go of the rope.
    Cut,
    /// The rope pulled harder than the player holds, for long enough.
    Limp,
    /// The plane hit the player hard enough to knock them flat.
    Knocked,
    /// The chain whipped into the player's legs and tripped them.
    Tripped,
    /// The player shot the plunger.
    Shot,
    /// The plunger stuck to a body.
    Stuck { to: u32 },
    /// It hit nothing in its time, or fell in the sea, and is back in the gun.
    Missed,
    /// The player dropped it, or what it stuck to is gone.
    Dropped,
    /// The player is on their feet again.
    Stood,
    /// The player went into the sea and is back where they started.
    Fell,
    /// The plane is still on the deck, and paid.
    Caught { damage: f32, paid: u32 },
    /// The plane left the deck.
    Lost,
    /// The run lost its last plane; the next starts with nothing.
    RunOver { money: u32 },
}

/// The whole state of the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    pub physics: Physics3,
    /// Steps since the start.
    pub frame: u32,
    /// The way the player faces, seen from above, −π to π, 0 toward the bow;
    /// and how far the view tilts down from level, negative up.
    pub heading: f32,
    pub tilt: f32,
    /// Whether `a`, the left click and `b` were held last step: each of what
    /// they do but the reel needs a fresh press.
    pub held_a: bool,
    pub held_click: bool,
    pub held_b: bool,
    /// The plunger gun's plunger.
    pub plunger: Plunger,
    /// Whether the rope is tied, the step it was tied at, and its length: the
    /// tuning's, or the distance it was tied across when that is longer.
    pub tied: bool,
    pub tied_at: u32,
    pub tied_length: f32,
    /// Whether the chain's links are on the deck: from a tie until the next
    /// tie or the round's end, tied or trailing from the plane after a let
    /// go.
    pub chain: bool,
    /// The steps in a row the rope has pulled more than the player holds.
    pub over: u32,
    /// The steps the player lies limp for yet, 0 standing, and the step they
    /// last went limp at.
    pub limp: u32,
    pub limp_at: u32,
    /// The player's velocity after the last step, to read a yank.
    pub player_vel: Vec3,
    pub phase: Phase,
    /// Steps since the phase began.
    pub phase_frames: u32,
    /// The plane's velocity after the last step, to read a jolt.
    pub plane_vel: Vec3,
    /// The damage of this round's plane so far, 0 to 1.
    pub damage: f32,
    /// The steps in a row the plane has been still.
    pub still: u32,
    /// The round, from 1, what the run has been paid, and the planes it lost.
    pub round: u32,
    pub money: u32,
    pub lost: u32,
    /// How the last round ended, shown in its results.
    pub outcome: Option<Outcome>,
    pub done: Done,
    /// The limp player's limbs, as drawn. They only decorate: no part of the
    /// state.
    #[serde(skip)]
    pub ragdoll: Decor<Ragdoll>,
}

/// `angle` brought into −π to π, from however many turns away: one step's
/// look can be several.
pub fn wrapped(angle: f32) -> f32 {
    let turned = (angle + PI).rem_euclid(TAU) - PI;
    turned.clamp(-PI, PI)
}

fn new_player(tuning: &Tuning, pos: Vec3) -> NewBody3 {
    NewBody3::dynamic(
        Shape3::Capsule {
            radius: PLAYER_RADIUS,
            height: PLAYER_HEIGHT,
        },
        pos,
    )
    .friction(tuning.crew_friction)
    .upright()
}

/// Where the plane flies on its approach, `frame` steps in: down a straight
/// line from behind and above the stern to its touchdown.
pub fn glide(tuning: &Tuning, frame: u32) -> Vec3 {
    let share = (frame as f32 / tuning.approach_frames() as f32).min(1.0);
    let from = TOUCHDOWN + vec3(-tuning.approach_distance, 0.0, tuning.approach_height);
    from + (TOUCHDOWN - from) * share
}

/// The id a part of the figure is tagged with: the player's body for the vest
/// and the helmet, 0 and 1 for each arm and each leg.
fn part_id(tag: &str, index: usize) -> u32 {
    match tag {
        "player" => PLAYER,
        _ => (index % 2) as u32,
    }
}

/// Whether a body is a link of the chain.
pub fn is_link(id: u32) -> bool {
    LINK_IDS.contains(&id)
}

/// The turn that lays a box along x the way `dir` points.
pub fn along(dir: Vec3) -> Turn3 {
    let level = dir.ground().length();
    Turn3::about_z(trig::atan2(dir.y, dir.x))
        * Turn3::about(vec3(0.0, 1.0, 0.0), -trig::atan2(dir.z, level))
}

/// Where the chain's joints are as it is laid, from `from` to `to`, a chain
/// of `length` in all: a V that bows out sideways, level, so a chain longer
/// than the gap is laid at its own length without a link inside another.
pub fn chain_points(from: Vec3, to: Vec3, length: f32) -> Vec<Vec3> {
    let gap = to - from;
    let span = gap.length();
    let level = gap.ground();
    let side = if level.length() > 0.0 {
        vec3(-level.y, level.x, 0.0) * (1.0 / level.length())
    } else {
        vec3(0.0, 1.0, 0.0)
    };
    let (half, chord) = (length / 2.0, span / 2.0);
    let bow = (half * half - chord * chord).max(0.0).sqrt();
    let apex = from + gap * 0.5 + side * bow;
    let half_links = LINKS / 2;
    (0..=LINKS)
        .map(|index| {
            if index <= half_links {
                from + (apex - from) * (index as f32 / half_links as f32)
            } else {
                apex + (to - apex) * ((index - half_links) as f32 / (LINKS - half_links) as f32)
            }
        })
        .collect()
}

impl World {
    /// The deck, the island and the player standing at the start.
    pub fn build(tuning: &Tuning) -> Physics3 {
        let mut physics = Physics3::new(UNITS_PER_METER, vec3(0.0, 0.0, -tuning.gravity));
        let (center, size) = DECK_BOX;
        physics.add(
            DECK,
            NewBody3::fixed(Shape3::Box { size }, center).friction(tuning.deck_friction),
        );
        let (center, size) = ISLAND_BOX;
        physics.add(
            ISLAND,
            NewBody3::fixed(Shape3::Box { size }, center).friction(0.5),
        );
        physics.add(PLAYER, new_player(tuning, START));
        physics
    }

    /// The player, who is always there.
    pub fn player(&self) -> &Body3 {
        match self.physics.body(PLAYER) {
            Some(player) => player,
            None => panic!("the player is body {PLAYER}, which is always there"),
        }
    }

    /// The plane, while there is one.
    pub fn plane(&self) -> Option<&Body3> {
        self.physics.body(PLANE)
    }

    /// The player's weight: their mass times gravity.
    pub fn weight(&self) -> f32 {
        self.physics.mass(PLAYER).unwrap_or(0.0) * self.tuning.gravity
    }

    /// What the rope or the plunger's line carries, the more, as a share of
    /// the player's weight; 0 with neither.
    pub fn pull(&self) -> f32 {
        let most = [LINE, PLUNGER_LINE]
            .into_iter()
            .filter_map(|id| self.physics.joint(id))
            .map(|line| line.pull)
            .fold(0.0, f32::max);
        most / self.weight().max(f32::MIN_POSITIVE)
    }

    /// What the middle of the picture looks at within the plunger's range,
    /// past the player: what the reticle locks on.
    /// The plunger out is looked through.
    pub fn aim(&self) -> Option<RayHit3> {
        let eye = self.eye();
        let far = eye + self.facing() * self.tuning.plunger_range;
        let hit = self.physics.ray(eye, far, Some(PLAYER))?;
        if hit.body != PLUNGER {
            return Some(hit);
        }
        let past = hit.at + self.facing() * (PLUNGER_RADIUS * 2.0 + 0.1);
        self.physics.ray(past, far, Some(PLAYER))
    }

    /// Where the plunger leaves the gun: at the player's chest, just past the
    /// capsule the way they face.
    pub fn muzzle(&self) -> Vec3 {
        let forward = Vec2::from_angle(self.heading);
        let clear = PLAYER_RADIUS + PLUNGER_RADIUS + 1.0;
        self.player().pos + vec3(forward.x * clear, forward.y * clear, EYE / 2.0)
    }

    /// The name of a body, for the HUD.
    pub fn name_of(id: u32) -> &'static str {
        match id {
            DECK => "DECK",
            ISLAND => "ISLAND",
            PLANE => "PLANE",
            PLUNGER => "PLUNGER",
            id if is_link(id) => "CHAIN",
            _ => "SOMETHING",
        }
    }

    /// Where the plane's hook is now.
    pub fn hook(&self) -> Option<Vec3> {
        let plane = self.plane()?;
        Some(plane.pos + plane.turn.apply(HOOK))
    }

    /// Whether the plane's hook is near enough, coming in or on the deck, for
    /// the hint to tell an untied player standing to get to it.
    pub fn hook_near(&self) -> bool {
        if self.tied || self.limp > 0 || !matches!(self.phase, Phase::Approach | Phase::Catch) {
            return false;
        }
        self.hook()
            .is_some_and(|hook| (hook - self.player().pos).length() <= self.tuning.ready_reach)
    }

    /// Whether the player can tie the rope now: standing, untied, the plane on
    /// the deck and its hook within reach.
    pub fn can_tie(&self) -> bool {
        if self.tied || self.limp > 0 || self.phase != Phase::Catch {
            return false;
        }
        self.hook()
            .is_some_and(|hook| (hook - self.player().pos).length() <= self.tuning.reach)
    }

    /// The way the view faces, of length 1: the heading, tilted.
    pub fn facing(&self) -> Vec3 {
        let forward = Vec2::from_angle(self.heading);
        let (sin, cos) = trig::sin_cos(self.tilt);
        vec3(forward.x * cos, forward.y * cos, -sin)
    }

    /// The player's head, which the camera turns about.
    pub fn head(&self) -> Vec3 {
        self.player().pos + vec3(0.0, 0.0, EYE)
    }

    /// Where the camera stands: behind the head along the view, above it and
    /// to its right, and nearer when a body stands between them.
    pub fn eye(&self) -> Vec3 {
        let tuning = &self.tuning;
        let forward = Vec2::from_angle(self.heading);
        let head = self.head();
        let beside = vec3(
            -forward.y * tuning.shoulder,
            forward.x * tuning.shoulder,
            tuning.camera_up,
        );
        let wanted = head + beside - self.facing() * tuning.camera_back;
        let far = (wanted - head).length();
        let share = match self.physics.ray(head, wanted, Some(PLAYER)) {
            Some(hit) if far > 0.0 => (hit.distance / far * 0.9).max(0.2),
            _ => 1.0,
        };
        head + (wanted - head) * share
    }

    /// The camera: at [`World::eye`], looking the way the view faces.
    pub fn camera(&self) -> Camera3 {
        let eye = self.eye();
        Camera3::look(eye, eye + self.facing() * 100.0).angle(self.tuning.view_angle)
    }

    /// The mouse: right turns the view clockwise seen from above, and down
    /// tilts it down.
    fn look(&mut self, input: &Input) {
        let (right, down) = input.look;
        let tuning = &self.tuning;
        self.heading = wrapped(self.heading + f32::from(right) * tuning.sensitivity);
        self.tilt = (self.tilt + f32::from(down) * tuning.sensitivity)
            .clamp(-tuning.tilt_up, tuning.tilt_down);
    }

    /// The arrows walk the player the way the view faces and sideways: a
    /// force toward the speed they ask, no more than the player's strength,
    /// all through the step, so the rope's pull is read against it. With none
    /// held the player pushes nothing and goes where they are pulled.
    fn walk(&mut self, input: &Input) {
        let (ahead, aside) = (-input.axis_y(), input.axis_x());
        if self.limp > 0 || (ahead == 0.0 && aside == 0.0) {
            return;
        }
        let forward = Vec2::from_angle(self.heading);
        let right = vec2(-forward.y, forward.x);
        let wanted = forward * ahead + right * aside;
        let wanted = wanted * (self.tuning.walk_speed / wanted.length());
        let Some(mass) = self.physics.mass(PLAYER) else {
            return;
        };
        let vel = self.player().vel;
        let force = vec3(wanted.x - vel.x, wanted.y - vel.y, 0.0) * (mass / DT);
        let most = self.tuning.walk_strength * self.weight();
        let force = if force.length() > most {
            force * (most / force.length())
        } else {
            force
        };
        let force = self.leaning(force);
        self.physics.force(PLAYER, force, None);
    }

    /// A tied player who walks away from the hook leans on the rope: they
    /// slow a plane that rolls away from them, but once it is still or comes
    /// toward them, their walk no longer pulls along the rope, so they cannot
    /// tow it back (the owner's answer of 2026-12-16).
    fn leaning(&self, force: Vec3) -> Vec3 {
        let (Some(hook), Some(plane)) = (self.hook(), self.plane()) else {
            return force;
        };
        if !self.tied {
            return force;
        }
        let apart = (self.player().pos - hook).ground();
        let far = apart.length();
        if far < self.tied_length * 0.9 || far <= 0.0 {
            return force;
        }
        // From the hook toward the player, along the deck.
        let away = vec3(apart.x / far, apart.y / far, 0.0);
        let along = force.dot(away);
        if along <= 0.0 || plane.vel.dot(away) < -self.tuning.lean_speed {
            return force;
        }
        force - away * along
    }

    /// The plunger gun, before the physics steps: a fresh click shoots, a
    /// click held on a stuck plunger reels its line in, and a fresh `b` drops
    /// it. Limp, the player does none of it.
    fn gun(&mut self, input: &Input, events: &mut Vec<Event>) {
        let (click, drop) = (input.mouse_left && !self.held_click, input.b && !self.held_b);
        self.held_click = input.mouse_left;
        self.held_b = input.b;
        if self.limp > 0 {
            return;
        }
        match self.plunger {
            Plunger::Held if click => self.shoot(events),
            Plunger::Held => {}
            _ if drop => {
                self.drop_plunger();
                events.push(Event::Dropped);
            }
            Plunger::Stuck { to, length } if input.mouse_left => self.reel(to, length),
            _ => {}
        }
    }

    /// A held click winches the player along the plunger's line toward
    /// where it is stuck, a force toward the reel's speed no more than its
    /// strength, and the same force the other way on what it is stuck to if
    /// that moves: a grapple to a fixed thing, a tug of war with the plane.
    /// The line takes in what slack that makes, to its shortest.
    fn reel(&mut self, to: u32, length: f32) {
        let tuning = &self.tuning;
        let (Some(line), Some(mass)) = (self.physics.joint(PLUNGER_LINE), self.physics.mass(PLAYER))
        else {
            return;
        };
        let (from, anchor) = (line.from, line.to);
        let gap = anchor - from;
        let far = gap.length();
        if far <= tuning.reel_min {
            return;
        }
        let toward = gap * (1.0 / far);
        let along = self.player().vel.dot(toward);
        // Slower over the last stretch, so the player comes to the end of the
        // line and does not swing past it.
        let speed = tuning.reel_speed.min((far - tuning.reel_min) * 4.0);
        let wanted = (speed - along).max(0.0) * (mass / DT);
        let force = toward * wanted.min(tuning.reel_strength * self.weight());
        self.physics.force(PLAYER, force, None);
        self.physics.force(to, force * -1.0, Some(anchor));
        let taken = (far + 1.0).clamp(tuning.reel_min, length);
        if taken < length {
            self.line_plunger(to, taken);
        }
    }

    /// The plunger shot from the muzzle to land where the reticle looks, or
    /// at the end of its range: aimed above it by as much as gravity takes
    /// in the flight, so it falls onto the place.
    fn shoot(&mut self, events: &mut Vec<Event>) {
        let tuning = &self.tuning;
        let target = match self.aim() {
            Some(hit) => hit.at,
            None => self.eye() + self.facing() * tuning.plunger_range,
        };
        let from = self.muzzle();
        let gap = target - from;
        let time = (gap.length() / tuning.plunger_speed.max(1.0)).max(DT);
        let vel = gap * (1.0 / time) + vec3(0.0, 0.0, 0.5 * tuning.gravity * time);
        let plunger = NewBody3::dynamic(
            Shape3::Ball {
                radius: PLUNGER_RADIUS,
            },
            from,
        )
        .velocity(vel)
        .density(2.0)
        .bullet();
        self.physics.add(PLUNGER, plunger);
        self.plunger = Plunger::Flying { since: self.frame };
        self.done.shot = true;
        events.push(Event::Shot);
    }

    /// The plunger's line, `length` long, from the player to where the
    /// plunger is stuck on body `to`. It is tied to that body and not to the
    /// plunger, which is light: a rope pulling on a light body welded to a
    /// heavy one bends it back and forth between them and moves the player
    /// hardly at all.
    fn line_plunger(&mut self, to: u32, length: f32) {
        let (Some(plunger), from) = (self.physics.body(PLUNGER), self.player().pos) else {
            return;
        };
        let at = plunger.pos;
        self.physics.unjoin(PLUNGER_LINE);
        let line = NewJoint3::rope(PLAYER, from, Some(to), at, length);
        if self.physics.join(PLUNGER_LINE, line) {
            self.plunger = Plunger::Stuck { to, length };
        }
    }

    /// After the step: a flying plunger that touched a body other than the
    /// player sticks to it, a little slack in its line, and one out of time
    /// or in the sea is back in the gun; a stuck one whose body is gone drops.
    fn plunger_lands(&mut self, hits: &[Hit3], events: &mut Vec<Event>) {
        match self.plunger {
            Plunger::Flying { since } => {
                let touched = hits.iter().find_map(|hit| match (hit.a, hit.b) {
                    (PLUNGER, other) | (other, PLUNGER) if other != PLAYER => Some(other),
                    _ => None,
                });
                let Some(plunger) = self.physics.body(PLUNGER) else {
                    self.plunger = Plunger::Held;
                    return;
                };
                let at = plunger.pos;
                let stuck = touched.is_some_and(|to| self.stick(to, events));
                let spent = self.frame >= since + self.tuning.plunger_frames || at.z < FALL_Z;
                if !stuck && spent {
                    self.drop_plunger();
                    events.push(Event::Missed);
                }
            }
            Plunger::Stuck { .. } => {
                if self.physics.joint(PLUNGER_STICK).is_none() {
                    self.drop_plunger();
                    events.push(Event::Dropped);
                }
            }
            Plunger::Held => {}
        }
    }

    /// The plunger back in the gun, its weld gone with it and its line, which
    /// is tied to what it stuck to, taken away.
    fn drop_plunger(&mut self) {
        self.physics.remove(PLUNGER);
        self.physics.unjoin(PLUNGER_LINE);
        self.plunger = Plunger::Held;
    }

    /// Before the step: a flying plunger that would meet a body other than
    /// the player within the step sticks where it meets it, as a plunger does,
    /// and does not skid on along it for the rest of the step.
    fn plunger_flies(&mut self, events: &mut Vec<Event>) {
        let Plunger::Flying { .. } = self.plunger else {
            return;
        };
        let Some(plunger) = self.physics.body(PLUNGER) else {
            return;
        };
        let (pos, vel) = (plunger.pos, plunger.vel);
        let speed = vel.length();
        if speed <= 0.0 {
            return;
        }
        let ahead = vel * (1.0 / speed) * (speed * DT + PLUNGER_RADIUS);
        let Some(hit) = self.physics.ray(pos, pos + ahead, Some(PLUNGER)) else {
            return;
        };
        if hit.body == PLAYER {
            return;
        }
        let at = hit.at + hit.normal * PLUNGER_RADIUS;
        self.physics.place(PLUNGER, at, Turn3::NONE);
        self.physics.set_velocity(PLUNGER, Vec3::ZERO);
        self.stick(hit.body, events);
    }

    /// The flying plunger stuck to body `to` where it is, a little slack in
    /// its line.
    fn stick(&mut self, to: u32, events: &mut Vec<Event>) -> bool {
        let Some(plunger) = self.physics.body(PLUNGER) else {
            return false;
        };
        let at = plunger.pos;
        if !self.physics.join(PLUNGER_STICK, NewJoint3::weld(PLUNGER, Some(to))) {
            return false;
        }
        let length = (at - self.player().pos).length() + self.tuning.plunger_slack;
        self.line_plunger(to, length);
        self.done.stuck = true;
        events.push(Event::Stuck { to });
        true
    }

    /// The length of each link of the chain laid at the last tie.
    pub fn link_length(&self) -> f32 {
        self.tied_length * self.tuning.chain_slack / LINKS as f32
    }

    /// The chain from the player at `from` to the hook at `to`, each link
    /// moving as the line between them does there, so tying on to a plane
    /// rolling by does not jerk it.
    fn lay_chain(&mut self, from: Vec3, to: Vec3) {
        let points = chain_points(from, to, self.link_length() * LINKS as f32);
        let start = self.player().vel;
        let end = self.plane().map_or(Vec3::ZERO, |plane| plane.vel);
        let size = vec3(self.link_length(), LINK_SIDE, LINK_SIDE);
        for (index, id) in LINK_IDS.enumerate() {
            let (a, b) = (points[index], points[index + 1]);
            let share = (index as f32 + 0.5) / LINKS as f32;
            let link = NewBody3::dynamic(Shape3::Box { size }, (a + b) * 0.5)
                .turn(along(b - a))
                .velocity(start + (end - start) * share)
                .density(self.tuning.link_density)
                .friction(self.tuning.link_friction)
                .damping(0.5, 2.0);
            self.physics.add(id, link);
        }
        for (index, joint) in LINK_JOINT_IDS.enumerate() {
            let index = index as u32;
            let holder = index.checked_sub(1).map_or(PLAYER, |before| LINK_IDS.start + before);
            let body = if index < LINKS { LINK_IDS.start + index } else { PLANE };
            let at = points[index as usize];
            self.physics.join(joint, NewJoint3::ball(body, Some(holder), at));
        }
        self.chain = true;
    }

    /// The chain gone, with its joints.
    fn remove_chain(&mut self) {
        for id in LINK_IDS {
            self.physics.remove(id);
        }
        self.chain = false;
    }

    /// The player lets go: the rope that pulls and the chain's first link
    /// leave their hands, and the chain trails from the plane.
    fn let_go(&mut self) {
        self.physics.unjoin(LINE);
        self.physics.unjoin(LINK_JOINT_IDS.start);
        self.tied = false;
    }

    /// A fresh press of `a`: let go of the rope, or tie it to the plane's hook.
    fn tie_or_cut(&mut self, events: &mut Vec<Event>) {
        if self.tied {
            self.let_go();
            events.push(Event::Cut);
            return;
        }
        if !self.can_tie() {
            return;
        }
        let Some(hook) = self.hook() else {
            return;
        };
        let from = self.player().pos;
        let length = self.tuning.line_length.max((hook - from).length());
        let line = NewJoint3::rope(PLAYER, from, Some(PLANE), hook, length);
        self.remove_chain();
        if self.physics.join(LINE, line) {
            self.tied = true;
            self.tied_at = self.frame;
            self.tied_length = length;
            self.lay_chain(from, hook);
            self.done.tied = true;
            events.push(Event::Tied);
        }
    }

    /// The player lets go of their feet: limp for a while.
    fn go_limp(&mut self) {
        self.physics.set_upright(PLAYER, false);
        self.limp = self.tuning.limp_frames.max(1);
        self.limp_at = self.frame;
        self.over = 0;
        self.done.limp = true;
    }

    /// The player on their feet at `pos`, still.
    fn stand(&mut self, pos: Vec3) {
        self.physics.place(PLAYER, pos, Turn3::NONE);
        self.physics.set_velocity(PLAYER, Vec3::ZERO);
        self.physics.set_spin(PLAYER, Vec3::ZERO);
        self.physics.set_upright(PLAYER, true);
        self.limp = 0;
        self.over = 0;
    }

    /// A hard hit by the plane knocks a standing player flat, and the chain
    /// whipping into them trips them.
    fn knocks(&mut self, hits: &[Hit3], events: &mut Vec<Event>) {
        let tuning = &self.tuning;
        let by = |hit: &&Hit3, what: fn(u32) -> bool, speed: f32| {
            hit.a == PLAYER && what(hit.b) && hit.speed >= speed
        };
        let knocked = (hits.iter()).any(|hit| by(&hit, |b| b == PLANE, tuning.knock_speed));
        let tripped = (hits.iter()).any(|hit| by(&hit, is_link, tuning.trip_speed));
        if self.limp > 0 {
            return;
        }
        if knocked {
            self.go_limp();
            self.done.knocked = true;
            events.push(Event::Knocked);
        } else if tripped {
            self.go_limp();
            self.done.tripped = true;
            events.push(Event::Tripped);
        }
    }

    /// Whether the rope pulls more than the player holds, lasting, or yanks
    /// them, a change of their speed in one step that a joint's pull mostly
    /// does not read: they then lie limp, and after a while stand where they
    /// lie.
    fn hold_or_fall(&mut self, events: &mut Vec<Event>) {
        if self.limp > 0 {
            self.limp -= 1;
            if self.limp == 0 {
                let lies = self.player().pos;
                self.stand(vec3(lies.x, lies.y, lies.z.max(PLAYER_HEIGHT / 2.0)));
                events.push(Event::Stood);
            }
            return;
        }
        self.over = if self.pull() > self.tuning.limp_pull {
            self.over + 1
        } else {
            0
        };
        let yank = (self.player().vel - self.player_vel).length();
        let on_a_line = self.tied || matches!(self.plunger, Plunger::Stuck { .. });
        let yanked = on_a_line && yank > self.tuning.yank_speed;
        if self.over >= self.tuning.limp_hold || yanked {
            self.go_limp();
            events.push(Event::Limp);
        }
    }

    /// The player in the sea comes back to the start, the rope let go.
    fn out_of_the_sea(&mut self, events: &mut Vec<Event>) {
        if self.player().pos.z >= FALL_Z {
            return;
        }
        if self.tied {
            self.let_go();
        }
        if self.plunger != Plunger::Held {
            self.drop_plunger();
        }
        self.stand(START);
        events.push(Event::Fell);
    }

    /// The plane, landing at its speed, as a body the physics moves: its mass
    /// the tuning's count of players.
    fn touch_down(&mut self) {
        self.physics.remove(PLANE);
        let player = self.physics.mass(PLAYER).unwrap_or(1.0);
        let volume = PLANE_SIZE.x * PLANE_SIZE.y * PLANE_SIZE.z;
        let density = (self.tuning.plane_mass * player / volume).max(f32::MIN_POSITIVE);
        let vel = vec3(self.tuning.landing_speed, 0.0, 0.0);
        let plane = NewBody3::dynamic(Shape3::Box { size: PLANE_SIZE }, TOUCHDOWN)
            .density(density)
            .friction(self.tuning.plane_friction)
            .velocity(vel)
            .damping(0.0, 0.5);
        self.physics.add(PLANE, plane);
        self.plane_vel = vel;
        self.damage = 0.0;
        self.still = 0;
    }

    /// One step of a catch: the plane's damage from a jolt and from the rope's
    /// strain, then whether it is lost, still, or out of time.
    fn catch(&mut self, events: &mut Vec<Event>) {
        let tuning = &self.tuning;
        let Some(plane) = self.physics.body(PLANE) else {
            return;
        };
        let (pos, vel) = (plane.pos, plane.vel);
        let jolt = (vel - self.plane_vel).length();
        if jolt > tuning.jolt_free {
            self.damage += (jolt - tuning.jolt_free) * tuning.jolt_cost;
        }
        let on_plane = matches!(self.plunger, Plunger::Stuck { to: PLANE, .. });
        let pulls = (self.physics.joint(LINE).map(|line| line.pull))
            .into_iter()
            .chain(on_plane.then(|| self.physics.joint(PLUNGER_LINE)).flatten().map(|line| line.pull))
            .reduce(|a, b| a + b);
        if let (Some(pull), Some(mass)) = (pulls, self.physics.mass(PLANE)) {
            let strain = pull / (mass * tuning.gravity).max(f32::MIN_POSITIVE);
            if strain > tuning.airframe {
                self.damage += (strain - tuning.airframe) * tuning.strain_cost * DT;
            }
        }
        self.damage = self.damage.min(1.0);
        self.plane_vel = vel;

        if pos.z < FALL_Z {
            self.physics.remove(PLANE);
            self.remove_chain();
            if on_plane {
                self.drop_plunger();
            }
            self.tied = false;
            self.lost += 1;
            self.done.lost = true;
            self.outcome = Some(Outcome {
                caught: false,
                damage: self.damage,
                paid: 0,
            });
            self.enter(Phase::Results);
            events.push(Event::Lost);
            return;
        }
        let on_deck = pos.z > 0.0 && (0.0..=DECK_LENGTH).contains(&pos.x);
        self.still = if vel.length() < tuning.stop_speed && on_deck {
            self.still + 1
        } else {
            0
        };
        if self.still >= tuning.stop_frames || (on_deck && self.phase_frames >= tuning.catch_frames)
        {
            let share = 1.0 - self.damage;
            let paid = (tuning.plane_value as f32 * share).round() as u32;
            self.money += paid;
            self.done.caught = true;
            self.outcome = Some(Outcome {
                caught: true,
                damage: self.damage,
                paid,
            });
            self.enter(Phase::Results);
            events.push(Event::Caught {
                damage: self.damage,
                paid,
            });
        }
    }

    /// The results shown: the next round, with the plane and the rope gone,
    /// and after the last plane lost a new run.
    fn next_round(&mut self, events: &mut Vec<Event>) {
        self.physics.remove(PLANE);
        self.remove_chain();
        if self.plunger != Plunger::Held {
            self.drop_plunger();
        }
        self.tied = false;
        self.outcome = None;
        if self.lost >= LIVES {
            events.push(Event::RunOver { money: self.money });
            self.round = 1;
            self.money = 0;
            self.lost = 0;
        } else {
            self.round += 1;
        }
        self.enter(Phase::Prep);
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.phase_frames = 0;
    }

    /// The round, after the physics has stepped.
    fn run_round(&mut self, events: &mut Vec<Event>) {
        self.phase_frames += 1;
        match self.phase {
            Phase::Prep => {
                if self.phase_frames >= self.tuning.prep_frames {
                    let at = glide(&self.tuning, 0);
                    self.physics.add(
                        PLANE,
                        NewBody3::moving(Shape3::Box { size: PLANE_SIZE }, at),
                    );
                    self.enter(Phase::Approach);
                    events.push(Event::Incoming { round: self.round });
                }
            }
            Phase::Approach => {
                if self.phase_frames >= self.tuning.approach_frames() {
                    self.touch_down();
                    self.enter(Phase::Catch);
                    events.push(Event::Touchdown);
                } else {
                    let at = glide(&self.tuning, self.phase_frames);
                    self.physics.move_to(PLANE, at, Turn3::NONE);
                }
            }
            Phase::Catch => self.catch(events),
            Phase::Results => {
                if self.phase_frames >= self.tuning.results_frames {
                    self.next_round(events);
                }
            }
        }
    }

    /// The rope's two ends as they are now, the player's first.
    pub fn line_ends(&self) -> Option<(Vec3, Vec3)> {
        self.physics.joint(LINE).map(|line| (line.from, line.to))
    }

    /// The capsule's place, turn and velocity, for the ragdoll.
    pub fn pose(&self) -> Pose {
        let player = self.player();
        Pose {
            pos: player.pos,
            turn: player.turn,
            vel: player.vel,
        }
    }

    /// The player's turn as drawn: the heading standing, the body's own lying.
    pub fn player_turn(&self) -> Turn3 {
        if self.limp > 0 {
            self.player().turn
        } else {
            Turn3::about_z(self.heading)
        }
    }

    /// The line in the middle of the screen: what the pilot says, or what the
    /// plane paid.
    pub fn banner(&self) -> Option<String> {
        match (self.phase, self.outcome) {
            (Phase::Prep, _) => Some(format!("ROUND {}. STAND BY.", self.round)),
            (Phase::Approach, _) => Some("INCOMING: BIPLANE. ROUTINE.".to_string()),
            (Phase::Results, Some(outcome)) if outcome.caught => Some(format!(
                "CAUGHT. DAMAGE {}%. PAID ${}",
                (outcome.damage * 100.0).round() as u32,
                outcome.paid
            )),
            (Phase::Results, Some(_)) if self.lost >= LIVES => {
                Some(format!("LOST. RUN OVER WITH ${}", self.money))
            }
            (Phase::Results, Some(_)) => Some("LOST. IT WENT IN THE SEA.".to_string()),
            _ => None,
        }
    }

    /// The reticle in the middle of the picture, where the plunger goes: a
    /// cross, light with corners round it when it locks on something in
    /// range, and the name of what. None while limp.
    fn draw_reticle(&self, d: &mut DrawList) {
        if self.limp > 0 {
            return;
        }
        let middle = vec2(CANVAS_SIZE.0 as f32 / 2.0, CANVAS_SIZE.1 as f32 / 2.0);
        let aim = self.aim();
        let ink = if aim.is_some() { HUD_INK } else { RETICLE_OFF };
        let arms = [
            Rect::new(middle.x - 7.0, middle.y - 1.0, 5.0, 2.0),
            Rect::new(middle.x + 2.0, middle.y - 1.0, 5.0, 2.0),
            Rect::new(middle.x - 1.0, middle.y - 7.0, 2.0, 5.0),
            Rect::new(middle.x - 1.0, middle.y + 2.0, 2.0, 5.0),
        ];
        for arm in arms {
            let shade = Rect::new(arm.x - 1.0, arm.y - 1.0, arm.w + 2.0, arm.h + 2.0);
            d.rect(shade, HUD_SHADE).tag("reticle", 0);
        }
        for arm in arms {
            d.rect(arm, ink).tag("reticle", 0);
        }
        let Some(hit) = aim else {
            return;
        };
        for (x, y) in [(-1.0, -1.0), (1.0, -1.0), (-1.0, 1.0), (1.0, 1.0)] {
            let corner = middle + vec2(x * 11.0, y * 11.0);
            let across = Rect::new(corner.x.min(corner.x - x * 4.0), corner.y - 1.0, 5.0, 2.0);
            let down = Rect::new(corner.x - 1.0, corner.y.min(corner.y - y * 4.0), 2.0, 5.0);
            d.rect(across, ink).tag("reticle", 1);
            d.rect(down, ink).tag("reticle", 1);
        }
        let name = World::name_of(hit.body);
        let width = name.len() as f32 * 8.0;
        d.text(vec2(middle.x - width / 2.0, middle.y + 16.0), name, ink)
            .tag("reticle", 2);
    }

    /// What the buttons do now, for the hint bar.
    pub fn hints(&self) -> Vec<Hint> {
        let mut hints = Vec::new();
        if self.tied {
            hints.push(Hint::key(buttons::A, "let go"));
        } else if self.can_tie() {
            hints.push(Hint::key(buttons::A, "tie the rope"));
        } else if self.hook_near() {
            hints.push(Hint::note("get by the hook to tie"));
        }
        if self.limp == 0 {
            match self.plunger {
                Plunger::Held => hints.push(Hint::key("click", "shoot")),
                Plunger::Flying { .. } => {}
                Plunger::Stuck { .. } => {
                    hints.push(Hint::key("hold click", "reel"));
                    hints.push(Hint::key(buttons::B, "drop"));
                }
            }
        }
        if hints.len() <= 1 && !self.hook_near() {
            hints.insert(0, Hint::note("arrows walk, mouse looks"));
        }
        BAR.fit(hints)
    }
}

impl Game for World {
    const NAME: &'static str = "landho";
    const TITLE: &'static str = "Land Ho!";

    const CANVAS_SIZE: (u32, u32) = CANVAS_SIZE;

    /// Mouse look (the engine's A166, decision 3): the window holds the mouse,
    /// and each step's input has how far it moved.
    const LOOK: bool = true;

    /// Every file in `assets/`, by its path from that folder, embedded with
    /// `include_bytes!`. A test fails on a file there that this list leaves
    /// out.
    const ASSETS: &'static [AssetFile<'static>] = &[AssetFile {
        name: "palette.txt",
        bytes: include_bytes!("../assets/palette.txt"),
    }];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    /// The deck has no chance in it yet, so the seed changes nothing.
    fn new(seed: u64, tuning: Tuning) -> Self {
        let mut physics = World::build(&tuning);
        physics.step();
        World {
            rng: Rng::new(seed),
            tuning,
            physics,
            frame: 0,
            heading: START_HEADING,
            tilt: 0.1,
            held_a: false,
            held_click: false,
            held_b: false,
            plunger: Plunger::Held,
            tied: false,
            tied_at: 0,
            tied_length: 0.0,
            chain: false,
            over: 0,
            limp: 0,
            limp_at: 0,
            player_vel: Vec3::ZERO,
            phase: Phase::Prep,
            phase_frames: 0,
            plane_vel: Vec3::ZERO,
            damage: 0.0,
            still: 0,
            round: 1,
            money: 0,
            lost: 0,
            outcome: None,
            done: Done::default(),
            ragdoll: Decor::new(),
        }
    }

    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        self.frame += 1;
        self.look(input);
        if input.a && !self.held_a {
            self.tie_or_cut(events);
        }
        self.held_a = input.a;
        self.gun(input, events);
        self.plunger_flies(events);
        self.walk(input);

        let hits = self.physics.step();

        self.plunger_lands(&hits, events);
        self.knocks(&hits, events);
        self.hold_or_fall(events);
        self.run_round(events);
        self.out_of_the_sea(events);
        self.player_vel = self.player().vel;

        // The decoration, last: a limp player's ragdoll follows the capsule,
        // laid afresh at each limp.
        let (gravity, limp, limp_at) = (self.tuning.gravity, self.limp, self.limp_at);
        let pose = self.pose();
        self.ragdoll.step(
            self.frame,
            || Ragdoll::laid(gravity, limp_at, pose),
            |ragdoll| match limp {
                0 => {}
                _ if ragdoll.laid_for == limp_at => ragdoll.follow(pose),
                _ => *ragdoll = Ragdoll::laid(gravity, limp_at, pose),
            },
        );
    }

    fn draw(&self, d: &mut DrawList) {
        // The scene is drawn by its light (the engine's A175): each face
        // between two colors of its ramp, warm where the sun is on it and
        // cool in the shade, a sky that pales to the horizon and a haze that
        // takes the far sea into it. Everything casts a shadow but the sea.
        let tuning = &self.tuning;
        let haze = Color::rgba(HORIZON.r, HORIZON.g, HORIZON.b, tuning.haze_most);
        d.scene(self.camera())
            .light(LIGHT)
            .shadows(tuning.shadow_reach)
            .soft()
            .tint(WARM, COOL)
            .haze(haze, tuning.haze_from, tuning.haze_full)
            .sky(SKY_TOP, HORIZON);
        d.block(
            vec3(DECK_LENGTH / 2.0, 0.0, SEA_LEVEL - 50.0),
            vec3(6000.0, 6000.0, 100.0),
            SEA,
        )
        .no_shadow()
        .tag("sea", 0);
        let (center, size) = HULL_BOX;
        d.block(center, size, HULL).tag("hull", 0);
        let (center, size) = DECK_BOX;
        d.block(center, size, STEEL).tag("deck", DECK);
        let (center, size) = ISLAND_BOX;
        d.block(center, size, STEEL).tag("island", ISLAND);
        // The paint: dashes down the middle and a line along each side.
        for dash in 0..14u32 {
            let x = 60.0 + dash as f32 * 80.0;
            d.block(vec3(x, 0.0, 0.15), vec3(40.0, 3.0, 0.3), PAINT)
                .tag("paint", dash);
        }
        for (side, y) in [(14u32, -150.0), (15, 150.0)] {
            d.block(
                vec3(DECK_LENGTH / 2.0, y, 0.15),
                vec3(DECK_LENGTH, 2.0, 0.3),
                PAINT,
            )
            .tag("paint", side);
        }

        // The plane: its box, with a fin, a propeller and the hook.
        if let Some(plane) = self.plane() {
            let (pos, turn) = (plane.pos, plane.turn);
            d.block(pos, PLANE_SIZE, PLANE_RED)
                .orient(turn)
                .tag("plane", PLANE);
            let parts = [
                (vec3(-40.0, 0.0, 18.0), vec3(14.0, 3.0, 12.0), PLANE_RED),
                (vec3(49.5, 0.0, 0.0), vec3(3.0, 4.0, 30.0), DARK),
                (HOOK, vec3(4.0, 4.0, 4.0), DARK),
            ];
            for (at, size, color) in parts {
                d.block(pos + turn.apply(at), size, color)
                    .orient(turn)
                    .tag("plane", PLANE);
            }
        }

        // The player: a figure in a vest and a yellow helmet, turned the way
        // they face; lying limp, the ragdoll laid for this limp, or the figure
        // as the capsule lies until there is one.
        let flopped = Cell::new(false);
        if self.limp > 0 {
            self.ragdoll.show(d, |ragdoll, d: &mut DrawList| {
                if ragdoll.laid_for != self.limp_at {
                    return;
                }
                for (index, (part, pos, turn)) in ragdoll.parts().enumerate() {
                    d.block(pos, part.size, part.color)
                        .orient(turn)
                        .tag(part.tag, part_id(part.tag, index));
                }
                flopped.set(true);
            });
        }
        if !flopped.get() {
            let (pos, turn) = (self.player().pos, self.player_turn());
            for (index, part) in ragdoll::PARTS.into_iter().enumerate() {
                d.block(pos + turn.apply(part.at), part.size, part.color)
                    .orient(turn)
                    .tag(part.tag, part_id(part.tag, index));
            }
        }

        // The plunger, a dark cup, and its line while it is stuck.
        if let Some(plunger) = self.physics.body(PLUNGER) {
            let side = PLUNGER_RADIUS * 2.0;
            d.block(plunger.pos, vec3(side, side, side), DARK)
                .orient(plunger.turn)
                .tag("plunger", PLUNGER);
        }
        if let Some(line) = self.physics.joint(PLUNGER_LINE) {
            let gap = line.to - line.from;
            let middle = line.from + gap * 0.5;
            d.block(middle, vec3(gap.length().max(0.5), 0.8, 0.8), ROPE)
                .orient(along(gap))
                .tag("plunger_line", PLUNGER_LINE);
        }

        // The chain, each link as its body lies.
        let size = vec3(self.link_length(), LINK_SIDE, LINK_SIDE);
        for link in (self.physics.bodies()).filter(|body| is_link(body.id)) {
            d.block(link.pos, size, ROPE)
                .orient(link.turn)
                .tag("rope", link.id);
        }
        d.end_scene();

        // The HUD: the run on the left, the rope's pull on the right, the
        // banner in the middle, and the hint bar along the bottom.
        let run = format!(
            "ROUND {}  ${}  LOST {}/{LIVES}",
            self.round, self.money, self.lost
        );
        d.text_scaled(HUD_POS, run, TEXT_SCALE, HUD_INK)
            .tag("hud", 0);
        let state = match (self.limp > 0, self.tied) {
            (true, _) => Some(format!(
                "LIMP  PULL {}%",
                (self.pull() * 100.0).round() as i32
            )),
            (false, true) => Some(format!("PULL {}%", (self.pull() * 100.0).round() as i32)),
            (false, false) => None,
        };
        if let Some(state) = state {
            d.text_scaled(vec2(12.0, 34.0), state, TEXT_SCALE, HUD_INK)
                .tag("hud", 0);
        }
        // What the plunger holds, low on the left, clear of the banner.
        if let Plunger::Stuck { to, length } = self.plunger {
            let meters = (length / UNITS_PER_METER).round() as u32;
            let line = format!("PLUNGER ON {}  {meters}M", World::name_of(to));
            d.text_scaled(vec2(12.0, 312.0), line, TEXT_SCALE, HUD_INK)
                .tag("hud", 1);
        }
        if let Some(banner) = self.banner() {
            let cell = 8.0 * TEXT_SCALE as f32;
            let width = buttons::shown_len(&banner) as f32 * cell;
            let at = vec2((CANVAS_SIZE.0 as f32 - width) / 2.0, 80.0);
            d.rect(
                Rect::new(at.x - 8.0, at.y - 6.0, width + 16.0, 28.0),
                HUD_SHADE,
            )
            .tag("hud", 0);
            d.text_scaled(at, banner, TEXT_SCALE, HUD_INK).tag("hud", 0);
        }
        self.draw_reticle(d);
        BAR.draw(&self.hints(), d);
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.physics.set_gravity(vec3(0.0, 0.0, -tuning.gravity));
        self.tuning = tuning;
    }

    /// No body's place or turn is not finite, the rope is there when it is
    /// tied and only then, the player is held upright when not limp and only
    /// then, the plane is there in the phases that have one, and the view's
    /// angles and the damage are in their ranges.
    fn check_invariants(&self) -> Result<(), String> {
        for body in self.physics.bodies() {
            if !(body.pos.is_finite() && body.turn.is_finite()) {
                return Err(format!(
                    "body {} is at {:?} turned {:?}",
                    body.id, body.pos, body.turn
                ));
            }
        }
        let line = self.physics.joint(LINE);
        let tied_to = line.map(|line| (line.a, line.b));
        if tied_to != self.tied.then_some((PLAYER, Some(PLANE))) {
            return Err(format!(
                "the rope is tied is {} and the joint is {line:?}",
                self.tied
            ));
        }
        let links = LINK_IDS.filter(|id| self.physics.body(*id).is_some()).count();
        if links != if self.chain { LINKS as usize } else { 0 } || (self.tied && !self.chain) {
            return Err(format!(
                "{links} links with the chain there {} and tied {}",
                self.chain, self.tied
            ));
        }
        let joints = (
            self.physics.body(PLUNGER).is_some(),
            self.physics.joint(PLUNGER_STICK).is_some(),
            self.physics.joint(PLUNGER_LINE).is_some(),
        );
        let wanted = match self.plunger {
            Plunger::Held => (false, false, false),
            Plunger::Flying { .. } => (true, false, false),
            Plunger::Stuck { .. } => (true, true, true),
        };
        if joints != wanted {
            return Err(format!(
                "the plunger is {:?} with its body, weld and line there {joints:?}",
                self.plunger
            ));
        }
        if self.player().upright != (self.limp == 0) {
            return Err(format!(
                "the player is limp for {} frames and upright is {}",
                self.limp,
                self.player().upright
            ));
        }
        let wants_plane = match self.phase {
            Phase::Prep => false,
            Phase::Approach | Phase::Catch => true,
            Phase::Results => self.outcome.is_some_and(|outcome| outcome.caught),
        };
        if self.plane().is_some() != wants_plane {
            return Err(format!(
                "in {:?} the plane is there is {}",
                self.phase,
                self.plane().is_some()
            ));
        }
        if !(-PI..=PI).contains(&self.heading) {
            return Err(format!(
                "the heading is {}, outside -pi to pi",
                self.heading
            ));
        }
        if !(-self.tuning.tilt_up..=self.tuning.tilt_down).contains(&self.tilt) {
            return Err(format!("the view's tilt is {}", self.tilt));
        }
        if !(0.0..=1.0).contains(&self.damage) {
            return Err(format!("the plane's damage is {}", self.damage));
        }
        if self.lost > LIVES {
            return Err(format!("{} planes lost, more than {LIVES}", self.lost));
        }
        Ok(())
    }

    /// The rope tied, the player limp and knocked flat, a plane caught and one
    /// lost.
    fn goals(&self, goals: &mut Goals) {
        goals.reach("tied", self.done.tied);
        goals.reach("limp", self.done.limp);
        goals.reach("knocked", self.done.knocked);
        goals.reach("tripped", self.done.tripped);
        goals.reach("shot", self.done.shot);
        goals.reach("stuck", self.done.stuck);
        goals.reach("caught", self.done.caught);
        goals.reach("lost", self.done.lost);
    }

    /// The player's cell, the phase, whether the rope is tied, and whether the
    /// player is limp.
    fn place(&self, place: &mut Place) {
        let pos = self.player().pos;
        place.key("x", (pos.x / 32.0) as i32);
        place.key("y", (pos.y / 32.0) as i32);
        place.key("phase", self.phase as i32);
        place.key("tied", self.tied);
        place.key("limp", self.limp > 0);
        place.at(pos.x as i32, (pos.y + DECK_WIDTH / 2.0) as i32);
    }

    /// A walk: a turn of the view, then one or two arrows held for a while,
    /// sometimes with `a`.
    fn next_move(&self, rng: &mut Rng) -> Option<Move> {
        let arrows = [
            "up",
            "down",
            "left",
            "right",
            "up+left",
            "up+right",
            "down+left",
            "down+right",
        ];
        let held = arrows[rng.index(arrows.len())];
        let frames = rng.range_i32(10, 90);
        let turn = rng.range_i32(-60, 61);
        let tie = if rng.range_i32(0, 3) == 0 { "a " } else { "" };
        let tilt = rng.range_i32(-40, 120);
        let gun = match rng.range_i32(0, 6) {
            0 => "mouse_left ".to_string(),
            1 => format!("mouse_left:{} ", rng.range_i32(30, 90)),
            2 => "b ".to_string(),
            _ => String::new(),
        };
        let script = format!("~{turn},{tilt}:5 {tie}{gun}{held}:{frames}");
        let script = Script::parse_inline(&script)
            .unwrap_or_else(|error| panic!("a walk is a script: {error:?}"));
        Some(Move::new(script).rest(30))
    }

    /// The player nearly still.
    fn at_rest(&self) -> bool {
        self.player().vel.length() < 2.0
    }
}
