//! A world being opened (the owner, 2026-12-22, of the Ascended Editor's: "make the viewport black with a loading screen & progress bar until
//! the scene is fully loaded"; "I want that loading screen on the normal game too, it's really good"): the view black, the world's name, the
//! steps it goes through each with its square (done green, in hand amber, to come empty, as docs/UI_STYLE.md's rows with a state), and a bar
//! cut in segments of the whole. What the steps are and where it is, the caller's (`desk::opening::Loading`).
use egui::{Align2, Rect, Stroke, StrokeKind, pos2, vec2};

use crate::look;

/// The bar's segments.
const SEGMENTS: usize = 32;
/// Its pulse (the owner, 2026-12-22: "a left to right pulsating effect to the loading bar to show the user the screen isn't frozen"): a brighter
/// band sweeping it from left to right once so many seconds, so wide each side of its middle, of the bar; still where the player asks for less
/// motion (docs/UI_STYLE.md, "What moves").
const PULSE: f64 = 1.8;
const BAND: f64 = 0.12;

/// What is said: the world's name; its steps, how much of the bar each is (as many, 1 in all), the one it is at (those before it done) and how far into it, 0 to 1 (0: not counted).
#[derive(Clone, Debug, PartialEq)]
pub struct Opening {
    pub name: String,
    pub steps: &'static [&'static str],
    pub shares: &'static [f64],
    pub step: usize,
    pub within: f64,
}
impl Opening {
    /// How far of the whole, 0 to 1.
    pub fn done(&self) -> f64 {
        let (before, of) = (self.shares.iter().take(self.step).sum::<f64>(), self.shares.get(self.step).copied().unwrap_or(0.0));
        (before + of * self.within.clamp(0.0, 1.0)).min(1.0)
    }
}

/// Drawn over `r`, a view's rectangle (the window's, the game's), at `time`, s; `still`: no pulse.
pub fn drawn(p: &egui::Painter, o: &Opening, r: Rect, (time, still): (f64, bool)) {
    let (p, u) = (p.with_clip_rect(r), look::UNIT);
    let steps = o.steps;
    p.rect_filled(r, 0.0, look::GROUND);
    let (row, wide) = (1.6 * u, (26.0 * u).min(r.width() - 2.0 * u));
    let high = 4.2 * u + steps.len() as f32 * row + 1.8 * u;
    let (left, top) = (r.center().x - wide / 2.0, r.center().y - high / 2.0);
    p.text(pos2(left, top), Align2::LEFT_TOP, "OPENING", look::strong(0.7), look::SECOND);
    p.text(pos2(left, top + 1.1 * u), Align2::LEFT_TOP, &o.name, look::titled(1.5), look::CYAN);
    for (k, step) in steps.iter().enumerate() {
        let y = top + 4.2 * u + k as f32 * row;
        let square = Rect::from_center_size(pos2(left + 0.35 * u, y + 0.5 * u), vec2(0.6 * u, 0.6 * u));
        let (fill, text, state) = match k.cmp(&o.step) {
            std::cmp::Ordering::Less => (Some(look::GREEN), look::TEXT, "done".to_string()),
            std::cmp::Ordering::Equal => (Some(look::AMBER), look::WHITE, if o.within > 0.0 { format!("{:.0} %", 100.0 * o.within) } else { "…".into() }),
            std::cmp::Ordering::Greater => (None, look::SECOND, String::new()),
        };
        match fill {
            Some(c) => p.rect_filled(square, 0.0, c),
            None => p.rect_stroke(square, 0.0, Stroke::new(1.0, look::faded(look::LINE, 0.6)), StrokeKind::Inside),
        };
        p.text(pos2(left + 1.2 * u, y), Align2::LEFT_TOP, *step, look::read(0.95), text);
        p.text(pos2(left + wide, y), Align2::RIGHT_TOP, state, look::read(0.85), if k == o.step { look::AMBER } else { look::GREEN });
        if k + 1 < steps.len() {
            p.hline(left..=left + wide, y + row - 0.3 * u, Stroke::new(1.0, look::faded(look::LINE, 0.25)));
        }
    }
    // (The bar: cut in segments like a level meter, each lit as far as the whole has come; its pulse brightens those it passes over.)
    let at = (time / PULSE).fract() * (1.0 + 4.0 * BAND) - 2.0 * BAND;
    let (y, gap) = (top + 4.2 * u + steps.len() as f32 * row + 0.6 * u, 0.15 * u);
    let one = (wide - gap * (SEGMENTS - 1) as f32) / SEGMENTS as f32;
    for k in 0..SEGMENTS {
        let cell = Rect::from_min_size(pos2(left + k as f32 * (one + gap), y), vec2(one, 0.7 * u));
        let x = (k as f64 + 0.5) / SEGMENTS as f64;
        let glow = if still { 0.0 } else { (-((x - at) / BAND).powi(2)).exp() as f32 };
        let colour = match x <= o.done() {
            true => look::CYAN.lerp_to_gamma(look::WHITE, 0.7 * glow),
            false => look::faded(look::LINE, 0.18).lerp_to_gamma(look::faded(look::CYAN, 0.5), 0.6 * glow),
        };
        p.rect_filled(cell, 0.0, colour);
    }
}
