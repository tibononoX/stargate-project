//! The laptop's place (the owner, 2026-12-29): on the pages of the turns, a band apart from the others, over the network, with how it is; and the page of its own
//! small overview, opened there: the job it has, those it did, how busy it is.
use egui::epaint::PathShape;
use egui::{Align2, Color32, Painter, Pos2, Rect, Sense, Shape, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::issues::at_right;
use super::switches::{Switch, switch};
use super::telemetry::RED;
use super::turns::{CARD, column, lower};
use super::{Asked, Shown, computer, jobs, line, turns};
use crate::clock::now;
use crate::parts::{bar, columns, heading, laid, lit, none, over, say, tip, under};
use crate::read::far::{Dials, part};
use crate::read::laptop::{Link, PLACES};
use crate::read::turns::Mode;
use crate::view::laptop::{ALONE, Empty, Far, Stands};
use crate::view::tips;
use crate::view::{Slot, View, places};

/// How high the band is, whether it has a job or not: nothing under it moves; the part of it that says how the laptop is, units.
pub(super) const BAND: f32 = 5.2;
const NAME: f32 = 20.0;
const SWITCH: &str = "It does the sessions' tests, two at once, while its own overview is open there. Off, it is given nothing more; the job it has goes on to its end.";

fn tone(f: &Far) -> Color32 {
    match f.stands() {
        Stands::Ready if f.link == Link::Asked => look::SECOND,
        Stands::Ready => look::GREEN,
        Stands::Off => look::SECOND,
        Stands::Gone => RED,
    }
}
/// A laptop open, seen from the front, `size` from its middle to its edge.
pub(super) fn icon(p: &Painter, c: Pos2, size: f32, colour: Color32) {
    let at = |x: f32, y: f32| c + size * vec2(x, y);
    p.rect_stroke(Rect::from_min_max(at(-0.72, -0.72), at(0.72, 0.3)), 0.0, Stroke::new(1.5, colour), StrokeKind::Middle);
    p.add(PathShape::convex_polygon(vec![at(-0.78, 0.46), at(0.78, 0.46), at(1.05, 0.78), at(-1.05, 0.78)], colour, Stroke::NONE));
}

/// Its places side by side, each always where it was: what runs in it, or how the one of that number stands empty.
fn both(ui: &mut Ui, r: Rect, slots: &[Slot], stands: impl Fn(usize) -> Empty, v: &View, shown: &mut Shown) {
    shown.far = places(&shown.far, slots, PLACES);
    let gap = 1.2 * UNIT;
    let wide = (r.width() - gap * (shown.far.len() as f32 - 1.0)) / shown.far.len() as f32;
    for (k, of) in shown.far.iter().enumerate() {
        let one = Rect::from_min_size(pos2(r.left() + k as f32 * (wide + gap), r.top()), vec2(wide, r.height()));
        match of.as_ref().and_then(|(at, who)| slots.iter().find(|s| s.since == *at && s.who == *who)) {
            Some(s) => turns::slot(ui, one, 0, Some(s), v),
            None => match stands(k) {
                Empty::Free(words) => empty(ui.painter(), one, words),
                Empty::Locked(why) => turns::place(ui.painter(), one, false, ["First place locked:", "Second place locked:"][k.min(1)], &why),
            },
        }
    }
}

/// The band on the page of the turns.
pub(super) fn band(ui: &mut Ui, r: Rect, f: &Far, v: &View, shown: &mut Shown) {
    let [name, rest] = [r.with_max_x(r.left() + NAME * UNIT), r.with_min_x(r.left() + (NAME + 1.2) * UNIT)];
    let p = ui.painter();
    let tone = tone(f);
    p.rect_stroke(name, 0.0, Stroke::new(1.0, look::faded(look::LINE, 0.4)), StrokeKind::Inside);
    p.rect_filled(name.with_max_x(name.left() + 0.25 * UNIT), 0.0, tone);
    let live = shown.live.far.as_ref().filter(|_| f.answers());
    ui.interact(name, ui.scope_id().with("laptop"), Sense::hover()).on_hover_ui(|ui| over(ui, &tips::laptop(f, live, now())));
    // (Its drawing over its link's, then what it is at: the owner's own sketch, 2027-01-01. Out of reach, it has no figures; what it is at is never guessed.)
    let middle = name.left() + 2.6 * UNIT;
    let place = Rect::from_center_size(pos2(middle, name.center().y - 1.0 * UNIT), vec2(2.0, 1.8) * UNIT);
    ui.scope_builder(egui::UiBuilder::new().max_rect(place), |ui| {
        let on = f.link != Link::Off;
        let what = if f.stands() == Stands::Gone { Switch::Gone } else { Switch::Laptop };
        if switch(ui, what, on, if on { "Laptop: on" } else { "Laptop: off" }, SWITCH) {
            shown.asked.push(Asked::Laptop(!on));
        }
    });
    let whole = f.answers() || f.link == Link::Asked;
    chain(ui.painter(), pos2(middle, name.center().y + 1.25 * UNIT), 0.85 * UNIT, whole, if f.answers() { look::GREEN } else { tone });
    if f.answers() {
        let all = Rect::from_min_max(pos2(name.left() + 5.0 * UNIT, name.top() + 0.75 * UNIT), pos2(name.right() - 1.1 * UNIT, name.bottom() - 0.6 * UNIT));
        dials(ui.painter(), all, live);
    }
    both(ui, rest, &f.slots, |_| f.empty(now()), v, shown);
}
/// Its four figures, each over its bar; a dash where it has not said.
fn dials(p: &Painter, r: Rect, live: Option<&Dials>) {
    let card = live.and_then(|d| d.card.as_ref());
    let all = [("CPU", live.map(|d| d.processor)), ("RAM", live.map(|d| part(d.memory))), ("GPU", card.map(|c| c.load)), ("VRAM", card.map(|c| part(c.memory)))];
    for (k, (name, is)) in all.into_iter().enumerate() {
        let wide = (r.width() - 1.4 * UNIT) / 2.0;
        let one = Rect::from_min_size(r.min + vec2((k % 2) as f32 * (wide + 1.4 * UNIT), (k / 2) as f32 * 2.05 * UNIT), vec2(wide, 1.75 * UNIT));
        let busy = is.is_some_and(|n| n > 0.9);
        p.text(one.left_top(), Align2::LEFT_TOP, name, look::read(0.95), look::SECOND);
        let figure = is.map_or("\u{2013}".into(), |n| format!("{:.0} %", 100.0 * n));
        p.text(one.right_top(), Align2::RIGHT_TOP, figure, look::strong(1.0), if busy { look::AMBER } else { look::WHITE });
        bar(p, one.with_min_y(one.bottom() - 0.35 * UNIT), is.map_or(0, lit), if busy { look::AMBER } else { look::LINE });
    }
}
/// Two links of a chain, one in the other; apart, each open where it broke.
fn chain(p: &Painter, c: Pos2, size: f32, whole: bool, colour: Color32) {
    let pen = Stroke::new(1.8, colour);
    // (Along the chain, then across it; it goes up to the right.)
    let at = |along: f32, across: f32| c + size * std::f32::consts::FRAC_1_SQRT_2 * vec2(along + across, across - along);
    const LONG: f32 = 0.3;
    const WIDE: f32 = 0.34;
    let turn = std::f32::consts::PI;
    for side in [-1.0f32, 1.0] {
        let middle = side * if whole { 0.42 } else { 0.66 };
        let end = |way: f32| (0..=8).map(move |k| turn * (k as f32 / 8.0 - 0.5)).map(move |a| (middle + way * (LONG + WIDE * a.cos()), way * WIDE * a.sin()));
        let far = end(side).map(|(x, y)| at(x, y));
        if whole {
            p.add(Shape::closed_line(far.chain(end(-side).map(|(x, y)| at(x, y))).collect(), pen));
        } else {
            let to = middle - side * 0.12;
            let open = std::iter::once(at(to, -side * WIDE)).chain(far).chain([at(to, side * WIDE)]);
            p.add(Shape::line(open.collect(), pen));
        }
    }
    if !whole {
        for across in [-0.75, 0.75] {
            p.line_segment([at(0.0, across * 0.55), at(0.0, across)], pen);
        }
    }
}
fn empty(p: &Painter, r: Rect, words: &str) {
    p.rect_stroke(r, 0.0, Stroke::new(1.0, look::faded(look::LINE, 0.4)), StrokeKind::Inside);
    let words = laid(p, &first_large(words), look::read(1.0), look::SECOND, r.width() - 2.2 * UNIT, 1);
    say(p, pos2(r.left() + 1.1 * UNIT, r.center().y - words.size().y / 2.0), words);
}
fn first_large(words: &str) -> String {
    let mut all = words.chars();
    all.next().map_or(String::new(), |c| c.to_uppercase().chain(all).collect())
}

/// The same in one line, for the first page.
pub(super) fn short(p: &Painter, r: Rect, f: &Far) {
    let (tone, busy) = (tone(f), !f.slots.is_empty());
    p.rect_stroke(r, 0.0, Stroke::new(1.0, look::faded(if busy { look::AMBER } else { look::LINE }, if busy { 0.9 } else { 0.4 })), StrokeKind::Inside);
    icon(p, pos2(r.left() + (1.1 + jobs::SIZE) * UNIT, r.center().y), 0.7 * UNIT, tone);
    let left = r.left() + (1.1 + jobs::ROOM) * UNIT;
    let words = f.words(now());
    let name = laid(p, &format!("Laptop {}{}", f.name().to_lowercase(), if words.is_empty() { "" } else { ":" }), look::strong(1.0), tone, r.width(), 1);
    let (wide, high) = (name.size().x, name.size().y);
    say(p, pos2(left, r.center().y - high / 2.0), name);
    // (Two jobs share the line.)
    let told: Vec<&str> = if f.slots.len() > 1 && f.stands() == Stands::Ready { f.slots.iter().map(|s| s.doing.as_str()).collect() } else { vec![&words] };
    let (from, gap) = (left + wide + 0.5 * UNIT, 1.4 * UNIT);
    let room = (r.right() - from - 1.1 * UNIT - gap * (told.len() as f32 - 1.0)) / told.len() as f32;
    for (k, t) in told.iter().enumerate() {
        let x = from + k as f32 * (room + gap);
        if k > 0 {
            p.vline(x - gap / 2.0, (r.center().y - 0.6 * UNIT)..=(r.center().y + 0.6 * UNIT), Stroke::new(1.0, look::LINE));
        }
        let more = laid(p, t, look::read(1.0), if busy { look::WHITE } else { look::SECOND }, room, 1);
        say(p, pos2(x, r.center().y - more.size().y / 2.0), more);
    }
}

const PAUSES: &str = "The laptop takes no more jobs; what it has goes on to its end. The desktop does them instead.";
const STARTS: &str = "The laptop takes jobs again.";

/// Its three modes, as the desktop has them (the owner, 2026-12-29: "add the same "Slower, Slow, Normal" modes on the laptop too").
pub(super) fn takes(mode: Mode) -> &'static str {
    match mode {
        Mode::Slower => "Half of the processor for the jobs, the rest yours. One job at a time.",
        Mode::Slow => "Three quarters of the processor for the jobs.",
        Mode::Normal => "All of the processor for the jobs, after what you do here.",
    }
}

/// What the "?" says of the laptop's own overview.
pub(super) const HELP: &str = "What this laptop does for the sessions: two jobs at most, sent by the desktop over your network, under what you do here yourself.\n\n\
Close this window and it stops: what it was at goes back to the desktop, what had passed kept. Open it again and it takes jobs again.\n\n\
Pause: it takes no more, what it has goes on to its end, and the desktop does the others itself.\n\n\
Slower, Slow, Normal: how much of the processor they may take, of what they do already too.\n\n\
Its bar goes by its steps and its time. The weight: it builds Rust.\n\n\
Connected: the desktop reaches this laptop, and can send it jobs.\n\n\
Ready: Windows lets the desktop in. Closed: its SSH service is stopped.";

/// In its header, after its title: whether the desktop is there.
pub(super) fn joined(ui: &mut Ui, at: Pos2, f: &Far) {
    let (there, what) = f.joined(now());
    let tone = if there { look::GREEN } else { look::AMBER };
    let words = laid(ui.painter(), if there { "Connected" } else { "Not connected" }, look::strong(1.15), tone, 20.0 * UNIT, 1);
    let r = Rect::from_min_size(pos2(at.x, at.y - 0.9 * UNIT), vec2(words.size().x + 1.2 * UNIT, 1.8 * UNIT));
    ui.painter().circle_filled(pos2(r.left() + 0.35 * UNIT, at.y), 0.35 * UNIT, tone);
    say(ui.painter(), pos2(r.left() + 1.2 * UNIT, at.y - words.size().y / 2.0), words);
    ui.interact(r, ui.scope_id().with("joined"), Sense::hover()).on_hover_ui(|ui| tip(ui, &what));
}

/// The page of the laptop's own overview: all there is of it.
pub(super) fn page(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    if !v.slots.is_empty() || !v.done.is_empty() {
        ui.request_repaint_after(std::time::Duration::from_millis(1010 - now().rem_euclid(1000) as u64));
    }
    let (top, rest) = under(lower(heading(ui, r, "At work here"), 0.7), CARD);
    let on = v.far.as_ref().is_none_or(|f| f.link != Link::Off);
    at_right(ui, Rect::from_min_size(pos2(r.right() - 24.0 * UNIT, r.top() - 0.3 * UNIT), vec2(23.6, 1.8) * UNIT), |ui| {
        if switch(ui, Switch::Runs, on, if on { "Pause" } else { "Start" }, if on { PAUSES } else { STARTS }) {
            shown.asked.push(Asked::Laptop(!on));
        }
        ui.add_space(1.2 * UNIT);
        turns::modes(ui, v, shown);
    });
    let link = v.far.as_ref().map(|f| f.link);
    let big = v.far.as_ref().is_some_and(|f| f.big);
    let stands = |k: usize| match link {
        Some(Link::Off) => Empty::Locked("paused, it takes no job until you start it again".into()),
        Some(Link::Away(_)) => Empty::Locked("Windows' SSH service does not answer, so the desktop can send nothing here".into()),
        _ if big => Empty::Locked(ALONE.into()),
        _ if v.mode == Mode::Slower && (k > 0 || !v.slots.is_empty()) => Empty::Locked("one at a time, it is set to Slower".into()),
        _ => Empty::Free("free"),
    };
    both(ui, top, &v.slots, stands, v, shown);
    let [left, right] = columns(lower(rest, 1.8), [60.0, 40.0], 3.6);
    ui.painter().vline(right.left() - 1.8 * UNIT, left.y_range(), Stroke::new(1.0, look::faded(look::LINE, 0.5)));
    let place = lower(heading(ui, left, "Done here"), 0.4);
    let words = laid(ui.painter(), &v.today, look::read(0.95), look::SECOND, left.width() - 12.0 * UNIT, 1);
    say(ui.painter(), pos2(left.right() - words.size().x, left.top() + 0.1 * UNIT), words);
    column(ui, place, |ui| {
        if v.done.is_empty() {
            none(ui, "Nothing yet.");
        }
        line::done(ui, &v.done, place.bottom());
    });
    computer::draw(ui, right, v, &shown.live, &mut shown.threads);
}
