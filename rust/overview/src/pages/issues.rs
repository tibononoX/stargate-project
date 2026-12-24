//! The issues (the owner, 2026-12-24: "refactor/improve the Issues tab"): at the left the tickets, those the owner is to check first, then those in hand and those
//! open, the newest first, so that none moves for a word said of it; those closed by day, and what was put off, a button each. Sought by their words and by what
//! they are about. At the right the one opened (`ticket.rs`), or a new one written.
use std::path::PathBuf;

use egui::{Align2, Key, Painter, Pos2, Rect, Response, Sense, Shape, Stroke, StrokeKind, TextEdit, Ui, UiBuilder, epaint::PathShape, epaint::PathStroke, pos2, vec2};
use ui::look::{self, UNIT};

use super::ticket::{self, adding, files, text, title, written};
use super::{Asked, Page, Shown, Writing};
use crate::parts::{badge, clicked, columns, dropdown, heading, laid, none, say, scrolled, square, tone, under};
use crate::read::docs::{Bug, Mend};
use crate::read::issues::{Draft, Kind, State, TICKETS};
use crate::read::record::At;
use crate::view::View;
use crate::view::tickets::Ticket;

pub use super::ticket::whom;

/// Which of the list is opened: by what it is, since the list moves.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Picked {
    Ticket(u32),
    /// Of docs/BUGS.md, by its first words.
    Bug(String),
    Later(String),
}
/// A line of the list: the heading it stands under, its number, its first words, a word under them.
#[derive(Clone, Debug, PartialEq)]
pub struct Item {
    pub pick: Picked,
    pub under: String,
    pub n: String,
    pub short: String,
    pub below: String,
    pub at: At,
    /// Given up, not mended.
    pub dropped: bool,
    /// The owner has not opened it yet.
    pub new: bool,
    pub pictures: usize,
}

/// The tickets the number by the page's name stands for, in words.
pub fn news(v: &View) -> String {
    let all: Vec<String> = list(v, 0, "", None).into_iter().filter(|i| i.new).map(|i| format!("{}. {}", i.n, i.short)).collect();
    format!("Yours to check, not read yet:\n\n{}", all.join("\n"))
}

/// The three lists, by their buttons.
pub const LISTS: [&str; 3] = ["To do", "Closed", "Put off"];
/// What a ticket with nothing said is about.
pub const NOTHING: &str = "No subject";

/// Which of the three a ticket stands in.
pub fn place(state: State) -> usize {
    usize::from(state.closed())
}
fn about(t: &Ticket) -> &str {
    if t.issue.about.is_empty() { NOTHING } else { &t.issue.about }
}
/// Whether all the words sought are in it: its number, its title, its text, what it is about, who has it, what was said of it.
fn holds(sought: &str, all: &[&str]) -> bool {
    let all = all.join("\n").to_lowercase();
    sought.to_lowercase().split_whitespace().all(|w| all.contains(w))
}
fn found(t: &Ticket, sought: &str) -> bool {
    let n = t.issue.n.to_string();
    let mut all = vec![n.as_str(), &t.issue.title, &t.issue.text, &t.issue.about, &t.by, &t.hand];
    all.extend(t.said.iter().map(|s| s.text.as_str()));
    sought.trim().is_empty() || holds(sought, &all)
}

/// One of the three lists, of those that hold the words sought and are about `of`; all, none.
pub fn list(v: &View, which: usize, sought: &str, of: Option<&str>) -> Vec<Item> {
    if which > 1 {
        let kept = v.later.iter().filter(|l| of.is_none() && holds(sought, &[&l.name, &l.text]));
        return kept.map(|l| Item { pick: Picked::Later(l.name.clone()), under: "docs/BACKLOG.md".into(), ..item(&l.name) }).collect();
    }
    let mut tickets: Vec<&Ticket> = v.tickets.iter().filter(|t| place(t.issue.state) == which && of.is_none_or(|a| a == about(t)) && found(t, sought)).collect();
    // (Those of a part by what never changes, their number, or once closed when they were.)
    let part = |t: &Ticket| match t.issue.state {
        State::Review => 0,
        State::Hand => 1,
        _ => 2,
    };
    tickets.sort_by_key(|t| if which == 0 { (part(t), 0, -i64::from(t.issue.n)) } else { (0, -t.ended, -i64::from(t.issue.n)) });
    let mut out: Vec<Item> = tickets.into_iter().map(ticket_line).collect();
    if of.is_none() {
        let at = |mend: Mend| if which == 1 { mend == Mend::Done } else { mend != Mend::Done };
        for b in v.bugs.iter().filter(|b| at(b.mend) && holds(sought, &[&b.short, &b.text, &b.under])) {
            out.push(bug_line(b));
        }
        // (Each with the tickets of its part.)
        if which == 0 {
            out.sort_by_key(|i| [CHECK, HAND, OPEN].iter().position(|p| *p == i.under));
        }
    }
    out
}
const CHECK: &str = "Yours to check";
const HAND: &str = "In hand";
const OPEN: &str = "Open";

fn item(short: &str) -> Item {
    Item { pick: Picked::Later(String::new()), under: String::new(), n: String::new(), short: short.into(), below: String::new(), at: At::Ahead, dropped: false, new: false, pictures: 0 }
}
fn ticket_line(t: &Ticket) -> Item {
    let i = &t.issue;
    let (under, at) = match i.state {
        State::Review => (CHECK.to_string(), At::Now),
        State::Hand => (HAND.into(), At::Now),
        State::Open => (OPEN.into(), At::Ahead),
        _ => (t.day.clone(), At::Done),
    };
    // (Whose it is, once closed who closed it; and when. Nothing of one that nothing has happened to since it came from the docs.)
    let who = match i.state {
        State::Fixed | State::Dropped => &t.way[3].who,
        State::Hand | State::Review if !t.hand.is_empty() => &t.hand,
        _ => &t.by,
    };
    let mut below = vec![i.about.clone(), if i.bug.is_empty() || *who != t.by { who.clone() } else { String::new() }];
    if i.bug.is_empty() || i.last > i.at {
        below.push(t.since.clone());
    }
    if i.state == State::Dropped {
        below.insert(0, State::Dropped.words().into());
    }
    below.retain(|w| !w.is_empty());
    Item {
        pick: Picked::Ticket(i.n),
        under,
        n: i.n.to_string(),
        below: below.join(", "),
        at,
        dropped: i.state == State::Dropped,
        new: t.new.is_some(),
        pictures: i.files.iter().filter(|f| Kind::of(&ticket::name(f)) == Kind::Picture).count(),
        ..item(&i.title)
    }
}
fn bug_line(b: &Bug) -> Item {
    let (under, at) = match b.mend {
        Mend::Open => (OPEN, At::Ahead),
        Mend::ToConfirm => (CHECK, At::Now),
        Mend::Done => ("docs/BUGS.md", At::Done),
    };
    Item { pick: Picked::Bug(b.short.clone()), under: under.into(), below: if b.under.is_empty() { "docs/BUGS.md".into() } else { format!("{}, docs/BUGS.md", b.under) }, at, ..item(&b.short) }
}

pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let [left, right] = columns(r, [44.0, 60.0], 4.4);
    ui.painter().vline(right.left() - 2.2 * UNIT, r.y_range(), Stroke::new(1.0, look::faded(look::LINE, 0.5)));
    shown.which = shown.which.min(LISTS.len() - 1);
    let (menu, place) = under(left, 5.6);
    let lists: [Vec<Item>; 3] = std::array::from_fn(|k| list(v, k, &shown.sought, shown.about.as_deref()));
    let was = shown.which;
    lines(ui, menu, v, &lists.each_ref().map(Vec::len), shown);
    if was != shown.which {
        pick(shown, None);
    }
    let items = &lists[shown.which];
    let mut at = items.iter().position(|i| Some(&i.pick) == shown.issue.as_ref());
    if shown.issue.is_none() && !items.is_empty() {
        // (The first new to the owner, what the number by the page's name is about; it is opened as if it was picked: it stays, and what is dropped
        // on the window goes to it.)
        let first = items.iter().position(|i| i.new).unwrap_or(0);
        at = Some(first);
        (shown.issue, shown.reveal) = (Some(items[first].pick.clone()), true);
    }
    let mut to = std::mem::take(&mut shown.reveal);
    if shown.draft.is_none() && !shown.typing {
        for (key, by) in [(Key::ArrowUp, -1), (Key::ArrowDown, 1)] {
            if !items.is_empty() && ui.input(|i| i.key_pressed(key)) {
                let k = at.map_or(0, |k| k.saturating_add_signed(by).min(items.len() - 1));
                (at, to) = (Some(k), true);
                pick(shown, Some(items[k].pick.clone()));
            }
        }
    }
    scrolled(ui, place, LISTS[shown.which], |ui| {
        if items.is_empty() {
            none(ui, if shown.sought.trim().is_empty() && shown.about.is_none() { "None." } else { "None of these." });
        }
        let mut part = "";
        for (k, i) in items.iter().enumerate() {
            if i.under != part || k == 0 {
                part = &i.under;
                ui.add_space(if k == 0 { 0.0 } else { 1.2 * UNIT });
                let of = || items.iter().filter(|o| o.under == part);
                let end = ui.cursor().min + vec2(ui.available_width() - 1.25 * UNIT, 0.7 * UNIT);
                look::heading(ui, &format!("{part}, {}", of().count()));
                let new = of().filter(|o| o.new).count();
                if new > 0 {
                    marked_new(ui.painter(), end, &format!("{new} new"));
                }
                ui.add_space(0.2 * UNIT);
            }
            let kept = matches!(i.pick, Picked::Ticket(n) if shown.replies.contains_key(&n));
            let seen = line(ui, i, shown.draft.is_none() && at == Some(k), kept);
            if to && at == Some(k) {
                seen.scroll_to_me(None);
            }
            if seen.clicked() {
                shown.draft = None;
                pick(shown, Some(i.pick.clone()));
            }
        }
    });
    shown.next = at.and_then(|k| items.get(k + 1).or_else(|| items.get(k.checked_sub(1)?))).map(|i| i.pick.clone());
    let mut right = right;
    if let Some(e) = &shown.failed {
        let words = laid(ui.painter(), e, look::strong(1.0), look::AMBER, right.width(), 2);
        right.min.y += say(ui.painter(), right.min, words) + 0.8 * UNIT;
    }
    if shown.draft.is_some() {
        return writing(ui, right, v, shown);
    }
    match shown.issue.clone() {
        Some(Picked::Ticket(n)) => {
            if let Some(t) = v.tickets.iter().find(|t| t.issue.n == n) {
                ui.push_id(n, |ui| ticket::draw(ui, right, v, t, shown));
            }
        }
        Some(Picked::Bug(short)) => {
            if let Some(b) = v.bugs.iter().find(|b| b.short == short) {
                ticket::bug(ui, right, b, shown);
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

/// Over the list: the three lists, each with how many are in it, a new ticket; the words sought, and what they are about.
fn lines(ui: &mut Ui, r: Rect, v: &View, many: &[usize; 3], shown: &mut Shown) {
    ui.scope_builder(UiBuilder::new().max_rect(r).layout(egui::Layout::left_to_right(egui::Align::Min)), |ui| {
        ui.spacing_mut().item_spacing.x = 0.25 * UNIT;
        for (k, name) in LISTS.iter().enumerate() {
            let on = shown.which == k;
            let seen = look::button(ui, &format!("{name}: {}", many[k]), true, on);
            if !on {
                let edge = PathShape::closed_line(look::cut_two(seen.rect.shrink(0.5), 0.4 * UNIT), PathStroke::new(1.0, look::faded(look::LINE, 0.6)));
                ui.painter().add(edge);
            }
            if k == 0 && !on && v.counts.new > 0 {
                badge(ui.painter(), seen.rect.right_top() + vec2(-0.15, -0.2) * UNIT, &v.counts.new.to_string());
            }
            if seen.clicked() {
                shown.which = k;
            }
        }
    });
    let new = Rect::from_min_size(pos2(r.right() - 12.0 * UNIT, r.top()), vec2(11.4, 2.0) * UNIT);
    if at_right(ui, new, |ui| look::button(ui, "New ticket", false, false).clicked()) {
        // (One already being written stays: it is not to be lost.)
        let one = shown.draft.take();
        begin(shown, one.unwrap_or_default());
    }
    let row = Rect::from_min_size(r.min + vec2(0.0, 2.7 * UNIT), vec2(r.width() - 0.6 * UNIT, 2.0 * UNIT));
    let menu = 17.0 * UNIT;
    let field = Rect::from_min_max(row.min, pos2(row.right() - menu - 0.8 * UNIT, row.bottom()));
    ui.scope_builder(UiBuilder::new().max_rect(field), |ui| {
        let hint = egui::RichText::new("Search").font(look::read(1.0)).color(look::faded(look::SECOND, 0.7));
        ui.add(TextEdit::singleline(&mut shown.sought).id_salt("sought").font(look::read(1.0)).hint_text(hint).margin(vec2(0.6, 0.12) * UNIT).desired_width(field.width()));
    });
    if !shown.sought.is_empty() {
        let cross = Rect::from_min_size(pos2(field.right() - 1.8 * UNIT, field.top()), vec2(1.6, 1.6) * UNIT);
        let shut = ui.interact(cross, ui.scope_id().with("unsought"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        ticket::cross(ui.painter(), cross.center(), if shut.hovered() { look::CYAN } else { look::SECOND });
        if shut.clicked() {
            shown.sought.clear();
        }
        shut.on_hover_text("Seek nothing");
    }
    // (All the subjects of this list, whatever is sought, by name.)
    if shown.which < 2 {
        let mut all: Vec<(&str, usize)> = Vec::new();
        for t in v.tickets.iter().filter(|t| self::place(t.issue.state) == shown.which) {
            match all.iter_mut().find(|a| a.0 == about(t)) {
                Some(a) => a.1 += 1,
                None => all.push((about(t), 1)),
            }
        }
        all.sort_by_key(|a| (a.0 == NOTHING, a.0.to_lowercase()));
        if let Some(a) = shown.about.as_deref().filter(|a| all.iter().all(|o| o.0 != *a)) {
            all.push((a, 0));
        }
        let names: Vec<String> = ["Every subject".to_string()].into_iter().chain(all.iter().map(|(a, n)| format!("{a}: {n}"))).collect();
        let mut k = shown.about.as_ref().and_then(|a| all.iter().position(|o| o.0 == a)).map_or(0, |k| k + 1);
        dropdown(ui, Rect::from_min_size(pos2(row.right() - menu, row.top()), vec2(menu, 2.0 * UNIT)), "about", &names, &mut k);
        shown.about = k.checked_sub(1).map(|k| all[k].0.to_string());
    }
}

/// Another one opened: what was being written to the one before is kept with it until it is opened again; its pictures are let go.
pub fn pick(shown: &mut Shown, one: Option<Picked>) {
    if shown.issue == one {
        return;
    }
    let old = std::mem::take(&mut shown.reply);
    if let Some(Picked::Ticket(n)) = &shown.issue
        && !(old.text.trim().is_empty() && old.files.is_empty())
    {
        shown.replies.insert(*n, old);
    }
    if let Some(Picked::Ticket(n)) = &one {
        shown.reply = shown.replies.remove(n).unwrap_or_default();
    }
    (shown.issue, shown.failed) = (one, None);
    shown.pictures = Default::default();
}
/// A ticket opened from another page, in the list it stands in, whatever was sought there.
pub fn show(shown: &mut Shown, v: &View, n: u32) {
    let state = v.tickets.iter().find(|t| t.issue.n == n).map(|t| t.issue.state).unwrap_or_default();
    (shown.page, shown.which, shown.draft, shown.reveal) = (Page::Issues, place(state), None, true);
    shown.sought.clear();
    shown.about = None;
    pick(shown, Some(Picked::Ticket(n)));
}
/// Written: what was being said is let go, the ticket opened, or the next one where it was closed. What was begun meanwhile stays, and what is shown with
/// it: a film takes a while to copy.
pub fn sent(shown: &mut Shown, w: &Writing, n: u32) {
    shown.failed = None;
    let of = match (&shown.draft, w.n) {
        (Some(d), None) if d.title == w.draft.title => d,
        (None, None) if shown.issue == Some(Picked::Bug(w.draft.bug.clone())) => &w.draft,
        (_, Some(n)) if shown.issue == Some(Picked::Ticket(n)) => &shown.reply,
        (_, n) => {
            // (Left meanwhile for another: its words were kept with it.)
            if let Some(n) = n.filter(|n| shown.replies.get(n) == Some(&w.draft)) {
                shown.replies.remove(&n);
            }
            return;
        }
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
    } else {
        shown.reply = Draft::default();
    }
    // (One closed gives its place to the next: so many can be gone through.)
    let closed = w.to.is_some_and(State::closed) && !new && more == Draft::default();
    let one = if closed { shown.next.take() } else { Some(Picked::Ticket(n)) };
    pick(shown, one.clone());
    if one == Some(Picked::Ticket(n)) {
        shown.reply = more;
    }
}
/// A new ticket's page, with what is known of it.
pub fn begin(shown: &mut Shown, d: Draft) {
    (shown.draft, shown.whose, shown.focus, shown.failed) = (Some(d), None, true, None);
}

pub(super) fn at_right<T>(ui: &mut Ui, r: Rect, inside: impl FnOnce(&mut Ui) -> T) -> T {
    ui.scope_builder(UiBuilder::new().max_rect(r).layout(egui::Layout::right_to_left(egui::Align::Min)), inside).inner
}

/// A picture, small: its frame, a hill in it.
fn picture(p: &Painter, c: Pos2, pen: Stroke) {
    let at = |x: f32, y: f32| c + vec2(x, y) * UNIT;
    p.rect_stroke(Rect::from_center_size(c, vec2(1.2, 0.9) * UNIT), 0.0, pen, StrokeKind::Middle);
    p.add(Shape::line(vec![at(-0.5, 0.3), at(-0.12, -0.12), at(0.12, 0.1), at(0.28, -0.05), at(0.52, 0.22)], pen));
}

/// The mark of the page's name, its right end at `end`.
fn marked_new(p: &Painter, end: Pos2, words: &str) {
    let wide = laid(p, words, look::strong(0.8), look::GROUND, 8.0 * UNIT, 1).size().x + 0.5 * UNIT;
    badge(p, end - vec2(wide / 2.0, 0.0), words);
}

/// A ticket of the list; `kept`, words of the owner's wait there, not sent.
fn line(ui: &mut Ui, i: &Item, on: bool, kept: bool) -> Response {
    let wide = ui.available_width() - 0.6 * UNIT;
    let (left, end) = (3.3 * UNIT, if i.pictures > 0 || i.new || kept { 4.6 } else { 0.6 } * UNIT);
    let (size, colour) = if on { (look::strong(1.05), look::WHITE) } else { (look::read(1.05), if i.at == At::Done { look::SECOND } else { look::TEXT }) };
    let words = laid(ui.painter(), &i.short, size, colour, wide - left - end - 1.5 * UNIT, 2);
    let below = (!i.below.is_empty()).then(|| laid(ui.painter(), &i.below, look::read(0.93), look::SECOND, wide - left - 1.5 * UNIT, 1));
    let high = words.size().y + below.as_ref().map_or(0.0, |b| b.size().y + 0.1 * UNIT);
    let (r, seen) = clicked(ui, high / UNIT + 1.1, on);
    let p = ui.painter();
    if i.n.is_empty() {
        square(p, r.min + vec2(1.4, 0.7) * UNIT, i.at);
    } else {
        let colour = if i.dropped { look::SECOND } else if i.at == At::Ahead { look::LIME } else { tone(i.at) };
        p.text(r.min + vec2(1.9 * UNIT, 0.0), Align2::RIGHT_TOP, &i.n, look::strong(1.05), colour);
    }
    let x = r.left() + left - 0.9 * UNIT;
    let down = say(p, pos2(x, r.top()), words);
    if let Some(b) = below {
        say(p, pos2(x, r.top() + down + 0.1 * UNIT), b);
    }
    if i.new {
        marked_new(p, r.right_top() + vec2(0.0, 0.7 * UNIT), "New");
    } else if kept {
        p.text(r.right_top(), Align2::RIGHT_TOP, "Not sent", look::strong(0.95), look::AMBER);
    } else if i.pictures > 0 {
        picture(p, r.right_top() + vec2(-0.7, 0.7) * UNIT, Stroke::new(1.2, look::SECOND));
        if i.pictures > 1 {
            p.text(r.right_top() + vec2(-1.7 * UNIT, 0.0), Align2::RIGHT_TOP, i.pictures.to_string(), look::read(0.95), look::SECOND);
        }
    }
    seen
}

fn writing(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let Some(mut d) = shown.draft.take() else { return };
    let place = heading(ui, r, "A new ticket");
    let place = Rect::from_min_max(place.min + vec2(0.0, 0.6 * UNIT), place.max);
    let mut left = false;
    ui.scope_builder(UiBuilder::new().max_rect(place), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        label(ui, "What it is, in a line");
        let seen = ui.add(TextEdit::singleline(&mut d.title).id_salt("title").font(look::strong(1.15)).margin(vec2(0.7, 0.5) * UNIT).desired_width(place.width()));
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
