//! Every mesh file of the game, by its name in `assets/`, and its text.

use crate::{build, gear, heli, planes, ship};

pub fn files() -> Vec<(&'static str, String)> {
    vec![
        ("planes.mesh", build::file(planes::ABOUT, &planes::solids())),
        ("heli.mesh", build::file(heli::ABOUT, &heli::solids())),
        ("gear.mesh", build::file(gear::ABOUT, &gear::solids())),
        ("ship.mesh", build::file(ship::ABOUT, &ship::solids())),
    ]
}
