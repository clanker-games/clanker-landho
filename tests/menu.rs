//! The menu Esc opens, a biplane that tows a banner for each row (the
//! engine's A201).

use engine::prelude::*;
use landho::{Tuning, World, menu};

fn drawn(world: &World, seat: u32, view: &MenuView) -> DrawList {
    let mut d = DrawList::new();
    world.draw_menu(seat, view, &mut d);
    d.check_vectors().unwrap();
    d
}

fn bounds(points: &[Vec2]) -> Rect {
    let (mut low, mut high) = (points[0], points[0]);
    for point in points {
        low = vec2(low.x.min(point.x), low.y.min(point.y));
        high = vec2(high.x.max(point.x), high.y.max(point.y));
    }
    Rect::new(low.x, low.y, high.x - low.x, high.y - low.y)
}

/// The boxes of all that is as small as a letter and in the ink of one.
fn letters(d: &DrawList) -> Vec<Rect> {
    let inks = [0xeef1f4, 0x2f343d, 0xfbe69b, 0xd8dde4, 0xf2c94c].map(Color::hex);
    (d.commands().iter())
        .filter_map(|command| match &command.op {
            Op::Polygon { points, color } if inks.contains(color) => Some(bounds(points)),
            _ => None,
        })
        .filter(|at| at.w < 25.0 && at.h < 40.0)
        .collect()
}

#[test]
fn every_word_is_on_its_banner_or_its_plate_with_any_number_of_rows() {
    let world = World::new(1, Tuning::default());
    let rows = World::MENU.rows.unwrap();
    for count in 1..=8 {
        for (title, note) in [
            ("Paused", None),
            ("Paused by player 2", Some(("Unsaved play is lost".to_string(), true))),
            (
                "Waiting for player 2, who may have left",
                Some(("A player is coming back".to_string(), false)),
            ),
        ] {
            let words = (0..count)
                .map(|row| match row {
                    1 => ("Effects".to_string(), Some("100%".to_string())),
                    _ => ("Quit to title".to_string(), None),
                })
                .collect();
            let view = menu_view(&rows, title, words, count / 2, note);
            let mut on_rows = vec![0; count];
            for at in letters(&drawn(&world, 0, &view)) {
                let row = view.rows.iter().position(|row| {
                    let [x, y, w, h] = row.at;
                    Rect::new(x, y, w, h).contains_rect(at)
                });
                let plates = [menu::TITLE, menu::RUN, menu::NOTE];
                match row {
                    Some(row) => on_rows[row] += 1,
                    // The one who hangs on is under the banners, eyes and all.
                    None if at.y > 302.0 => {}
                    None => assert!(
                        plates.iter().any(|plate| plate.contains_rect(at)),
                        "{count} rows, {title}: a letter is off its place at {at:?}"
                    ),
                }
            }
            // `Quit to title` has 11 letters, and `Effects < 100% >` 13.
            let want: Vec<usize> = (0..count).map(|row| if row == 1 { 13 } else { 11 }).collect();
            assert_eq!(on_rows, want, "{count} rows, {title}");
        }
    }
}

#[test]
fn the_plate_says_the_round_the_money_and_the_planes_lost() {
    let mut world = World::new(1, Tuning::default());
    (world.round, world.money, world.lost) = (4, 1150, 1);
    let want = [("Round", "4"), ("Money", "$1150"), ("Planes lost", "1 of 3")];
    assert_eq!(menu::run_lines(&world), want.map(|(name, value)| (name, value.to_string())));
}

/// The HUD's line of the run and its banner are behind clouds, so neither shows
/// through the title and the plane.
#[test]
fn the_huds_lines_do_not_show_behind_the_plane() {
    let mut world = World::new(1, Tuning::default());
    (world.round, world.money) = (12, 12_345);
    let view = menu_of(&world, 0, false).unwrap();
    let assets = engine::assets::Assets::of::<World>().unwrap();
    let mut game = DrawList::new();
    world.draw_seat(0, &mut game);
    let mut lines = Vec::new();
    for command in game.commands() {
        if let Op::Text { pos, text, scale, .. } = &command.op
            && (pos.y == landho::HUD_POS.y || pos.y == 80.0)
        {
            let wide = (text.len() as u32 * 8 * *scale) as f32;
            lines.push(Rect::new(pos.x, pos.y, wide, 8.0 * *scale as f32));
        }
    }
    assert_eq!(lines.len(), 2, "the run and the banner: {lines:?}");
    // What is over them is the same over black and over white.
    let over = |ground: Color| {
        let mut d = DrawList::new();
        d.clear(ground);
        world.draw_menu(0, &view, &mut d);
        rasterize_at(&d, assets, World::CANVAS_SIZE, Overlay::Off)
    };
    let (dark, light) = (over(Color::BLACK), over(Color::WHITE));
    for line in lines {
        for y in line.y as u32..line.bottom() as u32 {
            for x in line.x as u32..line.right() as u32 {
                assert_eq!(dark.pixel(x, y), light.pixel(x, y), "{x},{y} is open");
            }
        }
    }
}

/// The one who hangs on is the player whose menu it is, by their helmet.
#[test]
fn each_seat_hangs_on_in_its_own_helmet() {
    let world = World::new(1, Tuning::default());
    for (seat, helmet) in landho::ragdoll::HELMETS.into_iter().enumerate() {
        let view = menu_of(&world, seat as u32, false).unwrap();
        let d = drawn(&world, seat as u32, &view);
        let worn = (d.commands().iter()).any(|command| match &command.op {
            Op::Polygon { points, color } => *color == helmet && bounds(points).y > 302.0,
            _ => false,
        });
        assert!(worn, "seat {seat}");
    }
}
