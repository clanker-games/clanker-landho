//! The solids of `assets/*.mesh` as the game uses them: the box each plane's
//! body is and where its hook and propeller are, where a part that turns sits
//! on what carries it, and how each thing of several solids is drawn.
//!
//! The mesh files are written by `cargo run -q --example models` from
//! `examples/models`, and `tests/models.rs` holds these numbers to them.

use std::f32::consts::{PI, TAU};

use engine::prelude::*;
use engine::trig;

use crate::{DARK, HORIZON, PAINT, PLANE_RED, STEEL};

const AHEAD: Vec3 = vec3(1.0, 0.0, 0.0);
const ASIDE: Vec3 = vec3(0.0, 1.0, 0.0);

/// A plane: its solid, which faces +x with its origin at the middle of the
/// box its body is, the solid that casts its shadow, the box, where its
/// landing hook is from that middle, its propellers' solid and where each
/// is, on the nose or on the wings, its wings, which are a body of their own
/// welded to the box, and its trim, a solid of markings drawn over it, if it
/// has one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct PlaneModel {
    pub name: &'static str,
    pub shadow: &'static str,
    pub size: Vec3,
    pub hook: Vec3,
    pub prop: &'static str,
    pub props: &'static [Vec3],
    pub wings: &'static [WingRing],
    pub trim: Option<&'static str>,
    /// Whether it has a landing hook that snags an arresting wire and that a
    /// line clips onto. One with none is tied to at the same place on its
    /// tail, `hook`, where a line holds by suction alone.
    pub hooked: bool,
}

/// A cut across a wing as `examples/models` lofts it: `y` along the span,
/// its leading edge at `lead`, `chord` long toward the tail, its middle at
/// height `z` and `thick` at its thickest.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WingRing {
    pub y: f32,
    pub lead: f32,
    pub chord: f32,
    pub z: f32,
    pub thick: f32,
}

const fn ring(y: f32, lead: f32, chord: f32, z: f32, thick: f32) -> WingRing {
    WingRing {
        y,
        lead,
        chord,
        z,
        thick,
    }
}

impl PlaneModel {
    /// The corners of the box round each of its wings' cuts, from the middle
    /// of the plane's box: the points whose convex hull is the body of its
    /// wings, which reaches from tip to tip and, on a biplane, fills the bay
    /// between the two wings.
    pub fn wing_points(&self) -> Vec<Vec3> {
        let mut points = Vec::new();
        for ring in self.wings {
            let half = ring.thick / 2.0;
            for x in [ring.lead, ring.lead - ring.chord] {
                for z in [ring.z - half, ring.z + half] {
                    points.push(vec3(x, ring.y, z));
                }
            }
        }
        points
    }
}

/// Round 1's plane, the one the game flies now.
pub const BIPLANE: PlaneModel = PlaneModel {
    name: "biplane",
    shadow: "biplane_shadow",
    size: vec3(96.0, 24.0, 24.0),
    hook: vec3(-46.0, 0.0, -8.0),
    prop: "prop2",
    props: &[vec3(46.0, 0.0, 2.0)],
    wings: &[
        // The lower wing's tips and root, a little raised at the tips.
        ring(-36.0, 22.0, 15.0, -2.5, 2.6),
        ring(0.0, 24.0, 18.0, -4.5, 2.6),
        ring(36.0, 22.0, 15.0, -2.5, 2.6),
        // The upper wing's tips, level and ahead.
        ring(-40.0, 28.0, 19.0, 17.5, 2.6),
        ring(40.0, 28.0, 19.0, 17.5, 2.6),
    ],
    trim: None,
    hooked: true,
};

/// Round 2's prop trainer and round 3's prop fighter.
pub const TRAINER: PlaneModel = PlaneModel {
    name: "trainer",
    shadow: "trainer_shadow",
    size: vec3(112.0, 28.0, 28.0),
    hook: vec3(-54.0, 0.0, -9.0),
    prop: "prop2",
    props: &[vec3(53.0, 0.0, 1.5)],
    wings: &[
        ring(-48.0, 17.0, 14.0, -1.5, 3.2),
        ring(0.0, 23.0, 25.0, -7.0, 3.2),
        ring(48.0, 17.0, 14.0, -1.5, 3.2),
    ],
    trim: None,
    hooked: true,
};
pub const FIGHTER: PlaneModel = PlaneModel {
    name: "fighter",
    shadow: "fighter_shadow",
    size: vec3(128.0, 28.0, 30.0),
    hook: vec3(-61.0, 0.0, -10.0),
    prop: "prop3",
    props: &[vec3(60.0, 0.0, 1.0)],
    wings: &[
        ring(-56.0, 20.0, 12.0, 0.0, 3.2),
        ring(0.0, 31.0, 32.0, -7.0, 3.2),
        ring(56.0, 20.0, 12.0, 0.0, 3.2),
    ],
    trim: None,
    hooked: true,
};
/// Round 4's interceptor, a fighter of no real type: smaller and faster than the
/// prop fighter, its square-tipped wing low enough to knock a player.
pub const INTERCEPTOR: PlaneModel = PlaneModel {
    name: "interceptor",
    shadow: "interceptor_shadow",
    size: vec3(104.0, 26.0, 28.0),
    hook: vec3(-51.0, 0.0, -9.0),
    prop: "prop3",
    props: &[vec3(52.0, 0.0, 1.5)],
    wings: &[
        ring(-54.0, 17.0, 13.0, -1.1, 3.0),
        ring(-48.0, 18.5, 16.5, -1.7, 3.0),
        ring(-38.0, 20.0, 20.5, -2.6, 3.0),
        ring(-22.0, 21.5, 25.5, -4.0, 3.0),
        ring(0.0, 22.0, 30.0, -6.0, 3.0),
        ring(22.0, 21.5, 25.5, -4.0, 3.0),
        ring(38.0, 20.0, 20.5, -2.6, 3.0),
        ring(48.0, 18.5, 16.5, -1.7, 3.0),
        ring(54.0, 17.0, 13.0, -1.1, 3.0),
    ],
    trim: Some("interceptor_trim"),
    hooked: false,
};
/// Round 5's regional turboprop, round 6's cargo plane and round 7's bomber,
/// each noticeably larger than the last, with its engines on its wings. Their
/// wings are high, over the crew's heads; the bomber's reach past the island's
/// side, so it must be stopped short of it.
pub const TURBOPROP: PlaneModel = PlaneModel {
    name: "turboprop",
    shadow: "turboprop_shadow",
    size: vec3(168.0, 30.0, 36.0),
    hook: vec3(-82.0, 0.0, -14.0),
    prop: "prop4",
    props: &[vec3(40.0, -30.0, 12.0), vec3(40.0, 30.0, 12.0)],
    wings: &[
        ring(-88.0, 20.0, 14.0, 16.5, 3.4),
        ring(0.0, 27.0, 24.0, 17.0, 3.4),
        ring(88.0, 20.0, 14.0, 16.5, 3.4),
    ],
    trim: None,
    hooked: true,
};
pub const CARGO: PlaneModel = PlaneModel {
    name: "cargo",
    shadow: "cargo_shadow",
    size: vec3(212.0, 40.0, 46.0),
    hook: vec3(-103.0, 0.0, -16.0),
    prop: "prop4",
    props: &[
        vec3(50.0, -74.0, 17.0),
        vec3(50.0, -36.0, 17.0),
        vec3(50.0, 36.0, 17.0),
        vec3(50.0, 74.0, 17.0),
    ],
    wings: &[
        ring(-100.0, 18.0, 16.0, 21.0, 4.0),
        ring(0.0, 28.0, 34.0, 22.0, 4.0),
        ring(100.0, 18.0, 16.0, 21.0, 4.0),
    ],
    trim: None,
    hooked: true,
};
pub const BOMBER: PlaneModel = PlaneModel {
    name: "bomber",
    shadow: "bomber_shadow",
    size: vec3(236.0, 40.0, 42.0),
    hook: vec3(-113.0, 0.0, -12.0),
    prop: "prop4",
    props: &[
        vec3(60.0, -84.0, 8.0),
        vec3(60.0, -42.0, 8.0),
        vec3(60.0, 42.0, 8.0),
        vec3(60.0, 84.0, 8.0),
    ],
    wings: &[
        ring(-128.0, 16.0, 14.0, 13.0, 5.0),
        ring(0.0, 34.0, 40.0, 12.0, 5.0),
        ring(128.0, 16.0, 14.0, 13.0, 5.0),
    ],
    trim: None,
    hooked: true,
};
/// The supercarrier's planes: round 8's twin-jet airliner and round 9's
/// jumbo jet, longer than the bomber and with swept wings over the crew's
/// heads, the jumbo's wider than the carrier's deck. Their engines are jets:
/// what turns in each is the fan in its mouth.
pub const AIRLINER: PlaneModel = PlaneModel {
    name: "airliner",
    shadow: "airliner_shadow",
    size: vec3(300.0, 44.0, 56.0),
    hook: vec3(-148.0, 0.0, -20.0),
    prop: "jet_fan",
    props: &[vec3(50.0, -60.0, -13.0), vec3(50.0, 60.0, -13.0)],
    wings: &[
        ring(-150.0, -40.0, 16.0, 4.0, 5.0),
        ring(0.0, 44.0, 66.0, -4.0, 5.0),
        ring(150.0, -40.0, 16.0, 4.0, 5.0),
    ],
    trim: None,
    hooked: false,
};
pub const JUMBO: PlaneModel = PlaneModel {
    name: "jumbo",
    shadow: "jumbo_shadow",
    size: vec3(360.0, 56.0, 68.0),
    hook: vec3(-178.0, 0.0, -24.0),
    prop: "jet_fan",
    props: &[
        vec3(4.0, -124.0, -16.0),
        vec3(42.0, -64.0, -16.0),
        vec3(42.0, 64.0, -16.0),
        vec3(4.0, 124.0, -16.0),
    ],
    wings: &[
        ring(-190.0, -70.0, 20.0, 6.0, 6.0),
        ring(0.0, 52.0, 84.0, -4.0, 6.0),
        ring(190.0, -70.0, 20.0, 6.0, 6.0),
    ],
    trim: None,
    hooked: false,
};
/// Five more, each after an old kind of plane and no real type.
/// An open frame after the first planes: a small wing ahead and its two
/// propellers behind its wings.
pub const PUSHER: PlaneModel = PlaneModel {
    name: "pusher",
    shadow: "pusher_shadow",
    size: vec3(92.0, 22.0, 24.0),
    hook: vec3(-44.0, 0.0, -7.0),
    prop: "prop2",
    props: &[vec3(1.0, -17.0, 4.0), vec3(1.0, 17.0, 4.0)],
    wings: &[
        ring(-44.0, 24.0, 18.0, -5.0, 1.8),
        ring(44.0, 24.0, 18.0, -5.0, 1.8),
        ring(-44.0, 24.0, 18.0, 13.0, 1.8),
        ring(44.0, 24.0, 18.0, 13.0, 1.8),
    ],
    trim: None,
    hooked: true,
};
/// A monoplane with a bare frame for a tail.
pub const HOPPER: PlaneModel = PlaneModel {
    name: "hopper",
    shadow: "hopper_shadow",
    size: vec3(92.0, 20.0, 26.0),
    hook: vec3(-44.0, 0.0, -8.0),
    prop: "prop2",
    props: &[vec3(46.0, 0.0, 1.0)],
    wings: &[
        ring(-42.0, 25.0, 15.0, 7.0, 2.0),
        ring(0.0, 28.0, 20.0, 5.0, 2.0),
        ring(42.0, 25.0, 15.0, 7.0, 2.0),
    ],
    trim: None,
    hooked: true,
};
/// A stubby fighter of three wings, the middle one the longest.
pub const TRIPLANE: PlaneModel = PlaneModel {
    name: "triplane",
    shadow: "triplane_shadow",
    size: vec3(88.0, 22.0, 28.0),
    hook: vec3(-42.0, 0.0, -9.0),
    prop: "prop2",
    props: &[vec3(44.0, 0.0, 1.5)],
    wings: &[
        ring(-30.0, 20.0, 14.0, -6.5, 2.4),
        ring(30.0, 20.0, 14.0, -6.5, 2.4),
        ring(-41.0, 22.0, 14.0, 4.5, 2.4),
        ring(41.0, 22.0, 14.0, 4.5, 2.4),
        ring(-34.0, 25.0, 15.0, 17.5, 2.4),
        ring(34.0, 25.0, 15.0, 17.5, 2.4),
    ],
    trim: None,
    hooked: true,
};
/// A long-nosed fighter sold off to race, its scoop on its back.
pub const RACER: PlaneModel = PlaneModel {
    name: "racer",
    shadow: "racer_shadow",
    size: vec3(112.0, 26.0, 28.0),
    hook: vec3(-54.0, 0.0, -9.0),
    prop: "prop3",
    props: &[vec3(55.0, 0.0, 1.5)],
    wings: &[
        ring(-50.0, 13.0, 13.0, -1.0, 3.0),
        ring(0.0, 25.0, 27.0, -7.0, 3.0),
        ring(50.0, 13.0, 13.0, -1.0, 3.0),
    ],
    trim: None,
    hooked: true,
};
/// An old four-engined bomber, between the cargo plane and the bomber, its
/// wing over the crew's heads and just clear of the island.
pub const HEAVY: PlaneModel = PlaneModel {
    name: "heavy",
    shadow: "heavy_shadow",
    size: vec3(222.0, 40.0, 44.0),
    hook: vec3(-107.0, 0.0, -13.0),
    prop: "prop4",
    props: &[vec3(56.0, -74.0, 8.0), vec3(56.0, -38.0, 8.0), vec3(56.0, 38.0, 8.0), vec3(56.0, 74.0, 8.0)],
    wings: &[
        ring(-99.0, 18.0, 17.0, 13.0, 5.0),
        ring(0.0, 32.0, 37.0, 11.0, 5.0),
        ring(99.0, 18.0, 17.0, 13.0, 5.0),
    ],
    trim: None,
    hooked: true,
};
/// Every plane, the last five added after the rest so the hangar's ids of the
/// others stay.
pub const PLANES: [PlaneModel; 14] = [
    BIPLANE, TRAINER, FIGHTER, INTERCEPTOR, TURBOPROP, CARGO, BOMBER, AIRLINER, JUMBO, PUSHER, HOPPER, TRIPLANE, RACER,
    HEAVY,
];

/// On the helicopter, from its origin on the ground under its mast: where its
/// rotor turns, where its tail rotor does, and the hook a load hangs from.
pub const ROTOR_AT: Vec3 = vec3(0.0, 0.0, 43.0);
pub const TAIL_ROTOR_AT: Vec3 = vec3(-97.0, 3.0, 37.0);
pub const SLING_AT: Vec3 = vec3(0.0, 0.0, 3.0);
/// Where a sling or a parachute ties to a crate, from its origin on the ground.
pub const CRATE_TOP: Vec3 = vec3(0.0, 0.0, 18.0);
/// Where a line ties to the anchor, from its origin on the ground.
pub const ANCHOR_RING: Vec3 = vec3(0.0, 0.0, 27.0);
/// Where the fan's blades turn, from its origin on the ground.
pub const FAN_BLADES_AT: Vec3 = vec3(0.0, 0.0, 17.0);
/// Where the harpoon's gun turns on its pedestal.
pub const HARPOON_AT: Vec3 = vec3(0.0, 0.0, 9.0);
/// Where the radar turns, from the island's middle.
pub const RADAR_AT: Vec3 = vec3(14.0, 0.0, 132.0);

/// The frames a propeller, a rotor, a fan and the radar take to turn once.
pub const PROP_FRAMES: u32 = 7;
pub const ROTOR_FRAMES: u32 = 11;
pub const FAN_FRAMES: u32 = 9;
pub const RADAR_FRAMES: u32 = 240;

/// How far a thing that turns once every `frames` has turned at `frame`,
/// from −π to π.
pub fn spin(frame: u32, frames: u32) -> f32 {
    let frames = frames.max(1);
    (frame % frames) as f32 / frames as f32 * TAU - PI
}

/// The turn that takes a solid's +x to the way `toward` points, kept level
/// across. No turn for a `toward` of no length.
pub fn facing(toward: Vec3) -> Turn3 {
    let level = toward.ground().length();
    if !(level > 0.0 || toward.z != 0.0) {
        return Turn3::NONE;
    }
    let heading = if level > 0.0 { toward.ground().angle() } else { 0.0 };
    let pitch = trig::atan2(toward.z, level);
    Turn3::about_z(heading) * Turn3::about(ASIDE, PITCH_UP * pitch)
}

/// The way round y that lifts +x: [`Turn3::about`] turns by the right-hand
/// rule in a scene whose y runs down seen from above.
const PITCH_UP: f32 = -1.0;

/// A plane where its body is, its propeller turned by `spin`.
///
/// The plane as drawn casts no shadow: a shadow costs by the faces of the
/// thing that casts it, at every pixel on the thing or in its shade, and a
/// plane of some 400 faces rolling past the camera took a frame from 6 ms to
/// 34. Its shadow is cast by a solid of some 40 faces drawn inside it, which
/// also shades the plane's own body under its wings.
pub fn draw_plane(d: &mut DrawList, model: &PlaneModel, pos: Vec3, turn: Turn3, spin: f32, id: u32) {
    d.solid(model.shadow, pos).orient(turn).tag("plane", id);
    d.solid(model.name, pos).orient(turn).no_shadow().tag("plane", id);
    if let Some(trim) = model.trim {
        d.solid(trim, pos).orient(turn).no_shadow().tag("plane", id);
    }
    for (index, at) in model.props.iter().enumerate() {
        // Each engine a little out of step with the next.
        let spin = spin + index as f32 * 0.7;
        d.solid(model.prop, pos + turn.apply(*at))
            .orient(turn * Turn3::about(AHEAD, spin))
            .no_shadow()
            .tag("plane", id);
    }
}

/// The helicopter with its origin at `pos`, facing `heading`, its rotors
/// turned by `spin`.
pub fn draw_heli(d: &mut DrawList, pos: Vec3, heading: f32, spin: f32, id: u32) {
    let turn = Turn3::about_z(heading);
    d.solid("heli", pos).orient(turn).tag("heli", id);
    d.solid("rotor", pos + turn.apply(ROTOR_AT))
        .orient(turn * Turn3::about_z(spin))
        .tag("heli", id);
    d.solid("tail_rotor", pos + turn.apply(TAIL_ROTOR_AT))
        .orient(turn * Turn3::about(ASIDE, spin))
        .tag("heli", id);
}

/// A fan standing at `pos`, blowing the way `heading` points, its blades
/// turned by `spin`.
pub fn draw_fan(d: &mut DrawList, pos: Vec3, heading: f32, spin: f32, id: u32) {
    let turn = Turn3::about_z(heading);
    d.solid("fan", pos).orient(turn).tag("fan", id);
    d.solid("fan_blades", pos + FAN_BLADES_AT)
        .orient(turn * Turn3::about(AHEAD, spin))
        .tag("fan", id);
}

/// A mounted harpoon at `pos`, its gun aimed along `toward`.
pub fn draw_harpoon(d: &mut DrawList, pos: Vec3, toward: Vec3, id: u32) {
    d.solid("harpoon_base", pos).tag("harpoon", id);
    d.solid("harpoon", pos + HARPOON_AT)
        .orient(facing(toward))
        .tag("harpoon", id);
}

/// A foam cannon at `pos`, on the harpoon's pedestal, aimed along `toward`.
pub fn draw_foam_cannon(d: &mut DrawList, pos: Vec3, toward: Vec3, id: u32) {
    d.solid("harpoon_base", pos).tag("foam_cannon", id);
    d.solid("foam_cannon", pos + HARPOON_AT)
        .orient(facing(toward))
        .tag("foam_cannon", id);
}

/// The patrol boat's mast, its body's middle at `middle`: the pole, its yard
/// with a lamp at each end, stays to the deck and a radar bar that turns by
/// `spin`.
pub fn draw_mast(d: &mut DrawList, middle: Vec3, spin: f32, id: u32) {
    let foot = vec3(middle.x, middle.y, 0.0);
    let up = |z: f32| foot + vec3(0.0, 0.0, z);
    d.block(up(3.0), vec3(18.0, 18.0, 6.0), DARK).tag("mast", id);
    d.block(up(48.0), vec3(6.0, 6.0, 96.0), HORIZON).tag("mast", id);
    d.block(up(30.0), vec3(6.4, 6.4, 8.0), PLANE_RED).no_shadow().tag("mast", id);
    d.block(up(76.0), vec3(3.0, 44.0, 3.0), STEEL).tag("mast", id);
    for side in [-1.0, 1.0] {
        d.block(up(79.0) + vec3(0.0, 21.0 * side, 0.0), vec3(4.0, 4.0, 4.0), PAINT)
            .no_shadow()
            .tag("mast", id);
    }
    d.block(up(98.0), vec3(3.0, 22.0, 4.0), DARK).turn(spin).tag("mast", id);
}

/// The island, its middle at `middle`, and its radar turned by `spin`.
pub fn draw_island(d: &mut DrawList, middle: Vec3, spin: f32, id: u32) {
    d.solid("island", middle).tag("island", id);
    d.solid("radar", middle + RADAR_AT)
        .orient(Turn3::about_z(spin))
        .tag("island", id);
}

/// A plunger with the middle of its cup's mouth at `at`, the cup facing the
/// way `toward` points.
pub fn draw_plunger(d: &mut DrawList, at: Vec3, toward: Vec3, tag: &'static str, id: u32) {
    d.solid("plunger", at).orient(facing(toward)).tag(tag, id);
}
