//! The heading's three that open a program, each an icon in a frame, its name said where it is pointed at: the game, a gate with a play arrow; the
//! Ascended Editor, a pencil; the launcher, a rocket.
use egui::{Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, Vec2, pos2, vec2};
use ui::look::{self, UNIT};

use crate::opens::{ALL, What};
use crate::parts;

/// Laid leftwards from `right`, their right edge's middle; the one clicked.
pub fn draw(ui: &mut Ui, right: Pos2) -> Option<What> {
    let mut clicked = None;
    let side = 2.35 * UNIT;
    for (k, (what, name)) in ALL.into_iter().rev().enumerate() {
        let r = Rect::from_center_size(pos2(right.x - side / 2.0 - k as f32 * (side + 0.55 * UNIT), right.y), Vec2::splat(side));
        let seen = ui.interact(r, ui.scope_id().with(name), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let lit = seen.hovered();
        let (fill, pen) = if lit { (look::GLASS[1], look::CYAN) } else { (look::GLASS[0], look::LINE) };
        ui.painter().rect(r, 0.0, fill, Stroke::new(1.0, pen), StrokeKind::Inside);
        icon(ui.painter(), what, r.center(), 0.4 * side, Stroke::new(1.4, if lit { look::WHITE } else { look::CYAN }));
        if lit {
            said(ui, r, name);
        }
        if seen.clicked() {
            clicked = Some(what);
        }
    }
    clicked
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
