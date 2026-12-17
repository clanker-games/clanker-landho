# Land Ho!

A game on Clanker Engine, a 2D engine in Rust made for AI agents: everything is code or plain data, and every frame can be run, read, drawn and checked headless. Its first milestone is built (decision 9 in docs/design.md): one deck, one box of a plane, one player who ties a rope to it, goes limp and is dragged, and a payout. The owner found being dragged funny, and decision 1's chain of links and decision 2's ragdoll are built over it ("After the first milestone, as built" there), and the plunger gun's first two uses with a reticle ("The plunger gun, its first two uses, as built").

The game is a co-op physics game for two to six players who stop landing planes on a carrier's deck with ropes, a plunger gun and their own bodies, in 3D. [docs/design.md](docs/design.md) is what the owner wants it to be, what the engine gives and lacks for it, and the decisions still open: read it before anything is built, and build nothing an open decision covers until the owner has answered it.

## Tools

- Clanker Engine, at `../clanker-engine`, used by path. Its guide, `../clanker-engine/docs/guide.md`, is how to make a game with it: read it first. The reference docs it links, and the source of its crates, are there too. Nothing else in that repository is about making a game.
- `cargo sim`, `cargo play` and `cargo ship`, the engine's tools for this game, in `tools/`.
- Rust 1.99.0, pinned by `rust-toolchain.toml`.
- No other crates in the game: a test fails if `[dependencies]` holds anything but `engine`, `serde` and `physics` with its `3d` feature, the engine's rigid bodies in 3D ("Bodies in 3D" in the guide, and `../clanker-engine/docs/physics.md`).

## The project

- The canvas is 640×360, a scene in 3D (the guide's "Scenes"). The window scales it ×2, and screenshots ×1 unless `--scale` says otherwise.
- The origin is top-left, +x is right, +y is down. Units are pixels and seconds.
- The game steps at a fixed 60 Hz. Frame 0 is the state after `new`, frame N the state after N steps.
- `src/lib.rs` is the game, a `World` that implements the engine's `Game`, whose `NAME` is `landho` and `TITLE` `Land Ho!`: the deck, the plane's approach and catch, the rope and the chain of links over it, the plunger gun and its reticle, going limp, damage and pay. `src/ragdoll.rs` is the player as drawn, a figure standing and a ragdoll lying limp, a decoration (the engine's `Decor`) that nothing reads. `tuning.toml` holds every number a person tunes, each with a comment. `assets/palette.txt` is the palette, six ramps of five and the sky; it holds 31 colors of the 32 a palette may, so a new material takes a ramp that is there.
- The scene is drawn by its light ("The scene's light, as built" in docs/design.md, and the guide's "Scenes"): `d.scene(camera)` with `.light(LIGHT)`, `.shadows()`, `.soft()`, `.tint()`, `.haze()` and `.sky()`. A thing drawn in the scene takes the middle color of a ramp, so the light has two steps either way, and casts a shadow unless it says `.no_shadow()`, as the sea does. The shadows' reach and the haze's start, end and most are in `tuning.toml`.
- The buttons are `left`, `right`, `up`, `down`, `a`, `b` and `start`. In the window: arrows or WASD, Space or Z for `a`, X for `b`, Enter for `start`. Game code reads `Input`, never keys. Name a button in the game's text as `{a}`, `{b}` or `{start}`, never as a key, so a player on a gamepad reads its own buttons; a line of what the buttons do is the engine's `HintBar` ("Teaching the controls" in the engine's docs/guide.md). A tutorial is the engine's `Lesson` steps and `Lessons` in the state ("Lessons" there), never hand-made flags.
- The mouse is read only by a game that sets `Game::POINTER`: then `Input` has the left, right and middle buttons and the pointer in canvas pixels, and scripts write it as `mouse_left@120,40`. A game that turns its view with the mouse sets `Game::LOOK` instead, never both: the window holds the mouse, `input.look` is how far it moved in the step, there is no pointer, and scripts write a move as `~dx,dy`. This game is one of those (docs/design.md, decision 3): the mouse turns and tilts a camera behind the player's shoulder, and the arrows walk the way the view faces. A left click shoots the plunger where the reticle looks and holding it reels in; right click is kept for the gun's tie across. The guide has the rest.
- `tests/dependencies.rs` checks the dependencies, `tests/world.rs` the assets folder and what the picture shows, with the sky, the haze on the far sea and the shadows on the deck, `tests/round.rs` a round: a plane no one ties is lost, a player who ties on is yanked limp and the plane is caught and pays, letting go, standing again, a knock, the phases, three lost planes ending the run, the tie window and a player who cannot tow the plane back; `tests/chain.rs` the chain: laid, lying on the deck, how far it stretches, trailing after a let go, and tripping; `tests/ragdoll.rs` the figure and the ragdoll; and `tests/plunger.rs` the reticle's lock, a shot that sticks where it looked, reeling in, dropping, a miss, and a plunger that catches the plane.
- `Cargo.toml` pins the engine's commit in `[workspace.metadata.engine] rev`, and `.github/workflows/ship.yml` builds the game on GitHub for Windows, Linux and the browser from it.
- `NOTES.md` is what changed for the players, which each release carries and the launcher and the games page show: a draft under `# Next`, then each release's notes, newest first. The guide's "Release notes" has its shape.

## Working rules

- Change only this folder. The engine is read-only.
- Check the engine's API against its guide and source, not memory.
- Ground drawn by `ground` lines starts from one main tone that covers about three quarters of each kind, as the guide's "Ground" shows: `JOO` or `JOa`, not `JO`, which splits it half and half and reads as camouflage.
- Write tests with the code. A feature without a headless test is not finished.
- Keep tool output short by default, because it lands in an agent's context. Write full dumps to files.
- `cargo test` and `cargo lint` both pass when the work is done.
- A change a player would notice adds its line under `# Next` in `NOTES.md`, in the player's words, in the commit that makes it. Before a release is tagged, `cargo ship notes TAG` makes the draft that tag's notes: commit it, then tag.

## Environment

- Windows 11. The default shell is PowerShell.
- The folder is a git repository on branch `main`.

## Commands

- `cargo test`: every test of the game.
- `cargo lint`: clippy on the game and its tools with warnings as errors. It enforces the bans that keep game code deterministic.
- `cargo sim run --input "wait:430 a wait:400"`: run a script headless; this one ties the rope as the plane passes the player, at frame 431, and is dragged until the plane is caught. `~dx,dy` moves the mouse: `~1047,0:1` turns the player half round. It prints the frames and the hash, and writes the state, the events and the replay in `out/sim`. `--get PATH` prints one field of the end state, `--events all` the events.
- `cargo sim run --input "right:40" --shot end`: the same with a ×2 PNG of the end frame in `out/sim`. `--sheet every:10` puts up to 16 frames on one sheet, and `--pick X,Y` names every draw command that wrote that pixel.
- `cargo play`: the window, to play. R resets, F12 bookmarks the frame on screen, Esc quits. It applies edits to `tuning.toml` and the asset files as they are saved. An agent that opens it gives it `--out out/test/NAME`.
- Saving: when the game first saves, set `const SLOTS: u32 = 3;` and give `fn summary`, so the shipped player opens on a title screen with `Continue`, `New game`, `Load` and `Delete` (the engine's A147, "Save slots and the title screen" in its guide).
- `cargo sim assets` draws every sprite and map on one sheet, `cargo sim sound NAME` writes a sound as a WAV and a picture, `cargo sim check` and `cargo sim fuzz` check runs, and `cargo sim search` finds input that reaches a goal. `cargo sim run --help` lists every flag, and the guide has the rest.
- `cargo ship`: the game for people without Rust, in `out/ship`: a zip for this machine and a zip of the web page for itch.io. `cargo ship serve` plays the web page on localhost, and `cargo ship pin` pins the engine's commit for CI. The guide's "Shipping" has the rest.
- `python ../clanker-engine/scripts/sound_pick.py "a big dog barking once" --animal dog`: an animal's sound, cut from the engine's library of recordings that are free to use and ordered by the ear; `open` gives the owner a page to click each clip and pick one; `take CLIP ASSET` puts one in the game with its credit in `CREDITS.txt`, which `cargo ship` ships. An animal is a recording, never layers or sfxr. The guide's "Sound" has the rest.
