//! The heading's three that open a program, each an icon alone, no square round it (the owner, 2026-12-23), its name said where it is
//! pointed at: the game, a gate with a play arrow; the
//! Ascended Editor, a pencil; the launcher, a rocket.
use egui::{Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use ui::look::{self, UNIT};

use crate::opens::{ALL, What};
use crate::parts;

/// An icon's room, units.
pub const SIDE: f32 = 2.35;

/// Laid leftwards from `right`, their right edge's middle; the one clicked.
pub fn draw(ui: &mut Ui, right: Pos2) -> Option<What> {
    let mut asked = None;
    let side = SIDE * UNIT;
    for (k, (what, name)) in ALL.into_iter().rev().enumerate() {
        let r = Rect::from_center_size(pos2(right.x - side / 2.0 - k as f32 * (side + 0.55 * UNIT), right.y), Vec2::splat(side));
        if clicked(ui, r, name, false, |p, pen| icon(p, what, r.center(), 0.44 * side, pen)) {
            asked = Some(what);
        }
    }
    asked
}

/// An icon that does something, lit and its name under it where it is pointed at; `on`, it is as it says. Whether it was clicked.
pub fn clicked(ui: &mut Ui, r: Rect, name: &str, on: bool, icon: impl FnOnce(&Painter, Stroke)) -> bool {
    let seen = ui.interact(r, ui.scope_id().with(name), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let lit = seen.hovered();
    let line = match (lit, on) {
        (true, _) => look::WHITE,
        (_, true) => look::AMBER,
        _ => look::CYAN,
    };
    icon(ui.painter(), Stroke::new(if lit { 1.9 } else { 1.5 }, line));
    if lit {
        said(ui, r, name);
    }
    seen.clicked()
}

/// A pin, leant as one stuck in a board; `size` from its middle to its end.
pub fn pin(p: &Painter, c: Pos2, size: f32, pen: Stroke, full: bool) {
    let (s, k) = 0.6f32.sin_cos();
    let at = |x: f32, y: f32| c + size * vec2(x * k - y * s, x * s + y * k);
    let body = [[-0.5, -1.0], [0.5, -1.0], [0.3, -0.72], [0.3, -0.12], [0.62, 0.2], [-0.62, 0.2], [-0.3, -0.12], [-0.3, -0.72]].map(|[x, y]| at(x, y));
    if full {
        // (By its three parts, each convex: the whole is not.)
        for q in [[7, 0, 1, 2], [6, 7, 2, 3], [5, 6, 3, 4]] {
            p.add(Shape::convex_polygon(q.map(|n| body[n]).to_vec(), pen.color, Stroke::NONE));
        }
    } else {
        p.add(Shape::closed_line(body.to_vec(), pen));
    }
    p.line_segment([at(0.0, 0.2), at(0.0, 1.05)], pen);
}

/// An arrow up to a line: before all the others.
pub fn to_top(p: &Painter, c: Pos2, size: f32, pen: Stroke) {
    let at = |x: f32, y: f32| c + size * vec2(x, y);
    p.line_segment([at(-0.8, -1.0), at(0.8, -1.0)], pen);
    p.line_segment([at(0.0, 1.0), at(0.0, -0.5)], pen);
    p.add(Shape::line(vec![at(-0.62, 0.1), at(0.0, -0.55), at(0.62, 0.1)], pen));
}

/// The name under the icon, over all else: at once, with no wait and no fading.
fn said(ui: &Ui, r: Rect, name: &str) {
    let p = ui.ctx().layer_painter(egui::LayerId::new(egui::Order::Tooltip, ui.scope_id().with("said")));
    let words = parts::laid(&p, name, look::strong(1.0), look::TEXT, 20.0 * UNIT, 1);
    let place = Rect::from_center_size(pos2(r.center().x, r.bottom() + 1.3 * UNIT), words.size() + vec2(1.4, 0.6) * UNIT);
    p.rect(place, 0.0, look::GLASS[1], Stroke::new(1.0, look::CYAN), StrokeKind::Inside);
    p.galley(place.center() - words.size() / 2.0, words, look::TEXT);
}

/// One icon, `size` from its middle to its edge.
pub fn icon(p: &Painter, what: What, c: Pos2, size: f32, pen: Stroke) {
    // (Drawn upright, then leant.)
    let lean = |turn: f32| move |x: f32, y: f32| c + size * vec2(x * turn.cos() - y * turn.sin(), x * turn.sin() + y * turn.cos());
    let line = |points: Vec<Pos2>| p.add(Shape::closed_line(points, pen));
    match what {
        What::Game => {
            p.circle_stroke(c, size, pen);
            p.circle_stroke(c, 0.68 * size, Stroke::new(1.0, look::BLUE));
            for k in 0..9 {
                let at = lean(std::f32::consts::TAU * k as f32 / 9.0);
                p.add(Shape::convex_polygon(vec![at(-0.16, -1.06), at(0.16, -1.06), at(0.0, -0.7)], look::AMBER, Stroke::NONE));
            }
            let at = lean(0.0);
            p.add(Shape::convex_polygon(vec![at(-0.22, -0.38), at(0.42, 0.0), at(-0.22, 0.38)], pen.color, Stroke::NONE));
        }
        What::Editor => {
            let at = lean(0.7);
            line(vec![at(-0.27, -1.0), at(0.27, -1.0), at(0.27, 0.42), at(0.0, 1.05), at(-0.27, 0.42)]);
            p.line_segment([at(-0.27, 0.42), at(0.27, 0.42)], pen);
            p.line_segment([at(-0.27, -0.68), at(0.27, -0.68)], pen);
            p.add(Shape::convex_polygon(vec![at(0.13, 0.76), at(0.0, 1.05), at(-0.13, 0.76)], look::AMBER, Stroke::NONE));
        }
        What::Launcher => {
            let at = lean(0.7);
            line(vec![at(0.0, -1.1), at(0.26, -0.72), at(0.34, -0.2), at(0.24, 0.42), at(-0.24, 0.42), at(-0.34, -0.2), at(-0.26, -0.72)]);
            for s in [-1.0, 1.0] {
                p.add(Shape::line(vec![at(0.32 * s, -0.08), at(0.66 * s, 0.34), at(0.6 * s, 0.66), at(0.25 * s, 0.4)], pen));
            }
            p.circle_stroke(at(0.0, -0.38), 0.13 * size, pen);
            p.add(Shape::convex_polygon(vec![at(-0.18, 0.56), at(0.18, 0.56), at(0.0, 1.08)], look::AMBER, Stroke::NONE));
        }
    }
}
