//! The grade over the whole picture (the engine's A194): once a frame, after
//! the scene and before the HUD, and the helmets a player tells the crew by
//! stay as far apart with it as without, for a player may turn it off.

use engine::assets::Assets;
use engine::prelude::*;
use landho::ragdoll::HELMETS;
use landho::{CANVAS_SIZE, GRADE, Tuning, World};

#[test]
fn each_frame_is_graded_once_and_the_hud_after_it() {
    let assets = Assets::of::<World>().unwrap_or_else(|errors| panic!("{errors}"));
    let script = Script::parse_for::<World>("wait:120 up:120").expect("a valid script");
    let run = Run::<World>::new(1, Tuning::default(), script);
    let mut runner = run.runner();
    for frame in [0, 60, 240] {
        runner.run_to(frame);
        let mut d = DrawList::new();
        runner.state().draw(&mut d);
        d.check_finish().unwrap_or_else(|why| panic!("frame {frame}: {why}"));
        let at = |found: &dyn Fn(&engine::Command) -> bool| d.commands().iter().position(found);
        let finish = at(&|command| matches!(command.op, Op::Finish { .. })).expect("a finish");
        let ended = at(&|command| matches!(command.op, Op::EndScene)).expect("a scene");
        assert_eq!(finish, ended + 1, "frame {frame}: something is drawn between the scene and its grade");
        assert!(d.commands().len() > finish + 1, "frame {frame}: no HUD after it");
        // It does move the picture.
        let graded = rasterize_at(&d, assets, CANVAS_SIZE, Overlay::Off);
        d.leave_out_finish();
        let plain = rasterize_at(&d, assets, CANVAS_SIZE, Overlay::Off);
        let same = (0..CANVAS_SIZE.0).filter(|&x| graded.pixel(x, 200) == GRADE.of(plain.pixel(x, 200))).count();
        assert!(same as u32 > CANVAS_SIZE.0 / 2, "frame {frame}: {same} pixels of a row are graded");
    }
}

#[test]
fn the_helmets_stay_as_far_apart_as_they_are_without_it() {
    let apart = |a: Color, b: Color| {
        let part = |a: u8, b: u8| (f32::from(a) - f32::from(b)).powi(2);
        (part(a.r, b.r) + part(a.g, b.g) + part(a.b, b.b)).sqrt()
    };
    for (index, &a) in HELMETS.iter().enumerate() {
        for &b in &HELMETS[..index] {
            let (before, after) = (apart(a, b), apart(GRADE.of(a), GRADE.of(b)));
            println!("{a:?} and {b:?}: {before:.0} apart, {after:.0} graded");
            assert!(after >= 40.0 && after >= before * 0.95, "{a:?} and {b:?}: {before:.0} apart, {after:.0} graded");
        }
    }
}
