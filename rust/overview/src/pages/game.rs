//! The game the owner plays: on top how much is new since they last played, and of what; under it what came into it, as a line of time (`came.rs`), or what is
//! in it (`inside.rs`); at the foot a strip for what is on its way, which opens. One opened, a branch or what came in, stands whole in the page's place.
use std::sync::Arc;

use egui::{Align2, Color32, Painter, Pos2, Rect, Sense, Shape as Drawn, Stroke, Ui, UiBuilder, Vec2, pos2, vec2};
use ui::look::{self, UNIT};

use super::came::{self, Go, Laid};
use super::switches::{Switch, switch};
use super::{Asked, Shown, inside, openers, ticket};
use crate::parts::{Shape, clicked, columns, dropdown, laid, none, row, say, scrolled, tip};
use crate::view::{Knot, Live, Row, Stand, Stem, Tree, View};

/// How high what is new is, and the strip at the foot, units; how far apart the places of the way in are.
const HEAD: f32 = 4.6;
const FOOT: f32 = 2.4;
const APART: f32 = 2.8;

/// What the page shows: what changes the game, all that came into its branch, or what is in it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Which {
    #[default]
    Came,
    All,
    Inside,
}
pub const WHICH: [(Which, &str, &str); 3] =
    [(Which::Came, "What came in", "What changes the game itself"), (Which::All, "All work", "The tools, the docs and small mends too"), (Which::Inside, "What is in it", "What you can do or see in it today")];
/// How it is looked at: what of it, of which area (its place among them; none, any), whether the way in is open; where the line of time is to go, where it stands (none, at now), and its cards' places.
#[derive(Clone, Debug, Default)]
pub struct Game {
    pub which: Which,
    pub area: Option<usize>,
    pub way: bool,
    pub go: Go,
    pub at: Option<f32>,
    pub line: Option<Arc<Laid>>,
}

pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let t = &v.tree;
    let foot = r.with_min_y(r.bottom() - FOOT * UNIT);
    let page = Rect::from_min_max(pos2(r.left(), r.top() + HEAD * UNIT), pos2(r.right(), foot.top() - 0.8 * UNIT));
    news(ui, r.with_max_y(page.top()), t, shown);
    // (A branch opened that has since been merged is there no more; before anything is read, nothing is.)
    let there = |name: &String| t.knots.is_empty() || t.stems.iter().any(|s| s.name == *name) || t.knots.iter().any(|k| k.id == *name);
    let picked = shown.branch.take().filter(there).unwrap_or_default();
    shown.branch = Some(picked.clone()).filter(|p| !p.is_empty());
    let stem = t.stems.iter().find(|s| s.name == picked);
    let knot = t.knots.iter().find(|k| k.id == picked);
    if stem.is_some() || knot.is_some() || shown.game.way {
        let cross = Rect::from_min_size(pos2(page.right() - 2.0 * UNIT, page.top()), vec2(2.0, 2.0) * UNIT);
        let shut = ui.interact(cross, ui.scope_id().with("shut"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        ticket::cross(ui.painter(), cross.center(), if shut.hovered() { look::CYAN } else { look::SECOND });
        // (Where friends see it: whether they do this one.)
        let eye = Rect::from_min_size(pos2(cross.left() - (openers::SIDE + 0.6) * UNIT, page.top()), vec2(openers::SIDE, 2.0) * UNIT);
        if let (Some(k), Some(_)) = (knot.filter(|k| k.front), &t.web.link) {
            friends(ui, eye, k, t, shown);
        }
        let place = page.with_max_x(eye.left() - UNIT);
        match (stem, knot) {
            (Some(s), _) => stem_whole(ui, place.with_max_x(place.left() + 100.0 * UNIT), s),
            (_, Some(k)) => came::whole(ui, place, k, t, shown),
            _ => way(ui, place, t, shown),
        }
        if shut.on_hover_text("Back").clicked() {
            shut_one(shown);
        }
    } else if shown.game.which == Which::Inside {
        inside::draw(ui, page, &t.areas, shown.game.area);
    } else {
        came::draw(ui, page, t, &v.day, shown);
    }
    strip(ui, foot, t, shown);
}
/// Whether the friends see what came in, by an eye: a click hides it from them, or shows it again.
fn friends(ui: &mut Ui, r: Rect, k: &Knot, t: &Tree, shown: &mut Shown) {
    let seen = !t.web.hidden.contains(&k.id);
    ui.scope_builder(UiBuilder::new().max_rect(r), |ui| {
        let (name, about) = if seen { ("Your friends see it", "Hide it from their page, with its pictures.") } else { ("Hidden from your friends", "Show it on their page again.") };
        if switch(ui, Switch::Seen, seen, name, about) {
            shown.asked.push(Asked::Hide(k.id.clone(), seen));
        }
    });
}
/// The link of the friends' page, two rings of a chain: a click copies it, and it says so for a while.
fn link(ui: &mut Ui, middle: Pos2, link: &str) {
    let (id, now) = (ui.scope_id().with("link copied"), ui.input(|i| i.time));
    let copied = ui.data(|d| d.get_temp::<f64>(id)).is_some_and(|at| now - at < 3.0);
    let r = Rect::from_center_size(middle, Vec2::splat(openers::SIDE * UNIT));
    if openers::clicked(ui, r, if copied { "Copied" } else { "Copy your friends' link" }, copied, |p, pen| chain(p, middle, 0.9 * UNIT, pen)) {
        ui.ctx().copy_text(link.into());
        ui.data_mut(|d| d.insert_temp(id, now));
        ui.ctx().request_repaint_after(std::time::Duration::from_secs(3));
    }
}
/// Leant, each ring open where the other goes through it.
fn chain(p: &Painter, c: Pos2, size: f32, pen: Stroke) {
    let way = std::f32::consts::FRAC_1_SQRT_2;
    let at = |x: f32, y: f32| c + size * vec2((x + y) * way, (y - x) * way);
    for s in [-1.0f32, 1.0] {
        // (Round its far end, its two sides back towards the other.)
        let round = (0..=10).map(|k| std::f32::consts::PI * (k as f32 / 10.0 - 0.5)).map(|a| at(s * (0.72 + 0.34 * a.cos()), 0.34 * a.sin()));
        let ends = [at(s * 0.3, -0.34), at(s * 0.3, 0.34)];
        p.add(Drawn::line(std::iter::once(ends[0]).chain(round).chain([ends[1]]).collect(), pen));
    }
    p.line_segment([at(-0.42, 0.0), at(0.42, 0.0)], pen);
}

/// Shuts what is opened over the page, the last first; whether anything was.
pub fn shut_one(shown: &mut Shown) -> bool {
    shown.branch.take().is_some() || std::mem::take(&mut shown.game.way)
}

/// How much is new since the owner last played, and how much of it of each area: a click shows it; what the page shows, at its right.
fn news(ui: &mut Ui, r: Rect, t: &Tree, shown: &mut Shown) {
    let at = r.with_min_x(r.right() - 58.0 * UNIT);
    let (mut which, mut back) = (shown.game.which, false);
    ui.scope_builder(UiBuilder::new().max_rect(at).layout(egui::Layout::right_to_left(egui::Align::Min)), |ui| {
        ui.spacing_mut().item_spacing.x = 0.25 * UNIT;
        for (of, name, more) in WHICH.into_iter().rev() {
            if super::turns::choice(ui, name, which == of, more) {
                (which, back) = (of, true);
            }
        }
    });
    // (The menu leaves half a unit of its place free: its edge is under the buttons'.)
    areas(ui, Rect::from_min_size(pos2(r.right() - 27.0 * UNIT, r.top() + 2.2 * UNIT), vec2(27.5, 2.0) * UNIT), t, shown);
    if let Some(to) = &t.web.link {
        link(ui, pos2(r.right() - (28.0 + openers::SIDE / 2.0) * UNIT, r.top() + 3.2 * UNIT), to);
    }
    let new = t.counts.get(5).map_or(0, |c| c.0);
    let (many, words) = match (t.played.as_str(), new) {
        ("", _) => (String::new(), "Not played yet on this computer".to_string()),
        (p, 0) => (String::new(), format!("Nothing new in the game since you last played, {p}")),
        (p, n) => (n.to_string(), format!("new in the game since you last played, {p}")),
    };
    let mut x = r.left();
    if !many.is_empty() {
        let seen = ui.interact(Rect::from_min_size(r.min, vec2(many.len() as f32 * 1.6 + 0.8, 3.4) * UNIT), ui.scope_id().with("new"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        x = ui.painter().text(r.min - vec2(0.0, 0.5 * UNIT), Align2::LEFT_TOP, many, look::strong(2.9), if seen.hovered() { look::WHITE } else { look::LIME }).right() + 1.1 * UNIT;
        if seen.on_hover_text("Where you last played").clicked() {
            (which, back, shown.game.area, shown.game.go) = (Which::Came, true, None, Go::Played);
        }
    }
    // (The menu and the link are at the right of it, narrower than what the three choices may take.)
    let mid = Rect::from_min_max(pos2(x.max(r.left() + 42.0 * UNIT), r.top()), pos2(r.right() - 34.0 * UNIT, r.bottom()));
    if let Some(l) = t.live.as_ref().filter(|_| mid.width() > 16.0 * UNIT) {
        if live(ui, mid, l) {
            (which, back, shown.game.area, shown.game.go) = (Which::Came, true, None, Go::Live);
        }
    }
    let stop = if t.live.is_some() { mid.left().min(at.left()) } else { at.left() };
    let room = stop - x - UNIT;
    let high = say(ui.painter(), pos2(x, r.top()), laid(ui.painter(), &words, look::strong(1.15), look::WHITE, room, 1));
    let y = r.top() + high + 0.25 * UNIT;
    for (name, n) in &t.news {
        let of = t.areas.iter().position(|a| a.name == *name);
        let on = shown.game.area.is_some() && shown.game.area == of;
        let words = [laid(ui.painter(), &n.to_string(), look::strong(0.98), look::LIME, 4.0 * UNIT, 1), laid(ui.painter(), name, look::read(0.98), if on { look::WHITE } else { look::CYAN }, 20.0 * UNIT, 1)];
        let place = Rect::from_min_size(pos2(x, y), vec2(words[0].size().x + 0.35 * UNIT + words[1].size().x, 1.45 * UNIT));
        if place.right() > stop - UNIT {
            break;
        }
        let seen = ui.interact(place, ui.scope_id().with(("new of", name)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let p = ui.painter();
        if on || seen.hovered() {
            p.hline(place.x_range(), place.bottom(), Stroke::new(1.5, if on { look::WHITE } else { look::CYAN }));
        }
        let wide = words[0].size().x + 0.35 * UNIT;
        for (k, w) in words.into_iter().enumerate() {
            say(p, pos2(place.left() + if k == 1 { wide } else { 0.0 }, y), w);
        }
        if seen.on_hover_text(if on { "Every part again" } else { "Only these" }).clicked() {
            (which, back) = (Which::Came, true);
            (shown.game.area, shown.game.go) = (if on { None } else { of }, if on { Go::Now } else { Go::Played });
        }
        x = place.right() + 1.5 * UNIT;
    }
    if back {
        if which != shown.game.which && shown.game.go == Go::Stay {
            shown.game.go = Go::Now;
        }
        shown.game.which = which;
        while shut_one(shown) {}
    }
}
/// How much of it is not in the build everybody can play, and which build that is. Whether it was clicked.
fn live(ui: &mut Ui, r: Rect, l: &Live) -> bool {
    let (many, words) = if l.to_come == 0 { (String::new(), "All of it is live") } else { (l.to_come.to_string(), "to come live") };
    let build = format!("Live: the build of {}", l.when);
    let p = ui.painter();
    let number = laid(p, &many, look::strong(2.9), look::AMBER, 10.0 * UNIT, 1);
    let x = r.left() + if many.is_empty() { 0.0 } else { number.size().x + 1.1 * UNIT };
    let (first, second) = (laid(p, words, look::strong(1.15), look::WHITE, r.right() - x, 1), laid(p, &build, look::read(1.0), look::GREEN, r.right() - x, 1));
    let whole = Rect::from_min_max(r.min, pos2(x + first.size().x.max(second.size().x), r.top() + 3.4 * UNIT));
    let seen = ui.interact(whole, ui.scope_id().with("live"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    if seen.hovered() {
        p.rect_filled(whole.expand(0.3 * UNIT), 0.0, look::faded(look::LINE, 0.12));
    }
    say(p, r.min - vec2(0.0, 0.5 * UNIT), number);
    let y = r.top() + say(p, pos2(x, r.top()), first) + 0.25 * UNIT;
    say(p, pos2(x, y), second);
    let next = if l.of.next.is_some() { "\n\nAnother build is pushed, and not live yet." } else { "" };
    seen.on_hover_ui(|ui| tip(ui, &format!("Where the live build ends\n\nThe last build pushed, on the test site: what came in after it is to come.{next}"))).clicked()
}
/// The areas something came in for, how many times each; that all are shown, first.
fn areas(ui: &mut Ui, r: Rect, t: &Tree, shown: &mut Shown) {
    let all = shown.game.which == Which::All;
    let many = |a: usize| if shown.game.which == Which::Inside { t.areas[a].features.len() } else { t.knots.iter().filter(|k| came::seen(k, all, Some(a))).count() };
    let some: Vec<(usize, usize)> = (0..t.areas.len()).map(|a| (a, many(a))).filter(|(a, n)| *n > 0 || shown.game.area == Some(*a)).collect();
    let names: Vec<String> = std::iter::once("Every part of the game".to_string()).chain(some.iter().map(|(a, n)| format!("{}, {n}", t.areas[*a].name))).collect();
    let was = some.iter().position(|(a, _)| shown.game.area == Some(*a)).map_or(0, |k| k + 1);
    let mut k = was;
    dropdown(ui, r, "area", &names, &mut k);
    if k != was {
        shown.game.area = k.checked_sub(1).and_then(|k| some.get(k)).map(|a| a.0);
        shown.game.go = Go::Now;
        while shut_one(shown) {}
    }
}

/// What is on its way, a line of it: how many at each place; a click opens it.
fn strip(ui: &mut Ui, r: Rect, t: &Tree, shown: &mut Shown) {
    let seen = ui.interact(r, ui.scope_id().with("on its way"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    p.rect_filled(r, 0.0, look::faded(look::LINE, if seen.hovered() || shown.game.way { 0.14 } else { 0.06 }));
    let y = r.center().y;
    let mut x = p.text(pos2(r.left() + 0.9 * UNIT, y), Align2::LEFT_CENTER, "On its way", look::strong(1.0), look::HEADING).right() + 2.0 * UNIT;
    let mut told = Vec::new();
    for (k, (name, stems)) in places(t).into_iter().enumerate() {
        if k > 0 {
            p.add(Drawn::convex_polygon([[0.0, -0.4], [0.6, 0.0], [0.0, 0.4]].map(|[a, b]| pos2(x, y) + vec2(a, b) * UNIT).to_vec(), look::faded(look::SECOND, 0.6), Stroke::NONE));
            x += 1.8 * UNIT;
        }
        let many = stems.iter().map(|s| s.features.len()).sum::<usize>();
        let tone = if many == 0 { look::faded(look::SECOND, 0.7) } else { TONES[k] };
        x = p.text(pos2(x, y), Align2::LEFT_CENTER, name, look::read(1.0), tone).right() + 0.6 * UNIT;
        x = p.text(pos2(x, y), Align2::LEFT_CENTER, many, look::strong(1.0), if many == 0 { tone } else { look::WHITE }).right() + 1.8 * UNIT;
        if many > 0 {
            told.push(format!("{name}: {}", stems.iter().flat_map(|s| &s.features).cloned().collect::<Vec<_>>().join(", ")));
        }
    }
    if seen.on_hover_ui(|ui| tip(ui, &if told.is_empty() { "Nothing is on its way.".into() } else { told.join("\n\n") })).clicked() {
        let open = !shown.game.way || shown.branch.is_some();
        (shown.branch, shown.game.way) = (None, open);
    }
}
const TONES: [Color32; 4] = [look::SECOND, look::HEADING, look::AMBER, look::AMBER];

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

/// The places of the way in, side by side, each with what stands there; one opened stands whole.
fn way(ui: &mut Ui, r: Rect, t: &Tree, shown: &mut Shown) {
    let all = columns(r, [1.0; 4], APART);
    let many = |stems: &[&Stem]| stems.iter().map(|s| s.features.len()).sum::<usize>().to_string();
    for (k, ((name, stems), tone)) in places(t).into_iter().zip(TONES).enumerate() {
        let tone = if stems.is_empty() { look::faded(look::SECOND, 0.5) } else { tone };
        let place = head(ui, all[k], name, &many(&stems), tone, k < 3);
        scrolled(ui, place, name, |ui| {
            for (s, f) in stems.iter().flat_map(|s| s.features.iter().map(move |f| (s, f))) {
                stem(ui, s, f, shown);
            }
        });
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
    let (r, seen) = clicked(ui, 3.2, false);
    let p = ui.painter();
    let left = s.stand == Stand::Left;
    let low = r.top() + say(p, r.min, laid(p, feature, look::strong(1.0), if left { look::SECOND } else { look::WHITE }, r.width(), 1));
    let whose = if left { format!("{}, {}", s.title, s.tag.to_lowercase()) } else { s.title.clone() };
    say(p, pos2(r.left(), low), laid(p, &whose, look::read(0.8), look::faded(look::SECOND, 0.75), r.width(), 1));
    let more = [&feature.to_string(), &s.title, &s.last, &s.under, &s.turn].into_iter().filter(|w| !w.is_empty()).cloned().collect::<Vec<_>>().join("\n");
    if seen.on_hover_ui(|ui| tip(ui, &more)).clicked() {
        shown.branch = Some(s.name.clone());
    }
}

pub(super) fn list(ui: &mut Ui, name: &str, rows: &[Row], end: f32) {
    if rows.is_empty() {
        return;
    }
    ui.add_space(1.1 * UNIT);
    look::heading(ui, name);
    for c in rows {
        row(ui, c, Shape { when: 6.0, end, rows: 3, pad: 0.0 }, false);
    }
}
pub(super) fn text(ui: &mut Ui, words: &str, size: f32, colour: Color32, rows: usize) {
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
