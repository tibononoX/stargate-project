//! A ticket opened in full: where it stands on its way from opened to fixed, why it is the owner's to check, its words, its pictures, what happened to it, and what the
//! owner says of it; the same of a bug of docs/BUGS.md and of what was put off.
use std::path::{Path, PathBuf};

use egui::{Align2, Rect, Sense, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, pos2, vec2};
use ui::look::{self, UNIT};

use super::issues::{at_right, begin};
use super::large::Large;
use super::sessions::written as marked;
use super::{Asked, Page, Shown, Writing};
use crate::parts::{dropdown, laid, say, scrolled, tip, tone, under};
use crate::read::docs::{Bug, Mend};
use crate::read::issues::{Draft, Issue, Kind, OWNER, State, TICKETS};
use crate::read::record::At;
use crate::view::View;
use crate::view::tickets::Ticket;

/// The most pixels across a picture of a page takes: one wider is one opened large, let go at once (`pictures.rs`).
const WIDEST: f32 = 780.0;

/// Its title, large, and a word under it; what is left of the place.
pub(super) fn title(ui: &mut Ui, r: Rect, words: &str, below: &str) -> Rect {
    let p = ui.painter();
    let mut y = r.top() + say(p, r.min, laid(p, words, look::strong(1.45), look::WHITE, r.width(), 3)) + 0.35 * UNIT;
    y += say(p, pos2(r.left(), y), laid(p, below, look::read(1.0), look::SECOND, r.width(), 2)) + 1.0 * UNIT;
    Rect::from_min_max(pos2(r.left(), y), r.max)
}
pub(super) fn text(ui: &mut Ui, r: Rect, words: &str) {
    scrolled(ui, r, "whole", |ui| paragraph(ui, words));
}
fn paragraph(ui: &mut Ui, words: &str) {
    let wide = ui.available_width() - 0.8 * UNIT;
    ui.scope(|ui| marked(ui, words, wide));
}

pub(super) fn draw(ui: &mut Ui, r: Rect, v: &View, t: &Ticket, shown: &mut Shown) {
    let about = if t.issue.about.is_empty() { String::new() } else { format!(", {}", t.issue.about) };
    let place = title(ui, r, &t.issue.title, &format!("Ticket {}{about}", t.issue.n));
    let (path, place) = under(place, 4.4);
    way(ui, path, v, t, shown);
    let (top, below) = under(place, place.height() / UNIT - if shown.reply.files.is_empty() { 7.6 } else { 14.6 });
    if let Some(name) = t.new.as_ref().filter(|n| shown.seen.as_ref() != Some(n)) {
        shown.seen = Some(name.clone());
        shown.asked.push(Asked::Settle(name.clone()));
    }
    scrolled(ui, top, &format!("ticket {}", t.issue.n), |ui| {
        if !t.why.is_empty() {
            why(ui, &t.why);
        }
        if !t.issue.text.is_empty() {
            paragraph(ui, &t.issue.text);
            ui.add_space(1.0 * UNIT);
        }
        files(ui, &t.issue.files, shown, false);
        for s in &t.said {
            ui.add_space(0.9 * UNIT);
            let width = ui.available_width() - 0.8 * UNIT;
            let (at, _) = ui.allocate_exact_size(vec2(width, 1.9 * UNIT), Sense::hover());
            let p = ui.painter();
            p.hline(at.x_range(), at.top(), Stroke::new(1.0, look::faded(look::LINE, 0.25)));
            let y = at.bottom() - 0.2 * UNIT;
            let who = p.text(pos2(at.left(), y), Align2::LEFT_BOTTOM, &s.who, look::strong(1.0), if s.who == "You" { look::LIME } else { look::CYAN });
            p.text(pos2(who.right() + 0.7 * UNIT, y), Align2::LEFT_BOTTOM, &s.end, look::read(1.0), look::AMBER);
            p.text(pos2(at.right(), y), Align2::RIGHT_BOTTOM, &s.when, look::read(0.95), look::SECOND);
            // (Why it is the owner's to check stands at the top already.)
            if !s.text.is_empty() && s.text != t.why {
                paragraph(ui, &s.text);
            }
        }
        ui.add_space(0.8 * UNIT);
    });
    answer(ui, below, v, t, shown);
}

/// Its way, a piece for each of its four steps, each with whose it was and when; a session's name opens that session.
fn way(ui: &mut Ui, r: Rect, v: &View, t: &Ticket, shown: &mut Shown) {
    let each = r.width() / t.way.len() as f32;
    for (k, s) in t.way.iter().enumerate() {
        let one = Rect::from_min_size(pos2(r.left() + k as f32 * each, r.top()), vec2(each - 0.5 * UNIT, 3.4 * UNIT));
        let dropped = s.at != At::Ahead && s.name == State::Dropped.words();
        let colour = if dropped { look::SECOND } else { tone(s.at) };
        let session = v.sessions.iter().find(|o| !s.who.is_empty() && o.title == s.who);
        let seen = ui.interact(one, ui.scope_id().with(("way", k)), if session.is_some() { Sense::click() } else { Sense::hover() });
        let p = ui.painter();
        p.rect_filled(Rect::from_min_size(one.min, vec2(one.width(), 0.4 * UNIT)), 0.0, if s.at == At::Ahead { look::DEEP } else { colour });
        let words = if s.at == At::Now { look::strong(1.0) } else { look::read(1.0) };
        p.text(one.min + vec2(0.0, 0.75 * UNIT), Align2::LEFT_TOP, s.name, words, if s.at == At::Now { look::AMBER } else if s.at == At::Done { look::WHITE } else { look::faded(look::SECOND, 0.7) });
        p.text(pos2(one.right() - 1.0 * UNIT, one.top() + 0.75 * UNIT), Align2::RIGHT_TOP, &s.when, look::read(0.95), look::SECOND);
        let lit = session.is_some() && seen.hovered();
        say(p, one.min + vec2(0.0, 2.05 * UNIT), laid(p, &s.who, look::read(0.95), if lit { look::CYAN } else { look::SECOND }, one.width() - 1.0 * UNIT, 1));
        if let Some(o) = session {
            if seen.clicked() {
                (shown.page, shown.session) = (Page::Sessions, Some(o.id.clone()));
            }
            seen.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_ui(|ui| tip(ui, &format!("Opens {}", s.who)));
        }
    }
}

/// Why it is the owner's to check, before all the rest: a bar at its left, as those that wait have.
fn why(ui: &mut Ui, words: &str) {
    let width = ui.available_width() - 0.8 * UNIT;
    let words = laid(ui.painter(), words, look::read(1.08), look::WHITE, width - 2.6 * UNIT, 400);
    let (r, _) = ui.allocate_exact_size(vec2(width, words.size().y + 3.4 * UNIT), Sense::hover());
    let p = ui.painter();
    p.rect_filled(r, 0.0, look::faded(look::DEEP, 0.8));
    p.rect_filled(Rect::from_min_size(r.min, vec2(0.3 * UNIT, r.height())), 0.0, look::AMBER);
    p.text(r.min + vec2(1.4, 0.7) * UNIT, Align2::LEFT_TOP, "Yours to check", look::strong(1.0), look::AMBER);
    say(p, r.min + vec2(1.4, 2.4) * UNIT, words);
    ui.add_space(1.2 * UNIT);
}

/// Whom what the owner does with a ticket is told: the session that has it in hand, else that opened it; for one that is nobody's, the session
/// that looks after the tickets, and nobody once it is closed.
pub fn whom(i: &Issue, to: Option<State>) -> String {
    if !i.hand.is_empty() {
        return i.hand.clone();
    }
    match (i.by == OWNER || !i.bug.is_empty(), to.is_some_and(State::closed)) {
        (true, true) => String::new(),
        (true, false) => TICKETS.into(),
        _ => i.by.clone(),
    }
}

/// What the owner says of it, and does.
fn answer(ui: &mut Ui, r: Rect, v: &View, t: &Ticket, shown: &mut Shown) {
    ui.painter().hline(r.x_range(), r.top(), Stroke::new(1.0, look::faded(look::LINE, 0.5)));
    let mut place = Rect::from_min_max(r.min + vec2(0.0, 0.8 * UNIT), r.max);
    if !shown.reply.files.is_empty() {
        let (top, rest) = under(place, 7.0);
        ui.scope_builder(UiBuilder::new().max_rect(top), |ui| {
            let mut held = std::mem::take(&mut shown.reply.files);
            if let Some(k) = files(ui, &held, shown, true) {
                held.remove(k);
            }
            shown.reply.files = held;
        });
        place = rest;
    }
    let (words, foot) = under(place, 4.6);
    ui.scope_builder(UiBuilder::new().max_rect(words), |ui| {
        let hint = if t.issue.state == State::Review { "Say something, or what is still wrong" } else { "Say something" };
        written(ui, "say", &mut shown.reply.text, hint, 2, 4.2);
    });
    let (more, does) = (Rect::from_min_size(foot.min, vec2(25.0, 2.0) * UNIT), Rect::from_min_max(pos2(foot.left() + 25.0 * UNIT, foot.top()), foot.max));
    adding(ui, more, v, shown, false);
    if shown.busy {
        ui.painter().text(does.right_top(), Align2::RIGHT_TOP, "Writing", look::read(1.0), look::SECOND);
        return;
    }
    let new = !shown.reply.text.trim().is_empty() || !shown.reply.files.is_empty();
    let mut to = None;
    at_right(ui, does, |ui| {
        let mut one = |ui: &mut Ui, words: &str, lesser: bool, what: Option<State>| {
            if look::button(ui, words, lesser, false).clicked() {
                to = Some(what);
            }
        };
        match t.issue.state {
            State::Review => {
                one(ui, "Fixed, close it", false, Some(State::Fixed));
                one(ui, "Not fixed", true, Some(State::Open));
            }
            State::Open | State::Hand => {
                one(ui, "Fixed, close it", true, Some(State::Fixed));
                one(ui, "Drop it", true, Some(State::Dropped));
            }
            _ => one(ui, "Open it again", true, Some(State::Open)),
        }
        if new {
            one(ui, "Say it", t.issue.state == State::Review, None);
        }
    });
    if let Some(to) = to {
        let tell = whom(&t.issue, to);
        shown.asked.push(Asked::Write(Writing { n: Some(t.issue.n), title: t.issue.title.clone(), draft: shown.reply.clone(), to, tell }));
    }
}

pub(super) fn bug(ui: &mut Ui, r: Rect, b: &Bug, shown: &mut Shown) {
    let mut place = title(ui, r, &b.short, if b.seen.is_empty() { "docs/BUGS.md" } else { &b.seen });
    if b.mend != Mend::Done && !shown.busy {
        let (rest, foot) = under(place, place.height() / UNIT - 3.0);
        place = rest;
        let of = |text: String| Draft { title: b.short.clone(), text, files: Vec::new(), bug: b.short.clone() };
        let mut made = None;
        at_right(ui, Rect::from_min_max(foot.min + vec2(0.0, 1.0 * UNIT), foot.max), |ui| {
            if b.mend == Mend::ToConfirm && look::button(ui, "Fixed, close it", false, false).clicked() {
                made = Some(State::Fixed);
            }
            // (Not fixed, or to be given pictures and words of the owner's: a ticket, begun with what is known.)
            let words = if b.mend == Mend::ToConfirm { "Not fixed" } else { "Make it a ticket" };
            if look::button(ui, words, true, false).clicked() {
                begin(shown, of(b.text.clone()));
            }
        });
        if let Some(to) = made {
            shown.asked.push(Asked::Write(Writing { n: None, title: b.short.clone(), draft: of(b.text.clone()), to: Some(to), tell: TICKETS.into() }));
        }
    }
    text(ui, place, &b.text);
}

/// A box of words, so many rows, scrolled past `high` units.
pub(super) fn written(ui: &mut Ui, name: &str, words: &mut String, hint: &str, rows: usize, high: f32) {
    egui::ScrollArea::vertical().id_salt(name).max_height(high * UNIT).show(ui, |ui| {
        let wide = ui.available_width();
        let hint = egui::RichText::new(hint).font(look::read(1.05)).color(look::faded(look::SECOND, 0.7));
        ui.add(TextEdit::multiline(words).id_salt(name).font(look::read(1.05)).hint_text(hint).margin(vec2(0.7, 0.5) * UNIT).desired_width(wide).desired_rows(rows));
    });
}

/// A file from the disk, or a game's log; and for a new ticket, whose it is.
pub(super) fn adding(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown, new: bool) {
    let add = Rect::from_min_size(r.min, vec2(8.0, 2.0) * UNIT);
    ui.scope_builder(UiBuilder::new().max_rect(add), |ui| {
        if look::button(ui, "Add a file", true, false).clicked() {
            shown.asked.push(Asked::Files);
        }
    });
    let of = |l: &crate::view::Row| format!("{}, {}: {}", l.who, l.when, l.text);
    let names: Vec<String> = ["Add a game's log".to_string()].into_iter().chain(v.logs.iter().map(of)).collect();
    let mut log = 0;
    dropdown(ui, Rect::from_min_size(add.right_top() + vec2(0.6 * UNIT, 0.0), vec2(16.0, 2.0) * UNIT), if new { "log" } else { "its log" }, &names, &mut log);
    if let Some(l) = log.checked_sub(1).and_then(|k| v.logs.get(k)) {
        shown.add([PathBuf::from(&l.whole)]);
    }
    if new {
        // (The one chosen is kept itself, not its place: the list goes by who was last at work, and one may leave it.)
        let mut people = v.people.clone();
        people.extend(shown.whose.clone().filter(|w| v.people.iter().all(|p| p.short != w.short)));
        let names: Vec<String> = ["For whoever takes it".to_string()].into_iter().chain(people.iter().map(|p| format!("For {}", p.title))).collect();
        let mut k = shown.whose.as_ref().and_then(|w| people.iter().position(|p| p.short == w.short)).map_or(0, |k| k + 1);
        let whose = Rect::from_min_size(pos2(add.right() + 17.6 * UNIT, r.top()), vec2(22.0, 2.0) * UNIT);
        dropdown(ui, whose, "whose", &names, &mut k);
        shown.whose = k.checked_sub(1).map(|k| people.swap_remove(k));
    }
}

/// Its files: the pictures as large as there is room for by how many they are, a film, a log and the rest by their names, small. A click opens one, a picture
/// here; `held`, not written yet, all of them small, a cross takes one away: which.
pub(super) fn files(ui: &mut Ui, files: &[PathBuf], shown: &mut Shown, held: bool) -> Option<usize> {
    let (pictures, others): (Vec<usize>, Vec<usize>) = (0..files.len()).partition(|k| !held && Kind::of(&name(&files[*k])) == Kind::Picture);
    let size = match pictures.len() {
        1 => vec2(34.0, 19.1),
        2..=4 => vec2(21.5, 12.1),
        _ => vec2(15.5, 8.7),
    };
    grid(ui, files, &pictures, size, shown, held);
    if !pictures.is_empty() && !others.is_empty() {
        ui.add_space(0.8 * UNIT);
    }
    grid(ui, files, &others, vec2(13.2, 6.4), shown, held)
}
fn grid(ui: &mut Ui, files: &[PathBuf], which: &[usize], size: egui::Vec2, shown: &mut Shown, held: bool) -> Option<usize> {
    if which.is_empty() {
        return None;
    }
    let (room, gap) = (ui.available_width() - 0.8 * UNIT, 0.8 * UNIT);
    let wide = (size.x * UNIT).min(room).min(WIDEST / ui.ctx().pixels_per_point());
    let high = wide * size.y / size.x;
    let across = (((room + gap) / (wide + gap)) as usize).max(1);
    let rows = which.len().div_ceil(across);
    let (all, _) = ui.allocate_exact_size(vec2(room, rows as f32 * (high + gap) - gap), Sense::hover());
    let mut gone = None;
    for (at, &k) in which.iter().enumerate() {
        let f = &files[k];
        let r = Rect::from_min_size(all.min + vec2((at % across) as f32 * (wide + gap), (at / across) as f32 * (high + gap)), vec2(wide, high));
        let id = ui.scope_id().with(("file", k, f));
        let seen = ui.interact(r, id, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        file(ui, r, f, shown, seen.hovered());
        if held {
            let cross = Rect::from_min_size(pos2(r.right() - 1.7 * UNIT, r.top()), vec2(1.7, 1.7) * UNIT);
            let shut = ui.interact(cross, id.with("shut"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            ui.painter().rect_filled(cross, 0.0, look::faded(look::GROUND, 0.8));
            self::cross(ui.painter(), cross.center(), if shut.hovered() { look::CYAN } else { look::TEXT });
            if shut.clicked() {
                gone = Some(k);
                continue;
            }
        }
        if seen.clicked() {
            match Large::of(files, k) {
                Some(l) => shown.large = Some(l),
                None => shown.asked.push(Asked::Show(f.clone())),
            }
        }
        seen.on_hover_ui(|ui| tip(ui, &name(f)));
    }
    gone
}
pub(super) fn cross(p: &egui::Painter, c: egui::Pos2, colour: egui::Color32) {
    let (x, pen) = (Rect::from_center_size(c, vec2(0.6, 0.6) * UNIT), Stroke::new(1.5, colour));
    p.line_segment([x.left_top(), x.right_bottom()], pen);
    p.line_segment([x.right_top(), x.left_bottom()], pen);
}
pub(super) fn name(f: &Path) -> String {
    f.file_name().map_or(String::new(), |n| n.to_string_lossy().into_owned())
}

fn file(ui: &Ui, r: Rect, f: &Path, shown: &mut Shown, lit: bool) {
    let p = ui.painter();
    p.rect_filled(r, 0.0, look::faded(look::GROUND, 0.7));
    let kind = Kind::of(&name(f));
    // (Read at the pixels it takes here: laid one on one.)
    let ppp = ui.ctx().pixels_per_point();
    let picture = if kind == Kind::Picture { shown.pictures.of(f, [(r.width() * ppp) as u32, (r.height() * ppp) as u32]) } else { None };
    if let Some(t) = picture {
        let size = t.resolution_vec2() / ppp;
        let corner = ((r.center() - size / 2.0).to_vec2() * ppp).round() / ppp;
        p.image(t.id(), Rect::from_min_size(corner.to_pos2(), size), Rect::from_min_max(pos2(0.0, 0.0), pos2(1.0, 1.0)), egui::Color32::WHITE);
    } else {
        let (c, pen) = (r.center() - vec2(0.0, 0.8 * UNIT), Stroke::new(1.5, if lit { look::CYAN } else { look::SECOND }));
        if kind == Kind::Video {
            let film = Rect::from_center_size(c, vec2(3.2, 2.2) * UNIT);
            p.rect_stroke(film, 0.0, pen, StrokeKind::Middle);
            let play = [c + vec2(-0.45, -0.6) * UNIT, c + vec2(0.65, 0.0) * UNIT, c + vec2(-0.45, 0.6) * UNIT];
            p.add(egui::Shape::closed_line(play.to_vec(), pen));
        } else {
            let sheet = Rect::from_center_size(c, vec2(1.9, 2.5) * UNIT);
            p.rect_stroke(sheet, 0.0, pen, StrokeKind::Middle);
            for k in 0..3 {
                p.hline(sheet.left() + 0.4 * UNIT..=sheet.right() - 0.4 * UNIT, sheet.top() + (0.6 + 0.6 * k as f32) * UNIT, pen);
            }
        }
        let words = laid(p, &name(f), look::read(0.9), look::TEXT, r.width() - UNIT, 1);
        say(p, pos2(r.center().x - words.size().x / 2.0, r.bottom() - 1.6 * UNIT), words);
    }
    p.rect_stroke(r, 0.0, Stroke::new(1.0, look::faded(look::LINE, if lit { 1.0 } else { 0.45 })), StrokeKind::Inside);
}
