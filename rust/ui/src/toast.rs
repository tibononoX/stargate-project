//! A toast: a short word top right of the screen, in a small frame switched on as a screen is (UI_STYLE, "What moves"), a square before its
//! words: amber, breathing while something is in hand, steady once it is not. Under where one is while a menu is open.
use egui::{Rect, Stroke, Ui, pos2, vec2};

use crate::look;

/// What a toast says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Toast {
    pub text: &'static str,
    /// Still in hand: its square breathes.
    pub busy: bool,
}

/// How long its square takes to breathe in and out, s.
const BREATH: f64 = 2.2;

/// Drawn on `screen`, switched on `since` seconds ago (`time`, now); `low`: a menu is open, where one is stands over it.
pub fn drawn(ui: &Ui, screen: Rect, t: Toast, (since, time): (f64, f64), low: bool, still: bool) {
    let open = if still { 1.0 } else { (since / crate::OPENS).clamp(0.0, 1.0) as f32 };
    let words_on = if still { 1.0 } else { ((since - crate::OPENS) / crate::WORDS).clamp(0.0, 1.0) as f32 };
    let p = ui.painter();
    let words = p.layout_no_wrap(t.text.into(), look::read(1.0), look::faded(look::TEXT, words_on));
    let size = vec2(words.size().x + 3.6 * look::UNIT, 2.8 * look::UNIT);
    let top = screen.top() + if low { 9.0 } else { 1.5 } * look::UNIT;
    let r = Rect::from_min_size(pos2(screen.right() - 1.5 * look::UNIT - size.x, top), size);
    p.extend(look::framed(r, open, look::glassed(ui)));
    if words_on <= 0.0 {
        return;
    }
    let breath = if t.busy && !still { 0.55 + 0.45 * (time * std::f64::consts::TAU / BREATH).cos() as f32 } else { 1.0 };
    let square = Rect::from_center_size(pos2(r.left() + 1.4 * look::UNIT, r.center().y), vec2(0.6, 0.6) * look::UNIT);
    p.rect_filled(square, 0.0, look::faded(look::AMBER, breath * words_on));
    p.rect_stroke(square, 0.0, Stroke::new(1.0, look::faded(look::AMBER, words_on)), egui::StrokeKind::Inside);
    p.galley(pos2(square.right() + 0.6 * look::UNIT, r.center().y - words.size().y / 2.0), words, look::TEXT);
}
