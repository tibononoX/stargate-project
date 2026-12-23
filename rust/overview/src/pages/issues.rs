//! The issues: the tickets, the bugs of docs/BUGS.md that are none yet, and what was put off; one opened in full beside the list, answered, given
//! files, closed; or a new one written.
use std::path::{Path, PathBuf};

use egui::{Align2, Rect, Response, Sense, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, pos2, vec2};
use ui::look::{self, UNIT};

use super::large::Large;
use super::{Asked, Shown, Writing};
use crate::parts::{columns, dropdown, heading, laid, none, say, scrolled, square, tip, under};
use crate::read::docs::{Bug, Mend};
use crate::read::issues::{Draft, Issue, Kind, OWNER, State, TICKETS};
use crate::read::record::At;
use crate::view::{Ticket, View};

/// Which of the list is opened: by what it is, since the list moves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Picked {
    Ticket(u32),
    /// Of docs/BUGS.md, by its first words.
    Bug(String),
    Later(String),
}
/// A line of the list: the heading it stands under, its number, its first words, a word under them.
struct Item {
    pick: Picked,
    under: String,
    n: String,
    short: String,
    below: String,
    at: At,
}

const HANDED: &str = "Tickets";

/// The four lists of the menu: open, to review, closed, put off.
fn list(v: &View, which: usize) -> Vec<Item> {
    let ticket = |t: &Ticket| {
        let files = match t.issue.files.len() {
            0 => String::new(),
            1 => ", 1 file".into(),
            n => format!(", {n} files"),
        };
        let state = if t.issue.state == State::Hand { format!("In hand, {}", t.hand) } else { format!("{}{}, {}", if t.new.is_some() { "Not opened yet. " } else { "" }, t.issue.state.words(), t.by) };
        let at = match t.issue.state {
            State::Open => At::Ahead,
            State::Hand | State::Review => At::Now,
            _ => At::Done,
        };
        Item {
            pick: Picked::Ticket(t.issue.n),
            under: if t.issue.about.is_empty() { HANDED.into() } else { t.issue.about.clone() },
            n: t.issue.n.to_string(),
            short: t.issue.title.clone(),
            // (Nothing has happened to it since it came from the docs: nothing to say.)
            below: if t.issue.bug.is_empty() || t.issue.last > t.issue.at { format!("{state}, {}{files}", t.since) } else { String::new() },
            at,
        }
    };
    let bug = |b: &Bug| Item {
        pick: Picked::Bug(b.short.clone()),
        under: if b.under.is_empty() { "The rest of docs/BUGS.md".into() } else { b.under.clone() },
        n: String::new(),
        short: b.short.clone(),
        below: String::new(),
        at: if b.mend == Mend::Open { At::Ahead } else { At::Done },
    };
    let (states, mend): (&[State], Mend) = match which {
        0 => (&[State::Open, State::Hand], Mend::Open),
        1 => (&[State::Review], Mend::ToConfirm),
        2 => (&[State::Fixed, State::Dropped], Mend::Done),
        _ => {
            return v
                .later
                .iter()
                .map(|l| Item { pick: Picked::Later(l.name.clone()), under: String::new(), n: String::new(), short: l.name.clone(), below: String::new(), at: At::Ahead })
                .collect();
        }
    };
    let mut tickets: Vec<Item> = v.tickets.iter().filter(|t| states.contains(&t.issue.state)).map(ticket).collect();
    // (Those about nothing said first; the others by what they are about, as they come.)
    let mut abouts = vec![HANDED.to_string()];
    for t in &tickets {
        if !abouts.contains(&t.under) {
            abouts.push(t.under.clone());
        }
    }
    tickets.sort_by_key(|t| abouts.iter().position(|a| *a == t.under));
    tickets.into_iter().chain(v.bugs.iter().filter(|b| b.mend == mend).map(bug)).collect()
}

pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let [left, right] = columns(r, [48.0, 58.0], 4.4);
    ui.painter().vline(right.left() - 2.2 * UNIT, r.y_range(), Stroke::new(1.0, look::faded(look::LINE, 0.5)));
    let lists: [Vec<Item>; 4] = std::array::from_fn(|k| list(v, k));
    let names: Vec<String> = ["Open", "To review", "Closed", "Put off"].iter().zip(&lists).map(|(n, l)| format!("{n}: {}", l.len())).collect();
    let (menu, place) = under(left, 3.2);
    let was = shown.which;
    dropdown(ui, Rect::from_min_size(menu.min, vec2(18.0, 2.0) * UNIT), "issues", &names, &mut shown.which);
    if was != shown.which {
        pick(shown, None);
    }
    let new = Rect::from_min_size(pos2(menu.right() - 12.0 * UNIT, menu.top()), vec2(11.4, 2.0) * UNIT);
    if at_right(ui, new, |ui| look::button(ui, "New ticket", false, false).clicked()) {
        // (One already being written stays: it is not to be lost.)
        let one = shown.draft.take();
        begin(shown, one.unwrap_or_default());
    }
    let items = &lists[shown.which.min(3)];
    scrolled(ui, place, ["open", "review", "closed", "later"][shown.which.min(3)], |ui| {
        if items.is_empty() {
            none(ui, "None.");
        }
        let mut part = "";
        for (k, i) in items.iter().enumerate() {
            if i.under != part {
                part = &i.under;
                ui.add_space(if k == 0 { 0.0 } else { 1.0 * UNIT });
                look::heading(ui, part);
            }
            if line(ui, i, shown.draft.is_none() && shown.issue.as_ref() == Some(&i.pick)).clicked() {
                shown.draft = None;
                pick(shown, Some(i.pick.clone()));
            }
        }
    });
    let at = items.iter().position(|i| Some(&i.pick) == shown.issue.as_ref());
    shown.next = at.and_then(|k| items.get(k + 1).or_else(|| items.get(k.checked_sub(1)?))).map(|i| i.pick.clone());
    let mut right = right;
    if let Some(e) = &shown.failed {
        let words = laid(ui.painter(), e, look::strong(1.0), look::AMBER, right.width(), 2);
        right.min.y += say(ui.painter(), right.min, words) + 0.8 * UNIT;
    }
    if shown.draft.is_some() {
        return writing(ui, right, v, shown);
    }
    let picked = shown.issue.clone().or_else(|| items.first().map(|i| i.pick.clone()));
    match picked {
        Some(Picked::Ticket(n)) => {
            if let Some(t) = v.tickets.iter().find(|t| t.issue.n == n) {
                // (The one shown first is opened as if it was picked: what is dropped on the window goes to it.)
                shown.issue = Some(Picked::Ticket(n));
                ticket(ui, right, v, t, shown);
            }
        }
        Some(Picked::Bug(short)) => {
            if let Some(b) = v.bugs.iter().find(|b| b.short == short) {
                bug(ui, right, b, shown);
            }
        }
        Some(Picked::Later(name)) => {
            if let Some(l) = v.later.iter().find(|l| l.name == name) {
                let place = title(ui, right, &l.name, "Put off, docs/BACKLOG.md");
                text(ui, place, &l.text);
            }
        }
        None => {}
    }
}

/// Another one opened: what was being written to the one before is let go, as are its pictures.
pub fn pick(shown: &mut Shown, one: Option<Picked>) {
    if shown.issue != one {
        (shown.issue, shown.reply, shown.failed) = (one, Draft::default(), None);
        shown.pictures = Default::default();
    }
}
/// Written: what was being said is let go, the ticket opened, or the next one where it was closed. What was begun meanwhile stays, and what is shown with
/// it: a film takes a while to copy.
pub fn sent(shown: &mut Shown, w: &Writing, n: u32) {
    shown.failed = None;
    let of = match (&shown.draft, w.n) {
        (Some(d), None) if d.title == w.draft.title => d,
        (None, None) if shown.issue == Some(Picked::Bug(w.draft.bug.clone())) => &w.draft,
        (_, Some(n)) if shown.issue == Some(Picked::Ticket(n)) => &shown.reply,
        _ => return,
    };
    let text = of.text.strip_prefix(w.draft.text.as_str()).unwrap_or(&of.text).trim_start().to_string();
    let files: Vec<PathBuf> = of.files.iter().filter(|f| !w.draft.files.contains(f)).cloned().collect();
    let more = Draft { text, files, ..Draft::default() };
    if w.n.is_some() && shown.draft.is_some() {
        return shown.reply = more;
    }
    let new = shown.draft.take().is_some();
    if new {
        shown.which = 0;
    }
    // (One closed gives its place to the next: so many can be gone through.)
    let closed = w.to.is_some_and(State::closed) && !new && more == Draft::default();
    let one = if closed { shown.next.take() } else { Some(Picked::Ticket(n)) };
    pick(shown, one);
    shown.reply = more;
}
/// A new ticket's page, with what is known of it.
pub fn begin(shown: &mut Shown, d: Draft) {
    (shown.draft, shown.whose, shown.focus, shown.failed) = (Some(d), None, true, None);
}

pub(super) fn at_right<T>(ui: &mut Ui, r: Rect, inside: impl FnOnce(&mut Ui) -> T) -> T {
    ui.scope_builder(UiBuilder::new().max_rect(r).layout(egui::Layout::right_to_left(egui::Align::Min)), inside).inner
}

fn line(ui: &mut Ui, i: &Item, on: bool) -> Response {
    let width = ui.available_width() - 0.6 * UNIT;
    let p = ui.painter();
    let words = laid(p, &i.short, look::read(1.08), if on { look::WHITE } else { look::TEXT }, width - 3.6 * UNIT, 2);
    let below = (!i.below.is_empty()).then(|| laid(p, &i.below, look::read(0.95), look::SECOND, width - 3.6 * UNIT, 1));
    let high = words.size().y + below.as_ref().map_or(0.0, |b| b.size().y + 0.15 * UNIT) + 1.0 * UNIT;
    let (r, seen) = ui.allocate_exact_size(vec2(width, high), Sense::click());
    let seen = seen.on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    if on || seen.hovered() {
        p.rect_filled(r, 0.0, look::faded(look::LINE, if on { 0.2 } else { 0.08 }));
    }
    if i.n.is_empty() {
        square(p, r.min + vec2(1.5, 1.2) * UNIT, i.at);
    } else {
        p.text(r.min + vec2(2.0, 0.5) * UNIT, Align2::RIGHT_TOP, &i.n, look::strong(1.08), if i.at == At::Now { look::AMBER } else { look::LIME });
    }
    let y = r.top() + 0.5 * UNIT;
    let down = say(p, pos2(r.left() + 3.0 * UNIT, y), words);
    if let Some(b) = below {
        say(p, pos2(r.left() + 3.0 * UNIT, y + down + 0.15 * UNIT), b);
    }
    p.hline(r.x_range(), r.bottom(), Stroke::new(1.0, look::faded(look::LINE, 0.22)));
    seen
}

/// Its title, large, and a word under it; what is left of the place.
fn title(ui: &mut Ui, r: Rect, words: &str, below: &str) -> Rect {
    let p = ui.painter();
    let mut y = r.top() + say(p, r.min, laid(p, words, look::strong(1.45), look::WHITE, r.width(), 3)) + 0.35 * UNIT;
    y += say(p, pos2(r.left(), y), laid(p, below, look::read(1.0), look::SECOND, r.width(), 2)) + 1.0 * UNIT;
    Rect::from_min_max(pos2(r.left(), y), r.max)
}
fn text(ui: &mut Ui, r: Rect, words: &str) {
    scrolled(ui, r, "whole", |ui| paragraph(ui, words, 1.08));
}
fn paragraph(ui: &mut Ui, words: &str, size: f32) {
    let width = ui.available_width() - 0.8 * UNIT;
    let words = laid(ui.painter(), words, look::read(size), look::TEXT, width, 400);
    let (at, _) = ui.allocate_exact_size(vec2(width, words.size().y), Sense::hover());
    say(ui.painter(), at.min, words);
}

fn ticket(ui: &mut Ui, r: Rect, v: &View, t: &Ticket, shown: &mut Shown) {
    let state = if t.issue.state == State::Hand { format!("In hand, {}", t.hand) } else { t.issue.state.words().into() };
    let place = title(ui, r, &t.issue.title, &format!("Ticket {}. {state}. Opened by {}, {}", t.issue.n, t.by, t.opened));
    let (top, below) = under(place, place.height() / UNIT - if shown.reply.files.is_empty() { 10.0 } else { 17.0 });
    if let Some(name) = t.new.as_ref().filter(|n| shown.seen.as_ref() != Some(n)) {
        shown.seen = Some(name.clone());
        shown.asked.push(Asked::Settle(name.clone()));
    }
    scrolled(ui, top, &format!("ticket {}", t.issue.n), |ui| {
        if !t.why.is_empty() {
            why(ui, &t.why);
        }
        if !t.issue.text.is_empty() {
            paragraph(ui, &t.issue.text, 1.08);
            ui.add_space(1.0 * UNIT);
        }
        files(ui, &t.issue.files, shown, false);
        ui.add_space(0.4 * UNIT);
        for s in &t.said {
            ui.add_space(0.7 * UNIT);
            let width = ui.available_width() - 0.8 * UNIT;
            let (at, _) = ui.allocate_exact_size(vec2(width, 1.6 * UNIT), Sense::hover());
            let p = ui.painter();
            p.hline(at.x_range(), at.top(), Stroke::new(1.0, look::faded(look::LINE, 0.25)));
            let who = p.text(at.left_bottom(), Align2::LEFT_BOTTOM, &s.who, look::strong(0.98), look::CYAN);
            p.text(pos2(who.right() + 0.8 * UNIT, at.bottom()), Align2::LEFT_BOTTOM, &s.end, look::read(0.98), look::AMBER);
            p.text(at.right_bottom(), Align2::RIGHT_BOTTOM, &s.when, look::read(0.95), look::SECOND);
            if !s.text.is_empty() {
                paragraph(ui, &s.text, 1.05);
            }
        }
        ui.add_space(0.6 * UNIT);
    });
    answer(ui, below, v, t, shown);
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
    let (words, foot) = under(place, 6.0);
    ui.scope_builder(UiBuilder::new().max_rect(words), |ui| {
        let hint = if t.issue.state == State::Review { "Say something, or what is still wrong" } else { "Say something" };
        written(ui, "say", &mut shown.reply.text, hint, 3, 5.6);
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

fn bug(ui: &mut Ui, r: Rect, b: &Bug, shown: &mut Shown) {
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

fn writing(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let Some(mut d) = shown.draft.take() else { return };
    let place = heading(ui, r, "A new ticket");
    let place = Rect::from_min_max(place.min + vec2(0.0, 0.6 * UNIT), place.max);
    let mut left = false;
    ui.scope_builder(UiBuilder::new().max_rect(place), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        label(ui, "What it is, in a line");
        let seen = ui.add(TextEdit::singleline(&mut d.title).id_salt("title").font(look::strong(1.15)).margin(vec2(0.7, 0.5) * UNIT).desired_width(place.width() - 1.6 * UNIT));
        if std::mem::take(&mut shown.focus) {
            seen.request_focus();
        }
        ui.add_space(1.1 * UNIT);
        label(ui, "Where, when, how");
        written(ui, "text", &mut d.text, "", 9, 14.0);
        ui.add_space(1.1 * UNIT);
        if let Some(k) = files(ui, &d.files, shown, true) {
            d.files.remove(k);
        }
        if !d.files.is_empty() {
            ui.add_space(0.6 * UNIT);
        }
        let (more, _) = ui.allocate_exact_size(vec2(place.width(), 2.6 * UNIT), Sense::hover());
        shown.draft = Some(std::mem::take(&mut d));
        adding(ui, more, v, shown, true);
        d = shown.draft.take().unwrap_or_default();
        ui.add_space(1.2 * UNIT);
        let (last, _) = ui.allocate_exact_size(vec2(place.width(), 2.4 * UNIT), Sense::hover());
        let ready = !d.title.trim().is_empty() && !shown.busy;
        at_right(ui, last, |ui| {
            if look::button(ui, if shown.busy { "Writing" } else { "Open the ticket" }, !ready, false).clicked() && ready {
                let tell = shown.whose.as_ref().map_or(TICKETS.into(), |p| p.short.clone());
                shown.asked.push(Asked::Write(Writing { n: None, title: d.title.clone(), draft: d.clone(), to: None, tell }));
            }
            left = look::button(ui, "Leave it", true, false).clicked();
        });
    });
    if !left {
        shown.draft = Some(d);
    }
}

fn label(ui: &mut Ui, words: &str) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), 1.7 * UNIT), Sense::hover());
    ui.painter().text(r.min, Align2::LEFT_TOP, words, look::read(1.0), look::SECOND);
}
/// A box of words, so many rows, scrolled past `high` units.
fn written(ui: &mut Ui, name: &str, words: &mut String, hint: &str, rows: usize, high: f32) {
    egui::ScrollArea::vertical().id_salt(name).max_height(high * UNIT).show(ui, |ui| {
        let wide = ui.available_width() - 1.6 * UNIT;
        let hint = egui::RichText::new(hint).font(look::read(1.05)).color(look::faded(look::SECOND, 0.7));
        ui.add(TextEdit::multiline(words).id_salt(name).font(look::read(1.05)).hint_text(hint).margin(vec2(0.7, 0.5) * UNIT).desired_width(wide).desired_rows(rows));
    });
}

/// A file from the disk, or a game's log; and for a new ticket, whose it is.
fn adding(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown, new: bool) {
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

/// Its files: the pictures small, a film for a video, the rest by their names. A click opens one, a picture here; `held`, not written yet, a cross takes one away:
/// which.
fn files(ui: &mut Ui, files: &[PathBuf], shown: &mut Shown, held: bool) -> Option<usize> {
    if files.is_empty() {
        return None;
    }
    let (wide, high, gap) = (13.2 * UNIT, 6.4 * UNIT, 0.8 * UNIT);
    let across = (((ui.available_width() + gap) / (wide + gap)) as usize).max(1);
    let rows = files.len().div_ceil(across);
    let (all, _) = ui.allocate_exact_size(vec2(ui.available_width() - 0.8 * UNIT, rows as f32 * (high + gap) - gap), Sense::hover());
    let mut gone = None;
    for (k, f) in files.iter().enumerate() {
        let r = Rect::from_min_size(all.min + vec2((k % across) as f32 * (wide + gap), (k / across) as f32 * (high + gap)), vec2(wide, high));
        let id = ui.scope_id().with(("file", k, f));
        let seen = ui.interact(r, id, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        file(ui, r, f, shown, seen.hovered());
        if held {
            let cross = Rect::from_min_size(pos2(r.right() - 1.7 * UNIT, r.top()), vec2(1.7, 1.7) * UNIT);
            let shut = ui.interact(cross, id.with("shut"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
            ui.painter().rect_filled(cross, 0.0, look::faded(look::GROUND, 0.8));
            let (x, pen) = (Rect::from_center_size(cross.center(), vec2(0.6, 0.6) * UNIT), Stroke::new(1.5, if shut.hovered() { look::CYAN } else { look::TEXT }));
            ui.painter().line_segment([x.left_top(), x.right_bottom()], pen);
            ui.painter().line_segment([x.right_top(), x.left_bottom()], pen);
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
fn name(f: &Path) -> String {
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
