//! The day bar under the view (the owner, 2026-12-22: "The viewport should always have a draggable day length timebar to shift the time live
//! instead of using light & layers tab"): one day of the world's own clock, 0 to 24 h, its hours marked; the hour where the view is, its
//! handle; dragged or clicked, the world's clock goes there at once; a day sooner or later at its ends. Under the view's picture, so that
//! the view's own mouse (looking, turning round) stops above it.
use egui::{Align2, Rect, Sense, Stroke, pos2, vec2};
use ui::look;

use crate::view::View;

/// Its height, units.
pub const HIGH: f32 = 2.6;

/// An hour as the game's clock shows it.
pub fn told(hour: f64) -> String {
    format!("{:02}:{:02}", hour.floor() as u32 % 24, ((hour.fract() * 60.0).floor() as u32).min(59))
}

/// The bar laid in `strip`, for the view shown (none: no world is there yet); `held`: its hour told, nothing taken, while its loading screen is up.
pub fn ui(ui: &mut egui::Ui, strip: Rect, mut view: Option<&mut View>, held: bool) {
    let u = look::UNIT;
    let p = ui.painter_at(strip);
    p.rect_filled(strip, 0.0, look::GROUND);
    p.hline(strip.x_range(), strip.top(), Stroke::new(1.0, look::faded(look::LINE, 0.4)));
    let (cy, hour) = (strip.center().y, view.as_ref().and_then(|v| v.here().hour));
    let sense = |s: Sense| if held { Sense::hover() } else { s };
    p.text(pos2(strip.left() + 0.9 * u, cy), Align2::LEFT_CENTER, hour.map_or_else(|| "–".to_string(), told), look::strong(1.1), look::CYAN);
    let sooner = Rect::from_center_size(pos2(strip.left() + 6.4 * u, cy), vec2(1.8 * u, 1.6 * u));
    let later = Rect::from_center_size(pos2(strip.right() - 1.6 * u, cy), vec2(1.8 * u, 1.6 * u));
    for (r, by, words, sign) in [(sooner, -24.0, "A day sooner, the hour kept", "‹"), (later, 24.0, "A day later, the hour kept", "›")] {
        let pressed = ui.interact(r, ui.scope_id().with(words), sense(Sense::click())).on_hover_text(words);
        let lit = pressed.hovered() && !held;
        if lit {
            p.rect_filled(r, 0.0, look::faded(look::LINE, 0.15));
        }
        p.text(r.center(), Align2::CENTER_CENTER, sign, look::strong(1.3), if lit { look::CYAN } else { look::SECOND });
        if let (true, Some(v)) = (pressed.clicked(), &mut view) {
            v.flown.later(by);
        }
    }
    let bar = Rect::from_min_max(pos2(sooner.right() + 0.8 * u, cy - 0.75 * u), pos2(later.left() - 0.8 * u, cy + 0.15 * u));
    let moved = ui.interact(bar.expand2(vec2(0.0, 0.5 * u)), ui.scope_id().with("the day bar"), sense(Sense::click_and_drag()));
    drawn(&p, bar, hour, !held && (moved.hovered() || moved.dragged()));
    if let (Some(at), Some(v)) = (moved.interact_pointer_pos().filter(|_| moved.dragged() || moved.clicked()), view) {
        v.set_hour(f64::from(((at.x - bar.left()) / bar.width()).clamp(0.0, 0.9999)) * 24.0);
    }
}

/// The day: its hours marked, every sixth named under it; the hour's share filled, its handle.
fn drawn(p: &egui::Painter, bar: Rect, hour: Option<f64>, lit: bool) {
    let u = look::UNIT;
    p.rect_filled(bar, 0.0, look::DEEP);
    let x = |h: f64| bar.left() + bar.width() * (h / 24.0) as f32;
    if let Some(h) = hour {
        p.rect_filled(Rect::from_min_max(bar.min, pos2(x(h), bar.bottom())), 0.0, look::faded(look::CYAN, 0.35));
    }
    for h in 0..=24 {
        let long = h % 6 == 0;
        let top = if long { bar.top() } else { bar.bottom() - 0.35 * u };
        p.line_segment([pos2(x(f64::from(h)), top), pos2(x(f64::from(h)), bar.bottom())], Stroke::new(1.0, look::faded(look::LINE, if long { 0.8 } else { 0.45 })));
        if long {
            p.text(pos2(x(f64::from(h)), bar.bottom() + 0.15 * u), Align2::CENTER_TOP, format!("{h:02}"), look::read(0.7), look::SECOND);
        }
    }
    p.rect_stroke(bar, 0.0, Stroke::new(1.0, if lit { look::CYAN } else { look::LINE }), egui::StrokeKind::Inside);
    if let Some(h) = hour {
        let at = x(h);
        p.line_segment([pos2(at, bar.top() - 0.25 * u), pos2(at, bar.bottom())], Stroke::new(2.0, look::WHITE));
        p.add(egui::Shape::convex_polygon(
            vec![pos2(at - 0.35 * u, bar.top() - 0.45 * u), pos2(at + 0.35 * u, bar.top() - 0.45 * u), pos2(at, bar.top() - 0.05 * u)],
            look::CYAN,
            Stroke::NONE,
        ));
    }
}
