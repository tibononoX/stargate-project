//! The turns looked back on, under the turns' page: their figures, the time cut in stretches, whose time and what for, what failed and what took the longest.
use egui::{Align2, Color32, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2};
use ui::look::{self, UNIT};

use super::turns::{column, lower};
use super::{Shown, line};
use crate::clock::{DAY, HOUR, MINUTE, took};
use crate::parts::{Bit, columns, dropdown, heading, laid, none, plaque, pointed, say, tip, under};
use crate::view::View;
use crate::view::past::{Back, OVER, Share, Stretch};
use crate::view::runs::Span;

/// What a session's turns ran, of it what those that failed ran (the owner, 2026-12-25), and what they waited: told apart by eyes that see colours otherwise too.
const RAN: Color32 = look::LINE;
const LOST: Color32 = look::AMBER;
const WAITED: Color32 = look::BLUE;
/// A row of the two tables, units.
const ROW: f32 = 2.3;

/// The menu of the times to look back over. "This week" is the plan's, from when it last started again (the owner, 2026-12-25: "from reset to reset"): one to
/// pick once that is known; picked already, it stays, whatever was read first.
pub(super) fn times(ui: &mut Ui, at: Pos2, id: &str, v: &View, all: &[(Span, &str)], picked: &mut usize) {
    let there: Vec<usize> = (0..all.len()).filter(|k| all[*k].0 != Span::Plan || v.week.is_some() || k == picked).collect();
    let names: Vec<String> = there.iter().map(|k| all[*k].1.to_string()).collect();
    let mut k = there.iter().position(|k| k == picked).unwrap_or(0);
    dropdown(ui, Rect::from_min_size(at, vec2(18.0, 2.0) * UNIT), id, &names, &mut k);
    *picked = there[k];
}
/// Draws them from the top of `r`, as far down as they need; gives where they end.
pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) -> f32 {
    let rest = heading(ui, r, "Looking back");
    times(ui, pos2(r.right() - 18.0 * UNIT, r.top() - 0.3 * UNIT), "over", v, &OVER, &mut shown.over);
    let rest = under(rest, 0.9).1;
    let Some(b) = &v.past else { return said(ui, rest, "Looking.") };
    if b.tiles.is_empty() {
        return said(ui, rest, "No job ended in that time.");
    }
    let (place, rest) = under(rest, 7.0);
    for (t, r) in b.tiles.iter().zip(columns(place, [1.0; 5], 1.2)) {
        plaque(ui.painter(), r, t, false);
    }
    let (place, rest) = under(under(rest, 1.4).1, 13.6);
    let most = nice(b.stretches.iter().map(|s| s.waited.unwrap_or(0)).max().unwrap_or(0));
    let hundredth = ["100 %".to_string(), "50 %".into()];
    let says = |s: &Stretch| [s.when.clone(), s.tip.clone()];
    let curves = [
        Curve { name: "Jobs at once", marks: ["3".into(), "1.5".into()], of: &|s: &Stretch| Some(s.taken / 1.5), hot: 2.0, says },
        Curve { name: "How long a job waited in line, usually", marks: [took(most), took(most / 2)], of: &|s| s.waited.map(|w| w as f32 / most as f32), hot: 2.0, says },
        Curve { name: "The processor while jobs ran", marks: hundredth, of: &|s| s.processor, hot: 0.9, says },
    ];
    for (c, r) in curves.iter().zip(columns(place, [1.0; 3], 1.3)) {
        curve(ui, r, c, &b.stretches);
    }
    let end = tables(ui, under(rest, 1.8).1, b);
    // (What there is to look into: each with its words, not a figure alone.)
    let below = Rect::from_min_max(pos2(r.left(), end + 2.0 * UNIT), r.max);
    let mut low = end;
    let lists = [("What failed", &b.failed, "Nothing failed."), ("What took the longest", &b.longest, "")];
    for ((name, all, nothing), r) in lists.into_iter().zip(columns(below, [1.0; 2], 3.4)) {
        let place = lower(heading(ui, r, name), 0.3);
        if all.is_empty() {
            low = low.max(said(ui, place, nothing));
            continue;
        }
        low = low.max(column(ui, place, |ui| line::done(ui, all, f32::INFINITY)).1);
    }
    low
}
fn said(ui: &mut Ui, r: Rect, words: &str) -> f32 {
    ui.scope_builder(UiBuilder::new().max_rect(r), |ui| none(ui, words));
    r.top() + 3.0 * UNIT
}
/// The round time a scale ends at.
fn nice(most: i64) -> i64 {
    [2 * MINUTE, 10 * MINUTE, 20 * MINUTE, 30 * MINUTE, HOUR, 2 * HOUR, 4 * HOUR, 6 * HOUR, 12 * HOUR, DAY].into_iter().find(|m| *m >= most).unwrap_or((most / (2 * DAY) + 1) * 2 * DAY)
}

/// What a stretch of time held, or a run, a mark each. Drawn, it gives where its marks stand.
pub(super) struct Curve<'a, T> {
    pub name: &'a str,
    /// What its top line stands for, and the one half way.
    pub marks: [String; 2],
    pub of: &'a dyn Fn(&T) -> Option<f32>,
    /// From where it is one to look at.
    pub hot: f32,
    /// When one was, and all of it in words.
    pub says: fn(&T) -> [String; 2],
}
pub(super) fn curve<T>(ui: &mut Ui, r: Rect, c: &Curve<T>, all: &[T]) -> Rect {
    let seen = ui.interact(r, ui.scope_id().with(c.name), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 0.0, look::faded(look::DEEP, 0.4));
    p.rect_stroke(r, 0.0, Stroke::new(1.0, look::faded(look::LINE, 0.45)), StrokeKind::Inside);
    let inside = r.shrink2(vec2(1.1, 0.8) * UNIT);
    p.text(inside.min, Align2::LEFT_TOP, c.name, look::read(1.0), look::SECOND);
    let g = Rect::from_min_max(inside.min + vec2(4.6, 2.5) * UNIT, inside.max - vec2(0.0, 1.7) * UNIT);
    let lines = [c.marks[0].as_str(), &c.marks[1], "0"];
    for (k, mark) in lines.iter().enumerate() {
        let y = g.top() + g.height() * k as f32 / 2.0;
        p.hline(g.x_range(), y, Stroke::new(1.0, look::faded(look::LINE, if k == 2 { 0.5 } else { 0.18 })));
        p.text(pos2(g.left() - 0.6 * UNIT, y), Align2::RIGHT_CENTER, mark, look::read(0.9), look::SECOND);
    }
    if all.iter().all(|s| (c.of)(s).is_none()) {
        p.text(g.center(), Align2::CENTER_CENTER, "Not read in that time.", look::read(1.0), look::SECOND);
        return g;
    }
    let each = g.width() / all.len() as f32;
    let at = seen.hover_pos().filter(|m| g.x_range().contains(m.x)).map(|m| (((m.x - g.left()) / each) as usize).min(all.len() - 1));
    for (k, s) in all.iter().enumerate() {
        let x = g.left() + k as f32 * each;
        if at == Some(k) {
            p.rect_filled(Rect::from_min_max(pos2(x, g.top()), pos2(x + each, g.bottom())), 0.0, look::faded(look::LINE, 0.15));
        }
        let Some(part) = (c.of)(s).filter(|v| *v > 0.0) else { continue };
        let top = (g.bottom() - part.min(1.0) * g.height()).min(g.bottom() - 1.0);
        let colour = if part >= c.hot { look::AMBER } else { RAN };
        p.rect_filled(Rect::from_min_max(pos2(x + 1.0, top), pos2((x + each - 1.0).max(x + 2.0), g.bottom())), 0.0, colour);
    }
    // (The first, the middle one and the last: under more of them the words would touch.)
    let mut said = vec![0];
    if all.len() > 2 {
        said.push(all.len() / 2);
    }
    if all.len() > 1 {
        said.push(all.len() - 1);
    }
    for k in said {
        let (x, side) = match k {
            0 => (g.left(), Align2::LEFT_BOTTOM),
            k if k + 1 == all.len() => (g.right(), Align2::RIGHT_BOTTOM),
            k => (g.left() + (k as f32 + 0.5) * each, Align2::CENTER_BOTTOM),
        };
        p.text(pos2(x, inside.bottom() + 0.2 * UNIT), side, &(c.says)(&all[k])[0], look::read(0.9), look::SECOND);
    }
    if let Some(k) = at {
        seen.on_hover_ui_at_pointer(|ui| tip(ui, &(c.says)(&all[k])[1]));
    }
    g
}

/// The columns of a table, from its right edge: what each is called, how far its end is.
const ENDS: [(&str, f32); 4] = [("Failed", 0.4), ("Waits", 5.0), ("Runs", 10.4), ("Jobs", 15.4)];
const NAME: f32 = 14.4;

/// Whose time, and what for: a bar each, what they ran, those that failed last, then what they waited; one job's usual times beside.
fn tables(ui: &mut Ui, r: Rect, b: &Back) -> f32 {
    let mut end = r.top();
    for ((name, all), r) in [("By session", &b.sessions), ("By what they do", &b.kinds)].into_iter().zip(columns(r, [1.0; 2], 3.4)) {
        let place = heading(ui, r, name);
        let p = ui.painter();
        for (word, far) in ENDS {
            p.text(pos2(place.right() - far * UNIT, place.top()), Align2::RIGHT_TOP, word, look::read(0.9), look::SECOND);
        }
        // (Which part of the bar is which: a square of each colour, its word.)
        let mut x = place.left() + NAME * UNIT;
        for (word, colour) in [("Ran", RAN), ("Failed", LOST), ("Waited", WAITED)] {
            p.rect_filled(Rect::from_min_size(pos2(x, place.top() + 0.4 * UNIT), vec2(0.6, 0.6) * UNIT), 0.0, colour);
            x = p.text(pos2(x + 0.9 * UNIT, place.top()), Align2::LEFT_TOP, word, look::read(0.9), look::SECOND).right() + 0.9 * UNIT;
        }
        let most = all.iter().map(|s| s.ran + s.waited).max().unwrap_or(1).max(1);
        let mut y = place.top() + 1.7 * UNIT;
        for s in all {
            let r = Rect::from_min_max(pos2(place.left(), y), pos2(place.right(), y + ROW * UNIT));
            let seen = ui.interact(r, ui.scope_id().with((name, s.name.as_str())), Sense::hover());
            let bits = share(ui.painter(), r, s, most, seen.hovered());
            pointed(ui, seen, &bits, &format!("{}\n\n{}", s.name, s.tip));
            y += ROW * UNIT;
        }
        end = end.max(y);
    }
    end
}
fn share(p: &Painter, r: Rect, s: &Share, most: i64, over: bool) -> Vec<Bit> {
    let y = r.center().y;
    if over {
        p.rect_filled(r, 0.0, look::faded(look::LINE, 0.08));
    }
    p.hline(r.x_range(), r.top(), Stroke::new(1.0, look::faded(look::LINE, 0.25)));
    let name = laid(p, &s.name, look::strong(1.0), look::TEXT, (NAME - 0.8) * UNIT, 1);
    say(p, pos2(r.left(), y - name.size().y / 2.0), name);
    let (from, to) = (r.left() + NAME * UNIT, r.right() - (ENDS[3].1 + 3.6) * UNIT);
    let jobs = |n: usize| if n == 1 { "1 job".to_string() } else { format!("{n} jobs") };
    let went = s.turns - s.failed;
    let parts = [
        (s.ran - s.lost, went, RAN, format!("Ran: {}, {} that went well", took(s.ran - s.lost), jobs(went))),
        (s.lost, s.failed, LOST, format!("Failed: {}, {}", took(s.lost), jobs(s.failed))),
        (s.waited, s.turns, WAITED, format!("Waited: {} in line, {}", took(s.waited), jobs(s.turns))),
    ];
    let (mut x, mut bits) = (from, Vec::new());
    for (long, _, colour, says) in parts.into_iter().filter(|b| b.1 > 0) {
        let one = Rect::from_min_size(pos2(x, y - 0.45 * UNIT), vec2(((to - from).max(0.0) * long as f32 / most as f32).max(1.0), 0.9 * UNIT));
        p.rect_filled(one, 0.0, colour);
        x = one.right() + 2.0;
        bits.push((one, says));
    }
    let words = [
        (s.failed.to_string(), if s.failed > 0 { look::AMBER } else { look::SECOND }),
        (took(s.waits), look::TEXT),
        (s.usual.map_or(String::new(), took), look::TEXT),
        (s.turns.to_string(), look::WHITE),
    ];
    for ((_, far), (words, colour)) in ENDS.into_iter().zip(words) {
        p.text(pos2(r.right() - far * UNIT, y), Align2::RIGHT_CENTER, words, look::read(1.0), colour);
    }
    bits
}
