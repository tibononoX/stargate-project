//! The trip's own bar under the view, in the day's place: its seconds, what comes when marked on it, where one is; dragged or clicked, the trip goes there and is
//! held; dragged by the right button, that piece of it is played over and over; at its left its moment, and the icon that plays it or holds it.
use egui::{Align2, Color32, PointerButton, Rect, Sense, Shape, Stroke, pos2, vec2};
use ui::look;

use super::Wormhole;
use super::clock::{Clock, STEP, Span};

/// The icon that plays it, or holds it: drawn, its name told as it is pointed at.
fn plays(ui: &egui::Ui, r: Rect, c: &mut Clock) {
    let (u, name) = (look::UNIT, if c.plays { "Hold" } else { "Play" });
    let response = ui.interact(r, ui.scope_id().with("the trip played"), Sense::click());
    response.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
    let (p, m) = (ui.painter(), r.center());
    let ink = if response.hovered() { look::CYAN } else { look::SECOND };
    if c.plays {
        for x in [-0.28, 0.28] {
            p.rect_filled(Rect::from_center_size(m + vec2(x * u, 0.0), vec2(0.26 * u, 1.0 * u)), 0.0, ink);
        }
    } else {
        p.add(Shape::convex_polygon(vec![m + vec2(-0.4 * u, -0.55 * u), m + vec2(0.55 * u, 0.0), m + vec2(-0.4 * u, 0.55 * u)], ink, Stroke::NONE));
    }
    if response.clicked() {
        c.plays = !c.plays;
    }
    response.on_hover_text(name);
}

pub fn ui(ui: &mut egui::Ui, strip: Rect, w: &mut Wormhole, held: bool) {
    let u = look::UNIT;
    let p = ui.painter_at(strip);
    p.rect_filled(strip, 0.0, look::GROUND);
    p.hline(strip.x_range(), strip.top(), Stroke::new(1.0, look::faded(look::LINE, 0.4)));
    let (span, cy) = (w.span(), strip.center().y);
    p.text(pos2(strip.left() + 0.9 * u, cy), Align2::LEFT_CENTER, format!("{:.1} s", w.clock.at), look::strong(1.1), look::CYAN);
    if held {
        return;
    }
    plays(ui, Rect::from_center_size(pos2(strip.left() + 6.4 * u, cy), vec2(1.8 * u, 1.6 * u)), &mut w.clock);
    let bar = Rect::from_min_max(pos2(strip.left() + 8.1 * u, cy - 0.75 * u), pos2(strip.right() - 1.4 * u, cy + 0.15 * u));
    let moved = ui.interact(bar.expand2(vec2(0.0, 0.5 * u)), ui.scope_id().with("the trip's bar"), Sense::click_and_drag());
    let when = |x: f32| span[0] + f64::from(((x - bar.left()) / bar.width()).clamp(0.0, 1.0)) * (span[1] - span[0]);
    if let Some(at) = moved.interact_pointer_pos() {
        if moved.dragged_by(PointerButton::Secondary) {
            // (From where the button went down.)
            let from = ui.input(|i| i.pointer.press_origin()).map_or(at.x, |o| o.x);
            w.clock.loops(when(from), when(at.x), span);
        } else if moved.secondary_clicked() {
            w.clock.piece = None;
        } else if moved.dragged_by(PointerButton::Primary) || moved.clicked() {
            w.clock.goes(when(at.x), span);
        }
    }
    let marks = w.marks();
    drawn(&p, bar, (&w.clock, span, &marks), moved.hovered() || moved.dragged());
}

/// Its keys, over the view while it has them: played or held; a frame of the game's back or on; from its start.
pub fn keys(ui: &egui::Ui, w: &mut Wormhole) {
    let span = w.span();
    let (plays, by, start) = ui.input(|i| {
        let of = |k| i.num_presses(k) as f64;
        (i.key_pressed(egui::Key::Space), of(egui::Key::ArrowRight) - of(egui::Key::ArrowLeft), i.key_pressed(egui::Key::Home))
    });
    if plays {
        w.clock.plays = !w.clock.plays;
    }
    if by != 0.0 {
        w.clock.goes(w.clock.at + by * STEP, span);
    }
    if start {
        w.clock.at = w.clock.piece.map_or(span[0], |p| p[0]);
    }
}

/// What is marked on it: what comes when; the place behind the water before the tunnel, then all white, each lighter.
pub struct Marks {
    pub named: Vec<(f64, &'static str)>,
    pub lighter: [Span; 2],
}
impl Wormhole {
    pub fn marks(&mut self) -> Marks {
        let (m, [into, out], gate) = (self.way().moments, self.ways, self.gate);
        let water = |t: f64| gate.then_some(t);
        let named = [
            (water(into.water - into.all), "in"),
            (Some(0.0), if gate { "taken" } else { "in" }),
            (Some(m.within), "the tunnel"),
            (m.stars, "the stars"),
            (Some(m.there), "the world is there"),
            (Some(m.white), "all white"),
            (Some(if gate { m.white + out.water } else { m.over }), "out"),
        ];
        let mut named: Vec<_> = named.into_iter().filter_map(|(t, n)| Some((t?, n))).collect();
        named.sort_by(|a, b| a.0.total_cmp(&b.0));
        Marks { named, lighter: [[into.water - into.all, 0.0], [m.white, m.over]] }
    }
}

fn drawn(p: &egui::Painter, bar: Rect, (c, span, m): (&Clock, Span, &Marks), lit: bool) {
    let u = look::UNIT;
    let x = |t: f64| bar.left() + bar.width() * ((t - span[0]) / (span[1] - span[0])).clamp(0.0, 1.0) as f32;
    let part = |a: f64, b: f64| Rect::from_min_max(pos2(x(a), bar.top()), pos2(x(b), bar.bottom()));
    p.rect_filled(bar, 0.0, look::DEEP);
    for ([from, to], much) in m.lighter.into_iter().zip([0.18, 0.35]) {
        p.rect_filled(part(from, to), 0.0, look::faded(Color32::WHITE, much));
    }
    p.rect_filled(part(span[0], c.at), 0.0, look::faded(look::CYAN, 0.35));
    if let Some([a, b]) = c.piece {
        p.rect_stroke(part(a, b).expand2(vec2(0.0, 0.2 * u)), 0.0, Stroke::new(1.5, look::AMBER), egui::StrokeKind::Outside);
    }
    for s in span[0].ceil() as i32..=span[1] as i32 {
        let (at, long) = (x(f64::from(s)), s % 5 == 0);
        let top = if long { bar.top() + 0.35 * u } else { bar.bottom() - 0.3 * u };
        p.line_segment([pos2(at, top), pos2(at, bar.bottom())], Stroke::new(1.0, look::faded(look::LINE, if long { 0.7 } else { 0.4 })));
    }
    // (What comes when, each named under its mark where there is room for it.)
    let mut to = f32::NEG_INFINITY;
    for &(t, name) in &m.named {
        p.line_segment([pos2(x(t), bar.top()), pos2(x(t), bar.bottom() + 0.1 * u)], Stroke::new(1.5, look::TEXT));
        let g = p.layout_no_wrap(name.into(), look::read(0.7), look::SECOND);
        let left = (x(t) - 0.5 * g.size().x).clamp(bar.left(), bar.right() - g.size().x);
        if left > to + 0.4 * u {
            to = left + g.size().x;
            p.galley(pos2(left, bar.bottom() + 0.15 * u), g, look::SECOND);
        }
    }
    p.rect_stroke(bar, 0.0, Stroke::new(1.0, if lit { look::CYAN } else { look::LINE }), egui::StrokeKind::Inside);
    let at = x(c.at);
    p.line_segment([pos2(at, bar.top() - 0.25 * u), pos2(at, bar.bottom())], Stroke::new(2.0, look::WHITE));
    p.add(Shape::convex_polygon(
        vec![pos2(at - 0.35 * u, bar.top() - 0.45 * u), pos2(at + 0.35 * u, bar.top() - 0.45 * u), pos2(at, bar.top() - 0.05 * u)],
        look::CYAN,
        Stroke::NONE,
    ));
}
