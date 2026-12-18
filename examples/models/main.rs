//! Writes the game's solids, `assets/*.mesh`, from the parts in this folder:
//! `cargo run -q --example models`. No mesh file is edited by hand; a test,
//! `tests/models.rs`, fails when a file is not what this gives.

mod build;
mod files;
mod gear;
mod heli;
mod planes;
mod ship;

use std::path::Path;

fn main() {
    for (name, text) in files::files() {
        let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("assets").join(name);
        if let Err(error) = std::fs::write(&path, &text) {
            eprintln!("{}: {error}", path.display());
            std::process::exit(1);
        }
        println!("{name}: {} solids, {} lines", text.matches("\nsolid ").count(), text.lines().count());
    }
}
