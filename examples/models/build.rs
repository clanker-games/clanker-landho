//! A solid built from a few kinds of part and written as the lines of a
//! `*.mesh` file (the engine's guide, "Scenes"): corners at one place are one
//! corner, every part is closed, so the solid is, and no part shares an edge
//! with another, which the engine would count as open.
//!
//! A place is `[x, y, z]` as a scene has it: x the way the thing faces, y to
//! its right, z up.

use engine::trig::sin_cos;

pub type P = [f32; 3];

/// The most a mesh may hold (the engine's rendering.md, "Meshes").
const MOST_CORNERS: usize = 256;
const MOST_TRIANGLES: usize = 512;

pub struct Solid {
    pub name: &'static str,
    /// What it is, where its origin is and how large, as comment lines.
    pub note: &'static str,
    corners: Vec<P>,
    triangles: Vec<([usize; 3], char)>,
}

fn sub(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}

fn add(a: P, b: P) -> P {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}

fn times(a: P, by: f32) -> P {
    [a[0] * by, a[1] * by, a[2] * by]
}

fn cross(a: P, b: P) -> P {
    [
        a[1] * b[2] - a[2] * b[1],
        a[2] * b[0] - a[0] * b[2],
        a[0] * b[1] - a[1] * b[0],
    ]
}

fn length(a: P) -> f32 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

fn unit(a: P) -> P {
    times(a, 1.0 / length(a))
}

/// A number of a file: two places after the point, and no more than it needs.
fn number(value: f32) -> String {
    let hundredths = (value * 100.0).round() as i32;
    let text = format!("{:.2}", hundredths as f32 / 100.0);
    let text = text.trim_end_matches('0').trim_end_matches('.');
    if text == "-0" { "0".to_string() } else { text.to_string() }
}

impl Solid {
    pub fn new(name: &'static str, note: &'static str) -> Solid {
        Solid {
            name,
            note,
            corners: Vec::new(),
            triangles: Vec::new(),
        }
    }

    /// The corner at a place, the one there already if there is one: places
    /// are told apart by their hundredths, as the file writes them.
    fn corner(&mut self, at: P) -> usize {
        let at = at.map(|v| (v * 100.0).round() / 100.0 + 0.0);
        match self.corners.iter().position(|have| *have == at) {
            Some(index) => index,
            None => {
                self.corners.push(at);
                self.corners.len() - 1
            }
        }
    }

    /// One triangle. One with two corners at a place has no area and is left
    /// out: its neighbors meet along the edge it would have been.
    pub fn tri(&mut self, a: P, b: P, c: P, key: char) {
        let corners = [self.corner(a), self.corner(b), self.corner(c)];
        if corners[0] != corners[1] && corners[1] != corners[2] && corners[0] != corners[2] {
            self.triangles.push((corners, key));
        }
    }

    /// Four corners in order round a face.
    pub fn quad(&mut self, a: P, b: P, c: P, d: P, key: char) {
        self.tri(a, b, c, key);
        self.tri(a, c, d, key);
    }

    /// A flat face inside a ring, cut into a strip from side to side, which
    /// keeps its triangles wider than a fan from one corner does.
    pub fn cap(&mut self, ring: &[P], key: char) {
        let (mut low, mut high) = (0, ring.len() - 1);
        let mut from_low = true;
        while high - low >= 2 {
            if from_low {
                self.tri(ring[low], ring[low + 1], ring[high], key);
                low += 1;
            } else {
                self.tri(ring[low], ring[high - 1], ring[high], key);
                high -= 1;
            }
            from_low = !from_low;
        }
    }

    /// The sides between two rings of as many corners, side `i` in
    /// `keys[i % keys.len()]`.
    fn sides(&mut self, a: &[P], b: &[P], keys: &[char]) {
        let count = a.len();
        assert_eq!(count, b.len(), "{}: rings of {count} and {}", self.name, b.len());
        for side in 0..count {
            let next = (side + 1) % count;
            self.quad(a[side], a[next], b[next], b[side], keys[side % keys.len()]);
        }
    }

    /// A skin over rings in a row, closed by a flat face at each end.
    pub fn loft(&mut self, rings: &[Vec<P>], key: char) {
        self.striped(rings, &[key], key);
    }

    /// A loft whose sides take `keys` in turn round the rings, and its two
    /// ends `ends`.
    pub fn striped(&mut self, rings: &[Vec<P>], keys: &[char], ends: char) {
        for pair in rings.windows(2) {
            self.sides(&pair[0], &pair[1], keys);
        }
        self.cap(&rings[0], ends);
        self.cap(&rings[rings.len() - 1], ends);
    }

    /// A loft painted in patches: the stretch from ring `i` to the next takes
    /// `keys[i]` round its sides as [`Solid::striped`] does, so a pattern
    /// can change along it, and its two ends `ends`.
    pub fn patched(&mut self, rings: &[Vec<P>], keys: &[&[char]], ends: char) {
        assert_eq!(keys.len() + 1, rings.len(), "{}: a patch for each stretch", self.name);
        for (pair, keys) in rings.windows(2).zip(keys) {
            self.sides(&pair[0], &pair[1], keys);
        }
        self.cap(&rings[0], ends);
        self.cap(&rings[rings.len() - 1], ends);
    }

    /// A flat disc painted in rings, a roundel: its face at `middle` across
    /// the two ways `face` gives, square to each other, facing the way the
    /// first crossed with the second points, and its back `depth` behind it. Ring `i` reaches `radii[i]` from the middle in `keys[i]`,
    /// from the rim in, and the last fills the middle.
    pub fn roundel(&mut self, middle: P, face: (P, P), depth: f32, radii: &[f32], keys: &[char]) {
        let (across, up) = face;
        let ring = |at: P, radius: f32| -> Vec<P> {
            (0..8)
                .map(|corner| {
                    let (sin, cos) = sin_cos(std::f32::consts::TAU * (corner as f32 + 0.5) / 8.0);
                    add(at, add(times(across, radius * cos), times(up, radius * sin)))
                })
                .collect()
        };
        let back = sub(middle, times(unit(cross(across, up)), depth));
        let rear = ring(back, radii[0]);
        self.sides(&ring(middle, radii[0]), &rear, &[keys[0]]);
        self.cap(&rear, keys[0]);
        for index in 0..radii.len() {
            let outer = ring(middle, radii[index]);
            match radii.get(index + 1) {
                Some(&inner) => self.sides(&outer, &ring(middle, inner), &[keys[index]]),
                None => self.tip(&outer, middle, &[keys[index]]),
            }
        }
    }

    /// A loft whose stretches from ring to ring take `keys` in turn along
    /// it, its first end the first key and its last the last used.
    pub fn banded(&mut self, rings: &[Vec<P>], keys: &[char]) {
        for (index, pair) in rings.windows(2).enumerate() {
            self.sides(&pair[0], &pair[1], &[keys[index % keys.len()]]);
        }
        self.cap(&rings[0], keys[0]);
        self.cap(&rings[rings.len() - 1], keys[(rings.len() - 2) % keys.len()]);
    }

    /// A skin over rings in a row that comes round to the first again: a
    /// tire, a hoop.
    pub fn hoop(&mut self, rings: &[Vec<P>], key: char) {
        for index in 0..rings.len() {
            let next = (index + 1) % rings.len();
            self.sides(&rings[index], &rings[next], &[key]);
        }
    }

    /// The faces from a ring to a point, side `i` in `keys[i % keys.len()]`:
    /// a cone's side, a dome's top. The ring's own face is the caller's.
    pub fn tip(&mut self, ring: &[P], point: P, keys: &[char]) {
        for side in 0..ring.len() {
            let next = (side + 1) % ring.len();
            self.tri(ring[side], ring[next], point, keys[side % keys.len()]);
        }
    }

    /// A box by its middle and its size along x, y and z.
    pub fn block(&mut self, middle: P, size: P, key: char) {
        let [x, y, z] = middle;
        let [w, d, h] = times(size, 0.5);
        self.loft(
            &[
                vec![[x - w, y - d, z - h], [x - w, y + d, z - h], [x - w, y + d, z + h], [x - w, y - d, z + h]],
                vec![[x + w, y - d, z - h], [x + w, y + d, z - h], [x + w, y + d, z + h], [x + w, y - d, z + h]],
            ],
            key,
        );
    }

    /// A box along the line from one place to another, `wide` across, level,
    /// and `tall` the other way.
    pub fn beam(&mut self, from: P, to: P, wide: f32, tall: f32, key: char) {
        self.loft(&[square(from, to, wide, tall), square(to, add(to, sub(to, from)), wide, tall)], key);
    }

    /// The file's lines for this solid.
    pub fn text(&self) -> String {
        assert!(
            self.corners.len() <= MOST_CORNERS && self.triangles.len() <= MOST_TRIANGLES,
            "{} has {} corners and {} triangles: a mesh holds {MOST_CORNERS} and {MOST_TRIANGLES}",
            self.name,
            self.corners.len(),
            self.triangles.len()
        );
        let mut text = String::new();
        for line in self.note.lines() {
            text.push_str(&format!("# {}\n", line.trim()));
        }
        text.push_str(&format!("solid {}\n", self.name));
        for (index, [x, y, z]) in self.corners.iter().enumerate() {
            text.push_str(&format!("corner c{index} {} {} {}\n", number(*x), number(*y), number(*z)));
        }
        for ([a, b, c], key) in &self.triangles {
            text.push_str(&format!("triangle c{a} c{b} c{c} {key}\n"));
        }
        text
    }
}

/// The ring of a beam at `at`, square to the line from `at` toward `toward`.
fn square(at: P, toward: P, wide: f32, tall: f32) -> Vec<P> {
    let along = unit(sub(toward, at));
    // Level across, unless the beam stands upright: then across is y.
    let across = if along[0].abs() < 0.001 && along[1].abs() < 0.001 {
        [0.0, 1.0, 0.0]
    } else {
        unit(cross(along, [0.0, 0.0, 1.0]))
    };
    let up = unit(cross(across, along));
    let (across, up) = (times(across, wide / 2.0), times(up, tall / 2.0));
    vec![
        sub(sub(at, across), up),
        sub(add(at, across), up),
        add(add(at, across), up),
        add(sub(at, across), up),
    ]
}

/// A ring across x: a rectangle `half` wide each way of y = 0, from `low` to
/// `high`, with its four corners cut by `cut`, eight corners in all.
pub fn hull(x: f32, half: f32, low: f32, high: f32, cut: f32) -> Vec<P> {
    let cut = cut.min(half * 0.6).min((high - low) * 0.3);
    vec![
        [x, -half + cut, low],
        [x, half - cut, low],
        [x, half, low + cut],
        [x, half, high - cut],
        [x, half - cut, high],
        [x, -half + cut, high],
        [x, -half, high - cut],
        [x, -half, low + cut],
    ]
}

/// A ring across x of four: `half` wide at `low` and `top_half` at `high`.
pub fn cabin(x: f32, half: f32, top_half: f32, low: f32, high: f32) -> Vec<P> {
    vec![[x, -half, low], [x, half, low], [x, top_half, high], [x, -top_half, high]]
}

/// A ring of `sides` round a middle, across the axis `across` (0 for x, 1 for
/// y, 2 for z), its first corner at `phase` turns of a side from the next
/// axis.
pub fn round(across: usize, middle: P, radius: f32, sides: usize, phase: f32) -> Vec<P> {
    oval(across, middle, radius, radius, sides, phase)
}

/// A ring as [`round`] gives, `first` along the axis after `across` and
/// `second` along the one after that.
pub fn oval(across: usize, middle: P, first: f32, second: f32, sides: usize, phase: f32) -> Vec<P> {
    (0..sides)
        .map(|side| {
            let angle = std::f32::consts::TAU * (side as f32 + phase) / sides as f32;
            let (sin, cos) = sin_cos(angle);
            let mut at = middle;
            at[(across + 1) % 3] += first * cos;
            at[(across + 2) % 3] += second * sin;
            at
        })
        .collect()
}

/// A wing's ring at `y`: its leading edge at `lead`, `chord` long toward the
/// tail, `thick` at its thickest, its middle height `z`. Six corners.
pub fn wing(y: f32, lead: f32, chord: f32, z: f32, thick: f32) -> Vec<P> {
    let half = thick / 2.0;
    vec![
        [lead, y, z],
        [lead - chord * 0.25, y, z + half],
        [lead - chord * 0.7, y, z + half * 0.7],
        [lead - chord, y, z],
        [lead - chord * 0.7, y, z - half * 0.5],
        [lead - chord * 0.25, y, z - half],
    ]
}

/// A flat plate: an outline of (x, z) at `y`, for a fin.
pub fn plate(outline: &[(f32, f32)], y: f32) -> Vec<P> {
    outline.iter().map(|&(x, z)| [x, y, z]).collect()
}

/// Places turned about an axis (0 for x, 1 for y, 2 for z) through the
/// origin, by `turns` of a whole turn.
pub fn turned(ring: &[P], axis: usize, turns: f32) -> Vec<P> {
    let (sin, cos) = sin_cos(std::f32::consts::TAU * turns);
    let (a, b) = ((axis + 1) % 3, (axis + 2) % 3);
    ring.iter()
        .map(|at| {
            let mut to = *at;
            to[a] = at[a] * cos - at[b] * sin;
            to[b] = at[a] * sin + at[b] * cos;
            to
        })
        .collect()
}

/// Places moved by `by`.
pub fn moved(ring: &[P], by: P) -> Vec<P> {
    ring.iter().map(|at| add(*at, by)).collect()
}

/// A file of solids, with what it is at its top.
pub fn file(about: &str, solids: &[Solid]) -> String {
    let mut text = String::new();
    for line in about.lines() {
        text.push_str(&format!("# {}\n", line.trim()));
    }
    text.push_str(
        "#\n# Written by `cargo run -q --example models`, from examples/models: change it\n\
         # there, never here. A test fails when the two differ.\n",
    );
    for solid in solids {
        text.push('\n');
        text.push_str(&solid.text());
    }
    text
}
