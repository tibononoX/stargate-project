//! The turns' switches as icons (the owner, 2026-12-26: "replace these by icons"), no square round them: whether the hidden runs are seen, an eye; whether the open
//! copies are heard, a speaker; whether timings start, a stopwatch; the turns paused, or started again. One that is off is the same drawing, fainter, struck through its middle; pointed at, each says its name and what it does.
use egui::{CursorIcon, Painter, Pos2, Rect, Sense, Shape, Stroke, Ui, vec2};
use ui::look::{self, UNIT};

use super::jobs::dimmed;
use super::laptop;
use super::openers::SIDE;
use super::telemetry::RED;
use crate::parts::tip;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Switch {
    Seen,
    Heard,
    /// Bars while they run; an arrow while they are paused.
    Runs,
    /// A stopwatch: the timings are on.
    Timings,
    /// The laptop is given jobs.
    Laptop,
    /// The same, out of reach: red, crossed out (the owner's own drawing, 2027-01-01).
    Gone,
}

/// Draws one in the next place of a row; `on`, it is seen, heard, or they run. Whether it was clicked.
pub fn switch(ui: &mut Ui, what: Switch, on: bool, name: &str, about: &str) -> bool {
    let (r, seen) = ui.allocate_exact_size(vec2(SIDE, 1.8) * UNIT, Sense::click());
    seen.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    let colour = match (what, on) {
        _ if seen.hovered() => look::WHITE,
        (Switch::Gone, _) => RED,
        (Switch::Runs, false) => look::AMBER,
        (Switch::Runs, true) | (_, true) => look::CYAN,
        _ => look::SECOND,
    };
    icon(ui.painter(), what, on, r.center(), 0.86 * UNIT, colour);
    seen.on_hover_cursor(CursorIcon::PointingHand).on_hover_ui(|ui| tip(ui, &format!("{name}\n\n{about}"))).clicked()
}

/// `size` from its middle to its edge.
fn icon(p: &Painter, what: Switch, on: bool, c: Pos2, size: f32, bright: egui::Color32) {
    let off = !on && what != Switch::Runs;
    let colour = if off { dimmed(bright, 0.45) } else { bright };
    let pen = Stroke::new(1.7, colour);
    let at = |x: f32, y: f32| c + size * vec2(x, y);
    let full = |points: Vec<Pos2>| p.add(Shape::convex_polygon(points, colour, Stroke::NONE));
    // An arc about a point of it, from one angle to another.
    let arc = |x: f32, y: f32, wide: f32, high: f32, from: f32, to: f32| {
        let on = (0..=12).map(|k| from + (to - from) * k as f32 / 12.0).map(|a| at(x + wide * a.cos(), y + high * a.sin()));
        p.add(Shape::line(on.collect(), pen));
    };
    match what {
        Switch::Laptop => laptop::icon(p, c, size, colour),
        Switch::Gone => {
            laptop::icon(p, c, size, dimmed(colour, 0.6));
            for s in [-1.0, 1.0] {
                p.line_segment([at(-0.95 * s, -0.95), at(0.95 * s, 0.95)], Stroke::new(2.0, colour));
            }
        }
        Switch::Seen => {
            // (Two arcs that meet in its corners.)
            for s in [-1.0, 1.0] {
                arc(0.0, 0.62 * s, 1.177, 1.177, s * -2.587, s * -0.555);
            }
            p.circle_filled(c, 0.3 * size, colour);
        }
        Switch::Heard => {
            p.rect_filled(Rect::from_min_max(at(-1.0, -0.32), at(-0.6, 0.32)), 0.0, colour);
            full(vec![at(-0.6, -0.32), at(-0.02, -0.82), at(-0.02, 0.82), at(-0.6, 0.32)]);
            // (Its waves too where it is off: the line is through the middle of all of it, and it is one drawing in both.)
            arc(0.02, 0.0, 0.48, 0.48, -0.85, 0.85);
            arc(0.02, 0.0, 0.92, 0.92, -0.85, 0.85);
        }
        Switch::Timings => {
            p.circle_stroke(at(0.0, 0.14), 0.78 * size, pen);
            p.line_segment([at(0.0, 0.14), at(0.0, -0.32)], pen);
            p.line_segment([at(0.0, -0.64), at(0.0, -0.96)], pen);
            p.line_segment([at(-0.3, -0.98), at(0.3, -0.98)], pen);
        }
        Switch::Runs if on => {
            for x in [-0.42, 0.42] {
                p.rect_filled(Rect::from_center_size(at(x, 0.0), size * vec2(0.42, 1.6)), 0.0, colour);
            }
        }
        Switch::Runs => {
            full(vec![at(-0.55, -0.88), at(0.9, 0.0), at(-0.55, 0.88)]);
        }
    }
    if off {
        p.line_segment([at(-0.85, -0.85), at(0.85, 0.85)], Stroke::new(2.0, bright));
    }
}
