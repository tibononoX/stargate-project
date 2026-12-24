//! The gate as the first page and the page Plans draw it.
use std::f32::consts::TAU;

use egui::Shape;
use overview::read::told::Sum;

use super::*;

/// The chevrons lit, ninths of a turn from the top, in the order they are drawn, and where the share is written.
fn lit(shapes: &[Shape], share: &str, lamps: &mut Vec<Pos2>, middle: &mut Option<Pos2>) {
    for s in shapes {
        match s {
            Shape::Vec(more) => lit(more, share, lamps, middle),
            Shape::Path(p) if p.fill == egui::Color32::from_rgb(0xff, 0x6a, 0x2a) => lamps.push(Rect::from_points(&p.points).center()),
            Shape::Text(t) if t.galley.text() == share => *middle = Some(t.pos + t.galley.rect.center().to_vec2()),
            _ => {}
        }
    }
}

/// The owner, 2026-12-24: "chevrons lights up in the correct order (like in the show and the game)": 1 to 3 down the right, 4 to 6 up the left, 7 and 8 at
/// the bottom, 9 at the top; the same on both pages, whichever category is opened.
#[test]
fn the_same_chevrons_are_lit_on_both_pages_whatever_is_opened() {
    let ctx = egui::Context::default();
    ui::look::set(&ctx);
    let mut painter = Painter::default();
    let mut v = All::made().view(NOW);
    v.plans.truncate(1);
    let of = |done: f32| (1..=9).map(|n| Phase { n, name: format!("Part {n}"), hand: n % 2 == 0, sum: Some(Sum { done, all: 100.0, none: 0 }), ..Phase::default() }).collect();
    for (done, share, order) in [(10.0, "10%", &[][..]), (48.0, "48%", &[1, 2, 3, 6]), (80.0, "80%", &[1, 2, 3, 6, 7, 8, 4]), (99.8, "99%", &[1, 2, 3, 6, 7, 8, 4, 5]), (100.0, "100%", &[1, 2, 3, 6, 7, 8, 4, 5, 0])] {
        v.plans[0].plan.phases = of(done);
        for (page, phase) in [(Page::Home, None), (Page::Plans, None), (Page::Plans, Some(0)), (Page::Plans, Some(3)), (Page::Plans, Some(8))] {
            let mut shown = Shown { page, phase, ..Shown::default() };
            let mut out = Vec::new();
            for _ in 0..2 {
                let raw = RawInput { screen_rect: Some(Rect::from_min_size(Pos2::ZERO, vec2(2000.0, 1100.0))), ..RawInput::default() };
                let full = ctx.run_ui(raw, |ui| pages::draw(ui, &v, &mut shown, true));
                painter.take(&full.textures_delta);
                out = full.shapes.into_iter().map(|c| c.shape).collect();
            }
            let (mut lamps, mut middle) = (Vec::new(), None);
            lit(&out, share, &mut lamps, &mut middle);
            let middle = middle.unwrap_or_else(|| panic!("{page:?}: {share} is written"));
            let ninths: Vec<i32> = lamps.iter().map(|q| *q - middle).map(|d| (9.0 * d.x.atan2(-d.y) / TAU).round() as i32).map(|n| n.rem_euclid(9)).collect();
            assert_eq!(ninths, order, "{page:?}, {phase:?} opened, at {share}");
        }
    }
}
