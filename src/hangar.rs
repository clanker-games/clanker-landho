//! The hangar, the start `start = "hangar"` of `tuning.toml`: every solid of
//! the game stood on the deck ahead of the player, to walk about and look at.
//! No plane comes. It is drawn only: nothing here is a body, so the player
//! walks through all of it.
//!
//! `cargo sim run --set start=hangar --input "wait:30" --shot end` is the
//! picture, and `cargo play` with that line in `tuning.toml` the walk.

use std::f32::consts::PI;

use engine::prelude::*;
use engine::trig;

use crate::models::{
    ANCHOR_RING, CRATE_TOP, FAN_FRAMES, PLANES, PROP_FRAMES, ROTOR_FRAMES, SLING_AT, draw_fan,
    draw_foam_cannon, draw_harpoon, draw_heli, draw_plane, draw_plunger, spin,
};
use crate::draw_line;

/// Where the helicopter hovers, its origin, and how far under it its crate
/// is slung.
pub const HELI: Vec3 = vec3(300.0, 16.0, 84.0);
const SLUNG: f32 = 44.0;

/// The planes, each where its wheels stand, and the turn it is parked at: the
/// four small ones ahead of the player at the start, astern, the three large
/// ones behind them, toward the bow, and the two jets past the carrier's bow,
/// on the supercarrier's longer deck, where the hangar is.
const PARKED: [(Vec3, f32); 14] = [
    (vec3(330.0, -78.0, 0.0), 0.5),
    (vec3(214.0, 92.0, 0.0), -0.45),
    (vec3(196.0, -84.0, 0.0), 0.4),
    (vec3(96.0, 10.0, 0.0), 0.15),
    (vec3(640.0, -50.0, 0.0), -0.35),
    (vec3(860.0, -40.0, 0.0), 0.2),
    (vec3(1080.0, 10.0, 0.0), PI - 0.1),
    (vec3(1380.0, -100.0, 0.0), 0.2),
    (vec3(1630.0, 70.0, 0.0), PI - 0.12),
    // The five old ones, down the port side, and the heavy one by the bow.
    (vec3(230.0, -200.0, 0.0), 0.6),
    (vec3(350.0, -200.0, 0.0), 0.6),
    (vec3(470.0, -200.0, 0.0), 0.6),
    (vec3(600.0, -200.0, 0.0), 0.6),
    (vec3(1130.0, -190.0, 0.0), 0.1),
];

/// Everything of the hangar, at step `frame`.
pub fn draw(d: &mut DrawList, frame: u32) {
    // The planes: the biplane's propeller turning, the others' still.
    let turning = [spin(frame, PROP_FRAMES), 0.6, 0.3, 0.4, 0.2, 0.9, 0.5, 0.1, 0.7, 0.2, 0.5, 0.8, 0.3, 0.6];
    for (index, model) in PLANES.iter().enumerate() {
        let (at, heading) = PARKED[index];
        let pos = at + vec3(0.0, 0.0, model.size.z / 2.0);
        draw_plane(d, model, pos, Turn3::about_z(heading), turning[index], 100 + index as u32);
    }

    // The helicopter, hovering with a crate on its sling.
    let bob = trig::sin(spin(frame, 180)) * 3.0;
    let heli = HELI + vec3(0.0, 0.0, bob);
    draw_heli(d, heli, 0.45, spin(frame, ROTOR_FRAMES), 0);
    let slung = heli - vec3(0.0, 0.0, SLUNG);
    d.solid("crate", slung).turn(0.4).tag("crate", 0);
    draw_line(d, heli + SLING_AT, slung + CRATE_TOP, "sling", 0);

    // A crate come down under its parachute.
    let landed = vec3(340.0, 112.0, 0.0);
    d.solid("crate", landed).turn(-0.3).tag("crate", 1);
    d.solid("chute", landed + CRATE_TOP).tag("chute", 0);

    // The ship's fittings and the larger tools, in a row across the deck: an
    // anchor for two to drag, a ramp, a fan, an anchor on a line to a winch
    // post, a mounted harpoon and a crate.
    d.solid("anchor", vec3(424.0, -112.0, 0.0)).turn(0.9).scale(2.0).tag("anchor", 1);
    d.solid("ramp", vec3(420.0, -66.0, 0.0)).tag("ramp", 0);
    draw_fan(d, vec3(424.0, -24.0, 0.0), 0.3, spin(frame, FAN_FRAMES), 0);
    let anchor = vec3(426.0, 6.0, 0.0);
    d.solid("anchor", anchor).turn(1.2).tag("anchor", 0);
    let bollard = vec3(430.0, 34.0, 0.0);
    d.solid("bollard", bollard).tag("bollard", 0);
    draw_line(d, anchor + ANCHOR_RING, bollard + vec3(0.0, 0.0, 6.0), "sling", 1);
    draw_harpoon(d, vec3(426.0, 76.0, 0.0), vec3(-1.0, -0.4, 0.25), 0);
    draw_foam_cannon(d, vec3(470.0, 84.0, 0.0), vec3(-1.0, 0.3, 0.2), 0);
    d.solid("crate", vec3(424.0, 110.0, 0.0)).turn(0.2).tag("crate", 2);
    // The small things, nearest: a parachute's pack, a grenade and a plunger.
    d.solid("chute_pack", vec3(474.0, 22.0, 5.0)).turn(0.5).tag("chute_pack", 0);
    d.solid("grenade", vec3(474.0, 34.0, 3.6)).tag("grenade", 0);
    draw_plunger(d, vec3(474.0, 46.0, 0.0), vec3(0.0, 0.0, -1.0), "plunger", 9000);
}
