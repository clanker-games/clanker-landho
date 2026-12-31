//! The menu Esc opens (the engine's A201), as the owner picked it on
//! 2026-12-31: a biplane that tows a banner for each row, with one of the crew
//! hanging on at the end, and how the run goes beside them.

use engine::prelude::*;

use crate::ragdoll::HELMETS;
use crate::{LIVES, SEATS, World};

const WHITE: Color = Color::hex(0xeef1f4);
const DARK: Color = Color::hex(0x2f343d);
const GRAY: Color = Color::hex(0xaeb5bf);
const GRAY_LOW: Color = Color::hex(0x858d99);
const STEEL: Color = Color::hex(0x464c57);
const YELLOW: Color = Color::hex(0xf2c94c);
const PALE: Color = Color::hex(0xfbe69b);
const QUIET: Color = Color::hex(0xd8dde4);
const RED: Color = Color::hex(0xc0322e);
const RED_LOW: Color = Color::hex(0x8a1f22);
const RED_LIT: Color = Color::hex(0xe0584a);
const ORANGE: Color = Color::hex(0xd0701e);
const ORANGE_LOW: Color = Color::hex(0x9a4d14);
const ORANGE_LIT: Color = Color::hex(0xee9642);
const ROPE: Color = Color::hex(0xb38d60);
const ROPE_LOW: Color = Color::hex(0x6b4a2e);
const WOOD: Color = Color::hex(0x8f6a43);
const GOGGLES: Color = Color::hex(0xa8d4f0);
const TROUSERS: Color = Color::hex(0x1e4a86);
const TROUSERS_LOW: Color = Color::hex(0x163a6c);
const CLOUD: Color = Color::hex(0x4b5f77);
const CLOUD_LOW: Color = Color::hex(0x3c4f66);
const SHADOW: Color = Color::rgba(0, 0, 0, 90);
const PLATE: Color = Color::rgba(24, 28, 36, 215);

/// Where the ropes are tied to the plane.
const TOW: Vec2 = Vec2 { x: 320.0, y: 98.0 };
/// How far along the ropes are from the left, and where they end.
const ROPES: [f32; 2] = [189.0, 451.0];
const ROPE_END: f32 = 320.0;

/// The title, at most two lines of it, and the plate of the run and of what
/// the menu has to say.
pub const TITLE: Rect = Rect::new(28.0, 14.0, 180.0, 44.0);
pub const RUN: Rect = Rect::new(20.0, 131.0, 125.0, 136.0);
pub const NOTE: Rect = Rect::new(12.0, 275.0, 148.0, 24.0);

/// The colors of the engine's own panels, and where the rows are.
pub const LOOK: MenuLook = MenuLook {
    font: MenuFont::Smooth,
    back: 0x2f343d,
    row: 0x464c57,
    chosen: 0x9a4d14,
    edge: 0xf2c94c,
    ink: 0xeef1f4,
    dim: 0xd8dde4,
    warn: 0xf2c94c,
    rows: Some(MenuRows {
        at: (175.0, 132.0),
        wide: 290.0,
        pitch: 56.0,
        gap: 5.0,
        foot: 302.0,
    }),
};

fn mix(from: Color, to: Color, share: f32) -> Color {
    let part = |a: u8, b: u8| (f32::from(a) + (f32::from(b) - f32::from(a)) * share).round() as u8;
    Color::rgb(part(from.r, to.r), part(from.g, to.g), part(from.b, to.b))
}

/// A rect that is not moved to whole pixels, as `rect` is.
fn bar(d: &mut DrawList, x: f32, y: f32, w: f32, h: f32, color: Color) {
    d.polygon(
        &[vec2(x, y), vec2(x + w, y), vec2(x + w, y + h), vec2(x, y + h)],
        color,
    );
}

/// The largest size up to `size` at which `words`, bold, are no wider than
/// `room`.
fn fitted(words: &str, size: f32, room: f32) -> f32 {
    size * (room / bold_width(words, size).max(1.0)).min(1.0)
}

/// `title` on one line, or on two when one would be small.
fn title(title: &str, d: &mut DrawList) {
    let one = fitted(title, 38.0, TITLE.w);
    // The break that leaves the longer line shortest.
    let cut = (title.match_indices(' '))
        .map(|(at, _)| (&title[..at], &title[at + 1..]))
        .map(|(a, b)| (fitted(a, 22.0, TITLE.w).min(fitted(b, 22.0, TITLE.w)), a, b))
        .max_by(|a, b| a.0.total_cmp(&b.0));
    match cut {
        Some((two, a, b)) if one < 20.0 && two > one => {
            let top = TITLE.center().y - two;
            d.bold_words(vec2(TITLE.x, top), a, two, WHITE);
            d.bold_words(vec2(TITLE.x, top + two), b, two, WHITE);
        }
        _ => d.bold_words(vec2(TITLE.x, TITLE.center().y - one / 2.0), title, one, WHITE),
    }
}

/// How high the wave of banner `row` is at `along` of its length, from -1 to 1.
fn wave(row: usize, along: f32) -> f32 {
    trig::sin(along * 7.0 + row as f32 * 1.7)
}

fn banner(row: usize, words: &MenuRow, d: &mut DrawList) {
    const PARTS: usize = 28;
    let [x, y, w, h] = words.at;
    let (cloth, low, hem, ink) = if words.chosen {
        (ORANGE, ORANGE_LOW, YELLOW, WHITE)
    } else {
        (WHITE, GRAY, RED, DARK)
    };
    // It waves inside its row, where the mouse finds it.
    let sway = h * 0.07;
    let high = h - sway * 2.0;
    let edge = (h * 0.075).max(1.5);
    let place = |at: usize, down: f32| {
        let along = at as f32 / PARTS as f32;
        vec2(x + along * w, y + sway + down + wave(row, along) * sway)
    };
    let strip = |from: f32, to: f32| -> Vec<Vec2> {
        let over = (0..=PARTS).map(|at| place(at, from));
        over.chain((0..=PARTS).rev().map(|at| place(at, to))).collect()
    };
    let shadow: Vec<Vec2> = strip(0.0, high).iter().map(|at| *at + vec2(3.0, h * 0.08)).collect();
    d.polygon(&shadow, SHADOW);
    // The cloth ends under its hems, so that no light edge is outside them.
    let (over, under) = (edge / 2.0, high - edge / 2.0);
    d.polygon(&strip(over, under), cloth);
    // Folds, where the cloth turns from the light: a run of parts to a fold,
    // so that no seam is between two of one shade.
    let shade = |at: usize| match trig::cos(at as f32 / PARTS as f32 * 7.0 + row as f32 * 1.7) {
        turn if turn < -0.75 => 2,
        turn if turn < -0.2 => 1,
        _ => 0,
    };
    let mut from = 0;
    for at in 1..=PARTS {
        if at < PARTS && shade(at) == shade(from) {
            continue;
        }
        if shade(from) > 0 {
            let top = (from..=at).map(|at| place(at, over));
            let fold: Vec<Vec2> = top.chain((from..=at).rev().map(|at| place(at, under))).collect();
            d.polygon(&fold, mix(cloth, low, shade(from) as f32 / 2.0));
        }
        from = at;
    }
    d.polygon(&strip(0.0, edge), hem);
    d.polygon(&strip(high - edge, high), hem);

    let said = match &words.value {
        Some(value) => format!("{}   < {value} >", words.words),
        None => words.words.clone(),
    };
    let size = fitted(&said, (h * 0.68).min(33.0), w - 24.0);
    let left = x + (w - bold_width(&said, size)) / 2.0;
    d.bold_words(vec2(left, y + (h - size) / 2.0), &said, size, ink);
}

/// Clouds along the top, thickest behind the title. They hide the HUD's lines
/// there, which would show through the title and the plane.
fn clouds(d: &mut DrawList) {
    // A puff's middle along the top, how far down it reaches, and half its
    // width.
    const PUFFS: [(f32, f32, f32); 14] = [
        (-8.0, 58.0, 44.0),
        (44.0, 66.0, 46.0),
        (104.0, 61.0, 50.0),
        (160.0, 64.0, 42.0),
        (208.0, 50.0, 38.0),
        (252.0, 38.0, 36.0),
        (300.0, 41.0, 40.0),
        (352.0, 36.0, 40.0),
        (404.0, 40.0, 42.0),
        (456.0, 29.0, 36.0),
        (503.0, 29.0, 36.0),
        (550.0, 29.0, 36.0),
        (597.0, 29.0, 36.0),
        (642.0, 27.0, 34.0),
    ];
    for (color, lower) in [(CLOUD_LOW, 5.0), (CLOUD, 0.0)] {
        bar(d, 0.0, 0.0, 430.0, 28.0 + lower, color);
        bar(d, 430.0, 0.0, 176.0, 22.0 + lower, color);
        bar(d, 0.0, 0.0, 200.0, 50.0 + lower, color);
        bar(d, 600.0, 0.0, 40.0, 14.0 + lower, color);
        for (x, low, half) in PUFFS {
            let high = low.min(26.0);
            d.ellipse(vec2(x + lower, low + lower - high), half, high, color);
        }
    }
}

/// A cloud across the middle, `wide` of it, over what the game says there: the
/// plane is before it.
fn cloud(wide: f32, d: &mut DrawList) {
    let half = wide / 2.0 + 4.0;
    let puffs = (wide / 34.0).ceil().max(3.0);
    for (color, lower) in [(CLOUD_LOW, 5.0), (CLOUD, 0.0)] {
        bar(d, 320.0 - half, 72.0 + lower, half * 2.0, 32.0, color);
        for puff in 0..=puffs as u32 {
            let x = 320.0 - half + half * 2.0 * puff as f32 / puffs;
            let high = 19.0 + ((puff * 5) % 4) as f32 * 1.6;
            d.ellipse(vec2(x + lower, 87.0 + lower + (puff % 2) as f32 * 2.0), 27.0, high, color);
        }
    }
}

/// The two ropes, from the plane down past the banners.
fn ropes(d: &mut DrawList) {
    for (side, x) in ROPES.into_iter().enumerate() {
        let way = if side == 0 { 1.0 } else { -1.0 };
        let sways = [0.0, 3.5, -2.5, 3.0];
        let mut points = vec![TOW];
        points.extend((0..4).map(|at| vec2(x + sways[at] * way, 130.0 + at as f32 * 56.0)));
        points.push(vec2(x + 2.0, ROPE_END));
        d.stroke(&points, 5.5, ROPE_LOW);
        d.stroke(&points, 3.5, ROPE);
    }
}

/// The biplane, nose up a little, drawn in the pick's own pixels.
fn plane(d: &mut DrawList) {
    let (sin, cos) = trig::sin_cos(-0.0698);
    let at = |x: f32, y: f32| {
        let off = vec2(x - 640.0, y - 60.0);
        vec2(670.0 + off.x * cos - off.y * sin, 94.0 + off.x * sin + off.y * cos) / 2.0
    };
    let shape = |d: &mut DrawList, points: &[(f32, f32)], color: Color| {
        let points: Vec<Vec2> = points.iter().map(|&(x, y)| at(x, y)).collect();
        d.polygon(&points, color);
    };
    // The tail, the body, the nose and the propeller.
    shape(d, &[(420.0, 96.0), (400.0, 40.0), (436.0, 40.0), (480.0, 84.0)], RED_LOW);
    shape(d, &[(394.0, 98.0), (470.0, 92.0), (470.0, 104.0), (394.0, 108.0)], RED_LIT);
    shape(d, &[(430.0, 90.0), (560.0, 70.0), (790.0, 62.0), (842.0, 84.0), (842.0, 122.0), (780.0, 146.0), (560.0, 134.0), (430.0, 108.0)], RED);
    shape(d, &[(430.0, 104.0), (842.0, 106.0), (842.0, 122.0), (780.0, 146.0), (560.0, 134.0), (430.0, 108.0)], RED_LOW);
    shape(d, &[(838.0, 72.0), (872.0, 82.0), (872.0, 124.0), (838.0, 134.0)], GRAY);
    shape(d, &[(838.0, 106.0), (872.0, 104.0), (872.0, 124.0), (838.0, 134.0)], GRAY_LOW);
    let blade: Vec<(f32, f32)> = (0..32)
        .map(|k| Vec2::from_angle(std::f32::consts::TAU * k as f32 / 32.0))
        .map(|way| (880.0 + way.x * 6.0, 103.0 + way.y * 62.0))
        .collect();
    shape(d, &blade, Color::rgba(238, 241, 244, 120));
    d.ellipse(at(878.0, 103.0), 4.5, 4.5, DARK);
    // The wings and what is between them.
    shape(d, &[(640.0, 140.0), (830.0, 134.0), (836.0, 148.0), (640.0, 156.0)], RED_LOW);
    shape(d, &[(610.0, 4.0), (830.0, -4.0), (838.0, 12.0), (610.0, 22.0)], RED_LIT);
    shape(d, &[(610.0, 16.0), (838.0, 8.0), (838.0, 14.0), (610.0, 24.0)], RED_LOW);
    for x in [668.0, 786.0] {
        shape(d, &[(x - 2.5, 14.0), (x + 2.5, 14.0), (x + 2.5, 144.0), (x - 2.5, 144.0)], WOOD);
    }
    // The pilot, and the wheel.
    d.ellipse(at(720.0, 60.0), 7.5, 7.5, WOOD);
    shape(d, &[(702.0, 56.0), (738.0, 56.0), (734.0, 38.0), (708.0, 38.0)], ROPE_LOW);
    d.ellipse(at(728.0, 60.0), 3.0, 3.0, GOGGLES);
    d.stroke(&[at(750.0, 150.0), at(766.0, 184.0)], 3.0, STEEL);
    d.ellipse(at(768.0, 190.0), 8.5, 8.5, DARK);
    d.ellipse(at(768.0, 190.0), 3.5, 3.5, GRAY);
}

/// One of the deck's box people hanging by both hands, in the helmet of
/// `seat`.
fn hanger(seat: usize, d: &mut DrawList) {
    const SCALE: f32 = 0.37;
    let (x, y) = (ROPES[1] + 2.0, ROPE_END);
    let helmet = HELMETS[seat % HELMETS.len()];
    let mut part = |(px, py, w, h): (f32, f32, f32, f32), color: Color, low: Color| {
        bar(d, x + px * SCALE, y + py * SCALE, w * SCALE, h * SCALE, color);
        bar(d, x + (px + w * 0.68) * SCALE, y + py * SCALE, w * 0.32 * SCALE, h * SCALE, low);
    };
    for side in [-17.0, 4.0] {
        part((side, 62.0, 13.0, 34.0), TROUSERS, TROUSERS_LOW);
        part((side - 1.0, 94.0, 15.0, 9.0), DARK, DARK);
    }
    part((-21.0, 18.0, 42.0, 48.0), ORANGE, ORANGE_LOW);
    part((-21.0, 34.0, 42.0, 7.0), YELLOW, Color::hex(0xd9a21c));
    for side in [-33.0, 22.0] {
        part((side, -26.0, 11.0, 48.0), ORANGE_LIT, ORANGE);
        part((side - 1.0, -36.0, 13.0, 12.0), WOOD, ROPE_LOW);
    }
    part((-14.0, -8.0, 28.0, 25.0), ROPE, WOOD);
    part((-16.0, -14.0, 32.0, 11.0), helmet, mix(helmet, Color::BLACK, 0.3));
    for eye in [-8.0, 3.0] {
        part((eye, 3.0, 4.0, 5.0), DARK, DARK);
    }
}

/// How the run goes: a name and what it is at, as the HUD has them.
pub fn run_lines(world: &World) -> [(&'static str, String); 3] {
    [
        ("Round", world.round.to_string()),
        ("Money", format!("${}", world.money)),
        ("Planes lost", format!("{} of {LIVES}", world.lost)),
    ]
}

pub fn draw(world: &World, seat: u32, menu: &MenuView, d: &mut DrawList) {
    clouds(d);
    if let Some(wide) = world.banner_wide((seat as usize).min(SEATS - 1)) {
        cloud(wide, d);
    }
    ropes(d);
    for (at, row) in menu.rows.iter().enumerate() {
        banner(at, row, d);
    }
    plane(d);
    hanger((seat as usize).min(SEATS - 1), d);
    title(&menu.title, d);

    d.round_rect(RUN, 7.0, PLATE);
    for (at, (name, value)) in run_lines(world).iter().enumerate() {
        let y = RUN.y + 5.0 + at as f32 * 42.0;
        d.words(vec2(RUN.x + 11.0, y), name, 15.0, QUIET);
        let size = fitted(value, 21.0, RUN.w - 22.0);
        d.bold_words(vec2(RUN.x + 11.0, y + 16.0 + (21.0 - size) / 2.0), value, size, PALE);
    }
    if let Some((note, warns)) = &menu.note {
        d.round_rect(NOTE, 7.0, PLATE);
        let size = fitted(note, 14.0, NOTE.w - 16.0);
        let color = if *warns { YELLOW } else { WHITE };
        d.bold_words(vec2(NOTE.x + 8.0, NOTE.center().y - size / 2.0), note, size, color);
    }
}

