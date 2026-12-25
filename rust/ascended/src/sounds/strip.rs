//! What comes out, measured, drawn under the tuner's map: its loudness in figures, its spectrum held, and the same as a picture in time, where a loop shows as a
//! pattern and a click as a line.
use egui::{Align2, Color32, ColorImage, Rect, Shape, Stroke, TextureHandle, TextureOptions, pos2, vec2};
use sound::spectrum::{BANDS, at_hz, hz_of, level};
use ui::look;

use super::Sounds;
use super::measured::{COLUMNS, KEPT, figure};
use super::pictured::{DEEP, pitch, shade, top};

/// How high it is, units.
pub const HIGH: f32 = 12.0;
/// The picture in time as it was last laid, how many columns there were.
#[derive(Default)]
pub struct Picture {
    laid: Option<(usize, TextureHandle)>,
    top: f32,
}

impl Sounds {
    pub(super) fn strip(&mut self, ui: &egui::Ui, r: Rect) {
        let u = look::UNIT;
        let p = ui.painter_at(r.expand(2.0));
        p.hline(r.x_range(), r.top(), Stroke::new(1.0, look::faded(look::LINE, 0.3)));
        let inside = Rect::from_min_max(r.min + vec2(0.0, 0.6 * u), r.max);
        // (Narrow, its figures give way: one is said with the levels.)
        let narrow = r.width() < (super::map::NARROW - 2.0) * u;
        let (figures, rest) = inside.split_left_right_at_x(inside.left() + if narrow { 0.0 } else { 14.0 * u });
        if !narrow {
            self.loudness(&p, figures);
        }
        let (held, time) = rest.split_left_right_at_x(rest.left() + 0.42 * rest.width());
        self.spectrum(ui, &p, Rect::from_min_max(held.min + vec2(3.4 * u, 1.5 * u), held.max - vec2(1.6 * u, 1.3 * u)));
        self.in_time(ui, &p, Rect::from_min_max(time.min + vec2(2.6 * u, 1.5 * u), time.max - vec2(0.0, 1.3 * u)));
    }

    fn loudness(&self, p: &egui::Painter, r: Rect) {
        let u = look::UNIT;
        p.text(r.min, Align2::LEFT_TOP, "What comes out", look::titled(0.75), look::TEXT);
        let loud = self.measured.as_ref().and_then(|m| m.loud);
        let of = |f: fn(&(f32, f32, sound::meter::Loud)) -> f32| loud.as_ref().map_or("–".into(), |l| figure(f(l)));
        let rows = [("Over 0.4 s", of(|l| l.0), "LUFS"), ("Over 3 s", of(|l| l.1), "LUFS"), ("Since it began", of(|l| l.2.whole), "LUFS"), ("Quiet to loud", of(|l| l.2.range), "LU"), ("True peak", of(|l| l.2.peak), "dBFS")];
        for (k, (name, what, unit)) in rows.into_iter().enumerate() {
            let y = r.top() + (1.7 + 1.45 * k as f32) * u;
            p.text(pos2(r.left(), y), Align2::LEFT_TOP, name, look::read(0.85), look::SECOND);
            p.text(pos2(r.left() + 9.6 * u, y), Align2::RIGHT_TOP, what, look::strong(0.9), look::TEXT);
            p.text(pos2(r.left() + 10.0 * u, y), Align2::LEFT_TOP, unit, look::read(0.75), look::faded(look::SECOND, 0.8));
        }
    }

    /// Level by pitch.
    fn spectrum(&self, ui: &egui::Ui, p: &egui::Painter, r: Rect) {
        let u = look::UNIT;
        p.text(pos2(r.left(), r.top() - 1.5 * u), Align2::LEFT_TOP, format!("By pitch, held {:.0} s", self.look.held), look::titled(0.75), look::TEXT);
        let held = self.measured.as_ref().and_then(|m| m.held(self.look.held)).unwrap_or([f32::MIN; BANDS]);
        let most = held.iter().fold(f32::MIN, |a, l| a.max(*l));
        if most < -130.0 {
            p.text(r.center(), Align2::CENTER_CENTER, "–", look::read(0.9), look::SECOND);
            return;
        }
        let (high, low) = ((most / 10.0).ceil() * 10.0, (most / 10.0).ceil() * 10.0 - DEEP);
        let at = |band: f32, l: f32| pos2(egui::remap(band, 0.0..=BANDS as f32, r.x_range()), egui::remap_clamp(l, low..=high, r.bottom()..=r.top()));
        let grid = Stroke::new(1.0, look::faded(look::LINE, 0.2));
        for k in 0..=3 {
            let l = high - DEEP * k as f32 / 3.0;
            p.hline(r.x_range(), at(0.0, l).y, grid);
            p.text(pos2(r.left() - 0.3 * u, at(0.0, l).y), Align2::RIGHT_CENTER, format!("{l:.0}"), look::read(0.7), look::SECOND);
        }
        for f in [50.0, 200.0, 1000.0, 5000.0, 15_000.0] {
            let x = at(at_hz(f), low).x;
            p.vline(x, r.y_range(), grid);
            p.text(pos2(x, r.bottom() + 0.2 * u), Align2::CENTER_TOP, pitch(f), look::read(0.7), look::SECOND);
        }
        p.add(Shape::line(held.iter().enumerate().map(|(b, l)| at(b as f32 + 0.5, *l)).collect(), Stroke::new(2.0, look::CYAN)));
        if let Some(q) = ui.input(|i| i.pointer.hover_pos()).filter(|q| r.contains(*q)) {
            let b = (((q.x - r.left()) / r.width() * BANDS as f32) as usize).min(BANDS - 1);
            p.vline(q.x, r.y_range(), Stroke::new(1.0, look::faded(look::TEXT, 0.5)));
            let left = q.x > r.center().x;
            let (align, by) = if left { (Align2::RIGHT_TOP, -0.4 * u) } else { (Align2::LEFT_TOP, 0.4 * u) };
            p.text(pos2(q.x + by, r.top() + 0.1 * u), align, format!("{:.0} Hz, {:.0} dBFS", hz_of(b), held[b]), look::strong(0.8), look::TEXT);
        }
    }

    /// Pitch upward, time across, now at the right.
    fn in_time(&mut self, ui: &egui::Ui, p: &egui::Painter, r: Rect) {
        let u = look::UNIT;
        p.text(pos2(r.left(), r.top() - 1.5 * u), Align2::LEFT_TOP, format!("The last {KEPT} s"), look::titled(0.75), look::TEXT);
        p.rect_filled(r, 0.0, look::DEEP);
        if let Some(m) = &self.measured
            && !m.columns.is_empty()
        {
            let wide = KEPT * COLUMNS;
            if self.picture.laid.as_ref().is_none_or(|(n, _)| *n != m.drawn) {
                // (Its lightest follows the loudest of it, slowly down.)
                let now = top(m.columns.iter());
                self.picture.top = if now > self.picture.top || self.picture.laid.is_none() { now } else { self.picture.top.max(now) - 0.02 * (self.picture.top - now) };
                let mut pixels = vec![Color32::from_rgb(4, 12, 22); wide * BANDS];
                for (x, c) in m.columns.iter().rev().enumerate() {
                    for (b, power) in c.iter().enumerate() {
                        let [red, green, blue] = shade((level(*power) - self.picture.top) / DEEP + 1.0);
                        pixels[(BANDS - 1 - b) * wide + wide - 1 - x] = Color32::from_rgb(red, green, blue);
                    }
                }
                let (image, options) = (ColorImage::new([wide, BANDS], pixels), TextureOptions::LINEAR);
                match &mut self.picture.laid {
                    Some((n, t)) => {
                        t.set(image, options);
                        *n = m.drawn;
                    }
                    None => self.picture.laid = Some((m.drawn, ui.ctx().load_texture("the sound in time", image, options))),
                }
            }
            if let Some((_, t)) = &self.picture.laid {
                p.image(t.id(), r, Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), Color32::WHITE);
            }
        }
        for f in [50.0, 200.0, 1000.0, 5000.0, 15_000.0] {
            let y = egui::remap(at_hz(f), 0.0..=BANDS as f32, r.bottom()..=r.top());
            p.text(pos2(r.left() - 0.3 * u, y), Align2::RIGHT_CENTER, pitch(f), look::read(0.7), look::SECOND);
        }
        for t in (0..=KEPT).step_by(5) {
            let x = r.right() - t as f32 / KEPT as f32 * r.width();
            let (align, words) = if t == 0 { (Align2::RIGHT_TOP, "now".to_string()) } else { (Align2::CENTER_TOP, format!("{t} s ago")) };
            if t < KEPT {
                p.text(pos2(x, r.bottom() + 0.2 * u), align, words, look::read(0.7), look::SECOND);
            }
        }
    }
}
