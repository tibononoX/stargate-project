//! The game the owner plays: on top the way of what is being made into it, from a session's hands to its branch; under it what is in it, by its nine
//! areas; at its right what came into it, with where they last played. One opened, a branch or what came in, stands whole in the areas' place.
use egui::{Align2, Color32, Rect, Response, Sense, Shape as Drawn, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::{Shown, ticket};
use crate::parts::{Shape, clicked, columns, heading, laid, none, row, say, scrolled, tip, under};
use crate::read::git::Kind;
use crate::view::{Area, Knot, Row, Stand, Stem, Tree, View};

/// How high the way in is, units; how far apart its places are.
const WAY: f32 = 18.5;
const APART: f32 = 2.8;

pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let t = &v.tree;
    let (top, rest) = under(r, WAY);
    way(ui, top, t, shown);
    let [left, right] = columns(rest, [130.0, 58.0], 3.4);
    let picked = shown.branch.clone().unwrap_or_default();
    let stem = t.stems.iter().find(|s| s.name == picked);
    let knot = t.knots.iter().find(|k| k.id == picked);
    if stem.is_some() || knot.is_some() {
        let cross = Rect::from_min_size(pos2(left.right() - 2.0 * UNIT, left.top()), vec2(2.0, 2.0) * UNIT);
        let shut = ui.interact(cross, ui.scope_id().with("shut"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        ticket::cross(ui.painter(), cross.center(), if shut.hovered() { look::CYAN } else { look::SECOND });
        let place = Rect::from_min_max(left.min, pos2(cross.left() - UNIT, left.bottom()));
        if let Some(s) = stem {
            stem_whole(ui, place, s);
        } else if let Some(k) = knot {
            knot_whole(ui, place, k);
        }
        if shut.on_hover_text("Back to what is in the game").clicked() {
            shown.branch = None;
        }
    } else {
        areas(ui, left, &t.areas);
    }
    came(ui, right, t, &v.day, shown);
}

fn pick(shown: &mut Shown, id: &str) {
    shown.branch = (shown.branch.as_deref() != Some(id)).then(|| id.to_string());
}

fn colour(s: Stand) -> Color32 {
    match s {
        Stand::Merging | Stand::Waits => look::AMBER,
        Stand::Committed => look::HEADING,
        Stand::Written => look::SECOND,
        Stand::Left => look::faded(look::SECOND, 0.6),
    }
}

/// The places of the way in, each with whose work stands there: a session with two folders open at the same step is said once.
pub fn places(t: &Tree) -> [(&'static str, Vec<&Stem>); 4] {
    let of = |stands: &[Stand]| {
        let mut all: Vec<&Stem> = Vec::new();
        for s in t.stems.iter().filter(|s| stands.contains(&s.stand)) {
            if !(s.commits.is_empty() && all.iter().any(|o| o.commits.is_empty() && o.title == s.title)) {
                all.push(s);
            }
        }
        all
    };
    [("At work", of(&[Stand::Written])), ("Committed", of(&[Stand::Committed, Stand::Left])), ("Waits to be merged", of(&[Stand::Waits])), ("Being merged", of(&[Stand::Merging]))]
}

fn way(ui: &mut Ui, r: Rect, t: &Tree, shown: &mut Shown) {
    let all = columns(r, [40.0, 40.0, 40.0, 30.0, 34.0], APART);
    let tones = [look::SECOND, look::HEADING, look::AMBER, look::AMBER];
    let many = |stems: &[&Stem]| stems.iter().map(|s| s.features.len()).sum::<usize>().to_string();
    for (k, ((name, stems), tone)) in places(t).into_iter().zip(tones).enumerate() {
        let tone = if stems.is_empty() { look::faded(look::SECOND, 0.5) } else { tone };
        let place = head(ui, all[k], name, &many(&stems), tone, true);
        scrolled(ui, place, name, |ui| {
            for (s, f) in stems.iter().flat_map(|s| s.features.iter().map(move |f| (s, f))) {
                stem(ui, s, f, shown);
            }
        });
    }
    let new = t.counts.get(5).map_or(0, |c| c.0);
    let place = head(ui, all[4], "In the game", "", look::CYAN, false);
    let p = ui.painter();
    p.rect_filled(place, 0.0, look::faded(look::LINE, 0.12));
    let place = place.shrink2(vec2(1.2, 0.7) * UNIT);
    let (many, words) = if t.played.is_empty() { (String::new(), "Not played yet on this computer".to_string()) } else { (new.to_string(), format!("new since you last played, {}", t.played)) };
    let mut y = place.top();
    if !many.is_empty() {
        p.text(pos2(place.left(), y), Align2::LEFT_TOP, many, look::strong(2.6), if new > 0 { look::LIME } else { look::WHITE });
        y += 2.9 * UNIT;
    }
    y += say(p, pos2(place.left(), y), laid(p, &words, look::read(1.0), look::TEXT, place.width(), 2)) + 0.6 * UNIT;
    // (The last that came, as many as there is room for.)
    for f in t.knots.iter().filter(|k| k.kind == Kind::Game && k.merge).flat_map(|k| &k.features) {
        if y + 1.4 * UNIT > place.bottom() {
            break;
        }
        y += say(p, pos2(place.left(), y), laid(p, f, look::read(1.0), look::CYAN, place.width(), 1)) + 0.15 * UNIT;
    }
}

/// A place of the way: its name, how many stand there, its line that goes on to the next. The room under it.
fn head(ui: &Ui, r: Rect, name: &str, many: &str, tone: Color32, on: bool) -> Rect {
    let p = ui.painter();
    let name = p.text(r.min, Align2::LEFT_TOP, name, look::strong(1.15), tone);
    p.text(pos2(name.right() + 0.8 * UNIT, r.top()), Align2::LEFT_TOP, many, look::strong(1.15), look::WHITE);
    let y = r.top() + 2.2 * UNIT;
    let end = r.right() + if on { (APART - 0.5) * UNIT } else { 0.0 };
    p.hline(r.left()..=end, y, Stroke::new(2.0, tone));
    if on {
        let tip = pos2(end + 0.1 * UNIT, y);
        p.add(Drawn::convex_polygon(vec![tip, tip + vec2(-0.9, -0.5) * UNIT, tip + vec2(-0.9, 0.5) * UNIT], tone, Stroke::NONE));
    }
    Rect::from_min_max(pos2(r.left(), y + 0.5 * UNIT), r.max - vec2(0.0, 1.8 * UNIT))
}

/// One feature on its way in; small under it, whose it is.
fn stem(ui: &mut Ui, s: &Stem, feature: &str, shown: &mut Shown) {
    let (r, seen) = clicked(ui, 3.2, shown.branch.as_deref() == Some(&s.name));
    let p = ui.painter();
    let left = s.stand == Stand::Left;
    let low = r.top() + say(p, r.min, laid(p, feature, look::strong(1.0), if left { look::SECOND } else { look::WHITE }, r.width(), 1));
    let whose = if left { format!("{}, {}", s.title, s.tag.to_lowercase()) } else { s.title.clone() };
    say(p, pos2(r.left(), low), laid(p, &whose, look::read(0.8), look::faded(look::SECOND, 0.75), r.width(), 1));
    let more = [&feature.to_string(), &s.title, &s.last, &s.under, &s.turn].into_iter().filter(|w| !w.is_empty()).cloned().collect::<Vec<_>>().join("\n");
    if seen.on_hover_ui(|ui| tip(ui, &more)).clicked() {
        pick(shown, &s.name);
    }
}

/// What is in the game, an area a place, three by three.
fn areas(ui: &mut Ui, r: Rect, all: &[Area]) {
    if all.is_empty() {
        let place = heading(ui, r, "What is in it");
        scrolled(ui, place, "areas", |ui| none(ui, "Its page, docs/IN_THE_GAME.md, is not on the game's branch yet."));
        return;
    }
    const GAP: f32 = 1.4;
    // (A row of them as high as its fullest needs, in lines: its name's, what is being built, its features'.)
    let lines = |a: &Area| 2.2 + f32::from(u8::from(!a.building.is_empty())) + a.features.len().div_ceil(2) as f32;
    let needs: Vec<f32> = all.chunks(3).map(|row| row.iter().map(lines).fold(0.0, f32::max)).collect();
    let room = r.height() - (needs.len() as f32 - 1.0) * GAP * UNIT;
    let wide = columns(r, [1.0; 3], GAP);
    let mut top = r.top();
    for (row, need) in all.chunks(3).zip(&needs) {
        let high = room * need / needs.iter().sum::<f32>();
        for (a, at) in row.iter().zip(&wide) {
            area(ui, Rect::from_min_size(pos2(at.left(), top), vec2(at.width(), high)), a);
        }
        top += high + GAP * UNIT;
    }
}
fn area(ui: &mut Ui, r: Rect, a: &Area) {
    let p = ui.painter();
    p.rect_filled(r, 0.0, look::faded(look::DEEP, 0.6));
    p.rect_stroke(r, 0.0, Stroke::new(1.0, look::faded(look::LINE, 0.5)), StrokeKind::Inside);
    let inside = Rect::from_min_max(r.min + vec2(1.2, 0.8) * UNIT, r.max - vec2(0.6, 0.6) * UNIT);
    let many = p.text(pos2(inside.right() - 0.6 * UNIT, inside.top()), Align2::RIGHT_TOP, a.features.len(), look::strong(1.1), look::SECOND);
    let name = say(p, inside.min, laid(p, &a.name, look::strong(1.15), look::HEADING, many.left() - inside.left() - UNIT, 1));
    let mut top = inside.top() + name + 0.35 * UNIT;
    if !a.building.is_empty() {
        let mut plans: Vec<&str> = a.building.iter().map(|b| b.0.as_str()).collect();
        plans.dedup();
        let words = laid(p, &format!("Being built: {}", plans.join(", ")), look::read(0.95), look::AMBER, inside.width() - 0.6 * UNIT, 1);
        let at = Rect::from_min_size(pos2(inside.left(), top), vec2(inside.width(), words.size().y));
        top += say(p, at.min, words) + 0.25 * UNIT;
        let whole = a.building.iter().map(|(plan, phase)| format!("{plan}: {phase}")).collect::<Vec<_>>().join("\n");
        ui.interact(at, ui.scope_id().with((&a.name, "building")), Sense::hover()).on_hover_ui(|ui| tip(ui, &whole));
    }
    scrolled(ui, Rect::from_min_max(pos2(inside.left(), top), inside.max), &a.name, |ui| {
        // (In two columns, read down: the first has the odd one.)
        let half = a.features.len().div_ceil(2);
        for k in 0..half {
            let (line, _) = ui.allocate_exact_size(vec2(ui.available_width() - 0.6 * UNIT, 1.55 * UNIT), Sense::hover());
            for (f, r) in [a.features.get(k), a.features.get(half + k)].into_iter().zip(columns(line, [1.0; 2], 1.0)) {
                let Some(f) = f else { continue };
                let seen = ui.interact(r, ui.scope_id().with(&f.name), Sense::hover());
                let p = ui.painter();
                if seen.hovered() {
                    p.rect_filled(r, 0.0, look::faded(look::LINE, 0.12));
                }
                say(p, r.min, laid(p, &f.name, look::read(1.0), if f.fresh { look::LIME } else { look::TEXT }, r.width(), 1));
                seen.on_hover_ui(|ui| tip(ui, &format!("{}\n{}{}", f.name, f.words, if f.fresh { "\nNew since you last played" } else { "" })));
            }
        }
    });
}

/// What came into the game, the newest first: what changes it, or all, the tools' and the docs' too; a line where the owner last played.
fn came(ui: &mut Ui, r: Rect, t: &Tree, today: &str, shown: &mut Shown) {
    let place = heading(ui, r, "What came in");
    let at = Rect::from_min_size(pos2(r.right() - 24.0 * UNIT, r.top() - 0.3 * UNIT), vec2(23.4, 1.8) * UNIT);
    ui.scope_builder(egui::UiBuilder::new().max_rect(at).layout(egui::Layout::right_to_left(egui::Align::Min)), |ui| {
        for (all, name, more) in [(true, "All", "The tools' and the docs' too"), (false, "The game", "What changes the game itself")] {
            if look::button(ui, name, true, shown.every == all).on_hover_text(more).clicked() {
                shown.every = all;
            }
        }
    });
    let seen: Vec<&Knot> = t.knots.iter().filter(|k| shown.every || k.kind == Kind::Game).collect();
    scrolled(ui, place, if shown.every { "came all" } else { "came" }, |ui| {
        let mut day = "";
        let mut told = t.played.is_empty();
        for k in seen {
            if !told && !k.fresh {
                told = true;
                played(ui, &t.played);
            }
            if k.row.day != day {
                day = &k.row.day;
                ui.add_space(0.8 * UNIT);
                look::heading(ui, if day == today { "Today" } else { day });
            }
            if arrived(ui, k, shown.branch.as_deref() == Some(&k.id)).clicked() {
                pick(shown, &k.id);
            }
        }
    });
}
/// What one brought, and when; small under it, whose it was. Pointed at, all that was said of it.
fn arrived(ui: &mut Ui, k: &Knot, chosen: bool) -> Response {
    const WHEN: f32 = 4.2;
    let width = ui.available_width() - 0.6 * UNIT;
    let words = laid(ui.painter(), &k.features.join(", "), look::strong(1.0), look::TEXT, width - WHEN * UNIT, 2);
    let whose = laid(ui.painter(), &k.row.who, look::read(0.8), look::faded(look::SECOND, 0.75), width - WHEN * UNIT, 1);
    let tall = words.size().y + if k.row.who.is_empty() { 0.0 } else { whose.size().y };
    let (r, seen) = ui.allocate_exact_size(vec2(width, tall + 0.7 * UNIT), Sense::click());
    let p = ui.painter();
    if chosen || seen.hovered() {
        p.rect_filled(r, 0.0, look::faded(look::LINE, if chosen { 0.2 } else { 0.08 }));
    }
    let at = r.min + vec2(0.0, 0.3 * UNIT);
    p.text(at, Align2::LEFT_TOP, &k.row.when, look::read(0.95), look::LIME);
    let low = at.y + say(p, at + vec2(WHEN * UNIT, 0.0), words);
    if !k.row.who.is_empty() {
        say(p, pos2(at.x + WHEN * UNIT, low), whose);
    }
    p.hline(r.x_range(), r.bottom(), Stroke::new(1.0, look::faded(look::LINE, 0.25)));
    seen.on_hover_ui(|ui| tip(ui, &k.row.whole))
}
/// The line under what is new since then.
fn played(ui: &mut Ui, when: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - 0.6 * UNIT, 2.6 * UNIT), Sense::hover());
    let p = ui.painter();
    let words = p.text(r.center(), Align2::CENTER_CENTER, format!("You last played, {when}"), look::strong(0.95), look::LIME);
    for (from, to) in [(r.left(), words.left() - UNIT), (words.right() + UNIT, r.right())] {
        p.hline(from..=to, r.center().y, Stroke::new(1.5, look::LIME));
    }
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
    let place = title(ui, r, &s.features.join(", "), &format!("{}: {}", s.title, s.tag.to_lowercase()), colour(s.stand));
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
    let place = title(ui, r, &k.features.join(", "), &format!("{}, {}, {}", if k.row.who.is_empty() { &k.id } else { &k.row.who }, k.row.day, k.row.when), look::SECOND);
    scrolled(ui, place, &k.id, |ui| {
        text(ui, &k.row.whole, 1.05, look::TEXT, 60);
        list(ui, "What it brought", &k.brought, 0.0);
    });
}
