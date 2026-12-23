//! The trends of the game's frames: what changed from the earlier runs to the later ones, like for like; run by run at the place picked; place by
//! place; and which parts of a frame became lighter or heavier.
use egui::{Align2, Color32, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::Shown;
use super::past::{Curve, curve};
use super::telemetry::{RED, capital, counted};
use crate::parts::{clicked, columns, heading, laid, none, say, scrolled, under};
use crate::view::trend::{Mark, Part, Place, STEADY, Trend, change, changes};

pub const NAMES: [&str; 3] = ["Average", "1% low", "0.1% low"];

/// "+15 %", "steady", a dash where it is not known; green for more frames, red for fewer.
pub fn words(of: Option<f32>) -> (String, Color32) {
    match of {
        None => ("\u{2013}".into(), look::SECOND),
        Some(c) if c.abs() < STEADY => ("steady".into(), look::TEXT),
        Some(c) => (format!("{}{:.0} %", if c > 0.0 { "+" } else { "\u{2212}" }, 100.0 * c.abs()), if c > 0.0 { look::GREEN } else { RED }),
    }
}
fn fps(of: Option<f32>) -> String {
    of.map_or("\u{2013}".into(), |v| format!("{v:.0}fps"))
}

/// Its line among the runs: the three changes, in the order of the frames a second.
pub fn line(ui: &mut Ui, t: &Trend, on: bool) -> bool {
    let (r, seen) = clicked(ui, 3.7, on);
    let p = ui.painter();
    p.text(r.min, Align2::LEFT_TOP, "Trends", look::strong(1.1), look::WHITE);
    let told = if t.places.is_empty() { "Nothing run twice alike".into() } else { format!("{} compared, like for like", counted(t.runs)) };
    p.text(r.min + vec2(0.0, 1.45 * UNIT), Align2::LEFT_TOP, told, look::read(0.9), look::SECOND);
    if !t.places.is_empty() {
        let mut x = r.right();
        for (k, c) in changes(t.before, t.after).into_iter().enumerate().rev() {
            let (words, colour) = words(c);
            x = p.text(pos2(x, r.top()), Align2::RIGHT_TOP, words, look::strong(0.95), colour).left();
            if k > 0 {
                x = p.text(pos2(x, r.top()), Align2::RIGHT_TOP, " / ", look::read(0.95), look::SECOND).left();
            }
        }
    }
    seen.clicked()
}

pub fn draw(ui: &mut Ui, r: Rect, t: &Trend, shown: &mut Shown) {
    let p = ui.painter();
    let below = r.top() + say(p, r.min, laid(p, "Trends", look::titled(1.3), look::WHITE, r.width(), 1)) + 0.4 * UNIT;
    let told = format!("{} \u{b7} each place's later runs against its earlier ones", counted(t.runs));
    let below = below + say(p, pos2(r.left(), below), laid(p, &told, look::read(1.0), look::TEXT, r.width(), 1)) + 1.0 * UNIT;
    let rest = Rect::from_min_max(pos2(r.left(), below), r.max);
    let Some(picked) = shown.place.as_ref().and_then(|n| t.places.iter().find(|p| p.name == *n)).or(t.places.first()) else {
        ui.scope_builder(egui::UiBuilder::new().max_rect(rest), |ui| none(ui, "No place was run twice alike in that time."));
        return;
    };
    let (place, rest) = under(rest, 7.0);
    for (k, r) in columns(place, [1.0; 3], 1.3).into_iter().enumerate() {
        plaque(ui, r, NAMES[k], t.before[k], t.after[k]);
    }
    let rest = heading(ui, under(rest, 1.4).1, &picked.name);
    let (place, rest) = under(under(rest, 0.4).1, 13.6);
    for (k, r) in columns(place, [1.0; 3], 1.3).into_iter().enumerate() {
        runs(ui, r, k, picked);
    }
    let [whose, card, cpu] = columns(under(rest, 1.6).1, [1.0; 3], 2.4);
    let place = heading(ui, whose, "Place by place");
    let name = picked.name.clone();
    scrolled(ui, place, "places", |ui| {
        for one in &t.places {
            if row(ui, one, one.name == name) {
                shown.place = Some(one.name.clone());
            }
        }
    });
    for ((r, name), of) in [(card, "On the graphics card"), (cpu, "On the processor")].into_iter().zip(&t.parts) {
        let place = heading(ui, r, name);
        scrolled(ui, place, name, |ui| {
            if of.is_empty() {
                none(ui, "Not told by these runs.");
            }
            of.iter().for_each(|one| part(ui, one));
        });
    }
}

/// What a rate is now, what it was, by how much it changed.
fn plaque(ui: &Ui, r: Rect, name: &str, before: Option<f32>, after: Option<f32>) {
    let p = ui.painter();
    p.rect_filled(r, 0.0, look::faded(look::DEEP, 0.6));
    p.rect_stroke(r, 0.0, Stroke::new(1.0, look::faded(look::LINE, 0.5)), StrokeKind::Inside);
    let inside = r.shrink2(vec2(1.4, 0.95) * UNIT);
    p.text(inside.min, Align2::LEFT_TOP, name, look::read(1.0), look::SECOND);
    let (words, colour) = words(change(before, after));
    p.text(inside.min + vec2(0.0, 1.35 * UNIT), Align2::LEFT_TOP, words, look::strong(1.75), colour);
    p.text(inside.left_bottom(), Align2::LEFT_BOTTOM, format!("{}, from {}", fps(after), fps(before)), look::read(1.0), look::TEXT);
}

/// A place's runs one by one, a mark each; a line at what the earlier ones make together, one at what the later do.
fn runs(ui: &mut Ui, r: Rect, k: usize, of: &Place) {
    let most = of.marks.iter().filter_map(|m| m.rates[k]).fold(0.0, f32::max);
    let top = ((most / 10.0).ceil() * 10.0).max(10.0);
    let part = |m: &Mark| m.rates[k].map(|v| v / top);
    let says = |m: &Mark| [m.when.clone(), format!("{}, {}\n\n{}", m.when, m.who, [0, 1, 2].map(|k| format!("{} {}", NAMES[k], fps(m.rates[k]))).join("\n"))];
    let g = curve(ui, r, &Curve { name: NAMES[k], marks: [format!("{top:.0}"), format!("{:.0}", top / 2.0)], of: &part, hot: 2.0, says }, &of.marks);
    let cut = g.left() + g.width() * of.earlier as f32 / of.marks.len() as f32;
    let (_, colour) = words(change(of.before[k], of.after[k]));
    for (rate, from, to, colour) in [(of.before[k], g.left(), cut, look::WHITE), (of.after[k], cut, g.right(), colour)] {
        if let Some(rate) = rate {
            ui.painter().hline(from..=to, g.bottom() - (rate / top).min(1.0) * g.height(), Stroke::new(2.0, colour));
        }
    }
}

fn row(ui: &mut Ui, one: &Place, on: bool) -> bool {
    let (r, seen) = clicked(ui, 3.9, on);
    let p = ui.painter();
    let runs = p.text(r.right_top(), Align2::RIGHT_TOP, counted(one.marks.len()), look::read(0.9), look::SECOND);
    say(p, r.min, laid(p, &one.name, look::strong(0.98), look::WHITE, runs.left() - r.left() - UNIT, 1));
    let of = changes(one.before, one.after);
    for (k, at) in columns(r, [1.0; 3], 0.6).into_iter().enumerate() {
        let (words, colour) = words(of[k]);
        let name = p.text(at.min + vec2(0.0, 1.5 * UNIT), Align2::LEFT_TOP, NAMES[k], look::read(0.88), look::SECOND);
        p.text(pos2(name.right() + 0.5 * UNIT, name.top()), Align2::LEFT_TOP, words, look::strong(0.88), colour);
    }
    seen.clicked()
}

/// A part of a frame: from how long to how long; less is better.
fn part(ui: &mut Ui, one: &Part) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - 0.6 * UNIT, 2.2 * UNIT), Sense::hover());
    let (p, y) = (ui.painter(), r.center().y);
    let by = one.after - one.before;
    // (Under a tenth of a ms, and what is less than a twentieth of it, is what two runs of the same thing differ by.)
    let steady = by.abs() < 0.1 || by.abs() < 0.05 * one.before;
    let (words, colour) = if steady { ("steady".into(), look::TEXT) } else { (format!("{}{:.1} ms", if by > 0.0 { "+" } else { "\u{2212}" }, by.abs()), if by < 0.0 { look::GREEN } else { RED }) };
    p.text(pos2(r.right(), y), Align2::RIGHT_CENTER, words, look::strong(0.98), colour);
    let from = p.text(pos2(r.right() - 5.6 * UNIT, y), Align2::RIGHT_CENTER, format!("{:.1} to {:.1}", one.before, one.after), look::read(0.95), look::SECOND);
    let name = laid(p, &capital(&one.name), look::read(1.0), look::TEXT, from.left() - r.left() - UNIT, 1);
    say(p, pos2(r.left(), y - name.size().y / 2.0), name);
    p.hline(r.x_range(), r.bottom(), Stroke::new(1.0, look::faded(look::LINE, 0.22)));
}
