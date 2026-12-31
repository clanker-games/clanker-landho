//! Land Ho!: a crew of one to six on a carrier's deck stops a landing plane
//! with ropes, a plunger gun and their own bodies (docs/design.md).
//!
//! A round: a short prep, then the plane comes in over the stern and touches
//! down rolling up the deck toward the bow. A player walks up to it and ties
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
//! looks: `fire`, a click or a pad's right trigger, shoots a plunger that
//! sticks to what it hits and pays out a line back to the player, holding it
//! reels it in, and `b` drops it. With a plunger stuck, `tie`, a right click
//! or the left trigger, shoots the line's other end where the reticle looks,
//! and the line leaves the player and ties the two things together: the deck
//! to the plane, or a teammate to it (the gun's four uses in docs/design.md).
//!
//! The crew is a seat each of up to [`SEATS`], in a rollback match through
//! the engine's hub (decision 7). Everything of a player is in their
//! [`Member`], by seat; their bodies and joints have ids of their seat's own
//! ([`player_id`] and the rest). A seat no one plays has no body. A player
//! comes on the deck in a round's prep, so one who joins a match during a
//! catch watches until the next round (decision 8), and the plane's mass is
//! the crew's count of players.
//!
//! A player is drawn as a figure of six boxes, and while they lie limp as a
//! ragdoll that flops over the capsule, a decoration, [`ragdoll::Ragdoll`]
//! (decision 2).
//!
//! The scene is drawn by its light (the engine's A170 and A175): a sun off the
//! starboard bow, [`LIGHT`], each face lit softly along its ramp, warm in the
//! light and cool in the shade, shadows of everything but the sea, a sky that
//! pales to the horizon and a haze that takes the far sea into it.
//!
//! The plane, the plunger and the island are drawn from solids, low-poly
//! meshes of `assets/*.mesh` that [`models`] places; [`hangar`] stands every
//! solid of the game on the deck to look at, in place of a run.
//!
//! Its tuning is `tuning.toml`, its palette `assets/palette.txt`, and its
//! tests are in `tests/`. `cargo sim` runs it headless; `cargo play` opens its
//! window.

pub mod button;
pub mod canopy;
pub mod chute;
pub mod detonator;
pub mod fan;
pub mod grenade;
pub mod hangar;
pub mod net;
pub mod material;
pub mod menu;
pub mod models;
pub mod pilot;
pub mod pole;
pub mod ragdoll;
pub mod ramp;
pub mod rescue;
pub mod ship;
pub mod shop;
pub mod sound;
pub mod supply;
pub mod upgrade;

use std::cell::Cell;
use std::f32::consts::{PI, TAU};
use std::ops::Range;

use engine::Grade;
use engine::prelude::*;
use physics::prelude::*;
use serde::{Deserialize, Serialize};

use crate::models::PlaneModel;

pub use button::{BUTTON_AT, BUTTON_SIZE};
pub use ragdoll::{Gait, Pose, Ragdoll};
pub use chute::Chute;
pub use grenade::Blast;
pub use material::{Material, Strand};
pub use pilot::{Radio, Remark, call};
pub use rescue::{Heli, Lift};
pub use ship::Ship;
pub use shop::{COMPUTER_AT, Item};
pub use supply::{Good, Haul, PAD_AT, Supply};
pub use upgrade::{Fittings, Upgrade};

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
/// What the picture is moved by once the scene is drawn, and before the HUD: a
/// little more contrast and color, warm where it is light and blue in the shade.
/// It is the look only, and a player may turn it off.
pub const GRADE: Grade = Grade {
    contrast: 1.1,
    saturation: 1.12,
    light: Color::rgba(255, 236, 200, 40),
    dark: Color::rgba(30, 40, 110, 60),
};
pub const RETICLE_OFF: Color = Color::hex(0xae_b5_bf);

/// The seats of a match: the most players a crew has (decision 7).
pub const SEATS: usize = 6;

/// The ids of the bodies that are no one's.
pub const DECK: u32 = 0;
pub const ISLAND: u32 = 1;
pub const BUTTON: u32 = 2;
pub const PLANE: u32 = 3;
/// The plane's wings, a body of their own welded to its box, since a body is
/// one shape: a hull from tip to tip that knocks the crew over as the box
/// does. The weld's joint id.
pub const WINGS: u32 = 4;
pub const WING_WELD: u32 = 3;
/// The shop's computer by the button, a fixed body ([`shop`]); the hook of
/// the supply helicopter that brings what the crew bought, a ball the game
/// flies, the crate slung under it, and the sling's joint ([`supply`]).
pub const COMPUTER: u32 = 5;
pub const SUPPLY: u32 = 6;
pub const CRATE: u32 = 7;
pub const SLING: u32 = 5;
/// What the crew has bought and has on the deck, anchors and grenades, each a
/// body: the most there may be, with what is on order and in the crew's
/// pockets, and their ids.
pub const GOODS: u32 = 48;
pub const GOOD_IDS: Range<u32> = 200..200 + GOODS;

/// The rings set in the deck along each side and across the stern, which
/// lines are tied to: a plunger that meets one clips on and never pops off,
/// as one in an anchor does. Each is a fixed body, from where it stands on
/// the deck. None beside the island, and none in the plane's path. A line
/// from a ring on a side to the plane's hook swings the plane toward that
/// side; one from the stern pulls it back down the deck.
pub const RING_SPOTS: [Vec3; 21] = [
    vec3(RING_STERN, -110.0, 0.0),
    vec3(RING_STERN, -50.0, 0.0),
    vec3(RING_STERN, 50.0, 0.0),
    vec3(RING_STERN, 110.0, 0.0),
    vec3(100.0, -RING_Y, 0.0),
    vec3(225.0, -RING_Y, 0.0),
    vec3(350.0, -RING_Y, 0.0),
    vec3(475.0, -RING_Y, 0.0),
    vec3(600.0, -RING_Y, 0.0),
    vec3(725.0, -RING_Y, 0.0),
    vec3(850.0, -RING_Y, 0.0),
    vec3(975.0, -RING_Y, 0.0),
    vec3(1100.0, -RING_Y, 0.0),
    vec3(100.0, RING_Y, 0.0),
    vec3(225.0, RING_Y, 0.0),
    vec3(350.0, RING_Y, 0.0),
    vec3(475.0, RING_Y, 0.0),
    vec3(600.0, RING_Y, 0.0),
    vec3(850.0, RING_Y, 0.0),
    vec3(975.0, RING_Y, 0.0),
    vec3(1100.0, RING_Y, 0.0),
];
/// How far each side's row of rings is from the middle line, just inside the
/// deck's edge at 160 and outside the painted line at 150.
pub const RING_Y: f32 = 155.0;
/// How far the row across the stern is from the stern's edge at 0.
pub const RING_STERN: f32 = 6.0;
/// A ring's body, a box round its plate and its eye.
pub const RING_SIZE: Vec3 = vec3(10.0, 6.0, 8.3);
pub const RING_IDS: Range<u32> = 20..20 + RING_SPOTS.len() as u32;

/// Whether a body is a ring in the deck.
pub fn is_ring(id: u32) -> bool {
    (ship::FIRST_RING..ship::FIRST_RING + ship::MOST_RINGS).contains(&id)
}


/// Whether a body is the plane's: its box or its wings.
pub fn is_plane(id: u32) -> bool {
    id == PLANE || id == WINGS
}

/// The body a plunger or a line holds when it meets `id`: the plane's box for
/// its wings, since what pulls on the plane is read on the box.
fn holder(id: u32) -> u32 {
    if id == WINGS { PLANE } else { id }
}

/// The chain over a player's rope: its links, boxes along their length, and
/// the ball joints that hold them, the first to the player and the last to
/// the plane's hook.
pub const LINKS: u32 = 12;
pub const LINK_SIDE: f32 = 2.0;

/// Each seat's bodies and joints have ids in a block of their own, from
/// `CREW_IDS` and [`SEAT_IDS`] apart: the player, the plunger, the line's
/// other end in flight and the hook of the helicopter that fetches them from
/// the sea, then the links, by these places in the block; and its joints, the
/// rope, the plunger's line, its weld and the helicopter's winch line, then
/// the chain's, by the same places among joints.
const CREW_IDS: u32 = 1000;
pub const SEAT_IDS: u32 = 100;
const FIRST_LINK: u32 = 10;

const fn seat_ids(seat: usize) -> u32 {
    CREW_IDS + SEAT_IDS * seat as u32
}

/// Seat `seat`'s player, a capsule.
pub const fn player_id(seat: usize) -> u32 {
    seat_ids(seat)
}

/// Seat `seat`'s plunger, a ball.
pub const fn plunger_id(seat: usize) -> u32 {
    seat_ids(seat) + 1
}

/// The other end of seat `seat`'s plunger line, in flight to tie across.
pub const fn tail_id(seat: usize) -> u32 {
    seat_ids(seat) + 2
}

/// The hook of the helicopter that fetches seat `seat` from the sea, a small
/// ball the game flies.
pub const fn heli_id(seat: usize) -> u32 {
    seat_ids(seat) + 3
}

/// Its winch line, from the hook to the player.
pub const fn winch_id(seat: usize) -> u32 {
    seat_ids(seat) + 3
}

/// The links of seat `seat`'s chain.
pub const fn link_ids(seat: usize) -> Range<u32> {
    seat_ids(seat) + FIRST_LINK..seat_ids(seat) + FIRST_LINK + LINKS
}

/// The joint of seat `seat`'s rope, from the player to the plane's hook,
/// which carries the pull.
pub const fn line_id(seat: usize) -> u32 {
    seat_ids(seat)
}

/// Seat `seat`'s plunger line to the player, and the weld that sticks it.
pub const fn plunger_line_id(seat: usize) -> u32 {
    seat_ids(seat) + 1
}

pub const fn plunger_stick_id(seat: usize) -> u32 {
    seat_ids(seat) + 2
}

/// The ball joints of seat `seat`'s chain, one more than its links.
pub const fn link_joint_ids(seat: usize) -> Range<u32> {
    seat_ids(seat) + FIRST_LINK..seat_ids(seat) + FIRST_LINK + LINKS + 1
}

/// The seat a body of the crew is of, and its place in the seat's block.
pub fn seat_of(id: u32) -> Option<(usize, u32)> {
    let crew = id.checked_sub(CREW_IDS)?;
    let seat = (crew / SEAT_IDS) as usize;
    (seat < SEATS).then_some((seat, crew % SEAT_IDS))
}

/// Whether a body is a player.
pub fn is_player(id: u32) -> bool {
    seat_of(id).is_some_and(|(_, place)| place == 0)
}

/// Whether a body is a plunger or the other end of a plunger's line.
pub fn is_plunger(id: u32) -> bool {
    seat_of(id).is_some_and(|(_, place)| place == 1 || place == 2)
}

/// Whether a body is a rescue helicopter's hook.
pub fn is_heli(id: u32) -> bool {
    seat_of(id).is_some_and(|(_, place)| place == 3)
}

/// Whether a body is a link of a chain.
pub fn is_link(id: u32) -> bool {
    seat_of(id).is_some_and(|(_, place)| (FIRST_LINK..FIRST_LINK + LINKS).contains(&place))
}

/// The first seat's ids, which a game of one player has alone.
pub const PLAYER: u32 = player_id(0);
pub const PLUNGER: u32 = plunger_id(0);
pub const TAIL: u32 = tail_id(0);
pub const LINE: u32 = line_id(0);
pub const PLUNGER_LINE: u32 = plunger_line_id(0);
pub const PLUNGER_STICK: u32 = plunger_stick_id(0);
pub const LINK_IDS: Range<u32> = link_ids(0);
pub const LINK_JOINT_IDS: Range<u32> = link_joint_ids(0);

/// The plunger, a ball.
pub const PLUNGER_RADIUS: f32 = 1.5;
/// The lines the crew has tied across, from one thing to another, the most
/// there may be at once, and their joints' ids: a tie past the most cuts the
/// oldest.
pub const TIES: u32 = 8;
pub const TIE_IDS: Range<u32> = 40..40 + TIES;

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

/// A player, a capsule on its end, where each seat starts, and the way they
/// face then: toward the stern, where the plane comes from. The first seat
/// stands where a crew of one stands; the others beside the plane's path, on
/// both sides of it, a little up and down the deck. Every spot is clear of
/// the widest plane's wings, the fighter's, 56 from the middle line, so no
/// one who waits at their start is knocked flat by one rolling past.
pub const PLAYER_RADIUS: f32 = 5.0;
pub const PLAYER_HEIGHT: f32 = 20.0;
pub const START: Vec3 = vec3(520.0, 68.0, PLAYER_HEIGHT / 2.0);
pub const SPOTS: [Vec3; SEATS] = [
    START,
    vec3(520.0, -68.0, PLAYER_HEIGHT / 2.0),
    vec3(600.0, 76.0, PLAYER_HEIGHT / 2.0),
    vec3(600.0, -76.0, PLAYER_HEIGHT / 2.0),
    vec3(440.0, 76.0, PLAYER_HEIGHT / 2.0),
    vec3(440.0, -76.0, PLAYER_HEIGHT / 2.0),
];
pub const START_HEADING: f32 = PI;
pub const START_TILT: f32 = 0.1;
/// The head, which the camera turns about, above the capsule's middle.
pub const EYE: f32 = 8.0;

/// The share of a mounted line's pull across the way the plane points that
/// its wheels do not take.
const WHEELS_GIVE: f32 = 0.15;

/// The wings scraping the deck when the plane tips.
pub const WING_FRICTION: f32 = 0.5;

/// The body of a plane's wings, from the middle of its box.
fn wings_shape(model: &PlaneModel) -> Shape3 {
    Shape3::Hull {
        points: model.wing_points(),
    }
}

/// Where along the deck a plane's middle is as it touches down; its height is
/// half its box's, so its wheels are on the deck.
pub const TOUCHDOWN_X: f32 = 60.0;

/// Where `model`'s middle is as it touches down.
pub fn touchdown(model: &PlaneModel) -> Vec3 {
    vec3(TOUCHDOWN_X, 0.0, model.size.z / 2.0)
}

/// The starts `start` of `tuning.toml` may name: the deck, where a run waits
/// for a player to press the button by the island ([`button`]); a run from
/// its first round at once, which tests and scripts that time a round from
/// frame 0 use ([`Tuning::at_once`]); and the hangar, every solid stood on the
/// deck to look at ([`hangar`]).
pub const STARTS: [&str; 3] = ["deck", "round", "hangar"];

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
    actions: <World as Game>::ACTIONS,
    max_glyphs: 39,
    ..HintBar::new(Rect::new(0.0, 336.0, 640.0, 24.0))
};

/// The game's own actions (the engine's A180): the gun's two clicks, which a
/// player may bind to other keys and has on a pad's triggers.
pub const FIRE: Act = Act::of(<World as Game>::ACTIONS, "fire");
pub const TIE: Act = Act::of(<World as Game>::ACTIONS, "tie");
/// Throws a pulse grenade from the player's pocket ([`grenade`]).
pub const THROW: Act = Act::of(<World as Game>::ACTIONS, "throw");
/// Throws a parachute from the player's pocket, to stick to what it meets
/// ([`chute`]).
pub const CHUTE: Act = Act::of(<World as Game>::ACTIONS, "chute");
/// Clicks the detonator: the player's next channel goes off ([`detonator`]).
pub const DETONATE: Act = Act::of(<World as Game>::ACTIONS, "detonate");
/// Sets the gun to the next material the crew has ([`material`]).
pub const MATERIAL: Act = Act::of(<World as Game>::ACTIONS, "material");

/// The numbers a person tunes while watching. `tuning.toml` is the only place
/// the values live. The frictions and the plane's mass are read as a body is
/// made: the plane's at each touchdown, the deck's and the player's at a
/// reset.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Tuning {
    pub start: String,
    pub run: Vec<String>,
    pub big_run: Vec<String>,
    /// The planes a run on the patrol boat flies, and how many times what
    /// each pays on the carrier it pays there.
    pub boat_run: Vec<String>,
    pub boat_pay: f32,
    /// The ship a run begins on, `carrier` or `patrol`: the shop changes it
    /// before a run's first round, so in a running world it is the crew's
    /// choice and an edit to the file does not change it.
    pub ship: Ship,
    pub gravity: f32,
    pub walk_speed: f32,
    pub walk_strength: f32,
    pub lean_speed: f32,
    pub stride: f32,
    pub leg_swing: f32,
    pub arm_swing: f32,
    pub walk_lean: f32,
    pub walk_hop: f32,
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
    pub tow_fall_speed: f32,
    pub tow_fall_frames: u32,
    pub plunger_hold: f32,
    pub plunger_hold_frames: u32,
    pub hook_catch: f32,
    pub knock_speed: f32,
    pub knock_carry: f32,
    pub knock_aside: f32,
    pub knock_lift: f32,
    pub knock_spin: f32,
    pub knock_heft: f32,
    pub knock_heft_most: f32,
    pub knock_overboard_mass: f32,
    pub knock_unbraked: f32,
    pub knock_overboard: f32,
    pub plane_friction: f32,
    pub wing_density: f32,
    pub deck_friction: f32,
    pub crew_friction: f32,
    pub approach_distance: f32,
    pub approach_height: f32,
    pub prep_frames: u32,
    pub stop_speed: f32,
    pub stop_frames: u32,
    pub catch_frames: u32,
    pub results_frames: u32,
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
    pub button_reach: f32,
    pub heli_speed: f32,
    pub heli_from: f32,
    pub heli_height: f32,
    pub heli_hover: f32,
    pub winch_speed: f32,
    pub winch_short: f32,
    pub sea_clear: f32,
    pub sea_current: f32,
    pub rescue_lie: u32,
    pub start_money: u32,
    pub shop_reach: f32,
    pub anchor_price: u32,
    pub heavy_anchor_price: u32,
    pub grenade_price: u32,
    pub anchor_mass: f32,
    pub heavy_anchor_mass: f32,
    pub anchor_friction: f32,
    pub supply_sling: f32,
    pub supply_open: u32,
    pub pickup_reach: f32,
    pub grenade_speed: f32,
    pub grenade_fuse: u32,
    pub pulse_reach: f32,
    pub pulse_push: f32,
    pub pulse_fling: f32,
    pub wire_brake: f32,
    pub wire_soft: f32,
    pub wire_payout: f32,
    pub wire_snag: f32,
    pub island_hit: f32,
    pub island_scrape: f32,
    pub chute_price: u32,
    pub chute_drag: f32,
    pub chute_speed: f32,
    pub chute_open: f32,
    pub chute_least: f32,
    pub chute_flight: u32,
    pub start_cable: u32,
    pub cable_price: u32,
    pub cable_spool: u32,
    pub start_rows: u32,
    pub row_price: u32,
    pub boxes_price: u32,
    pub box_stack: u32,
    pub box_most: u32,
    pub box_mass: f32,
    pub pole_price: u32,
    pub pole_height: f32,
    pub pole_reach: f32,
    pub pole_hit: f32,
    pub barricade_hit: f32,
    pub net_price: u32,
    pub net_brake: f32,
    pub net_payout: f32,
    pub net_hit: f32,
    pub fan_price: u32,
    pub fan_mass: f32,
    pub fan_reach: f32,
    pub fan_cone: f32,
    pub fan_push: f32,
    pub fan_brake: f32,
    pub fan_turn_reach: f32,
    pub detonator_price: u32,
    pub channel_reach: f32,
    pub ramp_price: u32,
    pub ramp_slow: f32,
    pub ramp_hit: f32,
    pub ramp_reach: f32,
    pub harpoon_price: u32,
    pub winch_price: u32,
    pub foam_price: u32,
    pub mount_reach: f32,
    pub harpoon_speed: f32,
    pub harpoon_range: f32,
    pub harpoon_reload: u32,
    pub harpoon_brake: f32,
    pub harpoon_payout: f32,
    pub harpoon_hit: f32,
    pub winch_brake: f32,
    pub winch_crank: f32,
    pub winch_wind: f32,
    pub winch_payout: f32,
    pub foam_tank: u32,
    pub foam_range: f32,
    pub foam_brake: f32,
    pub slip_speed: f32,
    pub save_lift: f32,
    pub save_fall: f32,
    pub save_glide: f32,
    pub save_brake: f32,
    pub chain_price: u32,
    pub band_price: u32,
    pub rope_holds: f32,
    pub rope_wears: f32,
    pub chain_holds: f32,
    pub chain_brake: f32,
    pub chain_payout: f32,
    pub band_stretch: f32,
    pub band_pull: f32,
    pub band_brake: f32,
    pub band_payout: f32,
    pub biplane: PlaneTuning,
    pub trainer: PlaneTuning,
    pub fighter: PlaneTuning,
    pub interceptor: PlaneTuning,
    pub turboprop: PlaneTuning,
    pub cargo: PlaneTuning,
    pub bomber: PlaneTuning,
    pub airliner: PlaneTuning,
    pub jumbo: PlaneTuning,
    pub pusher: PlaneTuning,
    pub hopper: PlaneTuning,
    pub triplane: PlaneTuning,
    pub racer: PlaneTuning,
    pub heavy: PlaneTuning,
}

/// The numbers of one kind of plane, a table of `tuning.toml` named for its
/// model.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct PlaneTuning {
    /// Its mass, in players, for each player of the crew.
    pub mass: f32,
    /// Units a second along the deck as it touches down, and along its glide.
    pub speed: f32,
    /// What it pays caught with no damage.
    pub value: u32,
    /// The damage, of 1, that fire does it each second of the catch, for one
    /// that comes in burning ([`pilot`]).
    #[serde(default)]
    pub burns: f32,
    /// The chance that its hook, bent, misses a wire it rolls over.
    #[serde(default)]
    pub hook_slip: f32,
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
    /// How much `wire` pays out before it parts, by what it is: a line from
    /// the harpoon or the winch, a net, or a wire of its material.
    pub fn parts_at(&self, wire: &Wire) -> f32 {
        match (wire.mount, wire.material) {
            (Some(Upgrade::Harpoon), _) => self.harpoon_payout,
            (Some(_), _) => self.winch_payout,
            _ if wire.net => self.net_payout,
            (None, Material::Rope) => self.wire_payout,
            (None, Material::Chain) => self.wire_payout * self.chain_payout,
            (None, Material::Band) => self.wire_payout * self.band_payout,
        }
    }

    /// The tuning of `tuning.toml` with a run started at once, `start =
    /// "round"`: for tests and scripts that time a round from frame 0, where
    /// the game as it ships waits at the button.
    pub fn at_once() -> Tuning {
        Tuning {
            start: "round".to_string(),
            ..Tuning::default()
        }
    }

    /// The plane round `round` of a run flies, from 1: its model, the solid it
    /// is drawn as and the box its body is, and its numbers. `run` names one a
    /// round, and every round past the last flies the last again; a name that
    /// is no plane's is the biplane, which a test holds `tuning.toml` clear of.
    pub fn plane(&self, round: u32) -> (PlaneModel, &PlaneTuning) {
        let name = match self.ship_of(round) {
            Ship::Carrier => {
                let index = (round.max(1) as usize - 1).min(self.run.len().saturating_sub(1));
                self.run.get(index).map_or("biplane", String::as_str)
            }
            Ship::Patrol => {
                let index = (round.max(1) as usize - 1).min(self.boat_run.len().saturating_sub(1));
                self.boat_run.get(index).map_or("biplane", String::as_str)
            }
            Ship::Supercarrier => {
                let past = round as usize - self.run.len() - 1;
                let index = past.min(self.big_run.len().saturating_sub(1));
                self.big_run.get(index).map_or("biplane", String::as_str)
            }
        };
        let model = (models::PLANES.iter())
            .find(|model| model.name == name)
            .copied()
            .unwrap_or(models::BIPLANE);
        (model, self.plane_of(model.name))
    }

    /// The ship round `round` is on: the carrier for every plane of `run`,
    /// and the supercarrier after them, if `big_run` names any planes, and
    /// the carrier again for every round past `run` if it names none. A run
    /// on the patrol boat stays on it.
    pub fn ship_of(&self, round: u32) -> Ship {
        if self.ship == Ship::Patrol {
            Ship::Patrol
        } else if self.big_run.is_empty() || round as usize <= self.run.len() {
            Ship::Carrier
        } else {
            Ship::Supercarrier
        }
    }

    /// The numbers of the plane named `name`, its table; the biplane's for a
    /// name that is no plane's.
    pub fn plane_of(&self, name: &str) -> &PlaneTuning {
        match name {
            "trainer" => &self.trainer,
            "fighter" => &self.fighter,
            "interceptor" => &self.interceptor,
            "turboprop" => &self.turboprop,
            "cargo" => &self.cargo,
            "bomber" => &self.bomber,
            "airliner" => &self.airliner,
            "jumbo" => &self.jumbo,
            "pusher" => &self.pusher,
            "hopper" => &self.hopper,
            "triplane" => &self.triplane,
            "racer" => &self.racer,
            "heavy" => &self.heavy,
            _ => &self.biplane,
        }
    }

    /// The frames round `round`'s approach takes, from where its plane shows
    /// to its touchdown, at its landing speed.
    pub fn approach_frames(&self, round: u32) -> u32 {
        let seconds = self.approach_distance / self.plane(round).1.speed.max(1.0);
        ((seconds / DT).round() as u32).max(1)
    }
}

/// Where a round is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Phase {
    /// No plane is called: the crew is on the deck, before a run and between
    /// its rounds, the shop is open, and the next plane comes when a player
    /// presses the button by the island.
    Waiting,
    /// No plane yet.
    Prep,
    /// The plane flies in over the stern, a body the game moves.
    Approach,
    /// The plane is on the deck, a body the physics moves.
    Catch,
    /// What the plane paid, shown for a while.
    Results,
}

/// Where a player's plunger is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(tag = "state", rename_all = "snake_case")]
pub enum Plunger {
    /// In the gun.
    Held,
    /// In flight since the step `since`, its line paying out.
    Flying { since: u32 },
    /// Stuck to body `to`, its line `length` long.
    Stuck { to: u32, length: f32 },
    /// Stuck to body `to` as above, and the line's other end in flight since
    /// the step `since` to tie across to what it meets.
    Crossing { to: u32, length: f32, since: u32 },
}

impl Plunger {
    /// What the plunger is stuck to, if it is.
    pub fn stuck_to(self) -> Option<u32> {
        match self {
            Plunger::Stuck { to, .. } | Plunger::Crossing { to, .. } => Some(to),
            Plunger::Held | Plunger::Flying { .. } => None,
        }
    }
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

/// An arresting wire, as on a carrier: a line tied across the deck from a
/// ring on one side to a ring on the other, which the plane's hook snagged as
/// it rolled over it. Snagged, it runs from each ring to the hook and pays
/// out against a brake, so it holds the plane back by a steady pull rather
/// than stopping it short; past `wire_payout` it parts.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Wire {
    /// The two posts, a ring or a planted pole each, and where it is tied
    /// at each.
    pub rings: (u32, u32),
    pub from: Vec3,
    pub to: Vec3,
    /// Where it holds the plane, from the middle of its box in its own
    /// frame: the hook, or for a barricade the place on its nose or wings
    /// that ran into it.
    pub grip: Vec3,
    /// Whether it was strung higher than the hook passes, so the plane ran
    /// into it rather than its hook snagging it.
    pub barricade: bool,
    /// Whether it is a net hung between two poles, which holds harder and
    /// longer than a wire and is used once ([`net`]).
    #[serde(default)]
    pub net: bool,
    /// The upgrade on a mount that holds the plane by it, a harpoon or a
    /// winch, whose one line runs from the mount alone ([`upgrade`]).
    #[serde(default)]
    pub mount: Option<Upgrade>,
    /// Whether it holds the plane fast, by a hook or a barb, rather than by
    /// a plunger's suction, which slips when it pulls too hard.
    #[serde(default = "fast")]
    pub fast: bool,
    /// What it is made of ([`material`]).
    #[serde(default)]
    pub material: Material,
    /// Its length as it was tied, and as it has paid out to now: from each
    /// ring to the hook, the two together.
    pub rest: f32,
    pub length: f32,
    /// What it held the plane back with in the last step, a force.
    pub pull: f32,
}

fn fast() -> bool {
    true
}

impl Wire {
    /// The line from the upgrade `mount` at `from`, body `id`, to the place
    /// `grip` on the plane, `length` away, held fast there or by suction.
    pub(crate) fn from_mount(
        mount: Upgrade,
        id: u32,
        from: Vec3,
        grip: Vec3,
        length: f32,
        fast: bool,
    ) -> Wire {
        Wire {
            rings: (id, id),
            from,
            to: from,
            grip,
            barricade: false,
            net: false,
            mount: Some(mount),
            fast,
            material: Material::Rope,
            rest: length,
            length,
            pull: 0.0,
        }
    }

    /// How much it has paid out.
    pub fn paid(&self) -> f32 {
        (self.length - self.rest).max(0.0)
    }
}

/// Whether the segment from `a` to `b` crosses the one from `c` to `d`, seen
/// from above.
pub fn crosses(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> bool {
    let side = |p: Vec2, q: Vec2, r: Vec2| (q.x - p.x) * (r.y - p.y) - (q.y - p.y) * (r.x - p.x);
    let (d1, d2) = (side(c, d, a), side(c, d, b));
    let (d3, d4) = (side(a, b, c), side(a, b, d));
    ((d1 > 0.0) != (d2 > 0.0)) && ((d3 > 0.0) != (d4 > 0.0)) && d1 != d2 && d3 != d4
}

/// Where the path from `a` to `b` crosses the line from `c` to `d`, seen
/// from above, as the share of the way from `c` to `d`; None if they do not
/// cross.
pub fn crossing(a: Vec2, b: Vec2, c: Vec2, d: Vec2) -> Option<f32> {
    if !crosses(a, b, c, d) {
        return None;
    }
    let (r, q) = (b - a, d - c);
    let across = r.x * q.y - r.y * q.x;
    if across == 0.0 {
        return None;
    }
    let gap = c - a;
    let along = (gap.x * r.y - gap.y * r.x) / across;
    Some(along.clamp(0.0, 1.0))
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
    pub tied_across: bool,
    pub popped: bool,
    pub caught: bool,
    pub lost: bool,
    pub started: bool,
    pub fell: bool,
    pub rescued: bool,
    pub bought: bool,
    pub delivered: bool,
    pub threw: bool,
    pub pulsed: bool,
    pub snagged: bool,
    pub parted: bool,
    pub chute_opened: bool,
    pub planted: bool,
    pub barricaded: bool,
    #[serde(default)]
    pub net_hung: bool,
    #[serde(default)]
    pub netted: bool,
    #[serde(default)]
    pub detonated: bool,
    #[serde(default)]
    pub ramped: bool,
    #[serde(default)]
    pub harpooned: bool,
    #[serde(default)]
    pub foamed: bool,
    #[serde(default)]
    pub slipped: bool,
    #[serde(default)]
    pub saved: bool,
    #[serde(default)]
    pub fire_out: bool,
    #[serde(default)]
    pub hook_slipped: bool,
    #[serde(default)]
    pub snapped: bool,
}

/// A fact the game emits during a step, with the seat of the player it is
/// of where it is of one.
///
/// As JSON: `{"type":"caught","damage":0.0,"paid":1000}`.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(tag = "type", rename_all = "snake_case")]
pub enum Event {
    /// The plane of this round shows over the stern.
    Incoming { round: u32 },
    /// It is on the deck.
    Touchdown,
    /// A player came on the deck, in a round's prep.
    Joined { seat: u32 },
    /// A player left the match, and their body and lines with them.
    Left { seat: u32 },
    /// The player tied the rope to the plane's hook.
    Tied { seat: u32 },
    /// The player let go of the rope.
    Cut { seat: u32 },
    /// A line pulled harder than the player holds, for long enough.
    Limp { seat: u32 },
    /// The plane hit the player hard enough to knock them flat.
    Knocked { seat: u32 },
    /// A chain whipped into the player's legs and tripped them.
    Tripped { seat: u32 },
    /// The player shot the plunger.
    Shot { seat: u32 },
    /// The plunger stuck to a body.
    Stuck { seat: u32, to: u32 },
    /// It hit nothing in its time, or fell in the sea, and is back in the gun;
    /// or the line's other end did, and the plunger is still stuck.
    Missed { seat: u32 },
    /// The player shot the line's other end to tie across.
    ShotAcross { seat: u32 },
    /// The player tried to tie across with no cable left to do it with.
    NoCable { seat: u32 },
    /// The line left the player and ties body `from`, where the plunger
    /// stuck, to body `to`, where its other end did.
    TiedAcross { seat: u32, from: u32, to: u32 },
    /// The player dropped it, or what it stuck to is gone.
    Dropped { seat: u32 },
    /// A line held by a plunger's suction pulled harder than it holds and
    /// popped off: a seat's plunger line from its player, or a line tied
    /// across between two bodies.
    Popped { from: u32, to: u32 },
    /// The player is on their feet again.
    Stood { seat: u32 },
    /// A player pressed the button by the island, and the run begins.
    Started { seat: u32 },
    /// The player went into the sea, and a helicopter is coming for them.
    Fell { seat: u32 },
    /// The helicopter has them on its winch line.
    Winched { seat: u32 },
    /// It set them down on the deck at their start and let go.
    Rescued { seat: u32 },
    /// A player at the shop's computer chose another row of its list.
    Chose { seat: u32 },
    /// A player bought a thing at the shop's computer, and it is on order.
    Bought { seat: u32, item: Item },
    /// The supply helicopter is on its way with a crate of `items` things.
    SupplyInbound { items: u32 },
    /// Its crate is on the deck and has opened: `items` things stand there.
    Delivered { items: u32 },
    /// Its crate went in the sea, with the `items` things in it.
    SupplyLost { items: u32 },
    /// A thing the crew bought went in the sea.
    Sunk { item: Item },
    /// A player walked over a grenade and has it.
    PickedUp { seat: u32 },
    /// A player threw a grenade, its fuse lit.
    Threw { seat: u32 },
    /// A grenade went off, and pushed `pushed` bodies.
    Pulse { pushed: u32 },
    /// A grenade's pulse threw the player off their feet.
    Blasted { seat: u32 },
    /// A player threw a parachute.
    ChuteThrown { seat: u32 },
    /// A thrown parachute stuck to body `to`, packed.
    ChuteStuck { to: u32 },
    /// A parachute stuck to body `on` opened behind it.
    ChuteOpened { on: u32 },
    /// The plane's hook snagged an arresting wire, a line tied across the
    /// deck between ring `from` and ring `to`.
    Snagged { from: u32, to: u32 },
    /// A snagged wire paid out all it has and parted.
    Parted { from: u32, to: u32 },
    /// The plane touched the island and crumpled a wing or its nose on it.
    Crumpled,
    /// A player planted a pole in the deck.
    Planted { seat: u32 },
    /// A player pulled a planted pole up again, and carries it.
    PulledUp { seat: u32 },
    /// The plane ran into a planted pole and snapped it.
    PoleSnapped,
    /// A player turned a fan to blow the way they face.
    FanTurned { seat: u32 },
    /// The plane ran into a barricade, a wire strung between posts higher
    /// than its hook passes.
    Barricaded { from: u32, to: u32 },
    /// A player tied a net's first end to a pole.
    NetTied { seat: u32 },
    /// A player hung a net between two poles.
    NetHung { seat: u32 },
    /// The plane ran into a net hung between poles `from` and `to`.
    Netted { from: u32, to: u32 },
    /// A player set a grenade to wait on channel `channel` of their
    /// detonator, or with 0 took it off its channel.
    Channel { seat: u32, channel: u32 },
    /// A player clicked their detonator, and what waited on channel
    /// `channel` of theirs went off.
    Detonated { seat: u32, channel: u32 },
    /// A player set a ramp down on the deck.
    RampSet { seat: u32 },
    /// A player lifted a set ramp again, and carries it.
    RampLifted { seat: u32 },
    /// The plane rolled up a set ramp, and was jolted.
    Ramped,
    /// The plane met a set ramp from its side or its high end and knocked it
    /// loose.
    RampKnocked,
    /// A player put `upgrade`, or nothing, on mount `slot` of the ship.
    Fitted { seat: u32, slot: u32, upgrade: Option<Upgrade> },
    /// A player shot the mounted harpoon.
    HarpoonShot { seat: u32 },
    /// Its spear stuck in the plane.
    Harpooned { seat: u32 },
    /// Its spear met something else or nothing, and is wound back.
    HarpoonMissed { seat: u32 },
    /// The winch's drum took up a line tied to the plane.
    OnTheDrum,
    /// A player began to spray foam.
    Foaming { seat: u32 },
    /// A player ran through foam and slipped.
    Slipped { seat: u32 },
    /// A player in the air opened a parachute over themselves.
    Bailed { seat: u32 },
    /// They came down under it on their feet.
    Saved { seat: u32 },
    /// The plane's bent hook missed the wire between posts `from` and `to`,
    /// which lies there still.
    HookSlipped { from: u32, to: u32 },
    /// The fire on the plane is out.
    FireOut,
    /// A player set their gun to `material`.
    Switched { seat: u32, material: Material },
    /// A rope pulled too hard has begun to fray.
    Frayed,
    /// A line of `material` snapped.
    Snapped { material: Material },
    /// The plane is still on the deck, and paid.
    Caught { damage: f32, paid: u32 },
    /// The plane left the deck.
    Lost,
    /// The run lost its last plane; the next starts with nothing.
    RunOver { money: u32 },
    /// The run moved to another ship: the supercarrier once the carrier's
    /// planes are done, and the carrier again for a new run.
    Moved { ship: Ship },
}

/// Everything of one player, by their seat: whether they are on the deck,
/// their view, the buttons they held, their gun, their rope and their feet.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Member {
    /// Whether the seat has a player on the deck: their body is there.
    pub here: bool,
    /// The way the player faces, seen from above, −π to π, 0 toward the bow;
    /// and how far the view tilts down from level, negative up.
    pub heading: f32,
    pub tilt: f32,
    /// Whether `a`, `fire`, `tie`, `b`, `throw`, up and down were held last
    /// step: each of what they do but the reel needs a fresh press.
    pub held_a: bool,
    pub held_click: bool,
    pub held_tie: bool,
    pub held_b: bool,
    pub held_throw: bool,
    pub held_chute: bool,
    #[serde(default)]
    pub held_detonate: bool,
    pub held_up: bool,
    pub held_down: bool,
    /// The channel of their detonator they last called this round, 0 for
    /// none yet ([`detonator`]).
    #[serde(default)]
    pub called: u32,
    /// The row of the shop they have chosen, while they have it open
    /// ([`shop`]).
    pub shop: Option<u32>,
    /// The grenades in their pocket ([`grenade`]).
    pub grenades: u32,
    /// The parachutes in their pocket ([`chute`]).
    pub chutes: u32,
    /// The poles they carry ([`pole`]).
    pub poles: u32,
    /// The nets they carry, and the pole a net's first end is tied to while
    /// they go to the second ([`net`]).
    #[serde(default)]
    pub nets: u32,
    #[serde(default)]
    pub net_end: Option<u32>,
    /// The ramps they carry ([`ramp`]).
    #[serde(default)]
    pub ramps: u32,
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
    /// The steps in a row a line has pulled more than the player holds.
    pub over: u32,
    /// The steps in a row a line has towed the player on their feet faster
    /// than they can run.
    pub towed: u32,
    /// The steps the player lies limp for yet, 0 standing, and the step they
    /// last went limp at.
    pub limp: u32,
    pub limp_at: u32,
    /// The player's velocity after the last step, to read a yank.
    pub player_vel: Vec3,
    /// The helicopter that fetches them from the sea, from their fall until
    /// it has flown off again ([`rescue`]).
    pub heli: Option<Heli>,
    /// The frames their own parachute has been open over them, from 1, or 0
    /// for none ([`canopy`]).
    #[serde(default)]
    pub canopy: u32,
    /// What their gun is set to, and what the line that is out was shot as
    /// ([`material`]).
    #[serde(default)]
    pub material: Material,
    #[serde(default)]
    pub shot_with: Material,
    #[serde(default)]
    pub held_material: bool,
    /// The limp player's limbs, as drawn. They only decorate: no part of the
    /// state.
    #[serde(skip)]
    pub ragdoll: Decor<Ragdoll>,
    /// How the standing player's figure walks, as drawn: a decoration too.
    #[serde(skip)]
    pub gait: Decor<Gait>,
}

impl Member {
    /// A seat with no one on the deck, looking as a player starts.
    pub fn empty() -> Member {
        Member {
            here: false,
            heading: START_HEADING,
            tilt: START_TILT,
            held_a: false,
            held_click: false,
            held_tie: false,
            held_b: false,
            held_throw: false,
            held_chute: false,
            held_detonate: false,
            called: 0,
            held_up: false,
            held_down: false,
            shop: None,
            grenades: 0,
            chutes: 0,
            poles: 0,
            nets: 0,
            net_end: None,
            ramps: 0,
            plunger: Plunger::Held,
            tied: false,
            tied_at: 0,
            tied_length: 0.0,
            chain: false,
            over: 0,
            towed: 0,
            limp: 0,
            limp_at: 0,
            player_vel: Vec3::ZERO,
            heli: None,
            canopy: 0,
            material: Material::Rope,
            shot_with: Material::Rope,
            held_material: false,
            ragdoll: Decor::new(),
            gait: Decor::new(),
        }
    }
}

/// The whole state of the game.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct World {
    pub rng: Rng,
    pub tuning: Tuning,
    pub physics: Physics3,
    /// Steps since the start.
    pub frame: u32,
    /// Each seat's player, [`SEATS`] of them.
    pub crew: Vec<Member>,
    /// The lines tied across, by their joints' ids in [`TIE_IDS`], the oldest
    /// first. They are the crew's: no one holds them.
    pub ties: Vec<u32>,
    /// The lines held by a plunger's suction that pull harder than it holds,
    /// each joint's id and the steps in a row it has, in the order they are
    /// read: a tie across by its place in `ties`, then each seat's plunger.
    pub strain: Vec<(u32, u32)>,
    /// What the crew's lines are made of but new rope, by their joints, and
    /// what the crew has bought to make them of ([`material`]).
    #[serde(default)]
    pub strands: Vec<Strand>,
    #[serde(default)]
    pub materials: Vec<Material>,
    pub phase: Phase,
    /// Steps since the phase began.
    pub phase_frames: u32,
    /// The plane's velocity after the last step, to read a jolt.
    pub plane_vel: Vec3,
    /// The damage of this round's plane so far, 0 to 1.
    pub damage: f32,
    /// The steps in a row the plane has been still.
    pub still: u32,
    /// Whether the plane has touched the island this catch: a wing or the
    /// nose crumpled on it.
    pub crumpled: bool,
    /// The ship the run is on ([`ship`]).
    pub ship: Ship,
    /// The rows of rings the crew has put in the deck, bought at the shop:
    /// the first this many of [`Ship::ring_rows`], on either ship.
    pub rows: u32,
    /// Whether the crew has the detonator, bought at the shop, for the run
    /// ([`detonator`]).
    #[serde(default)]
    pub detonator: bool,
    /// The ship's upgrades the crew owns and what stands on its mounts
    /// ([`upgrade`]).
    #[serde(default)]
    pub fittings: Fittings,
    /// Whether the round's plane is on fire, and what its pilot has said
    /// ([`pilot`]).
    #[serde(default)]
    pub burning: bool,
    #[serde(default)]
    pub radio: Radio,
    /// The round, from 1, what the run has been paid, and the planes it lost.
    pub round: u32,
    pub money: u32,
    pub lost: u32,
    /// The lengths of cable the crew has to tie lines across with: each
    /// tie across uses one, and the shop sells more by the spool.
    pub cable: u32,
    /// How the last round ended, shown in its results.
    pub outcome: Option<Outcome>,
    /// What the crew bought and has on the deck, each a body ([`supply`]).
    pub goods: Vec<Good>,
    /// What is bought and waits for the supply helicopter's next trip.
    pub orders: Vec<Item>,
    /// The supply helicopter, while it is out.
    pub supply: Option<Supply>,
    /// The grenades' pulses of the last frames, to draw ([`grenade`]).
    pub blasts: Vec<Blast>,
    /// The arresting wires the plane's hook has snagged ([`Wire`]).
    pub wires: Vec<Wire>,
    /// The nets hung between two planted poles, waiting for a plane
    /// ([`net`]).
    #[serde(default)]
    pub nets: Vec<net::Hung>,
    /// The parachutes stuck to things, until the round's end ([`chute`]).
    pub chutes: Vec<Chute>,
    pub done: Done,
}

/// `angle` brought into −π to π, from however many turns away: one step's
/// look can be several.
pub fn wrapped(angle: f32) -> f32 {
    let turned = (angle + PI).rem_euclid(TAU) - PI;
    turned.clamp(-PI, PI)
}

/// Whether a body turned by `turn` stands straight up, to a quarter of a
/// degree, whichever way it faces.
fn straight(turn: Turn3) -> bool {
    turn.x.abs().max(turn.y.abs()) < 0.002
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

/// Where round `round`'s plane flies on its approach, `frame` steps in: down a
/// straight line from behind and above the stern to its touchdown.
pub fn glide(tuning: &Tuning, round: u32, frame: u32) -> Vec3 {
    let share = (frame as f32 / tuning.approach_frames(round) as f32).min(1.0);
    let at = touchdown(&tuning.plane(round).0);
    let from = at + vec3(-tuning.approach_distance, 0.0, tuning.approach_height);
    from + (at - from) * share
}

/// The id a part of seat `seat`'s figure is tagged with: the player's body for
/// the vest and the helmet, and two a seat for the arms and the legs.
fn part_id(seat: usize, tag: &str, index: usize) -> u32 {
    match tag {
        "player" => player_id(seat),
        _ => (seat * 2 + index % 2) as u32,
    }
}

/// Whether one end of `joint` is on body `id`.
pub fn ends_on(joint: &Joint3, id: u32) -> bool {
    joint.a == id || joint.b == Some(id)
}

/// Whether `joint` is a line: a rope, which pulls, and not a link's ball or a
/// plunger's weld.
pub fn is_line(joint: &Joint3) -> bool {
    matches!(joint.kind, JointKind3::Rope { .. })
}

/// Whether a hit is between body `id` and a body `other` says.
fn hit_between(hit: &Hit3, id: u32, other: impl Fn(u32) -> bool) -> bool {
    (hit.a == id && other(hit.b)) || (hit.b == id && other(hit.a))
}

/// The turn that lays a box along x the way `dir` points.
pub fn along(dir: Vec3) -> Turn3 {
    let level = dir.ground().length();
    Turn3::about_z(trig::atan2(dir.y, dir.x))
        * Turn3::about(vec3(0.0, 1.0, 0.0), -trig::atan2(dir.z, level))
}

/// A thin line of rope from `from` to `to`, drawn as a box along it and
/// tagged `tag` and `id`.
pub(crate) fn draw_line(d: &mut DrawList, from: Vec3, to: Vec3, tag: &'static str, id: u32) {
    let gap = to - from;
    d.block(from + gap * 0.5, vec3(gap.length().max(0.5), 0.8, 0.8), ROPE)
        .orient(along(gap))
        .tag(tag, id);
}

/// An arresting wire from `from` to `to`: a dark steel cable, a little
/// thicker than a rope.
pub(crate) fn draw_cable(d: &mut DrawList, from: Vec3, to: Vec3, tag: &'static str, id: u32) {
    let gap = to - from;
    d.block(from + gap * 0.5, vec3(gap.length().max(0.5), 1.2, 1.2), DARK)
        .orient(along(gap))
        .tag(tag, id);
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
    /// The deck, the island and the first seat's player standing at the
    /// start.
    pub fn build(tuning: &Tuning) -> Physics3 {
        let mut physics = Physics3::new(UNITS_PER_METER, vec3(0.0, 0.0, -tuning.gravity));
        World::build_ship(&mut physics, tuning, Ship::Carrier, tuning.start_rows);
        physics.add(PLAYER, new_player(tuning, START));
        physics
    }

    /// The fixed bodies of ship `ship`: its deck, its island, the button,
    /// the shop's computer and the rings in its deck.
    fn build_ship(physics: &mut Physics3, tuning: &Tuning, ship: Ship, rows: u32) {
        let (center, size) = ship.deck_box();
        physics.add(
            DECK,
            NewBody3::fixed(Shape3::Box { size }, center).friction(tuning.deck_friction),
        );
        let (center, size) = ship.island_box();
        physics.add(
            ISLAND,
            NewBody3::fixed(Shape3::Box { size }, center).friction(0.5),
        );
        physics.add(BUTTON, button::button_body(ship.button_at(), 0.5));
        physics.add(COMPUTER, shop::computer_body(ship.computer_at(), 0.5));
        for (id, at, turn) in ship.ring_rows().into_iter().take(rows as usize).flatten() {
            let middle = at + vec3(0.0, 0.0, RING_SIZE.z / 2.0);
            let ring = NewBody3::fixed(Shape3::Box { size: RING_SIZE }, middle)
                .turn(Turn3::about_z(turn))
                .friction(0.5);
            physics.add(id, ring);
        }
    }

    /// The rings in the deck of the ship the run is on: the rows the crew
    /// has bought, each its body's id, where it stands and its turn.
    pub fn rings(&self) -> Vec<(u32, Vec3, f32)> {
        let rows = self.ship.ring_rows();
        rows.into_iter().take(self.rows as usize).flatten().collect()
    }

    /// Whether every row of rings the ship has is in.
    pub fn all_rows(&self) -> bool {
        self.rows as usize >= self.ship.ring_rows().len()
    }

    /// The rings in the deck back to the first `rows` rows, as a new run
    /// starts with.
    pub(crate) fn set_rows(&mut self, rows: u32) {
        for (id, _, _) in self.ship.rings() {
            self.physics.remove(id);
        }
        self.rows = 0;
        for _ in 0..rows {
            self.put_in_row();
        }
        self.rows = rows;
    }

    /// The next row of rings put in the deck, bought at the shop: it stays
    /// for the run, on whichever ship it is on.
    pub(crate) fn put_in_row(&mut self) {
        let Some(row) = self.ship.ring_rows().into_iter().nth(self.rows as usize) else {
            return;
        };
        for (id, at, turn) in row {
            let middle = at + vec3(0.0, 0.0, RING_SIZE.z / 2.0);
            let ring = NewBody3::fixed(Shape3::Box { size: RING_SIZE }, middle)
                .turn(Turn3::about_z(turn))
                .friction(0.5);
            self.physics.add(id, ring);
        }
        self.rows += 1;
    }

    /// The run moves to ship `ship`: its fixed bodies in place of the last
    /// ship's, and every player on the deck back at their start, where they
    /// are on every ship. What the crew bought stands where it stood.
    pub(crate) fn move_to(&mut self, ship: Ship, events: &mut Vec<Event>) {
        if ship == self.ship {
            return;
        }
        for (id, _, _) in self.ship.rings() {
            self.physics.remove(id);
        }
        for id in [DECK, ISLAND, BUTTON, COMPUTER] {
            self.physics.remove(id);
        }
        World::build_ship(&mut self.physics, &self.tuning, ship, self.rows);
        self.ship = ship;
        self.move_fittings(events);
        for seat in self.seats().collect::<Vec<_>>() {
            if self.crew[seat].rescuing() {
                continue;
            }
            self.physics.place(player_id(seat), ship.spots()[seat], Turn3::NONE);
            self.physics.set_velocity(player_id(seat), Vec3::ZERO);
        }
        events.push(Event::Moved { ship });
    }

    /// Seat `seat`'s player on the deck, where they stand or lie. Panics for a
    /// seat with no one on the deck, which only a mistake of the game asks
    /// for: ask [`World::here`] first.
    pub fn player(&self, seat: usize) -> &Body3 {
        match self.physics.body(player_id(seat)) {
            Some(player) => player,
            None => panic!("seat {seat} has no player on the deck"),
        }
    }

    /// Whether this is the hangar and no run: the tuning's `start`.
    pub fn hangar(&self) -> bool {
        self.tuning.start == "hangar"
    }

    /// Whether seat `seat` has a player on the deck.
    pub fn here(&self, seat: usize) -> bool {
        self.crew.get(seat).is_some_and(|member| member.here)
    }

    /// The seats with a player on the deck.
    pub fn seats(&self) -> impl Iterator<Item = usize> + '_ {
        (0..SEATS).filter(|seat| self.here(*seat))
    }

    /// The count of players on the deck.
    pub fn crew_size(&self) -> usize {
        self.seats().count()
    }

    /// The plane, while there is one.
    pub fn plane(&self) -> Option<&Body3> {
        self.physics.body(PLANE)
    }

    /// A player's weight: their mass times gravity. Every player is the same.
    pub fn weight(&self) -> f32 {
        let player = self.seats().next().map_or(PLAYER, player_id);
        self.physics.mass(player).unwrap_or(0.0) * self.tuning.gravity
    }

    /// Every line with an end on body `id`: a rope to the hook, a plunger's
    /// line, a line tied across.
    pub fn lines_on(&self, id: u32) -> impl Iterator<Item = &Joint3> {
        (self.physics.joints()).filter(move |joint| is_line(joint) && ends_on(joint, id))
    }

    /// What the most pulling line on seat `seat`'s player carries, their own
    /// or a line on them as a teammate's anchor, as a share of their weight;
    /// 0 with none.
    pub fn pull(&self, seat: usize) -> f32 {
        let most = (self.lines_on(player_id(seat)))
            .map(|line| line.pull)
            .fold(0.0, f32::max);
        most / self.weight().max(f32::MIN_POSITIVE)
    }

    /// What the middle of seat `seat`'s picture looks at within the plunger's
    /// range, past the player: what the reticle locks on. Plungers are looked
    /// through.
    pub fn aim(&self, seat: usize) -> Option<RayHit3> {
        let eye = self.eye(seat);
        let facing = self.facing(seat);
        let far = eye + facing * self.tuning.plunger_range;
        let mut from = eye;
        for _ in 0..4 {
            let hit = self.physics.ray(from, far, Some(player_id(seat)))?;
            if !is_plunger(hit.body) {
                return Some(hit);
            }
            from = hit.at + facing * (PLUNGER_RADIUS * 2.0 + 0.1);
        }
        None
    }

    /// Where the plunger leaves seat `seat`'s gun: at the player's chest, just
    /// past the capsule the way they face.
    pub fn muzzle(&self, seat: usize) -> Vec3 {
        let forward = Vec2::from_angle(self.crew[seat].heading);
        let clear = PLAYER_RADIUS + PLUNGER_RADIUS + 1.0;
        self.player(seat).pos + vec3(forward.x * clear, forward.y * clear, EYE / 2.0)
    }

    /// The name of a body, for the HUD: a thing the crew bought by what it
    /// is, and the rest by [`World::name_of`].
    pub fn name(&self, id: u32) -> &'static str {
        match self.goods.iter().find(|good| good.id == id) {
            // A thing that waits on a channel says which.
            Some(good) if good.channel > 0 && good.item == Item::Fan => match good.channel {
                1 => "FAN CH1",
                2 => "FAN CH2",
                _ => "FAN CH3",
            },
            Some(good) if good.channel > 0 && good.item == Item::Grenade => match good.channel {
                1 => "GRENADE CH1",
                2 => "GRENADE CH2",
                _ => "GRENADE CH3",
            },
            Some(good) => good.item.short(),
            None if self.is_mast(id) => "MAST",
            None => match upgrade::mount_of(id).and_then(|slot| self.on_mount(slot)) {
                Some(upgrade) => upgrade.name(),
                None => World::name_of(id),
            },
        }
    }

    /// The name of a body that is no thing the crew bought.
    pub fn name_of(id: u32) -> &'static str {
        match id {
            DECK => "DECK",
            ISLAND => "ISLAND",
            BUTTON => "BUTTON",
            COMPUTER => "SHOP",
            SUPPLY => "HELICOPTER",
            CRATE => "CRATE",
            PLANE | WINGS => "PLANE",
            id if is_ring(id) => "RING",
            id if is_plunger(id) => "PLUNGER",
            id if is_link(id) => "CHAIN",
            id if is_player(id) => "CREW",
            id if is_heli(id) => "HELICOPTER",
            _ => "SOMETHING",
        }
    }

    /// Where the plane's hook is now.
    pub fn hook(&self) -> Option<Vec3> {
        let plane = self.plane()?;
        Some(plane.pos + plane.turn.apply(self.flying().0.hook))
    }

    /// Whether the plane's hook is near enough, coming in or on the deck, for
    /// the hint to tell seat `seat`, untied and standing, to get to it.
    pub fn hook_near(&self, seat: usize) -> bool {
        let member = &self.crew[seat];
        if !member.here || member.tied || member.limp > 0 {
            return false;
        }
        if !matches!(self.phase, Phase::Approach | Phase::Catch) {
            return false;
        }
        (self.hook())
            .is_some_and(|hook| (hook - self.player(seat).pos).length() <= self.tuning.ready_reach)
    }

    /// Whether seat `seat` can tie the rope now: standing, untied, the plane
    /// on the deck and its hook within reach.
    pub fn can_tie(&self, seat: usize) -> bool {
        let member = &self.crew[seat];
        if !member.here || member.tied || member.limp > 0 || self.phase != Phase::Catch {
            return false;
        }
        (self.hook()).is_some_and(|hook| (hook - self.player(seat).pos).length() <= self.tuning.reach)
    }

    /// The way seat `seat`'s view faces, of length 1: the heading, tilted.
    pub fn facing(&self, seat: usize) -> Vec3 {
        let member = &self.crew[seat];
        let forward = Vec2::from_angle(member.heading);
        let (sin, cos) = trig::sin_cos(member.tilt);
        vec3(forward.x * cos, forward.y * cos, -sin)
    }

    /// Seat `seat`'s head, which the camera turns about; for a seat with no
    /// one on the deck, where the head would be at their start.
    pub fn head(&self, seat: usize) -> Vec3 {
        let body = match self.physics.body(player_id(seat)) {
            Some(player) => player.pos,
            None => self.ship.spots()[seat],
        };
        body + vec3(0.0, 0.0, EYE)
    }

    /// Where seat `seat`'s camera stands: behind the head along the view,
    /// above it and to its right, and nearer when a body stands between them.
    pub fn eye(&self, seat: usize) -> Vec3 {
        let tuning = &self.tuning;
        let forward = Vec2::from_angle(self.crew[seat].heading);
        let head = self.head(seat);
        let beside = vec3(
            -forward.y * tuning.shoulder,
            forward.x * tuning.shoulder,
            tuning.camera_up,
        );
        let wanted = head + beside - self.facing(seat) * tuning.camera_back;
        let far = (wanted - head).length();
        let share = match self.physics.ray(head, wanted, Some(player_id(seat))) {
            Some(hit) if far > 0.0 => (hit.distance / far * 0.9).max(0.2),
            _ => 1.0,
        };
        let eye = head + (wanted - head) * share;
        // Never under the sea's top, for a player afloat in it who looks up.
        vec3(eye.x, eye.y, eye.z.max(SEA_LEVEL + 6.0))
    }

    /// Seat `seat`'s camera: at [`World::eye`], looking the way the view
    /// faces.
    pub fn camera(&self, seat: usize) -> Camera3 {
        let eye = self.eye(seat);
        Camera3::look(eye, eye + self.facing(seat) * 100.0).angle(self.tuning.view_angle)
    }

    /// The mouse: right turns the view clockwise seen from above, and down
    /// tilts it down.
    fn look(&mut self, seat: usize, input: &Input) {
        let (right, down) = input.look;
        let tuning = &self.tuning;
        let member = &mut self.crew[seat];
        member.heading = wrapped(member.heading + f32::from(right) * tuning.sensitivity);
        member.tilt = (member.tilt + f32::from(down) * tuning.sensitivity)
            .clamp(-tuning.tilt_up, tuning.tilt_down);
    }

    /// The arrows walk the player the way the view faces and sideways: a
    /// force toward the speed they ask, no more than the player's strength,
    /// all through the step, so a line's pull is read against it. With none
    /// held the player pushes nothing and goes where they are pulled.
    fn walk(&mut self, seat: usize, input: &Input) {
        let (ahead, aside) = (-input.axis_y(), input.axis_x());
        let member = &self.crew[seat];
        if member.limp > 0 || member.shop.is_some() || (ahead == 0.0 && aside == 0.0) {
            return;
        }
        let forward = Vec2::from_angle(self.crew[seat].heading);
        let right = vec2(-forward.y, forward.x);
        let wanted = forward * ahead + right * aside;
        let wanted = wanted * (self.tuning.walk_speed / wanted.length());
        let id = player_id(seat);
        let Some(mass) = self.physics.mass(id) else {
            return;
        };
        let vel = self.player(seat).vel;
        let force = vec3(wanted.x - vel.x, wanted.y - vel.y, 0.0) * (mass / DT);
        let most = self.tuning.walk_strength * self.weight();
        let force = if force.length() > most {
            force * (most / force.length())
        } else {
            force
        };
        let force = self.leaning(seat, force);
        self.physics.force(id, force, None);
    }

    /// A tied player who walks away from the hook leans on the rope: they
    /// slow a plane that rolls away from them, but once it is still or comes
    /// toward them, their walk no longer pulls along the rope, so they cannot
    /// tow it back (the owner's answer of 2026-12-16).
    fn leaning(&self, seat: usize, force: Vec3) -> Vec3 {
        let (Some(hook), Some(plane)) = (self.hook(), self.plane()) else {
            return force;
        };
        let member = &self.crew[seat];
        if !member.tied {
            return force;
        }
        let apart = (self.player(seat).pos - hook).ground();
        let far = apart.length();
        if far < member.tied_length * 0.9 || far <= 0.0 {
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

    /// The plunger gun, before the physics steps: a fresh `fire` shoots, a
    /// `fire` held on a stuck plunger reels its line in, a fresh `tie` on a
    /// stuck plunger shoots the line's other end to tie across, and a fresh
    /// `b` drops it. Limp, the player does none of it.
    fn gun(&mut self, seat: usize, input: &Input, events: &mut Vec<Event>) {
        let (fire, tie) = (input.held(FIRE), input.held(TIE));
        let member = &mut self.crew[seat];
        let (click, across) = (fire && !member.held_click, tie && !member.held_tie);
        let drop = input.b && !member.held_b;
        member.held_click = fire;
        member.held_tie = tie;
        member.held_b = input.b;
        if member.limp > 0 {
            return;
        }
        // Beside a harpoon or a foam cannon in a round, `fire` is its.
        if let Some(upgrade) = self.mans(seat) {
            self.man(seat, upgrade, (fire, click), events);
            return;
        }
        let member = &self.crew[seat];
        let who = seat as u32;
        match member.plunger {
            Plunger::Held if click => {
                self.launch(seat, plunger_id(seat));
                self.crew[seat].shot_with = self.crew[seat].material;
                self.crew[seat].plunger = Plunger::Flying { since: self.frame };
                self.done.shot = true;
                events.push(Event::Shot { seat: who });
            }
            Plunger::Held => {}
            _ if drop => {
                self.drop_plunger(seat);
                events.push(Event::Dropped { seat: who });
            }
            Plunger::Stuck { .. } if across && self.cable == 0 => {
                events.push(Event::NoCable { seat: who });
            }
            Plunger::Stuck { to, length } if across => {
                self.launch(seat, tail_id(seat));
                let since = self.frame;
                self.crew[seat].plunger = Plunger::Crossing { to, length, since };
                events.push(Event::ShotAcross { seat: who });
            }
            Plunger::Stuck { .. } if fire && self.crew[seat].shot_with == Material::Band => {
                self.reel_band(seat);
            }
            Plunger::Stuck { to, length } if fire => self.reel(seat, to, length),
            _ => {}
        }
    }

    /// A held `fire` winches the player along the plunger's line toward
    /// where it is stuck, a force toward the reel's speed no more than its
    /// strength, and the same force the other way on what it is stuck to if
    /// that moves: a grapple to a fixed thing, a tug of war with the plane.
    /// The line takes in what slack that makes, to its shortest.
    fn reel(&mut self, seat: usize, to: u32, length: f32) {
        let tuning = &self.tuning;
        let id = player_id(seat);
        let (Some(line), Some(mass)) = (
            self.physics.joint(plunger_line_id(seat)),
            self.physics.mass(id),
        ) else {
            return;
        };
        let (from, anchor) = (line.from, line.to);
        let gap = anchor - from;
        let far = gap.length();
        if far <= tuning.reel_min {
            return;
        }
        let toward = gap * (1.0 / far);
        let along = self.player(seat).vel.dot(toward);
        // Slower over the last stretch, so the player comes to the end of the
        // line and does not swing past it.
        let speed = tuning.reel_speed.min((far - tuning.reel_min) * 4.0);
        let wanted = (speed - along).max(0.0) * (mass / DT);
        let force = toward * wanted.min(tuning.reel_strength * self.weight());
        // Never longer than the line is: one stuck to a thing at the player's
        // feet is shorter than the reel's shortest.
        let taken = (far + 1.0).max(tuning.reel_min).min(length);
        self.physics.force(id, force, None);
        self.physics.force(to, force * -1.0, Some(anchor));
        if taken < length {
            self.line_plunger(seat, to, taken);
        }
    }

    /// Seat `seat`'s plunger, or the line's other end, body `id`, shot from
    /// the muzzle to land where the reticle looks, or at the end of its
    /// range: aimed above it by as much as gravity takes in the flight, so it
    /// falls onto the place.
    fn launch(&mut self, seat: usize, id: u32) {
        let tuning = &self.tuning;
        let target = match self.aim(seat) {
            Some(hit) => hit.at,
            None => self.eye(seat) + self.facing(seat) * tuning.plunger_range,
        };
        let from = self.muzzle(seat);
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
        self.physics.add(id, plunger);
    }

    /// Seat `seat`'s plunger line, `length` long, from the player to where
    /// the plunger is stuck on body `to`. It is tied to that body and not to
    /// the plunger, which is light: a rope pulling on a light body welded to a
    /// heavy one bends it back and forth between them and moves the player
    /// hardly at all.
    fn line_plunger(&mut self, seat: usize, to: u32, length: f32) {
        let Some(plunger) = self.physics.body(plunger_id(seat)) else {
            return;
        };
        let (at, from) = (plunger.pos, self.player(seat).pos);
        self.physics.unjoin(plunger_line_id(seat));
        let line = NewJoint3::rope(player_id(seat), from, Some(to), at, length);
        if self.physics.join(plunger_line_id(seat), line) {
            self.crew[seat].plunger = match self.crew[seat].plunger {
                Plunger::Crossing { since, .. } => Plunger::Crossing { to, length, since },
                _ => Plunger::Stuck { to, length },
            };
        }
    }

    /// The body a flying plunger of seat `seat` may stick to, or its line's
    /// other end tie to: not their own player, and no plunger.
    fn takes_a_plunger(seat: usize, id: u32) -> bool {
        id != player_id(seat) && !is_plunger(id) && !is_heli(id) && id != SUPPLY
    }

    /// After the step: a flying plunger that touched a body sticks to it, a
    /// little slack in its line, and one out of time or in the sea is back in
    /// the gun; the line's other end in flight ties across to what it
    /// touched, or is back with the player; and a stuck plunger whose body is
    /// gone drops.
    fn plunger_lands(&mut self, seat: usize, hits: &[Hit3], events: &mut Vec<Event>) {
        let who = seat as u32;
        let touched = |id: u32| {
            hits.iter().find_map(|hit| match (hit.a, hit.b) {
                (one, other) | (other, one) if one == id && World::takes_a_plunger(seat, other) => {
                    Some(other)
                }
                _ => None,
            })
        };
        let plunger = self.crew[seat].plunger;
        if plunger.stuck_to().is_some() && self.physics.joint(plunger_stick_id(seat)).is_none() {
            self.drop_plunger(seat);
            events.push(Event::Dropped { seat: who });
            return;
        }
        match plunger {
            Plunger::Crossing { to, length, since } => {
                let Some(tail) = self.physics.body(tail_id(seat)) else {
                    self.crew[seat].plunger = Plunger::Stuck { to, length };
                    return;
                };
                let at = tail.pos;
                let tied = (touched(tail_id(seat)))
                    .is_some_and(|other| self.tie_across(seat, other, events));
                let spent = self.frame >= since + self.tuning.plunger_frames || at.z < FALL_Z;
                if !tied && spent {
                    self.physics.remove(tail_id(seat));
                    self.crew[seat].plunger = Plunger::Stuck { to, length };
                    events.push(Event::Missed { seat: who });
                }
            }
            Plunger::Flying { since } => {
                let touched = touched(plunger_id(seat));
                let Some(body) = self.physics.body(plunger_id(seat)) else {
                    self.crew[seat].plunger = Plunger::Held;
                    return;
                };
                let at = body.pos;
                let stuck = touched.is_some_and(|to| self.stick(seat, to, events));
                let spent = self.frame >= since + self.tuning.plunger_frames || at.z < FALL_Z;
                if !stuck && spent {
                    self.drop_plunger(seat);
                    events.push(Event::Missed { seat: who });
                }
            }
            Plunger::Stuck { .. } | Plunger::Held => {}
        }
    }

    /// Seat `seat`'s plunger back in the gun, its weld gone with it, the
    /// line's other end if it is in flight, and its line, which is tied to
    /// what it stuck to, taken away.
    pub(crate) fn drop_plunger(&mut self, seat: usize) {
        self.physics.remove(plunger_id(seat));
        self.physics.remove(tail_id(seat));
        self.physics.unjoin(plunger_line_id(seat));
        self.crew[seat].plunger = Plunger::Held;
    }

    /// Whether a line's end on body `id` holds whatever pulls it: a ring in
    /// the deck or an anchor, which a plunger clips onto, or the world. Any
    /// other is held by the plunger's suction alone, but for the plane's
    /// hook ([`World::on_the_hook`]).
    pub fn holds(&self, id: Option<u32>) -> bool {
        id.is_none_or(|id| {
            self.is_mast(id)
                || is_ring(id) || self.is_anchor(id) || self.is_pole(id) || self.is_winch(id)
        })
    }

    /// Whether body `id` is the patrol boat's mast.
    pub fn is_mast(&self, id: u32) -> bool {
        id == ISLAND && self.ship == Ship::Patrol
    }

    /// Whether a line's end at `at` on body `id` holds: on a ring, an
    /// anchor, or the plane's hook.
    pub fn holds_at(&self, id: Option<u32>, at: Vec3) -> bool {
        self.holds(id) || (id.is_some_and(is_plane) && self.on_the_hook(at))
    }

    /// Whether a place on the plane is within `hook_catch` of its landing
    /// hook, where a plunger or a line's end clips onto the hook.
    pub fn on_the_hook(&self, at: Vec3) -> bool {
        self.flying().0.hooked
            && self.hook().is_some_and(|hook| (hook - at).length() <= self.tuning.hook_catch)
    }

    /// After the step: a line held at an end by a plunger's suction, on the
    /// deck, the plane's body, a teammate or anything but a ring, an anchor
    /// or the plane's hook, that
    /// pulls harder than `plunger_hold` players' weight for
    /// `plunger_hold_frames` steps in a row pops off. A line snapping taut is
    /// a jolt that a joint's pull mostly misses, so it is the pull that
    /// follows that pops it. A seat's plunger line
    /// goes back in the gun, and a line tied across is gone. A player's own
    /// end of their line is the gun in their hands, which does not pop.
    fn pop_strained(&mut self, seats: &[usize], events: &mut Vec<Event>) {
        let most = self.tuning.plunger_hold * self.weight();
        let mut lines: Vec<(u32, Option<usize>)> = self.ties.iter().map(|id| (*id, None)).collect();
        for &seat in seats {
            if self.crew[seat].plunger.stuck_to().is_some() {
                lines.push((plunger_line_id(seat), Some(seat)));
            }
        }
        let before = std::mem::take(&mut self.strain);
        let mut popped = Vec::new();
        for (id, seat) in lines {
            let Some(joint) = self.physics.joint(id) else {
                continue;
            };
            let suction = match seat {
                Some(_) => !self.holds_at(joint.b, joint.to),
                None => !self.holds_at(Some(joint.a), joint.from) || !self.holds_at(joint.b, joint.to),
            };
            if !suction || joint.pull <= most {
                continue;
            }
            let over = before.iter().find(|(was, _)| *was == id).map_or(0, |(_, over)| *over) + 1;
            if over >= self.tuning.plunger_hold_frames {
                popped.push((id, seat, joint.a, joint.b.unwrap_or(DECK)));
            } else {
                self.strain.push((id, over));
            }
        }
        for (id, seat, from, to) in popped {
            match seat {
                Some(seat) => self.drop_plunger(seat),
                None => {
                    self.physics.unjoin(id);
                    self.ties.retain(|tie| *tie != id);
                }
            }
            self.done.popped = true;
            events.push(Event::Popped { from, to });
        }
    }

    /// Seat `seat`'s line's other end, in flight, meets body `other`: the line
    /// leaves the player and ties where the plunger is stuck to where the end
    /// is, a little slack in it, and the gun has a new plunger. Not to the
    /// body the plunger is stuck to, nor to a plunger, nor to the player who
    /// shot it. A tie past [`TIES`] cuts the oldest.
    fn tie_across(&mut self, seat: usize, other: u32, events: &mut Vec<Event>) -> bool {
        let other = holder(other);
        let Plunger::Crossing { to, .. } = self.crew[seat].plunger else {
            return false;
        };
        let (Some(line), Some(tail)) = (
            self.physics.joint(plunger_line_id(seat)),
            self.physics.body(tail_id(seat)),
        ) else {
            return false;
        };
        if other == to || !World::takes_a_plunger(seat, other) {
            return false;
        }
        let (anchor, at) = (line.to, tail.pos);
        // Met by the plane's hook, it clips onto the hook itself.
        let at = match self.hook() {
            Some(hook) if is_plane(other) && self.on_the_hook(at) => hook,
            _ => at,
        };
        let material = self.crew[seat].shot_with;
        let (length, rest) = self.cut_to(material, (at - anchor).length().max(1.0));
        if self.ties.len() >= TIES as usize {
            let oldest = self.ties.remove(0);
            self.physics.unjoin(oldest);
        }
        let Some(id) = TIE_IDS.clone().find(|id| !self.ties.contains(id)) else {
            return false;
        };
        if !self.physics.join(id, NewJoint3::rope(to, anchor, Some(other), at, length)) {
            return false;
        }
        self.ties.push(id);
        self.set_strand(Strand { id, material, rest, wear: 0.0 });
        self.cable = self.cable.saturating_sub(1);
        self.drop_plunger(seat);
        self.done.tied_across = true;
        events.push(Event::TiedAcross {
            seat: seat as u32,
            from: to,
            to: other,
        });
        true
    }

    /// Every line tied across, as its joint.
    pub fn tie_lines(&self) -> impl Iterator<Item = &Joint3> {
        self.ties.iter().filter_map(|id| self.physics.joint(*id))
    }

    /// Cuts every line tied across.
    fn cut_ties(&mut self) {
        for id in std::mem::take(&mut self.ties) {
            self.physics.unjoin(id);
        }
    }

    /// Before the step: a flying plunger of seat `seat` that would meet a body
    /// within the step sticks where it meets it, as a plunger does, and does
    /// not skid on along it for the rest of the step; the line's other end in
    /// flight ties across there.
    fn plunger_flies(&mut self, seat: usize, events: &mut Vec<Event>) {
        let id = match self.crew[seat].plunger {
            Plunger::Flying { .. } => plunger_id(seat),
            Plunger::Crossing { .. } => tail_id(seat),
            Plunger::Held | Plunger::Stuck { .. } => return,
        };
        let Some(plunger) = self.physics.body(id) else {
            return;
        };
        let (pos, vel) = (plunger.pos, plunger.vel);
        let speed = vel.length();
        if speed <= 0.0 {
            return;
        }
        let ahead = vel * (1.0 / speed) * (speed * DT + PLUNGER_RADIUS);
        let Some(hit) = self.physics.ray(pos, pos + ahead, Some(id)) else {
            return;
        };
        if !World::takes_a_plunger(seat, hit.body) {
            return;
        }
        let at = hit.at + hit.normal * PLUNGER_RADIUS;
        self.physics.place(id, at, Turn3::NONE);
        self.physics.set_velocity(id, Vec3::ZERO);
        if id == plunger_id(seat) {
            self.stick(seat, hit.body, events);
        } else {
            self.tie_across(seat, hit.body, events);
        }
    }

    /// Seat `seat`'s flying plunger stuck to body `to` where it is, a little
    /// slack in its line.
    fn stick(&mut self, seat: usize, to: u32, events: &mut Vec<Event>) -> bool {
        let to = holder(to);
        let Some(plunger) = self.physics.body(plunger_id(seat)) else {
            return false;
        };
        let at = plunger.pos;
        let weld = NewJoint3::weld(plunger_id(seat), Some(to));
        if !self.physics.join(plunger_stick_id(seat), weld) {
            return false;
        }
        let material = self.crew[seat].shot_with;
        let (length, rest) = self.cut_to(material, (at - self.player(seat).pos).length());
        self.line_plunger(seat, to, length);
        self.set_strand(Strand { id: plunger_line_id(seat), material, rest, wear: 0.0 });
        self.done.stuck = true;
        events.push(Event::Stuck {
            seat: seat as u32,
            to,
        });
        true
    }

    /// The length of each link of the chain laid at seat `seat`'s last tie.
    pub fn link_length(&self, seat: usize) -> f32 {
        self.crew[seat].tied_length * self.tuning.chain_slack / LINKS as f32
    }

    /// Seat `seat`'s chain from the player at `from` to the hook at `to`, each
    /// link moving as the line between them does there, so tying on to a
    /// plane rolling by does not jerk it.
    fn lay_chain(&mut self, seat: usize, from: Vec3, to: Vec3) {
        let points = chain_points(from, to, self.link_length(seat) * LINKS as f32);
        let start = self.player(seat).vel;
        let end = self.plane().map_or(Vec3::ZERO, |plane| plane.vel);
        let size = vec3(self.link_length(seat), LINK_SIDE, LINK_SIDE);
        for (index, id) in link_ids(seat).enumerate() {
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
        let first = link_ids(seat).start;
        for (index, joint) in link_joint_ids(seat).enumerate() {
            let index = index as u32;
            let holder = index.checked_sub(1).map_or(player_id(seat), |before| first + before);
            let body = if index < LINKS { first + index } else { PLANE };
            let at = points[index as usize];
            self.physics.join(joint, NewJoint3::ball(body, Some(holder), at));
        }
        self.crew[seat].chain = true;
    }

    /// Seat `seat`'s chain gone, with its joints, and any plunger stuck to
    /// one of its links back in its gun, as one is whose body is gone.
    fn remove_chain(&mut self, seat: usize) {
        for other in 0..SEATS {
            if self.crew[other].plunger.stuck_to().is_some_and(|to| link_ids(seat).contains(&to)) {
                self.drop_plunger(other);
            }
        }
        for id in link_ids(seat) {
            self.physics.remove(id);
        }
        self.crew[seat].chain = false;
    }

    /// Seat `seat` lets go: the rope that pulls and the chain's first link
    /// leave their hands, and the chain trails from the plane.
    fn let_go(&mut self, seat: usize) {
        self.physics.unjoin(line_id(seat));
        self.physics.unjoin(link_joint_ids(seat).start);
        self.crew[seat].tied = false;
    }

    /// A fresh press of `a`: let go of the rope, or tie it to the plane's hook.
    fn tie_or_cut(&mut self, seat: usize, events: &mut Vec<Event>) {
        let who = seat as u32;
        if self.crew[seat].tied {
            self.let_go(seat);
            events.push(Event::Cut { seat: who });
            return;
        }
        if !self.can_tie(seat) {
            return;
        }
        let Some(hook) = self.hook() else {
            return;
        };
        let from = self.player(seat).pos;
        let length = self.tuning.line_length.max((hook - from).length());
        let line = NewJoint3::rope(player_id(seat), from, Some(PLANE), hook, length);
        self.remove_chain(seat);
        if self.physics.join(line_id(seat), line) {
            let frame = self.frame;
            let member = &mut self.crew[seat];
            member.tied = true;
            member.tied_at = frame;
            member.tied_length = length;
            self.lay_chain(seat, from, hook);
            self.done.tied = true;
            events.push(Event::Tied { seat: who });
        }
    }

    /// Seat `seat` lets go of their feet: limp for a while.
    pub(crate) fn go_limp(&mut self, seat: usize) {
        self.physics.set_upright(player_id(seat), false);
        let (limp, frame) = (self.tuning.limp_frames.max(1), self.frame);
        let member = &mut self.crew[seat];
        member.limp = limp;
        member.limp_at = frame;
        member.over = 0;
        member.towed = 0;
        self.done.limp = true;
    }

    /// Seat `seat`'s player on their feet at `pos`, still.
    pub(crate) fn stand(&mut self, seat: usize, pos: Vec3) {
        let id = player_id(seat);
        self.physics.place(id, pos, Turn3::NONE);
        self.physics.set_velocity(id, Vec3::ZERO);
        self.physics.set_spin(id, Vec3::ZERO);
        self.physics.set_upright(id, true);
        self.crew[seat].limp = 0;
        self.crew[seat].canopy = 0;
        self.crew[seat].over = 0;
        self.crew[seat].towed = 0;
    }

    /// After the step: seat `seat`'s player on their feet stands straight.
    /// The physics holds them upright by letting nothing push them over, but a
    /// line's tug or a rub along the island spins them about the up axis,
    /// nothing slows that, and in a body that spins the rounding of its turn
    /// grows until it lies on its side and rolls, rising and falling under a
    /// figure still drawn standing. So whatever would tip them is taken out
    /// each step; the spin itself, which moves how a line pulls, is left.
    fn steady(&mut self, seat: usize) {
        if self.crew[seat].limp > 0 {
            return;
        }
        let id = player_id(seat);
        let player = self.player(seat);
        let (pos, turn, spin) = (player.pos, player.turn, player.spin);
        if spin.x != 0.0 || spin.y != 0.0 {
            self.physics.set_spin(id, vec3(0.0, 0.0, spin.z));
        }
        if !straight(turn) {
            let facing = Turn3::new(0.0, 0.0, turn.z, turn.w).unit();
            self.physics.place(id, pos, facing.unwrap_or(Turn3::NONE));
        }
    }

    /// A hard hit by the plane, by an anchor it drags or by the supply crate
    /// knocks a standing player flat, and a chain, anyone's, whipping into
    /// them trips them.
    fn knocks(&mut self, seat: usize, hits: &[Hit3], events: &mut Vec<Event>) {
        let tuning = &self.tuning;
        let id = player_id(seat);
        let heavy = |other: u32| is_plane(other) || other == CRATE || self.is_anchor(other);
        let knocked_by = (hits.iter())
            .find(|hit| hit.speed >= tuning.knock_speed && hit_between(hit, id, heavy))
            .map(|hit| if hit.a == id { hit.b } else { hit.a });
        let tripped =
            (hits.iter()).any(|hit| hit.speed >= tuning.trip_speed && hit_between(hit, id, is_link));
        if self.crew[seat].limp > 0 {
            return;
        }
        let who = seat as u32;
        if let Some(by) = knocked_by {
            self.go_limp(seat);
            self.fling(seat, by);
            self.done.knocked = true;
            events.push(Event::Knocked { seat: who });
        } else if tripped {
            self.go_limp(seat);
            self.done.tripped = true;
            events.push(Event::Tripped { seat: who });
        }
    }

    /// Seat `seat`'s player, knocked flat by body `by`, flung clear of it
    /// rather than pushed along in front: ahead the way it goes, a little
    /// faster than it, off its path to the side they stood on by the time
    /// they come down, up, and tumbling. A plane heavier than `knock_heft`
    /// lifts and tumbles them harder, by the square root of how much
    /// heavier, and throws them farther aside the nearer it still rolls to
    /// its touchdown speed; one of `knock_overboard_mass` or more that nothing
    /// has braked yet throws them on down the runway, off the end of the deck
    /// it rolls toward.
    fn fling(&mut self, seat: usize, by: u32) {
        let hitter = if is_plane(by) { PLANE } else { by };
        let Some((from, vel)) = self.physics.body(hitter).map(|body| (body.pos, body.vel)) else {
            return;
        };
        let player = self.player(seat);
        let (at, had) = (player.pos, player.vel);
        // The way it goes along the deck, or, still, from it to the player.
        let level = vec3(vel.x, vel.y, 0.0);
        let speed = level.length();
        let ahead = if speed > 1.0 {
            level * (1.0 / speed)
        } else {
            let gap = vec3(at.x - from.x, at.y - from.y, 0.0);
            let far = gap.length();
            if far > 0.01 { gap * (1.0 / far) } else { vec3(1.0, 0.0, 0.0) }
        };
        let tuning = &self.tuning;
        // How heavy it is, how near its touchdown speed it still rolls, and
        // whether it is heavy enough to throw a player overboard.
        let (heft, fresh, heavy) = if is_plane(by) {
            let (_, plane) = self.flying();
            let share = plane.mass / tuning.knock_heft.max(f32::MIN_POSITIVE);
            let heft = share.max(1.0).sqrt().min(tuning.knock_heft_most.max(1.0));
            let fresh = (speed / plane.speed.max(1.0)).clamp(0.0, 1.0);
            (heft, fresh, plane.mass >= tuning.knock_overboard_mass)
        } else {
            (1.0, 0.0, false)
        };
        let left = vec3(-ahead.y, ahead.x, 0.0);
        // The side of its path they stood on; dead on it, the seat's own.
        let off = (at - from).dot(left);
        let side = if off.abs() > 0.5 {
            off.signum()
        } else if seat.is_multiple_of(2) {
            1.0
        } else {
            -1.0
        };
        let gravity = tuning.gravity.max(1.0);
        let lift = (tuning.knock_lift * heft).max(had.z).max(1.0);
        let aloft = 2.0 * lift / gravity;
        let mut onward = speed * tuning.knock_carry;
        let mut aside = tuning.knock_aside * (1.0 + (heft - 1.0) * fresh);
        if heavy && fresh >= tuning.knock_unbraked && ahead.x.abs() > 0.1 {
            // Down the runway and off its end, past it by the time they come
            // down; aside only enough to be clear of its path.
            let end = if ahead.x > 0.0 { self.ship.length() - at.x } else { at.x };
            onward = onward.max((end + tuning.knock_overboard) / ahead.x.abs() / aloft);
            aside = tuning.knock_aside;
        }
        // As far aside by the time they come down, however high they go.
        let thrown = ahead * onward + left * (side * aside / aloft);
        let fling = vec3(thrown.x, thrown.y, lift);
        // Head over heels the way they are thrown.
        let spin = vec3(-fling.y, fling.x, 0.0) * (1.0 / fling.length().max(1.0));
        let spin = spin * (tuning.knock_spin * heft);
        let id = player_id(seat);
        self.physics.set_velocity(id, fling);
        self.physics.set_spin(id, spin);
    }

    /// Whether a line on seat `seat` pulls more than they hold, lasting,
    /// yanks them, a change of their speed in one step that a joint's pull
    /// mostly does not read, or tows them faster than they can run: they then
    /// lie limp, and after a while stand where they lie.
    fn hold_or_fall(&mut self, seat: usize, events: &mut Vec<Event>) {
        let who = seat as u32;
        if self.crew[seat].rescuing() {
            return;
        }
        if self.crew[seat].canopy > 0 {
            // Under a canopy they stand once they are down ([`canopy`]).
            return;
        }
        if self.crew[seat].limp > 0 {
            // One flung through the air, or off the deck's edge, comes down
            // before they stand: no one stands on nothing.
            if self.crew[seat].limp == 1 && self.physics.touching(player_id(seat)).is_empty() {
                return;
            }
            self.crew[seat].limp -= 1;
            if self.crew[seat].limp == 0 {
                let lies = self.player(seat).pos;
                self.stand(seat, vec3(lies.x, lies.y, lies.z.max(PLAYER_HEIGHT / 2.0)));
                events.push(Event::Stood { seat: who });
            }
            return;
        }
        let pulled = self.pull(seat) > self.tuning.limp_pull;
        let yank = (self.player(seat).vel - self.crew[seat].player_vel).length();
        let on_a_line = self.lines_on(player_id(seat)).next().is_some();
        let yanked = on_a_line && yank > self.tuning.yank_speed;
        // No one runs as fast as a plane: a line that tows a player along the
        // deck faster than they can run takes them off their feet, however
        // gently it came taut.
        let towed = on_a_line && self.player(seat).vel.ground().length() > self.tuning.tow_fall_speed;
        let member = &mut self.crew[seat];
        member.over = if pulled { member.over + 1 } else { 0 };
        member.towed = if towed { member.towed + 1 } else { 0 };
        if member.over >= self.tuning.limp_hold || yanked || member.towed >= self.tuning.tow_fall_frames {
            self.go_limp(seat);
            events.push(Event::Limp { seat: who });
        }
    }

    /// Lets go of every line on seat `seat`'s player that is someone else's:
    /// a teammate's plunger stuck to them drops, and a line tied across to
    /// them is cut. For a player who is put somewhere at once, or leaves.
    fn free(&mut self, seat: usize, events: &mut Vec<Event>) {
        let id = player_id(seat);
        for other in 0..SEATS {
            if other != seat && self.crew[other].plunger.stuck_to() == Some(id) {
                self.drop_plunger(other);
                events.push(Event::Dropped { seat: other as u32 });
            }
        }
        let on_them: Vec<u32> = (self.tie_lines())
            .filter(|tie| ends_on(tie, id))
            .map(|tie| tie.id)
            .collect();
        for tie in on_them {
            self.physics.unjoin(tie);
        }
        let physics = &self.physics;
        self.ties.retain(|tie| physics.joint(*tie).is_some());
        self.shed_chutes(id);
    }

    /// A player comes on the deck at their seat's start, as they begin.
    fn join(&mut self, seat: usize, input: &Input, events: &mut Vec<Event>) {
        let id = player_id(seat);
        self.physics.remove(id);
        self.remove_heli(seat);
        self.physics.add(id, new_player(&self.tuning, self.ship.spots()[seat]));
        self.crew[seat] = Member {
            here: true,
            held_a: input.a,
            held_click: input.held(FIRE),
            held_tie: input.held(TIE),
            held_b: input.b,
            ..Member::empty()
        };
        events.push(Event::Joined { seat: seat as u32 });
    }

    /// A player leaves the match: their body, their rope, their chain, their
    /// plunger and every line on them go with them.
    fn leave(&mut self, seat: usize, events: &mut Vec<Event>) {
        self.free(seat, events);
        self.drop_plunger(seat);
        self.remove_chain(seat);
        self.physics.unjoin(line_id(seat));
        self.physics.remove(player_id(seat));
        self.remove_heli(seat);
        self.disarm(seat);
        self.crew[seat] = Member::empty();
        events.push(Event::Left { seat: seat as u32 });
    }

    /// A seat whose player has left, which the engine says by an away input,
    /// leaves the deck; a seat whose player is in the match and not on the
    /// deck comes on in a round's prep, so a player who joins during a catch
    /// watches until the next round (decision 8).
    fn comings_and_goings(&mut self, inputs: &[Input], events: &mut Vec<Event>) {
        for seat in 0..SEATS {
            let input = inputs.get(seat).copied().unwrap_or(Input::AWAY);
            let here = self.crew[seat].here;
            if here && input.away {
                self.leave(seat, events);
            } else if !here && !input.away && matches!(self.phase, Phase::Waiting | Phase::Prep) {
                self.join(seat, &input, events);
            }
        }
    }

    /// The plane, landing at its speed, as a body the physics moves: its mass
    /// the tuning's count of players for each player of the crew.
    /// What was joined to the plane on its approach, a plunger and its line or
    /// a line tied across, is joined again as it was: the plane is made anew,
    /// and its joints went with the body it was.
    fn touch_down(&mut self) {
        let kept: Vec<(u32, NewJoint3)> = (self.physics.joints())
            .filter(|joint| ends_on(joint, PLANE))
            .map(|joint| {
                let again = match joint.kind {
                    JointKind3::Weld => NewJoint3::weld(joint.a, joint.b),
                    kind => NewJoint3 {
                        kind,
                        a: joint.a,
                        at_a: joint.from,
                        b: joint.b,
                        at_b: joint.to,
                    },
                };
                (joint.id, again)
            })
            .collect();
        self.remove_plane();
        let crew = self.crew_size().max(1) as f32;
        let player = self.weight() / self.tuning.gravity.max(f32::MIN_POSITIVE);
        let (model, numbers) = self.flying();
        let (size, at) = (model.size, touchdown(&model));
        let volume = size.x * size.y * size.z;
        let mass = numbers.mass * crew * player.max(1.0);
        let density = (mass / volume).max(f32::MIN_POSITIVE);
        let vel = vec3(numbers.speed, 0.0, 0.0);
        // The wings take their share of the plane's mass, so the two weigh
        // what the box weighed alone.
        let wings = NewBody3::dynamic(wings_shape(&model), at)
            .density((density * self.tuning.wing_density).max(f32::MIN_POSITIVE))
            .friction(WING_FRICTION)
            .velocity(vel)
            .damping(0.0, 0.5);
        self.physics.add(WINGS, wings);
        let rest = mass - self.physics.mass(WINGS).unwrap_or(0.0);
        let density = (rest / volume).max(f32::MIN_POSITIVE);
        let plane = NewBody3::dynamic(Shape3::Box { size }, at)
            .density(density)
            .friction(self.tuning.plane_friction)
            .velocity(vel)
            .damping(0.0, 0.5);
        self.physics.add(PLANE, plane);
        self.physics.join(WING_WELD, NewJoint3::weld(PLANE, Some(WINGS)));
        for (id, joint) in kept {
            self.physics.join(id, joint);
        }
        self.plane_vel = vel;
        self.damage = 0.0;
        self.still = 0;
        self.crumpled = false;
    }

    /// The plane gone, its box and its wings, and the weld and every joint
    /// on them with them.
    fn remove_plane(&mut self) {
        self.physics.remove(WINGS);
        self.physics.remove(PLANE);
        self.wires.clear();
        self.shed_chutes(PLANE);
    }

    /// The plane this round flies: its model and its numbers.
    pub fn flying(&self) -> (PlaneModel, &PlaneTuning) {
        self.tuning.plane(self.round)
    }

    /// The plane's mass, its box's and its wings', while it is a body the
    /// physics moves.
    pub fn plane_mass(&self) -> Option<f32> {
        let wings = self.physics.mass(WINGS).unwrap_or(0.0);
        self.physics.mass(PLANE).map(|mass| mass + wings)
    }

    /// Whether a line tied across is a wire, ready to be snagged: from one
    /// post to another, a ring in the deck or a planted pole each end.
    pub fn is_wire(&self, joint: &Joint3) -> bool {
        self.is_post(joint.a) && joint.b.is_some_and(|b| self.is_post(b))
    }

    /// After the step: a wire that the plane passed over in the step, seen
    /// from above, is snagged. Low enough at that place, no higher than
    /// `wire_snag` and a little, the hook snags it as it passes, if the hook
    /// is down; strung higher, up to the plane's top, its nose runs into it
    /// and it is a barricade, which costs the plane `barricade_hit`. It
    /// leaves its posts' joint and becomes a [`Wire`] from each post to
    /// where it holds the plane.
    fn snag_wires(&mut self, events: &mut Vec<Event>) {
        let (Some(plane), Some(hook)) = (self.plane().copied(), self.hook()) else {
            return;
        };
        let model = self.flying().0;
        let back = plane.vel * DT;
        let snag = self.tuning.wire_snag;
        let top = (model.wing_points().iter())
            .map(|point| point.z)
            .fold(model.size.z / 2.0, f32::max);
        let nose = plane.pos + plane.turn.apply(vec3(model.size.x / 2.0, 0.0, 0.0));
        let undo = plane.turn.inverse();
        let mut snagged: Vec<(u32, Wire)> = Vec::new();
        for tie in self.tie_lines() {
            if !self.is_wire(tie) {
                continue;
            }
            let (c, d) = (tie.from.ground(), tie.to.ground());
            let height = |along: f32| tie.from.z + (tie.to.z - tie.from.z) * along;
            let by_hook = (model.hooked && hook.z <= snag)
                .then(|| crossing(hook.ground() - back.ground(), hook.ground(), c, d))
                .flatten()
                .filter(|along| height(*along) <= snag + 4.0)
                .map(|_| (model.hook, false));
            let by_nose = || {
                let along = crossing(nose.ground() - back.ground(), nose.ground(), c, d)?;
                let high = height(along);
                let local_top = plane.pos.z + top;
                (high > snag + 4.0 && high <= local_top).then(|| {
                    let at = tie.from + (tie.to - tie.from) * along;
                    let grip = undo.apply(vec3(nose.x, nose.y, at.z) - plane.pos);
                    (grip, true)
                })
            };
            let Some((grip, barricade)) = by_hook.or_else(by_nose) else {
                continue;
            };
            let Strand { material, rest, .. } = self.strand(tie.id);
            let rest = match tie.kind {
                _ if material == Material::Band => rest,
                JointKind3::Rope { length } => length,
                _ => (tie.to - tie.from).length(),
            };
            let held = plane.pos + plane.turn.apply(grip);
            let need = (held - tie.from).length() + (held - tie.to).length();
            let wire = Wire {
                rings: (tie.a, tie.b.unwrap_or(tie.a)),
                from: tie.from,
                to: tie.to,
                grip,
                barricade,
                net: false,
                mount: None,
                fast: true,
                material,
                rest,
                length: rest.max(need),
                pull: 0.0,
            };
            snagged.push((tie.id, wire));
        }
        let nose_local = vec3(model.size.x / 2.0, 0.0, 0.0);
        let mut netted = Vec::new();
        for (index, hung) in self.nets.iter().enumerate() {
            let Some((a, b)) = self.net_feet(*hung) else {
                continue;
            };
            if nose.z > a.z + self.tuning.pole_height
                || crossing(nose.ground() - back.ground(), nose.ground(), a.ground(), b.ground()).is_none()
            {
                continue;
            }
            let lift = vec3(0.0, 0.0, self.tuning.pole_height / 2.0);
            let (from, to) = (a + lift, b + lift);
            let rest = (to - from).length();
            let held = plane.pos + plane.turn.apply(nose_local);
            let need = (held - from).length() + (held - to).length();
            netted.push(index);
            self.wires.push(Wire {
                rings: *hung,
                from,
                to,
                grip: nose_local,
                barricade: true,
                net: true,
                mount: None,
                fast: true,
                material: Material::Rope,
                rest,
                length: rest.max(need),
                pull: 0.0,
            });
            self.damage = (self.damage + self.tuning.net_hit).min(1.0);
            self.done.netted = true;
            events.push(Event::Netted { from: hung.0, to: hung.1 });
        }
        for index in netted.into_iter().rev() {
            self.nets.remove(index);
        }
        for (id, wire) in snagged {
            if !wire.barricade && self.hook_slips() {
                self.done.hook_slipped = true;
                events.push(Event::HookSlipped { from: wire.rings.0, to: wire.rings.1 });
                continue;
            }
            self.physics.unjoin(id);
            self.ties.retain(|tie| *tie != id);
            self.wires.push(wire);
            let (from, to) = wire.rings;
            if wire.barricade {
                self.damage = (self.damage + self.tuning.barricade_hit).min(1.0);
                self.done.barricaded = true;
                events.push(Event::Barricaded { from, to });
            } else {
                self.done.snagged = true;
                events.push(Event::Snagged { from, to });
            }
        }
    }

    /// Where wire `wire` holds the plane now, if the plane is there.
    pub fn grip(&self, wire: &Wire) -> Option<Vec3> {
        let plane = self.plane()?;
        Some(plane.pos + plane.turn.apply(wire.grip))
    }

    /// Before the step: each snagged wire holds the plane back where it
    /// holds it, the hook or the nose, along the two lengths of it to its
    /// posts, while the plane draws it out: `wire_brake` players' weight for
    /// each player on the deck, as the plane is scaled, once it pays out at
    /// `wire_soft` or faster, and less slower, so a plane at rest is not
    /// pulled back. Slack, it does nothing. Paid out past `wire_payout`, it
    /// parts.
    fn brake_wires(&mut self, events: &mut Vec<Event>) {
        if self.wires.is_empty() {
            return;
        }
        let Some(plane) = self.plane().copied() else {
            self.wires.clear();
            return;
        };
        // Set, like the plane, for the crew on the deck.
        let crew = self.crew_size().max(1) as f32;
        let brake = self.tuning.wire_brake * self.weight() * crew;
        let net_brake = self.tuning.net_brake * self.weight() * crew;
        let soft = self.tuning.wire_soft.max(1.0);
        // The harpoon's line and the winch's, each from its mount alone; the
        // winch's harder while someone cranks it, and winding in.
        let cranked = (self.seats()).any(|seat| self.cranks(seat));
        let each = self.weight() * crew;
        let harpoon = (self.tuning.harpoon_brake * each, 0.0);
        let crank = if cranked { self.tuning.winch_crank } else { 1.0 };
        let wind = if cranked { self.tuning.winch_wind } else { 0.0 };
        let winch = (self.tuning.winch_brake * each * crank, wind);
        // What a plunger's suction holds, for a winch's line not on the hook.
        let suction = self.tuning.plunger_hold * self.weight() * 0.95;
        // A net spreads its pull over the whole airframe, so it pulls no
        // harder than the plane takes without strain.
        let net_most = self.plane_mass().unwrap_or(0.0) * self.tuning.gravity * self.tuning.airframe * 0.9;
        let mut parted = Vec::new();
        let mut forces = Vec::new();
        for (index, wire) in self.wires.iter_mut().enumerate() {
            let payout = self.tuning.parts_at(wire);
            let arm = plane.turn.apply(wire.grip);
            let held = plane.pos + arm;
            let spun = vec3(
                plane.spin.y * arm.z - plane.spin.z * arm.y,
                plane.spin.z * arm.x - plane.spin.x * arm.z,
                plane.spin.x * arm.y - plane.spin.y * arm.x,
            );
            let going = plane.vel + spun;
            if let Some(mount) = wire.mount {
                let (brake, wind) = match mount {
                    Upgrade::Harpoon => harpoon,
                    _ => winch,
                };
                let line = held - wire.from;
                let far = line.length().max(0.01);
                wire.pull = 0.0;
                if far < wire.length - 0.5 && wind <= 0.0 {
                    continue;
                }
                wire.length = if wind > 0.0 { far } else { wire.length.max(far) };
                if wire.paid() > payout {
                    parted.push(index);
                    continue;
                }
                let away = line * (1.0 / far);
                // Wound in to near the drum, it is only held.
                let wind = if far > 60.0 { wind } else { 0.0 };
                let rate = going.dot(away) + wind;
                if rate <= 0.0 {
                    continue;
                }
                // The drum slips before it tips a light plane over.
                let pull = brake.min(net_most * 0.6) * (rate / soft).min(1.0);
                wire.pull = if wire.fast { pull } else { pull.min(suction) };
                // The mount is off to a side: the plane's wheels, which roll
                // only the way it points, take most of the pull aside, or a
                // light one would be hauled over the edge.
                let nose = plane.turn.apply(vec3(1.0, 0.0, 0.0));
                let force = away * -wire.pull;
                let rolling = nose * force.dot(nose);
                forces.push((rolling + (force - rolling) * WHEELS_GIVE, held));
                continue;
            }
            let (a, b) = (held - wire.from, held - wire.to);
            let need = a.length() + b.length();
            wire.pull = 0.0;
            if need < wire.length - 0.5 {
                continue;
            }
            // A band draws in again as the plane comes back; the rest has paid
            // out what it has.
            let band = wire.material == Material::Band;
            wire.length = if band { need.max(wire.rest) } else { wire.length.max(need) };
            let brake = match wire.material {
                _ if wire.net => net_brake,
                Material::Rope => brake,
                Material::Chain => brake * self.tuning.chain_brake,
                Material::Band => brake * self.tuning.band_brake,
            };
            if wire.paid() > payout {
                parted.push(index);
                continue;
            }
            let away = a * (1.0 / a.length().max(0.01)) + b * (1.0 / b.length().max(0.01));
            let rate = going.dot(away);
            if rate <= 0.0 && !band {
                continue;
            }
            // A band pulls by how far it is stretched, whichever way the
            // plane goes, a little less as it lets go.
            let pull = if band {
                let share = (need - wire.rest).max(0.0) / payout.max(1.0);
                brake * share * if rate > 0.0 { 1.0 } else { 0.95 }
            } else {
                brake * (rate / soft).min(1.0)
            };
            let mut force = away * -pull;
            // A band is let throw a light plane harder than that.
            let net_most = if band { net_most * 1.8 } else { net_most };
            if (wire.net || band) && force.length() > net_most {
                force = force * (net_most / force.length());
            }
            wire.pull = force.length();
            forces.push((force, held));
        }
        for (force, held) in forces {
            self.physics.force(PLANE, force, Some(held));
        }
        for index in parted.into_iter().rev() {
            let wire = self.wires.remove(index);
            if wire.mount == Some(Upgrade::Harpoon) {
                self.fittings.reload = self.tuning.harpoon_reload;
            }
            if wire.material != Material::Rope {
                self.done.snapped = true;
                events.push(Event::Snapped { material: wire.material });
                self.whip(wire.from, wire.to, events);
            }
            self.done.parted = true;
            events.push(Event::Parted {
                from: wire.rings.0,
                to: wire.rings.1,
            });
        }
    }

    /// One step of a catch: the plane's damage from a jolt and from the lines'
    /// strain, then whether it is lost, still, or out of time.
    fn catch(&mut self, events: &mut Vec<Event>) {
        self.snag_wires(events);
        self.ride_ramps(events);
        let tuning = &self.tuning;
        let Some(plane) = self.physics.body(PLANE) else {
            return;
        };
        let (pos, vel) = (plane.pos, plane.vel);
        let jolt = (vel - self.plane_vel).length();
        if jolt > tuning.jolt_free {
            self.damage += (jolt - tuning.jolt_free) * tuning.jolt_cost;
        }
        let wires = self.wires.iter().map(|wire| wire.pull).reduce(|a, b| a + b);
        let chutes = (self.chutes.iter())
            .filter(|chute| chute.to == PLANE)
            .map(|chute| chute.pull)
            .reduce(|a, b| a + b);
        let pulls = (self.lines_on(PLANE).map(|line| line.pull))
            .chain(wires)
            .chain(chutes)
            .reduce(|a, b| a + b);
        if let (Some(pull), Some(mass)) = (pulls, self.plane_mass()) {
            let strain = pull / (mass * tuning.gravity).max(f32::MIN_POSITIVE);
            if strain > tuning.airframe {
                self.damage += (strain - tuning.airframe) * tuning.strain_cost * DT;
            }
        }
        // The island is no backstop: a wing or the nose that touches it is
        // crumpled however slowly it comes, once, and scraped for as long as
        // it stays against it.
        let on_island = [PLANE, WINGS].iter().any(|id| {
            self.physics
                .touching(*id)
                .iter()
                .any(|touch| touch.other == ISLAND)
        });
        if on_island {
            if !self.crumpled {
                self.damage += tuning.island_hit;
                self.crumpled = true;
                events.push(Event::Crumpled);
            }
            self.damage += tuning.island_scrape * DT;
        }
        self.damage = self.damage.min(1.0);
        self.plane_vel = vel;

        if pos.z < FALL_Z {
            self.remove_plane();
            for seat in 0..SEATS {
                self.remove_chain(seat);
                self.crew[seat].tied = false;
                if self.crew[seat].plunger.stuck_to() == Some(PLANE) {
                    self.drop_plunger(seat);
                }
            }
            let physics = &self.physics;
            self.ties.retain(|id| physics.joint(*id).is_some());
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
        let on_deck = pos.z > 0.0 && (0.0..=self.ship.length()).contains(&pos.x);
        self.still = if vel.length() < tuning.stop_speed && on_deck {
            self.still + 1
        } else {
            0
        };
        if self.still >= tuning.stop_frames || (on_deck && self.phase_frames >= tuning.catch_frames)
        {
            let share = 1.0 - self.damage;
            let pay = if self.ship == Ship::Patrol { tuning.boat_pay } else { 1.0 };
            let paid = (tuning.plane(self.round).1.value as f32 * share * pay).round() as u32;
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

    /// The results shown: the next round, with the plane and the lines gone,
    /// and after the last plane lost a new run, with nothing of the last
    /// one's money or of what it bought.
    fn next_round(&mut self, events: &mut Vec<Event>) {
        self.remove_plane();
        for seat in 0..SEATS {
            self.remove_chain(seat);
            if self.crew[seat].plunger != Plunger::Held {
                self.drop_plunger(seat);
            }
            self.crew[seat].tied = false;
        }
        self.cut_ties();
        self.clear_round();
        // A parachute is used once: every one stuck on is gone.
        self.chutes.clear();
        self.outcome = None;
        if self.lost >= LIVES {
            events.push(Event::RunOver { money: self.money });
            self.round = 1;
            self.money = self.tuning.start_money;
            self.cable = self.tuning.start_cable;
            self.set_rows(self.tuning.start_rows);
            self.detonator = false;
            self.clear_materials();
            self.clear_fittings(events);
            self.lost = 0;
            self.clear_supplies(events);
        } else {
            self.round += 1;
        }
        let ship = self.tuning.ship_of(self.round);
        self.move_to(ship, events);
        // The game as it ships waits at the button before each round, so the
        // crew has the time to shop and to drag what it bought into place.
        if self.waits() {
            self.enter(Phase::Waiting);
        } else {
            self.enter(Phase::Prep);
        }
    }

    fn enter(&mut self, phase: Phase) {
        self.phase = phase;
        self.phase_frames = 0;
        // Each round's first click of a detonator calls its channel 1.
        if phase == Phase::Prep {
            for member in &mut self.crew {
                member.called = 0;
            }
            // A fan on a channel waits for its click again.
            for good in &mut self.goods {
                good.running = false;
            }
        }
    }

    /// The round, after the physics has stepped.
    fn run_round(&mut self, events: &mut Vec<Event>) {
        if self.hangar() {
            return;
        }
        self.phase_frames += 1;
        match self.phase {
            Phase::Waiting => {}
            Phase::Prep => {
                if self.phase_frames >= self.tuning.prep_frames {
                    let model = self.flying().0;
                    let at = glide(&self.tuning, self.round, 0);
                    let size = model.size;
                    self.physics.add(PLANE, NewBody3::moving(Shape3::Box { size }, at));
                    self.physics.add(WINGS, NewBody3::moving(wings_shape(&model), at));
                    self.brief();
                    self.enter(Phase::Approach);
                    events.push(Event::Incoming { round: self.round });
                }
            }
            Phase::Approach => {
                if self.phase_frames >= self.tuning.approach_frames(self.round) {
                    self.touch_down();
                    self.enter(Phase::Catch);
                    events.push(Event::Touchdown);
                } else {
                    let at = glide(&self.tuning, self.round, self.phase_frames);
                    self.physics.move_to(PLANE, at, Turn3::NONE);
                    self.physics.move_to(WINGS, at, Turn3::NONE);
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

    /// Seat `seat`'s rope's two ends as they are now, the player's first.
    pub fn line_ends(&self, seat: usize) -> Option<(Vec3, Vec3)> {
        self.physics.joint(line_id(seat)).map(|line| (line.from, line.to))
    }

    /// Seat `seat`'s capsule's place, turn and velocity, and how far down
    /// they look, for the ragdoll.
    pub fn pose(&self, seat: usize) -> Pose {
        let player = self.player(seat);
        Pose {
            pos: player.pos,
            turn: player.turn,
            vel: player.vel,
            aim: self.crew[seat].tilt,
        }
    }

    /// Seat `seat`'s turn as drawn: the heading standing, the body's own
    /// lying.
    pub fn player_turn(&self, seat: usize) -> Turn3 {
        if self.crew[seat].limp > 0 {
            self.player(seat).turn
        } else {
            Turn3::about_z(self.crew[seat].heading)
        }
    }

    /// The line in the middle of seat `seat`'s screen: what the pilot says,
    /// what the plane paid, or that they come on at the next round.
    pub fn banner(&self, seat: usize) -> Option<String> {
        if !self.here(seat) {
            return Some("YOU JOIN AT THE NEXT ROUND.".to_string());
        }
        if let Some(rescue) = self.rescue_banner(seat) {
            return Some(rescue.to_string());
        }
        match (self.phase, self.outcome) {
            _ if self.hangar() => Some("THE HANGAR. WALK ABOUT.".to_string()),
            (Phase::Waiting, _)
                if self.ship == Ship::Supercarrier
                    && self.round as usize == self.tuning.run.len() + 1 =>
            {
                Some(format!("THE SUPERCARRIER. ROUND {} NEXT", self.round))
            }
            (Phase::Waiting, _) if self.round > 1 => Some(format!(
                "ROUND {} NEXT: SHOP OR PRESS THE BUTTON",
                self.round
            )),
            (Phase::Waiting, _) if self.ship == Ship::Patrol => {
                Some("PRESS THE BUTTON BY THE MAST".to_string())
            }
            (Phase::Waiting, _) => Some("PRESS THE BUTTON BY THE ISLAND".to_string()),
            (Phase::Prep, _) => Some(format!("ROUND {}. STAND BY.", self.round)),
            (Phase::Approach | Phase::Catch, _) => self.pilot_says().map(str::to_string),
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

    /// The reticle in the middle of seat `seat`'s picture, where the plunger
    /// goes: a cross, light with corners round it when it locks on something
    /// in range, and the name of what. None while limp or off the deck.
    fn draw_reticle(&self, seat: usize, d: &mut DrawList) {
        if !self.here(seat) || self.crew[seat].limp > 0 {
            return;
        }
        let middle = vec2(CANVAS_SIZE.0 as f32 / 2.0, CANVAS_SIZE.1 as f32 / 2.0);
        let aim = self.aim(seat);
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
        let name = if is_plane(hit.body) && self.on_the_hook(hit.at) {
            "HOOK"
        } else {
            self.name(hit.body)
        };
        let width = name.len() as f32 * 8.0;
        d.text(vec2(middle.x - width / 2.0, middle.y + 16.0), name, ink)
            .tag("reticle", 2);
    }

    /// What the buttons do now for seat `seat`, for the hint bar.
    pub fn hints(&self, seat: usize) -> Vec<Hint> {
        let mut hints = Vec::new();
        if !self.here(seat) {
            return hints;
        }
        let member = &self.crew[seat];
        if member.rescuing() {
            return BAR.fit(vec![Hint::note("hang on, help is coming")]);
        }
        if member.shop.is_some() {
            return BAR.fit(vec![
                Hint::note("up, down choose"),
                Hint::key(buttons::A, "buy"),
                Hint::key(buttons::B, "close"),
            ]);
        }
        if member.canopy > 0 {
            return BAR.fit(vec![Hint::note("arrows glide")]);
        }
        if self.can_bail(seat) {
            return BAR.fit(vec![Hint::key("{chute}", "OPEN YOUR CHUTE")]);
        }
        if member.tied {
            hints.push(Hint::key(buttons::A, "let go"));
        } else if self.wants_shop(seat) {
            hints.push(Hint::key(buttons::A, "shop"));
        } else if self.can_press(seat) && self.round > 1 {
            hints.push(Hint::key(buttons::A, "next plane"));
        } else if self.can_press(seat) {
            hints.push(Hint::key(buttons::A, "start the run"));
        } else if self.can_tie(seat) {
            hints.push(Hint::key(buttons::A, "tie the rope"));
        } else if self.can_fit(seat).is_some() {
            hints.push(Hint::key(buttons::A, "change the mount"));
        } else if let Some(hint) = self.mount_hint(seat) {
            hints.push(hint);
        } else if self.fan_near(seat).is_some() {
            hints.push(Hint::key(buttons::A, "turn the fan"));
            if self.can_wire_fan(seat) {
                hints.push(Hint::key(buttons::B, "set its channel"));
            }
        } else if self.channel_near(seat).is_some() {
            hints.push(Hint::key(buttons::A, "set its channel"));
        } else if member.nets > 0 && self.pole_near(seat).is_some_and(|pole| member.net_end != Some(pole)) {
            let what = if member.net_end.is_some() { "hang the net" } else { "tie the net here" };
            hints.push(Hint::key(buttons::A, what));
        } else if self.pole_near(seat).is_some() {
            hints.push(Hint::key(buttons::A, "pull up the pole"));
        } else if self.ramp_near(seat).is_some() {
            hints.push(Hint::key(buttons::A, "lift the ramp"));
        } else if self.plant_spot(seat).is_some() {
            hints.push(Hint::key(buttons::A, "plant the pole"));
        } else if self.ramp_spot(seat).is_some() {
            hints.push(Hint::key(buttons::A, "set the ramp down"));
        } else if self.phase == Phase::Waiting && !self.hangar() {
            let by = if self.ship == Ship::Patrol { "button by the mast starts" } else { "button by the island starts" };
            hints.push(Hint::note(by));
        } else if self.hook_near(seat) {
            let what = if self.flying().0.hooked { "get by the hook to tie" } else { "get by the tail to tie" };
            hints.push(Hint::note(what));
        }
        if member.limp == 0 {
            match member.plunger {
                Plunger::Held if self.mans(seat).is_some() => {}
                Plunger::Held => hints.push(Hint::key("{fire}", "shoot")),
                Plunger::Flying { .. } | Plunger::Crossing { .. } => {}
                Plunger::Stuck { .. } => {
                    hints.push(Hint::key("hold {fire}", "reel"));
                    hints.push(Hint::key(buttons::B, "drop"));
                    if self.cable > 0 {
                        hints.push(Hint::key("{tie}", "tie across"));
                    } else {
                        hints.push(Hint::note("no cable to tie across"));
                    }
                }
            }
            if member.plunger == Plunger::Held && self.stock().count() > 1 {
                hints.push(Hint::key("{material}", "line"));
            }
            if member.grenades > 0 {
                hints.push(Hint::key("{throw}", "throw"));
            }
            if member.chutes > 0 {
                hints.push(Hint::key("{chute}", "chute"));
            }
        }
        // The detonator clicks in a limp player's hand too.
        if self.next_channel(seat).is_some() {
            hints.push(Hint::key("{detonate}", "detonate"));
        }
        if hints.len() <= 1 && !self.hook_near(seat) {
            hints.insert(0, Hint::note("walk, look about"));
        }
        BAR.fit(hints)
    }

    /// The figure of seat `seat`'s player, a vest and a helmet of the seat's
    /// color turned the way they face, the plunger in its gun while they hold
    /// it; lying limp, the ragdoll laid for this limp, or the figure as the
    /// capsule lies until there is one.
    fn draw_player(&self, seat: usize, d: &mut DrawList) {
        let member = &self.crew[seat];
        let helmet = ragdoll::HELMETS[seat % ragdoll::HELMETS.len()];
        let loaded = member.plunger == Plunger::Held;
        let id = |tag: &'static str, index: usize| match tag {
            "trim" | "gun" => (seat * 16 + index) as u32,
            _ => part_id(seat, tag, index),
        };
        let flopped = Cell::new(false);
        if member.limp > 0 {
            member.ragdoll.show(d, |ragdoll, d: &mut DrawList| {
                if ragdoll.laid_for != member.limp_at {
                    return;
                }
                ragdoll::draw(d, ragdoll.parts(), helmet, loaded, id);
                flopped.set(true);
            });
        }
        if !flopped.get() {
            ragdoll::draw(d, self.figure(seat), helmet, loaded, id);
        }
    }

    /// Seat `seat`'s figure as it stands: each part with where it is and how
    /// it is turned, walking as its gait has it, or still before the gait's
    /// first step and while the player lies limp.
    pub fn figure(&self, seat: usize) -> [(ragdoll::Part, Vec3, Turn3); 6] {
        let member = &self.crew[seat];
        let (pos, turn) = (self.player(seat).pos, self.player_turn(seat));
        let mut gait = Gait::STILL;
        if member.limp == 0 {
            member.gait.show(&mut gait, |walking, gait: &mut Gait| *gait = *walking);
        }
        ragdoll::standing(pos, turn, &gait, member.tilt, &self.tuning)
    }

    /// The deck as it is, from seat `seat`'s camera.
    fn draw_scene(&self, seat: usize, d: &mut DrawList) {
        // The scene is drawn by its light (the engine's A175): each face
        // between two colors of its ramp, warm where the sun is on it and
        // cool in the shade, a sky that pales to the horizon and a haze that
        // takes the far sea into it. Everything casts a shadow but the sea.
        let tuning = &self.tuning;
        let haze = Color::rgba(HORIZON.r, HORIZON.g, HORIZON.b, tuning.haze_most);
        d.scene(self.camera(seat))
            .light(LIGHT)
            .shadows(tuning.shadow_reach)
            .soft()
            .tint(WARM, COOL)
            .haze(haze, tuning.haze_from, tuning.haze_full)
            .sky(SKY_TOP, HORIZON);
        let ship = self.ship;
        d.block(
            vec3(ship.length() / 2.0, 0.0, SEA_LEVEL - 50.0),
            vec3(6000.0, 6000.0, 100.0),
            SEA,
        )
        .no_shadow()
        .tag("sea", 0);
        let (center, size) = ship.hull_box();
        d.block(center, size, HULL).tag("hull", 0);
        let (center, size) = ship.deck_box();
        d.block(center, size, STEEL).tag("deck", DECK);
        let radar = models::spin(self.frame, models::RADAR_FRAMES);
        match ship {
            Ship::Patrol => models::draw_mast(d, ship.island_box().0, radar, ISLAND),
            _ => models::draw_island(d, ship.island_box().0, radar, ISLAND),
        }
        // The paint: dashes down the middle and a line along each side.
        let dashes = ((ship.length() - 80.0) / 80.0) as u32;
        for dash in 0..dashes {
            let x = 60.0 + dash as f32 * 80.0;
            d.block(vec3(x, 0.0, 0.15), vec3(40.0, 3.0, 0.3), PAINT)
                .tag("paint", dash);
        }
        let line = ship.side_line();
        for (side, y) in [(100u32, -line), (101, line)] {
            d.block(
                vec3(ship.length() / 2.0, y, 0.15),
                vec3(ship.length(), 2.0, 0.3),
                PAINT,
            )
            .tag("paint", side);
        }

        // The rings along each edge, too small to cast a shadow worth its
        // cost.
        for (id, at, turn) in self.rings() {
            d.solid("deck_ring", at).turn(turn).no_shadow().tag("ring", id);
        }

        // The plane, its propeller turning while it flies or rolls.
        if let Some(plane) = self.plane() {
            let turning = self.phase == Phase::Approach
                || plane.vel.length() >= self.tuning.stop_speed;
            let spin = if turning {
                models::spin(self.frame, models::PROP_FRAMES)
            } else {
                0.0
            };
            models::draw_plane(d, &self.flying().0, plane.pos, plane.turn, spin, PLANE);
            self.draw_fire(d);
        }
        if self.hangar() {
            hangar::draw(d, self.frame);
        }

        for crew in self.seats() {
            self.draw_player(crew, d);
            // The plunger and its line while it is stuck, and the line's
            // other end in flight: each a cup that faces the way it flies, or
            // along its line from the player once it is stuck.
            let line = self.physics.joint(plunger_line_id(crew));
            let stuck_to = self.crew[crew].plunger.stuck_to();
            let clipped = stuck_to.is_some() && line.is_some_and(|line| self.holds_at(stuck_to, line.to));
            for id in [plunger_id(crew), tail_id(crew)] {
                if id == plunger_id(crew) && clipped {
                    continue;
                }
                if let Some(plunger) = self.physics.body(id) {
                    let toward = match line {
                        Some(line) if id == plunger_id(crew) => line.to - line.from,
                        _ => plunger.vel,
                    };
                    models::draw_plunger(d, plunger.pos, toward, "plunger", id);
                }
            }
            if let Some(line) = line {
                self.draw_strand(d, line, "plunger_line");
            }
        }
        // Each line tied across, a plunger at each end facing what it holds,
        // and none at an end clipped onto a ring, an anchor or the hook. One
        // from ring to ring is an arresting wire, a dark steel cable.
        for tie in self.tie_lines() {
            if self.is_wire(tie) && self.strand(tie.id).material == Material::Rope {
                draw_cable(d, tie.from, tie.to, "tie", tie.id);
                continue;
            }
            self.draw_strand(d, tie, "tie");
            let along = tie.to - tie.from;
            if !self.holds_at(Some(tie.a), tie.from) {
                models::draw_plunger(d, tie.from, along * -1.0, "tie", tie.id);
            }
            if !self.holds_at(tie.b, tie.to) {
                models::draw_plunger(d, tie.to, along, "tie", tie.id);
            }
        }

        // Each snagged wire, from its posts to where it holds the plane.
        for (index, wire) in self.wires.iter().enumerate() {
            if let Some(held) = self.grip(wire) {
                let id = index as u32 * 8;
                if wire.mount.is_some() {
                    draw_cable(d, wire.from, held, "wire", id);
                } else if wire.net {
                    // A net wrapped round the nose: rope from low and high
                    // on each pole.
                    let half = vec3(0.0, 0.0, self.tuning.pole_height / 2.0 - 4.0);
                    for (k, post) in [wire.from - half, wire.from + half, wire.to - half, wire.to + half]
                        .into_iter()
                        .enumerate()
                    {
                        draw_line(d, post, held, "net", 1000 + id + k as u32);
                    }
                } else if wire.material == Material::Rope {
                    draw_cable(d, wire.from, held, "wire", id);
                    draw_cable(d, wire.to, held, "wire", id + 1);
                } else {
                    let worn = wire.paid() / (self.tuning.wire_payout * self.tuning.band_payout).max(1.0);
                    for (k, post) in [wire.from, wire.to].into_iter().enumerate() {
                        let ends = (post, held);
                        material::draw_material(d, ends, wire.material, worn.min(1.0), "wire", id + k as u32);
                    }
                }
            }
        }

        // The chains, each link as its body lies, a seat's links as long as
        // that seat's last tie made them.
        for link in (self.physics.bodies()).filter(|body| is_link(body.id)) {
            let Some((crew, _)) = seat_of(link.id) else {
                continue;
            };
            let size = vec3(self.link_length(crew), LINK_SIDE, LINK_SIDE);
            d.block(link.pos, size, ROPE)
                .orient(link.turn)
                .tag("rope", link.id);
        }
        self.draw_button(d);
        self.draw_computer(d);
        self.draw_mounts(d);
        self.draw_pad(d);
        self.draw_goods(d);
        self.draw_nets(d);
        self.draw_supply(d);
        self.draw_blasts(d);
        self.draw_chutes(d);
        self.draw_canopies(d);
        self.draw_helis(d);
        d.end_scene();
    }

    /// Seat `seat`'s HUD: the run on the left, the pull on them under it, the
    /// banner in the middle, what the plunger holds low on the left, the
    /// reticle, and the hint bar along the bottom.
    fn draw_hud(&self, seat: usize, d: &mut DrawList) {
        let crew = self.crew_size();
        let run = if crew > 1 {
            format!(
                "ROUND {}  ${}  LOST {}/{LIVES}  CREW {crew}",
                self.round, self.money, self.lost
            )
        } else {
            format!(
                "ROUND {}  ${}  LOST {}/{LIVES}",
                self.round, self.money, self.lost
            )
        };
        d.text_scaled(HUD_POS, run, TEXT_SCALE, HUD_INK)
            .tag("hud", 0);
        if self.here(seat) {
            let member = &self.crew[seat];
            let pull = (self.pull(seat) * 100.0).round() as i32;
            let state = match (member.limp > 0, member.tied) {
                _ if member.rescuing() => Some("OVERBOARD".to_string()),
                (true, _) => Some(format!("LIMP  PULL {pull}%")),
                (false, true) => Some(format!("PULL {pull}%")),
                (false, false) => None,
            };
            if let Some(state) = state {
                d.text_scaled(vec2(12.0, 34.0), state, TEXT_SCALE, HUD_INK)
                    .tag("hud", 0);
            }
            // What the plunger holds, low on the left, clear of the banner.
            if let Plunger::Stuck { to, length } | Plunger::Crossing { to, length, .. } =
                member.plunger
            {
                let meters = (length / UNITS_PER_METER).round() as u32;
                let line = format!("PLUNGER ON {}  {meters}M", self.name(to));
                d.text_scaled(vec2(12.0, 312.0), line, TEXT_SCALE, HUD_INK)
                    .tag("hud", 1);
            }
            // The grenades and the parachutes in their pocket, at the top
            // right.
            let pockets = [
                ("CABLE", if self.hangar() { 0 } else { self.cable }),
                ("GRENADES", member.grenades),
                ("CHUTES", member.chutes),
                ("POLES", member.poles),
                ("NETS", member.nets),
                ("RAMPS", member.ramps),
                // The seconds of foam in the tank, to the player at it.
                (
                    "FOAM",
                    if self.mans(seat) == Some(Upgrade::Foam) { self.fittings.tank.div_ceil(60) } else { 0 },
                ),
                // The channel their detonator's next click sets off.
                ("DETONATE CH", self.next_channel(seat).unwrap_or(0)),
            ];
            // What the gun is set to, once there is more than rope.
            let set = (self.stock().count() > 1).then(|| format!("LINE {}", member.material.name()));
            let counts = (pockets.into_iter())
                .filter(|(_, count)| *count > 0)
                .map(|(name, count)| format!("{name} {count}"));
            let mut y = 34.0;
            for line in set.into_iter().chain(counts) {
                let width = line.len() as f32 * 8.0 * TEXT_SCALE as f32;
                let at = vec2(CANVAS_SIZE.0 as f32 - 12.0 - width, y);
                d.text_scaled(at, line, TEXT_SCALE, HUD_INK).tag("hud", 2);
                y += 20.0;
            }
        }
        if let Some(banner) = self.banner(seat).filter(|_| self.crew[seat].shop.is_none()) {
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
        if self.crew[seat].shop.is_some() {
            self.draw_shop(seat, d);
        } else {
            self.draw_reticle(seat, d);
        }
        BAR.draw(&self.hints(seat), d);
    }

    /// How wide the banner in the middle of seat `seat`'s HUD is, if there is
    /// one, for the menu, which has a cloud over it.
    fn banner_wide(&self, seat: usize) -> Option<f32> {
        let banner = self.banner(seat).filter(|_| self.crew[seat].shop.is_none())?;
        Some(buttons::shown_len(&banner) as f32 * 8.0 * TEXT_SCALE as f32 + 16.0)
    }

    /// One seat's turn of a step, before the physics: what their buttons do.
    fn act(&mut self, seat: usize, input: &Input, events: &mut Vec<Event>) {
        let member = &mut self.crew[seat];
        let fresh = shop::Fresh {
            a: input.a && !member.held_a,
            up: input.up && !member.held_up,
            down: input.down && !member.held_down,
        };
        member.held_a = input.a;
        member.held_up = input.up;
        member.held_down = input.down;
        if member.shop.is_some() {
            // At the shop's computer the buttons work its list, and nothing
            // else.
            self.browse(seat, input, fresh, events);
        } else {
            if fresh.a {
                if self.wants_shop(seat) {
                    self.crew[seat].shop = Some(0);
                } else if self.can_press(seat) {
                    self.press(seat, events);
                } else if self.crew[seat].tied || self.can_tie(seat) {
                    self.tie_or_cut(seat, events);
                } else if self.works(seat, Upgrade::Winch) || self.refit(seat, events) {
                    // Held, it cranks the winch; or the mount is changed.
                } else if !self.aim_fan(seat, events)
                    && !self.set_channel(seat, events)
                    && !self.hang_net(seat, events)
                    && !self.lift_ramp(seat, events)
                    && !self.work_pole(seat, events)
                {
                    self.set_ramp(seat, events);
                }
            }
            if input.b && !self.crew[seat].held_b {
                self.set_fan_channel(seat, events);
            }
            self.gun(seat, input, events);
            self.switch(seat, input, events);
            self.throw(seat, input, events);
            self.throw_chute(seat, input, events);
            self.detonate(seat, input, events);
        }
        self.plunger_flies(seat, events);
    }

    /// A limp player's ragdoll follows the capsule, laid afresh at each limp,
    /// and a standing player's gait follows the ground the capsule covers,
    /// from still each time they stand again.
    fn decorate(&self, seat: usize) {
        let member = &self.crew[seat];
        let player = self.player(seat);
        let going = self.player_turn(seat).inverse().apply(vec3(player.vel.x, player.vel.y, 0.0));
        member.gait.step(
            self.frame,
            || Gait::STILL,
            |gait| match member.limp {
                0 => gait.step(going.ground(), &self.tuning),
                _ => *gait = Gait::STILL,
            },
        );
        let (gravity, limp, limp_at) = (self.tuning.gravity, member.limp, member.limp_at);
        let ship = self.ship;
        let pose = self.pose(seat);
        member.ragdoll.step(
            self.frame,
            || Ragdoll::laid(gravity, limp_at, pose, ship),
            |ragdoll| match limp {
                0 => {}
                _ if ragdoll.laid_for == limp_at => ragdoll.follow(pose),
                _ => *ragdoll = Ragdoll::laid(gravity, limp_at, pose, ship),
            },
        );
    }
}

impl Game for World {
    const NAME: &'static str = "landho";
    const TITLE: &'static str = "Land Ho!";
    const ICON: Option<&'static [u8]> = Some(include_bytes!("../icon.png"));

    const CANVAS_SIZE: (u32, u32) = CANVAS_SIZE;

    /// A biplane that tows a banner for each row ([`menu`]).
    const MENU: MenuLook = menu::LOOK;

    /// The window draws the scene on the GPU, at its own size (the engine's A192).
    const GPU_SCENE: bool = true;

    /// Mouse look (the engine's A166, decision 3): the window holds the mouse,
    /// and each step's input has how far it moved.
    const LOOK: bool = true;

    /// The gun's two clicks, as actions (the engine's A180), so a pad has
    /// them on its triggers and a player may bind them elsewhere: `fire`
    /// shoots and reels, `tie` ties the line across; and `throw`, which
    /// throws a grenade. Add a new one at the end, so old scripts and replays
    /// mean what they meant.
    const ACTIONS: &'static [Action] = &[
        Action::new("fire", "Shoot and reel")
            .key(Bind::MouseLeft)
            .pad(Bind::PadRT),
        Action::new("tie", "Tie across")
            .key(Bind::MouseRight)
            .pad(Bind::PadLT),
        Action::new("throw", "Throw a grenade")
            .key(Bind::G)
            .pad(Bind::PadRB),
        Action::new("chute", "Throw a parachute")
            .key(Bind::C)
            .pad(Bind::PadLB),
        Action::new("detonate", "Click the detonator")
            .key(Bind::F)
            .pad(Bind::PadNorth),
        Action::new("material", "Rope, chain or band")
            .key(Bind::R)
            .pad(Bind::PadWest),
    ];

    /// A crew of up to six (decision 7), in a rollback match through the
    /// engine's hub (A128, A140): a host may start with fewer, and the seats
    /// past them are away. A friend of a player in it may join it running
    /// (A142), and comes on the deck at the next round's prep (decision 8).
    const PLAYERS: u32 = SEATS as u32;
    const NETCODE: Netcode = Netcode::Rollback;
    const JOIN_RUNNING: Joining = Joining::Friends;

    /// Every file in `assets/`, by its path from that folder, embedded with
    /// `include_bytes!`. A test fails on a file there that this list leaves
    /// out.
    const ASSETS: &'static [AssetFile<'static>] = &[
        AssetFile {
            name: "palette.txt",
            bytes: include_bytes!("../assets/palette.txt"),
        },
        AssetFile {
            name: "planes.mesh",
            bytes: include_bytes!("../assets/planes.mesh"),
        },
        AssetFile {
            name: "heli.mesh",
            bytes: include_bytes!("../assets/heli.mesh"),
        },
        AssetFile {
            name: "gear.mesh",
            bytes: include_bytes!("../assets/gear.mesh"),
        },
        AssetFile {
            name: "ship.mesh",
            bytes: include_bytes!("../assets/ship.mesh"),
        },
        AssetFile {
            name: "sounds.toml",
            bytes: include_bytes!("../assets/sounds.toml"),
        },
        AssetFile {
            name: "incoming.wav",
            bytes: include_bytes!("../assets/incoming.wav"),
        },
        AssetFile {
            name: "under.wav",
            bytes: include_bytes!("../assets/under.wav"),
        },
        AssetFile {
            name: "gulls.wav",
            bytes: include_bytes!("../assets/gulls.wav"),
        },
    ];

    type Tuning = Tuning;
    type Event = Event;
    type Frame = DrawList;

    /// The only chance on the deck is a bent hook's, from the seed. The
    /// first seat's player is on the deck from frame 0; the others come on in
    /// the first step, if they play.
    fn new(seed: u64, tuning: Tuning) -> Self {
        assert!(
            STARTS.contains(&tuning.start.as_str()),
            "start = {:?}: the starts are {STARTS:?}",
            tuning.start
        );
        let mut physics = World::build(&tuning);
        physics.step();
        let phase = if tuning.start == "deck" {
            Phase::Waiting
        } else {
            Phase::Prep
        };
        let mut crew: Vec<Member> = (0..SEATS).map(|_| Member::empty()).collect();
        crew[0].here = true;
        let hangar = tuning.start == "hangar";
        let start_rows = tuning.start_rows;
        let mut world = World {
            rng: Rng::new(seed),
            tuning,
            physics,
            frame: 0,
            crew,
            ties: Vec::new(),
            strain: Vec::new(),
            phase,
            phase_frames: 0,
            plane_vel: Vec3::ZERO,
            damage: 0.0,
            still: 0,
            crumpled: false,
            ship: Ship::Carrier,
            rows: start_rows,
            detonator: false,
            fittings: Fittings::default(),
            strands: Vec::new(),
            materials: Vec::new(),
            burning: false,
            radio: Radio::default(),
            round: 1,
            money: 0,
            lost: 0,
            cable: 0,
            outcome: None,
            goods: Vec::new(),
            orders: Vec::new(),
            supply: None,
            blasts: Vec::new(),
            wires: Vec::new(),
            nets: Vec::new(),
            chutes: Vec::new(),
            done: Done::default(),
        }
        .with_start_money();
        world.clear_fittings(&mut Vec::new());
        let ship = world.tuning.ship_of(world.round);
        world.move_to(ship, &mut Vec::new());
        // The hangar stands on the supercarrier, which has room for the jets.
        if hangar {
            world.move_to(Ship::Supercarrier, &mut Vec::new());
            let every = world.ship.ring_rows().len() as u32;
            world.set_rows(every);
            world.physics.step();
        }
        world
    }

    /// A game of one player: the first seat, and no one in the others.
    fn step(&mut self, input: &Input, events: &mut Vec<Event>) {
        let mut inputs = [Input::AWAY; SEATS];
        inputs[0] = *input;
        self.step_players(&inputs, events);
    }

    /// Every seat alike, in seat order at each stage, so no one's move of a
    /// frame is seen first: who comes and goes, every view turned, every
    /// player's buttons, every walk, the physics, then what it did to each.
    fn step_players(&mut self, inputs: &[Input], events: &mut Vec<Event>) {
        self.frame += 1;
        let first = events.len();
        self.comings_and_goings(inputs, events);
        let input = |seat: usize| inputs.get(seat).copied().unwrap_or(Input::AWAY);
        self.fittings.spray = None;
        let seats: Vec<usize> = self.seats().collect();
        for &seat in &seats {
            self.look(seat, &input(seat));
        }
        for &seat in &seats {
            self.act(seat, &input(seat), events);
        }
        for &seat in &seats {
            self.walk(seat, &input(seat));
        }
        for &seat in &seats {
            self.swim(seat);
            self.swing(seat);
            self.glide(seat, &input(seat));
        }
        self.steady_sling(events);
        self.work_mounts(events);
        self.stretch_bands(events);
        if self.phase == Phase::Catch {
            self.brake_wires(events);
        }
        self.snap_poles(events);
        self.knock_ramps(events);
        self.blow_fans();
        self.drag_chutes(events);

        let hits = self.physics.step();

        for &seat in &seats {
            self.plunger_lands(seat, &hits, events);
        }
        self.stick_chutes(&hits, events);
        let physics = &self.physics;
        self.ties.retain(|id| physics.joint(*id).is_some());
        self.pop_strained(&seats, events);
        self.wear_lines(events);
        for &seat in &seats {
            self.knocks(seat, &hits, events);
        }
        for &seat in &seats {
            self.hold_or_fall(seat, events);
            self.land(seat, events);
            self.steady(seat);
        }
        self.tend_mounts(events);
        self.run_round(events);
        self.tend_goods(events);
        self.tend_nets();
        for &seat in &seats {
            self.gather(seat, events);
        }
        self.burn_fuses(events);
        self.fly_supply(events);
        self.close_shops();
        for &seat in &seats {
            self.overboard(seat, events);
            self.fly_heli(seat, events);
            self.crew[seat].player_vel = self.player(seat).vel;
        }
        // A parachute goes with what it was stuck to.
        let physics = &self.physics;
        self.chutes.retain(|chute| physics.body(chute.to).is_some());
        self.burn(events);
        self.remark(events.get(first..).unwrap_or_default());
        // The decoration, last.
        for &seat in &seats {
            self.decorate(seat);
        }
    }

    fn draw(&self, d: &mut DrawList) {
        self.draw_seat(0, d);
    }

    /// What seat `seat` sees: the deck from behind their shoulder, or from
    /// their start while they wait to come on, and their own HUD.
    fn draw_seat(&self, seat: u32, d: &mut DrawList) {
        let seat = (seat as usize).min(SEATS - 1);
        self.draw_scene(seat, d);
        d.finish().graded(GRADE);
        self.draw_hud(seat, d);
    }

    fn draw_menu(&self, seat: u32, menu: &MenuView, d: &mut DrawList) {
        menu::draw(self, seat, menu, d);
    }

    fn sound(event: &Event) -> Option<&'static str> {
        Self::sound_seat(event, 0)
    }

    /// What an event plays in seat `seat`'s window ([`sound::of`]): every
    /// seat hears the deck alike, but for what only its own player need
    /// hear, a plunger that missed or came off.
    fn sound_seat(event: &Event, seat: u32) -> Option<&'static str> {
        sound::of(event, seat)
    }

    /// The sounds that last, as seat `seat` hears them ([`sound::voices`]):
    /// the sea, the plane's engine, a helicopter's rotor, a limp player
    /// scraping along the deck, steps and a gun's reel, each by where it is
    /// from the seat's head.
    fn voices(&self, seat: u32, voices: &mut Voices) {
        sound::voices(self, seat as usize, voices);
    }

    fn set_tuning(&mut self, tuning: Tuning) {
        self.physics.set_gravity(vec3(0.0, 0.0, -tuning.gravity));
        // The ship is the crew's choice by now.
        let ship = self.tuning.ship;
        self.tuning = Tuning { ship, ..tuning };
    }

    /// No body's place or turn is not finite; for each seat, the body is
    /// there when the player is on the deck and only then, the rope is there
    /// when it is tied and only then, the chain and the plunger are as the
    /// state says, the player is held upright when not limp and only then,
    /// and the view's angles are in their ranges; the ties are as listed, the
    /// plane is there in the phases that have one, and the damage is in its
    /// range.
    fn check_invariants(&self) -> Result<(), String> {
        for body in self.physics.bodies() {
            if !(body.pos.is_finite() && body.turn.is_finite()) {
                return Err(format!(
                    "body {} is at {:?} turned {:?}",
                    body.id, body.pos, body.turn
                ));
            }
        }
        if self.crew.len() != SEATS {
            return Err(format!("{} seats, not {SEATS}", self.crew.len()));
        }
        for (seat, member) in self.crew.iter().enumerate() {
            self.check_seat(seat, member)?;
        }
        let joined = TIE_IDS.filter(|id| self.physics.joint(*id).is_some()).count();
        let listed = self.ties.iter().all(|id| TIE_IDS.contains(id));
        if !listed || joined != self.ties.len() || self.ties.len() > TIES as usize {
            return Err(format!(
                "the ties are {:?} and {joined} of their joints are there",
                self.ties
            ));
        }
        let wants_plane = match self.phase {
            Phase::Waiting | Phase::Prep => false,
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
        if !self.wires.is_empty() && !(self.plane().is_some() && matches!(self.phase, Phase::Catch | Phase::Results)) {
            return Err(format!("{} wires are snagged in {:?} with no plane", self.wires.len(), self.phase));
        }
        if !(0.0..=1.0).contains(&self.damage) {
            return Err(format!("the plane's damage is {}", self.damage));
        }
        if self.lost > LIVES {
            return Err(format!("{} planes lost, more than {LIVES}", self.lost));
        }
        self.check_supplies()?;
        self.check_chutes()?;
        self.check_fittings()?;
        self.check_strands()?;
        Ok(())
    }

    /// The rope tied, a player limp, knocked flat and tripped, the plunger
    /// shot, stuck and tied across, a plane caught and one lost.
    fn goals(&self, goals: &mut Goals) {
        goals.reach("tied", self.done.tied);
        goals.reach("limp", self.done.limp);
        goals.reach("knocked", self.done.knocked);
        goals.reach("tripped", self.done.tripped);
        goals.reach("shot", self.done.shot);
        goals.reach("stuck", self.done.stuck);
        goals.reach("tied_across", self.done.tied_across);
        goals.reach("popped", self.done.popped);
        goals.reach("caught", self.done.caught);
        goals.reach("lost", self.done.lost);
        goals.reach("started", self.done.started);
        goals.reach("fell", self.done.fell);
        goals.reach("rescued", self.done.rescued);
        goals.reach("bought", self.done.bought);
        goals.reach("delivered", self.done.delivered);
        goals.reach("threw", self.done.threw);
        goals.reach("pulsed", self.done.pulsed);
        goals.reach("snagged", self.done.snagged);
        goals.reach("parted", self.done.parted);
        goals.reach("chute_opened", self.done.chute_opened);
        goals.reach("detonated", self.done.detonated);
        goals.reach("ramped", self.done.ramped);
        goals.reach("harpooned", self.done.harpooned);
        goals.reach("foamed", self.done.foamed);
        goals.reach("slipped", self.done.slipped);
        goals.reach("saved", self.done.saved);
        goals.reach("fire_out", self.done.fire_out);
        goals.reach("hook_slipped", self.done.hook_slipped);
        goals.reach("snapped", self.done.snapped);
    }

    /// The first seat's cell, the phase, whether its rope is tied, and
    /// whether its player is limp.
    fn place(&self, place: &mut Place) {
        let Some(player) = self.physics.body(PLAYER) else {
            return;
        };
        let pos = player.pos;
        place.key("x", (pos.x / 32.0) as i32);
        place.key("y", (pos.y / 32.0) as i32);
        place.key("phase", self.phase as i32);
        place.key("tied", self.crew[0].tied);
        place.key("limp", self.crew[0].limp > 0);
        place.at(pos.x as i32, (pos.y + self.ship.width() / 2.0) as i32);
    }

    /// A walk: a turn of the view, then one or two arrows held for a while,
    /// sometimes with `a`, or a shot, a reel, a drop, a tie across, a throw
    /// of a grenade or a parachute, or a click of the detonator.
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
        let gun = match rng.range_i32(0, 11) {
            0 => "fire ".to_string(),
            1 => format!("fire:{} ", rng.range_i32(30, 90)),
            2 => "b ".to_string(),
            3 => "tie ".to_string(),
            4 => "throw ".to_string(),
            5 => "chute ".to_string(),
            6 => "detonate ".to_string(),
            7 => "material ".to_string(),
            _ => String::new(),
        };
        let script = format!("~{turn},{tilt}:5 {tie}{gun}{held}:{frames}");
        let script = Script::parse_for::<World>(&script)
            .unwrap_or_else(|error| panic!("a walk is a script: {error:?}"));
        Some(Move::new(script).rest(30))
    }

    /// The first seat's player nearly still.
    fn at_rest(&self) -> bool {
        self.physics.body(PLAYER).is_none_or(|player| player.vel.length() < 2.0)
    }
}

impl World {
    /// The invariants of one seat, for [`World::check_invariants`].
    fn check_seat(&self, seat: usize, member: &Member) -> Result<(), String> {
        let body = self.physics.body(player_id(seat));
        if body.is_some() != member.here {
            return Err(format!(
                "seat {seat} is on the deck is {} and its body is there is {}",
                member.here,
                body.is_some()
            ));
        }
        let line = self.physics.joint(line_id(seat));
        let tied_to = line.map(|line| (line.a, line.b));
        if tied_to != member.tied.then_some((player_id(seat), Some(PLANE))) {
            return Err(format!(
                "seat {seat}'s rope is tied is {} and the joint is {line:?}",
                member.tied
            ));
        }
        let links = (link_ids(seat)).filter(|id| self.physics.body(*id).is_some()).count();
        if links != if member.chain { LINKS as usize } else { 0 } || (member.tied && !member.chain)
        {
            return Err(format!(
                "seat {seat} has {links} links with the chain there {} and tied {}",
                member.chain, member.tied
            ));
        }
        let joints = (
            self.physics.body(plunger_id(seat)).is_some(),
            self.physics.joint(plunger_stick_id(seat)).is_some(),
            self.physics.joint(plunger_line_id(seat)).is_some(),
            self.physics.body(tail_id(seat)).is_some(),
        );
        let wanted = match member.plunger {
            Plunger::Held => (false, false, false, false),
            Plunger::Flying { .. } => (true, false, false, false),
            Plunger::Stuck { .. } => (true, true, true, false),
            Plunger::Crossing { .. } => (true, true, true, true),
        };
        if joints != wanted {
            return Err(format!(
                "seat {seat}'s plunger is {:?} with its body, weld, line and other end there \
                 {joints:?}",
                member.plunger
            ));
        }
        if let Some(body) = body
            && body.upright != (member.limp == 0)
        {
            return Err(format!(
                "seat {seat} is limp for {} frames and upright is {}",
                member.limp, body.upright
            ));
        }
        if let Some(body) = body
            && member.limp == 0
            && !straight(body.turn)
        {
            return Err(format!("seat {seat} is on their feet and their body lies turned {:?}", body.turn));
        }
        if member.canopy > 0 && (member.limp == 0 || member.rescuing()) {
            return Err(format!("seat {seat} has a canopy over them on their feet or in the sea"));
        }
        self.check_rescue(seat, member)?;
        if !member.here && (member.limp > 0 || member.tied) {
            return Err(format!("seat {seat} is off the deck and limp or tied"));
        }
        if member.shop.is_some() && !self.can_shop(seat) {
            return Err(format!("seat {seat} has the shop open and cannot shop"));
        }
        if member.shop.is_some_and(|row| row as usize >= Item::ALL.len()) {
            return Err(format!("seat {seat}'s row of the shop is {:?}", member.shop));
        }
        if !(-PI..=PI).contains(&member.heading) {
            return Err(format!(
                "seat {seat}'s heading is {}, outside -pi to pi",
                member.heading
            ));
        }
        if !(-self.tuning.tilt_up..=self.tuning.tilt_down).contains(&member.tilt) {
            return Err(format!("seat {seat}'s view's tilt is {}", member.tilt));
        }
        Ok(())
    }
}
