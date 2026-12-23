//! The status strip along the main window's bottom (docs/ascended-editor-plan/02-the-program.md §8): tiles of real figures, "–" when one is
//! not known; those that change set a digit to a cell, so that they keep their width.
use egui::{Align2, Rect, Stroke, pos2};
use ui::look;

use crate::view::View;

/// A digit's cell, of the letters' size: Chakra Petch's widest digit.
const CELL: f32 = 0.636;

/// Of the view shown; none, no world is there yet: each figure "–".
pub fn ui(ui: &mut egui::Ui, r: Rect, view: Option<&View>) {
    let p = ui.painter_at(r);
    p.rect_filled(r, 0.0, look::GROUND);
    p.line_segment([r.left_top(), r.right_top()], Stroke::new(1.0, look::FRAME));
    let none = || "–".to_string();
    let here = view.map(View::here).unwrap_or_default();
    let hour = here.hour.map_or_else(none, |h| format!("{:02}:{:02}", h.floor() as u32 % 24, ((h.fract() * 60.0).floor() as u32).min(59)));
    let height = view.map(|v| v.flown.high()).map_or_else(none, |high| if high < 1000.0 { format!("{high:.0} m") } else { format!("{:.1} km", high / 1000.0) });
    let mode = match view {
        None => "–",
        Some(v) if v.flown.seated => "Seated",
        Some(v) if v.flown.walks => "On foot",
        Some(_) => "Flying",
    };
    let rate = view.filter(|v| v.rate > 0.0).map_or_else(none, |v| format!("{:.0}", v.rate));
    let world = if here.world.is_empty() { none() } else { here.world.clone() };
    let tiles: [(&str, String, bool); 5] =
        [("World", world, false), ("Hour", hour, true), ("Height", height, true), ("Moving", mode.into(), false), ("Frames a second", rate, true)];
    let mut x = r.left() + 0.8 * look::UNIT;
    for (name, value, figure) in tiles {
        x = tile(&p, pos2(x, r.center().y), name, &value, figure) + 1.6 * look::UNIT;
    }
}

/// A tile: its name small, its value; gives its right edge.
fn tile(p: &egui::Painter, at: egui::Pos2, name: &str, value: &str, figure: bool) -> f32 {
    let named = p.layout_no_wrap(name.to_uppercase(), look::titled(0.5), look::SECOND);
    p.galley(pos2(at.x, at.y - named.size().y / 2.0), named.clone(), look::SECOND);
    let x = at.x + named.size().x + 0.5 * look::UNIT;
    let size = 0.95;
    let font = look::strong(size);
    if !figure {
        let r = p.text(pos2(x, at.y), Align2::LEFT_CENTER, value, font, look::CYAN);
        return r.right();
    }
    // (Each digit in a cell of its own, so a figure keeps its width as it changes.)
    let cell = CELL * font.size;
    let mut cx = x;
    for c in value.chars() {
        let w = if c.is_ascii_digit() { cell } else { p.layout_no_wrap(c.to_string(), font.clone(), look::CYAN).size().x };
        p.text(pos2(cx + w / 2.0, at.y), Align2::CENTER_CENTER, c, font.clone(), look::CYAN);
        cx += w;
    }
    cx
}
