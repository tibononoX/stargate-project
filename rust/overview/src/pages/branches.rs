//! The branches, drawn as the tree they are, the newest at the top: the game's own as a trunk, each branch not merged as a line from where it last met
//! it up to where it stands now, each merge with its foot at the trunk's left. Beside it, how many stand how; or the one opened, whole.
use egui::epaint::CubicBezierShape;
use egui::{Align2, Color32, Pos2, Rect, Response, Sense, Shape as Drawn, Stroke, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::Shown;
use crate::parts::{Shape, columns, heading, laid, none, row, say, scrolled};
use crate::read::git::TRUNK;
use crate::view::{Knot, Row, Stand, Stem, Tree, View};

/// A branch's row, how far apart the lines are, the room of the merges' feet left of the trunk, how high a line turns into it: units.
const HIGH: f32 = 5.1;
const LANE: f32 = 1.9;
const FEET: f32 = 2.6;
const TURN: f32 = 1.7;

pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let [left, right] = columns(r, [72.0, 40.0], 3.4);
    let t = &v.tree;
    scrolled(ui, left, "tree", |ui| tree(ui, t, &v.day, shown));
    let picked = shown.branch.clone().unwrap_or_default();
    if let Some(s) = t.stems.iter().chain([&t.trunk]).find(|s| s.name == picked) {
        stem_whole(ui, right, s);
    } else if let Some(k) = t.knots.iter().find(|k| k.id == picked) {
        knot_whole(ui, right, k);
    } else {
        standing(ui, right, t);
    }
}

fn colour(s: Stand) -> Color32 {
    match s {
        Stand::Merging | Stand::Waits => look::AMBER,
        Stand::Committed => look::HEADING,
        Stand::Written => look::SECOND,
        Stand::Left => look::faded(look::SECOND, 0.6),
    }
}

/// Which line each branch has, from the trunk's: those that met it last the nearest, so that none crosses another on its way there.
pub fn lanes(stems: &[Stem]) -> Vec<usize> {
    let mut by: Vec<usize> = (0..stems.len()).collect();
    by.sort_by_key(|k| (stems[*k].met.unwrap_or(usize::MAX), *k));
    let mut out = vec![0; stems.len()];
    for (lane, k) in by.into_iter().enumerate() {
        out[k] = lane + 1;
    }
    out
}

fn curve(from: Pos2, to: Pos2, by: [Pos2; 2], pen: Stroke) -> Drawn {
    CubicBezierShape::from_points_stroke([from, by[0], by[1], to], false, Color32::TRANSPARENT, pen).into()
}

fn tree(ui: &mut Ui, t: &Tree, today: &str, shown: &mut Shown) {
    let all = ui.available_rect_before_wrap();
    let lanes = lanes(&t.stems);
    let trunk = all.left() + FEET * UNIT;
    let words = trunk + (lanes.len() as f32 * LANE + 1.7) * UNIT;
    let under = ui.painter().add(Drawn::Noop);
    let is = |shown: &Shown, id: &str| shown.branch.as_deref() == Some(id);
    let pick = |shown: &mut Shown, id: &str| shown.branch = (!is(shown, id)).then(|| id.to_string());

    let mut tops = Vec::new();
    for (s, lane) in t.stems.iter().zip(&lanes) {
        let at = pos2(trunk + *lane as f32 * LANE * UNIT, 0.0);
        let (y, seen) = stem(ui, s, words, is(shown, &s.name));
        tops.push(pos2(at.x, y));
        if seen.clicked() {
            pick(shown, &s.name);
        }
    }
    let (head, seen) = stem(ui, &t.trunk, words, is(shown, TRUNK));
    if seen.clicked() {
        pick(shown, TRUNK);
    }

    let mut lines = Vec::new();
    let mut knots = Vec::new();
    let mut day = "";
    for k in &t.knots {
        if k.row.day != day {
            day = &k.row.day;
            ui.add_space(0.9 * UNIT);
            let place = Rect::from_min_size(pos2(words, ui.cursor().top()), vec2(all.right() - words, 1.9 * UNIT));
            ui.scope_builder(egui::UiBuilder::new().max_rect(place), |ui| look::heading(ui, if day == today { "Today" } else { day }));
        }
        let (y, seen) = knot(ui, k, words, is(shown, &k.id));
        let at = pos2(trunk, y);
        if k.merge {
            let foot = at + vec2(-1.6, 1.15) * UNIT;
            lines.push(curve(at, foot, [at - vec2(1.1 * UNIT, 0.0), foot - vec2(0.0, 0.9 * UNIT)], Stroke::new(1.8, look::GREEN)));
            lines.push(Drawn::circle_filled(foot, 0.22 * UNIT, look::GREEN));
        }
        knots.push(at);
        if seen.clicked() {
            pick(shown, &k.id);
        }
    }
    let end = knots.last().map_or(head, |k| k.y);
    for ((s, top), lane) in t.stems.iter().zip(&tops).zip(&lanes) {
        let pen = Stroke::new(2.0, colour(s.stand));
        let Some(to) = s.met.and_then(|k| knots.get(k)) else {
            lines.push(Drawn::line_segment([*top, pos2(top.x, end)], pen));
            continue;
        };
        // (Higher the further it comes from: none lies on another's turn.)
        let turn = pos2(top.x, to.y - (TURN + 0.35 * *lane as f32) * UNIT);
        lines.push(Drawn::line_segment([*top, turn], pen));
        lines.push(curve(turn, *to, [pos2(turn.x, to.y - 0.2 * UNIT), pos2(trunk + 0.6 * UNIT, to.y)], pen));
    }
    let mut over = Vec::new();
    lines.push(Drawn::line_segment([pos2(trunk, head), pos2(trunk, end)], Stroke::new(2.6, look::CYAN)));
    for (k, at) in t.knots.iter().zip(&knots) {
        over.push(Drawn::circle_filled(*at, if k.merge { 0.42 } else { 0.27 } * UNIT, if k.merge { look::GREEN } else { look::CYAN }));
    }
    over.push(Drawn::circle_filled(pos2(trunk, head), 0.6 * UNIT, look::CYAN));
    for (s, top) in t.stems.iter().zip(&tops) {
        let (n, pen) = (s.commits.len(), Stroke::new(2.0, colour(s.stand)));
        over.push(egui::epaint::CircleShape { center: *top, radius: if n == 0 { 0.55 } else { 0.95 } * UNIT, fill: look::GLASS[0], stroke: pen }.into());
    }
    lines.extend(over);
    ui.painter().set(under, Drawn::Vec(lines));
    for (s, top) in t.stems.iter().zip(&tops).filter(|(s, _)| !s.commits.is_empty()) {
        ui.painter().text(*top, Align2::CENTER_CENTER, s.commits.len(), look::strong(0.95), look::WHITE);
    }
}

/// What a row stands on: its place, lit where chosen or pointed at.
fn place(ui: &mut Ui, words: f32, high: f32, on: bool) -> (Rect, Response) {
    let width = ui.available_width() - 0.6 * UNIT;
    let (r, seen) = ui.allocate_exact_size(vec2(width, high), Sense::click());
    let seen = seen.on_hover_cursor(egui::CursorIcon::PointingHand);
    let r = Rect::from_min_max(pos2(words, r.top()), r.max);
    if on || seen.hovered() {
        ui.painter().rect_filled(Rect::from_min_max(r.min - vec2(0.5 * UNIT, 0.0), r.max), 0.0, look::faded(look::LINE, if on { 0.2 } else { 0.08 }));
    }
    ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, look::faded(look::LINE, 0.22)));
    (r, seen)
}

/// A branch: whose it is and where it stands, what is on it, how far it is and what the computer does for it. How high its line begins.
fn stem(ui: &mut Ui, s: &Stem, words: f32, on: bool) -> (f32, Response) {
    let high = if s.last.is_empty() { HIGH - 1.45 } else { HIGH };
    let (r, seen) = place(ui, words, high * UNIT, on);
    let p = ui.painter();
    let mut y = r.top() + 0.6 * UNIT;
    let tag = p.text(pos2(r.right(), y), Align2::RIGHT_TOP, &s.tag, look::strong(1.0), if s.stand == Stand::Left { look::SECOND } else { colour(s.stand) });
    let title = laid(p, &s.title, look::strong(1.2), look::WHITE, tag.left() - r.left() - UNIT, 1);
    let middle = y + title.size().y / 2.0;
    say(p, pos2(r.left(), y), title);
    y += 1.55 * UNIT;
    if !s.last.is_empty() {
        say(p, pos2(r.left(), y), laid(p, &s.last, look::read(1.05), look::TEXT, r.width(), 1));
        y += 1.45 * UNIT;
    }
    let under = laid(p, &s.under, look::read(0.95), look::SECOND, r.width() * 0.62, 1);
    let left = r.width() - under.size().x - 1.5 * UNIT;
    say(p, pos2(r.left(), y), under);
    if !s.turn.is_empty() {
        let turn = laid(p, &s.turn, look::read(0.95), look::AMBER, left, 1);
        say(p, pos2(r.right() - turn.size().x, y), turn);
    }
    (middle, seen)
}

/// A commit of the trunk's: when, whose, what, how many commits it brought. How high its knot is.
fn knot(ui: &mut Ui, k: &Knot, words: f32, on: bool) -> (f32, Response) {
    const WHEN: f32 = 4.0;
    let p = ui.painter();
    let end = laid(p, &k.row.end, look::read(0.95), look::GREEN, 9.0 * UNIT, 1);
    let room = ui.available_rect_before_wrap().right() - 0.6 * UNIT - words - (WHEN + 1.0) * UNIT - end.size().x;
    let who = (!k.row.who.is_empty()).then(|| laid(p, &k.row.who, look::strong(1.0), look::CYAN, room, 1));
    let text = laid(p, &k.row.text, look::read(1.0), look::TEXT, room, 2);
    let first = who.as_ref().map_or_else(|| text.rows.first().map_or(0.0, |r| r.height()), |w| w.size().y);
    let high = who.as_ref().map_or(0.0, |w| w.size().y) + text.size().y;
    let (r, seen) = place(ui, words, high + 0.8 * UNIT, on);
    let p = ui.painter();
    let top = r.top() + 0.35 * UNIT;
    p.text(pos2(r.left(), top), Align2::LEFT_TOP, &k.row.when, look::read(1.0), look::LIME);
    say(p, pos2(r.right() - end.size().x, top), end);
    let mut y = top;
    for g in who.into_iter().chain([text]) {
        y += say(p, pos2(r.left() + WHEN * UNIT, y), g);
    }
    (top + first / 2.0, seen)
}

/// With none opened: how many stand how, and those with nothing left to merge.
fn standing(ui: &mut Ui, r: Rect, t: &Tree) {
    let place = heading(ui, r, "How they stand");
    scrolled(ui, place, "standing", |ui| {
        ui.add_space(0.5 * UNIT);
        for (n, what) in &t.counts {
            let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - 0.8 * UNIT, 2.5 * UNIT), Sense::hover());
            let (p, dim) = (ui.painter(), *n == 0);
            p.text(pos2(r.left() + 2.6 * UNIT, r.center().y), Align2::RIGHT_CENTER, n, look::strong(1.5), if dim { look::faded(look::SECOND, 0.6) } else { look::WHITE });
            p.text(pos2(r.left() + 3.7 * UNIT, r.center().y), Align2::LEFT_CENTER, what, look::read(1.08), if dim { look::faded(look::SECOND, 0.8) } else { look::TEXT });
        }
        ui.add_space(1.4 * UNIT);
        look::heading(ui, "Merged whole");
        ui.add_space(0.2 * UNIT);
        if t.merged.is_empty() {
            none(ui, "None lately.");
        }
        for m in &t.merged {
            row(ui, m, Shape { when: 0.0, end: 7.4, rows: 1, pad: 0.0 }, false);
        }
        if t.older > 0 {
            ui.add_space(0.5 * UNIT);
            none(ui, &format!("{} more, longer ago.", t.older));
        }
    });
}

fn list(ui: &mut Ui, name: &str, rows: &[Row], end: f32) {
    if rows.is_empty() {
        return;
    }
    ui.add_space(1.1 * UNIT);
    look::heading(ui, name);
    for c in rows {
        row(ui, c, Shape { when: 6.0, end, rows: 3, pad: 0.0 }, false);
    }
}
fn text(ui: &mut Ui, words: &str, size: f32, colour: Color32, rows: usize) {
    let width = ui.available_width() - 0.8 * UNIT;
    let words = laid(ui.painter(), words, look::read(size), colour, width, rows);
    let (at, _) = ui.allocate_exact_size(vec2(width, words.size().y), Sense::hover());
    say(ui.painter(), at.min, words);
}
fn title(ui: &Ui, r: Rect, words: &str, tag: &str, colour: Color32) -> Rect {
    let p = ui.painter();
    let mut y = r.top() + say(p, r.min, laid(p, words, look::strong(1.5), look::WHITE, r.width(), 3)) + 0.3 * UNIT;
    if !tag.is_empty() {
        y += say(p, pos2(r.left(), y), laid(p, tag, look::strong(1.05), colour, r.width(), 1)) + 0.3 * UNIT;
    }
    Rect::from_min_max(pos2(r.left(), y + 0.5 * UNIT), r.max)
}

fn stem_whole(ui: &mut Ui, r: Rect, s: &Stem) {
    const FILES: usize = 14;
    let place = title(ui, r, &s.title, &s.tag, colour(s.stand));
    scrolled(ui, place, &s.name, |ui| {
        for (name, words) in &s.facts {
            text(ui, name, 0.95, look::SECOND, 1);
            text(ui, words, 1.05, look::TEXT, 3);
            ui.add_space(0.6 * UNIT);
        }
        list(ui, "Its commits, not merged", &s.commits, 7.4);
        if !s.files.is_empty() {
            ui.add_space(1.1 * UNIT);
            look::heading(ui, "Being written");
            for f in s.files.iter().take(FILES) {
                text(ui, f, 0.98, look::TEXT, 1);
            }
            if s.files.len() > FILES {
                none(ui, &format!("And {} more.", s.files.len() - FILES));
            }
        }
        if !s.note.is_empty() {
            ui.add_space(1.1 * UNIT);
            look::heading(ui, "What was said as it was handed over");
            text(ui, &s.note, 1.0, look::TEXT, 60);
        }
    });
}
fn knot_whole(ui: &mut Ui, r: Rect, k: &Knot) {
    let place = title(ui, r, if k.row.who.is_empty() { "A commit" } else { &k.row.who }, &format!("{}, {}, {}", k.id, k.row.day, k.row.when), look::SECOND);
    scrolled(ui, place, &k.id, |ui| {
        text(ui, &k.row.whole, 1.05, look::TEXT, 60);
        list(ui, "What it brought", &k.brought, 0.0);
    });
}
