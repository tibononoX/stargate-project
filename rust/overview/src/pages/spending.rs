//! The trends of the tokens: what changed against as long a time before, over the time picked; mark by mark; and what moved it.
use egui::{Align2, Color32, Rect, Sense, Stroke, Ui, pos2};
use ui::look::{self, UNIT};

use super::past::Curve;
use super::trends::{against, changed, plaque, sign};
use crate::parts::{columns, heading, laid, none, say, under};
use crate::view::spending::{Kind, Measure, Moved, Trend};
use crate::view::tokens::{money, nice};

/// A line of the lists, units.
const LINE: f32 = 2.0;

/// By how much, and its colour: green for the same work at less, red for more; neither, where more is no worse.
fn words(m: &Measure) -> (String, Color32) {
    let by = m.before.zip(m.after).filter(|(b, _)| *b > 0.0).map(|(b, a)| (a / b - 1.0) as f32);
    let (words, _) = changed(by);
    let colour = if m.better { changed(by.map(|b| -b)).1 } else { look::WHITE };
    (words, colour)
}

/// Drawn from the top of `r`, as far down as it needs; gives where it ends.
pub fn draw(ui: &mut Ui, r: Rect, of: Option<&Trend>) -> f32 {
    let Some(t) = of else {
        ui.scope_builder(egui::UiBuilder::new().max_rect(r), |ui| none(ui, "Too little is kept to hold one time against another."));
        return r.top() + 3.0 * UNIT;
    };
    ui.painter().text(r.min, Align2::LEFT_TOP, format!("{}.", t.told), look::read(1.0), look::TEXT);
    let (place, rest) = under(under(r, 2.4).1, 7.0);
    let known = |kind: Kind, v: Option<f64>| v.map_or("\u{2013}".into(), |v| kind.told(v));
    for (m, r) in t.measures.iter().zip(columns(place, [1.0; 5], 1.2)) {
        plaque(ui, r, m.name, words(m), format!("{}, from {}", known(m.kind, m.after), known(m.kind, m.before)));
    }
    let (place, rest) = under(under(rest, 1.2).1, 13.6);
    for (m, r) in t.measures.iter().zip(columns(place, [1.0; 5], 1.2)) {
        marks(ui, r, m, t);
    }
    let rest = under(rest, 1.8).1;
    let mut low = rest.top();
    for ((name, all), r) in ["By category, a day", "By what was done, a day", "By session, a day"].into_iter().zip(&t.lists).zip(columns(rest, [1.0; 3], 2.4)) {
        let mut place = heading(ui, r, name);
        if all.is_empty() {
            ui.scope_builder(egui::UiBuilder::new().max_rect(place), |ui| none(ui, "Nothing to speak of."));
        }
        for one in all {
            let (r, rest) = under(place, LINE);
            line(ui, r, one);
            place = rest;
        }
        low = low.max(place.top() + if all.is_empty() { 3.0 * UNIT } else { 0.0 });
    }
    low
}

/// A figure mark by mark, with a line at what it was before and one at what it is.
fn marks(ui: &mut Ui, r: Rect, m: &Measure, t: &Trend) {
    let top = nice(m.each.iter().flatten().copied().fold(0.0, f64::max));
    let all: Vec<(&[String; 2], Option<f64>, Kind)> = t.marks.iter().zip(&m.each).map(|(when, v)| (when, *v, m.kind)).collect();
    let part = |one: &(&[String; 2], Option<f64>, Kind)| one.1.map(|v| (v / top) as f32);
    let says = |one: &(&[String; 2], Option<f64>, Kind)| [one.0[0].clone(), format!("{}\n\n{}", one.0[1], one.1.map_or("not known".into(), |v| one.2.told(v)))];
    let curve = Curve { name: "", marks: [short(m.kind, top), short(m.kind, top / 2.0)], of: &part, hot: 2.0, says };
    against(ui, r, (m.name, &curve), &all, t.earlier, ([m.before, m.after].map(|v| v.map(|v| (v / top) as f32)), words(m).1));
}
/// A scale's end in the least room: "$1.2 k", "$0.40", "200 k".
fn short(kind: Kind, v: f64) -> String {
    match kind {
        Kind::Money if v >= 1000.0 => format!("${} k", (v / 100.0).round() / 10.0),
        Kind::Money if v >= 10.0 => format!("${v:.0}"),
        Kind::Money => money(v),
        _ => kind.told(v).replace(".0 ", " "),
    }
}

/// One that moved: from how much to how much a day.
fn line(ui: &mut Ui, r: Rect, one: &Moved) {
    let seen = ui.interact(r, ui.scope_id().with(("moved", r.min.x as i32, one.name.as_str())), Sense::hover());
    let (p, y) = (ui.painter(), r.center().y);
    if seen.hovered() {
        p.rect_filled(r, 0.0, look::faded(look::LINE, 0.08));
    }
    p.hline(r.x_range(), r.top(), Stroke::new(1.0, look::faded(look::LINE, 0.25)));
    let by = one.after - one.before;
    p.text(pos2(r.right(), y), Align2::RIGHT_CENTER, format!("{}{}", sign(by as f32), money(by.abs())), look::strong(1.0), look::WHITE);
    let from = p.text(pos2(r.right() - 6.4 * UNIT, y), Align2::RIGHT_CENTER, format!("{} to {}", money(one.before), money(one.after)), look::read(0.95), look::SECOND);
    let name = laid(p, &one.name, look::strong(1.0), look::TEXT, from.left() - r.left() - UNIT, 1);
    say(p, pos2(r.left(), y - name.size().y / 2.0), name);
    seen.on_hover_ui_at_pointer(|ui| crate::parts::tip(ui, &one.name));
}
