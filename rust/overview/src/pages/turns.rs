//! The turns at the computer, who has one, who waits, what just finished; beside them the computer itself, live; under them, the turns looked back on.
use egui::epaint::{PathShape, PathStroke};
use egui::{Align2, Color32, Painter, Rect, ScrollArea, Sense, Stroke, StrokeKind, Ui, UiBuilder, Vec2, pos2, vec2};
use ui::look::{self, UNIT};

use super::{Asked, Shown, issues::at_right, jobs, openers, past};
use crate::live::{Live, Point, SHOWN};
use crate::clock::{near, nearly, now, since};
use crate::paint::FADES;
use crate::parts::{ALL, OPEN, Shape, YOURS, bar, columns, counting, fading, filled, heading, laid, lit, none, row, say, scrolled, tip, under};
use crate::read::guess::whole;
use crate::read::turns::Mode;
use crate::view::third::Told;
use crate::view::{Row, Slot, View};

/// What the button does, under the mouse.
const PAUSES: &str = "What runs goes on to its end; nothing new starts until you press Start. Your own game still opens.";
const STARTS: &str = "Those in line start again, in their order.";
/// What a mode lets the sessions take.
fn takes(mode: Mode) -> &'static str {
    match mode {
        Mode::Slower => "Half of the processor for the sessions, the rest yours. One game at a time, no timing.",
        Mode::Slow => "Three quarters of the processor for the sessions. A third job while there is room.",
        Mode::Normal => "All of the processor for the sessions. A third job nearly always.",
    }
}
/// Its place, while two run or fewer.
/// The room left round the words of a turn's row, units.
const PAD: f32 = 0.8;

/// The page, all of it on one sheet that is scrolled: what goes on now takes the height of the window, what is looked back on stands under it.
pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    // (Drawn again as the clock passes to the next second, while something counts.)
    if !(v.slots.is_empty() && v.next.is_empty()) {
        ui.request_repaint_after(std::time::Duration::from_millis(1010 - now().rem_euclid(1000) as u64));
    }
    // (Its bar in the margin, beside what it holds.)
    let sheet = Rect::from_min_max(r.min, pos2(r.right() + 1.6 * UNIT, r.bottom()));
    ui.scope_builder(UiBuilder::new().max_rect(sheet), |ui| {
        ui.set_clip_rect(sheet.expand2(vec2(UNIT, 1.0)));
        let mut area = ScrollArea::vertical().id_salt("turns").auto_shrink([false, false]);
        if let Some(down) = shown.down.take() {
            area = area.vertical_scroll_offset(down * UNIT);
        }
        shown.at = fading(ui, area, |ui| page(ui, Rect::from_min_size(ui.max_rect().min, r.size()), v, shown)) / UNIT;
    });
}
fn page(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let [left, right] = columns(r, [46.0, 60.0], 4.4);
    let (told, low) = turns(ui, left, v, shown);
    computer(ui, right, v, &shown.live);
    let low = low.max(r.bottom());
    ui.painter().vline(right.left() - 2.2 * UNIT, r.top()..=low, Stroke::new(1.0, look::faded(look::LINE, 0.5)));
    let below = |y: f32| Rect::from_min_max(pos2(r.left(), y), pos2(r.right(), y + 1000.0 * UNIT));
    let mut end = past::draw(ui, below(low + 2.4 * UNIT), v, shown);
    let more = &v.done[told..];
    if !more.is_empty() {
        let place = lower(heading(ui, below(end + 2.4 * UNIT), "Finished before those above"), 0.3);
        for (half, r) in more.chunks(more.len().div_ceil(2)).zip(columns(place, [1.0; 2], 3.4)) {
            end = end.max(column(ui, r, |ui| finished(ui, half, f32::INFINITY)).1);
        }
    }
    ui.allocate_rect(Rect::from_min_max(r.min, pos2(r.right(), end + UNIT)), Sense::hover());
}
/// Things one under the other from the top of a place; what they give, and where they end.
fn column<T>(ui: &mut Ui, r: Rect, inside: impl FnOnce(&mut Ui) -> T) -> (T, f32) {
    ui.scope_builder(UiBuilder::new().max_rect(r), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let gives = inside(ui);
        (gives, ui.cursor().top())
    })
    .inner
}
/// The turns done, as many as stand whole above `bottom`, three at least; how many.
fn finished(ui: &mut Ui, all: &[Row], bottom: f32) -> usize {
    let mut high = 0.0;
    for (k, d) in all.iter().enumerate() {
        if k >= 3 && ui.cursor().top() + high > bottom {
            return k;
        }
        high = row(ui, d, Shape { when: 3.8, end: 9.6, rows: 1, pad: PAD }, false).rect.height();
    }
    all.len()
}

/// The rest of a place, `by` units lower.
fn lower(r: Rect, by: f32) -> Rect {
    Rect::from_min_max(pos2(r.left(), (r.top() + by * UNIT).min(r.bottom())), r.max)
}

/// How much of the computer the sessions may take, three buttons side by side, Slower first, laid from the right (the owner, 2026-12-24: "Don't make dropdowns
/// for the mode but rather 3 buttons next to each other in the right order").
pub(super) fn modes(ui: &mut Ui, v: &View, shown: &mut Shown) {
    ui.spacing_mut().item_spacing.x = 0.25 * UNIT;
    for mode in Mode::ALL.into_iter().rev() {
        let on = mode == v.mode;
        if choice(ui, mode.name(), on, takes(mode)) && !on {
            shown.asked.push(Asked::Mode(mode));
        }
    }
}

/// One of a row of choices, its edge drawn while it is not the one; whether it was clicked.
fn choice(ui: &mut Ui, name: &str, on: bool, about: &str) -> bool {
    let seen = look::button(ui, name, true, on).on_hover_ui(|ui| tip(ui, about));
    if !on {
        let edge = PathShape::closed_line(look::cut_two(seen.rect.shrink(0.5), 0.4 * UNIT), PathStroke::new(1.0, look::faded(look::LINE, 0.6)));
        ui.painter().add(edge);
    }
    seen.clicked()
}
/// The kinds of sessions, those lit going sooner (the owner, 2026-12-24: "buttons next to "next in line" label to give more priority to specific categories
/// like "Auto, UI, Tool, Debug, World""): as many as they like, or Auto, laid from the right.
fn kinds(ui: &mut Ui, v: &View, shown: &mut Shown) {
    ui.spacing_mut().item_spacing.x = 0.25 * UNIT;
    let lit = |but: &str| v.kinds.iter().filter(|k| k.1 && k.0 != but).map(|k| k.0.to_string()).collect::<Vec<_>>();
    for (kind, on) in v.kinds.iter().rev() {
        if choice(ui, kind, *on, &format!("The {kind} sessions' jobs go before the others in line. One that has waited 20 minutes is passed no more, and the overview's own merge still goes first.")) {
            let mut tags = lit(kind);
            if !on {
                tags.push((*kind).into());
            }
            shown.asked.push(Asked::Favour(tags));
        }
    }
    let auto = v.kinds.iter().all(|k| !k.1);
    if choice(ui, "Auto", auto, "No kind of session goes before another.") && !auto {
        shown.asked.push(Asked::Favour(Vec::new()));
    }
}

/// Those that run, those that wait, those done: how many of these stand here, and where it all ends.
fn turns(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) -> (usize, f32) {
    at_right(ui, Rect::from_min_size(pos2(r.right() - 24.0 * UNIT, r.top()), vec2(24.0, 1.8) * UNIT), |ui| {
        ui.spacing_mut().item_spacing.x = 0.25 * UNIT;
        let does = if v.paused { "Start" } else { "Pause" };
        if look::button(ui, does, false, false).on_hover_ui(|ui| tip(ui, if v.paused { STARTS } else { PAUSES })).clicked() {
            shown.asked.push(Asked::Pause(!v.paused));
        }
        ui.add_space(1.2 * UNIT);
        modes(ui, v, shown);
    });
    let mut rest = lower(heading(ui, r, if v.paused { "Turns at the computer: paused" } else { "Turns at the computer" }), 1.0);
    for (k, s) in v.slots.iter().map(Some).chain(std::iter::repeat_n(None, v.free)).enumerate() {
        let (one, below) = under(rest, match s {
            // (A timing takes the place of all three.)
            Some(s) if s.timing => 2.0 * (5.2 + 0.8) + 2.8,
            Some(s) if s.kept => 5.2 + 1.5,
            Some(_) => 5.2,
            None => 2.8,
        });
        slot(ui, one, k, s, v);
        rest = lower(below, 0.8);
    }
    if let Some(told) = v.third.told(&shown.live, now()) {
        let (one, below) = under(rest, 2.8);
        third(ui, one, &told);
        rest = lower(below, 0.8);
    }
    let from = |y: f32| Rect::from_min_max(pos2(r.left(), y), pos2(r.right(), y + 1000.0 * UNIT));
    let line = from(rest.top() + 0.8 * UNIT);
    at_right(ui, Rect::from_min_max(pos2(r.left() + 11.0 * UNIT, line.top() - 0.25 * UNIT), pos2(r.right(), line.top() + 1.55 * UNIT)), |ui| kinds(ui, v, shown));
    let place = lower(heading(ui, line, &format!("Next in line: {}", v.next.len())), 0.3);
    let ((), end) = column(ui, place, |ui| {
        if v.next.is_empty() {
            none(ui, "Nobody waits.");
        }
        for n in &v.next {
            let r = row(ui, n, Shape { when: 1.8, end: END, rows: 1, pad: PAD }, false).rect;
            if let Some((id, on)) = &n.put {
                let at = Rect::from_center_size(pos2(r.right() - (END + PAD - 1.0) * UNIT, r.center().y), Vec2::splat(openers::SIDE * UNIT));
                // (Its own place, or every row's would be one and the same button.)
                let mut own = ui.new_child(UiBuilder::new().max_rect(at).id_salt(id));
                if openers::clicked(&mut own, at, if *on { "Back to its place" } else { "Go first" }, *on, |p, pen| openers::to_top(p, at.center(), 0.36 * openers::SIDE * UNIT, pen)) {
                    shown.asked.push(Asked::First(id.clone(), !on));
                }
            }
        }
        if let Some(words) = &v.gather {
            ui.add_space(0.4 * UNIT);
            none(ui, words);
        }
    });
    let place = lower(heading(ui, from(end + 1.2 * UNIT), &format!("Finished: {}", v.today)), 0.3);
    column(ui, place, |ui| {
        if v.done.is_empty() {
            none(ui, "Nothing yet.");
        }
        // (Clear of where the page fades.)
        finished(ui, &v.done, r.bottom() - FADES * UNIT)
    })
}

/// The room at the right of one in line, units: its times, and the button that puts it first.
const END: f32 = 9.6;

/// The place of a third turn: its padlock, shut or open, and by what.
pub(super) fn third(ui: &Ui, r: Rect, t: &Told) {
    place(ui.painter(), r, t.open, if t.open { "Third turn open:" } else { "Third turn locked:" }, &t.words);
}
/// A turn's empty place with its padlock: its state, then by what.
fn place(p: &Painter, r: Rect, open: bool, name: &str, why: &str) {
    let (tone, words) = if open { (look::GREEN, look::TEXT) } else { (look::SECOND, look::SECOND) };
    p.rect_stroke(r, 0.0, Stroke::new(1.0, look::faded(if open { look::GREEN } else { look::LINE }, if open { 0.7 } else { 0.4 })), StrokeKind::Inside);
    let at = pos2(r.left() + (1.1 + jobs::SIZE) * UNIT, r.center().y);
    jobs::padlock(p, at, 0.62 * UNIT, open, tone);
    let left = r.left() + (1.1 + jobs::ROOM) * UNIT;
    let name = laid(p, name, look::strong(1.0), tone, r.width(), 1);
    let (wide, high) = (name.size().x, name.size().y);
    say(p, pos2(left, r.center().y - high / 2.0), name);
    let more = laid(p, why, look::read(1.0), words, r.right() - left - wide - 1.6 * UNIT, 1);
    say(p, pos2(left + wide + 0.5 * UNIT, r.center().y - more.size().y / 2.0), more);
}

/// The turn `k` of those there are: what runs in it, or that it is free, or its padlock.
pub(super) fn slot(ui: &mut Ui, r: Rect, k: usize, s: Option<&Slot>, v: &View) {
    let p = ui.painter();
    if s.is_none() && v.shut {
        let (name, why) = v.idle.split_once(": ").map_or((v.idle.to_string(), ""), |(a, b)| (if a == "Locked" { format!("{} turn locked:", if k == 0 { "First" } else { "Second" }) } else { format!("{a}:") }, b));
        return place(p, r, false, &name, why);
    }
    let (fill, edge) = if s.is_some() { (look::DEEP, Stroke::new(2.0, look::AMBER)) } else { (Color32::TRANSPARENT, Stroke::new(1.0, look::faded(look::LINE, 0.4))) };
    p.rect_filled(r, 0.0, look::faded(fill, 0.8));
    p.rect_stroke(r, 0.0, edge, StrokeKind::Inside);
    let inside = r.shrink2(vec2(1.1, 0.75) * UNIT);
    let Some(s) = s else {
        p.text(inside.left_center(), Align2::LEFT_CENTER, v.idle, look::read(1.0), look::SECOND);
        return;
    };
    let ran = now() - s.since;
    counting(p, inside.right_top(), &since(s.since, now()), look::strong(1.15), look::WHITE);
    // (Beside its two lines of words.)
    jobs::before(p, s.job, inside.min, 3.0 * UNIT, false);
    let left = inside.left() + jobs::ROOM * UNIT;
    // (The same room for the words whatever the time is, or they would move as it counts.)
    let words = inside.right() - left - 10.0 * UNIT;
    let doing = laid(p, &s.doing, look::strong(1.12), look::WHITE, words, 1);
    say(p, pos2(left, inside.top()), doing);
    let second = inside.top() + 1.6 * UNIT;
    // (Past its guess it is reckoned anew: the bar is never full of one that goes on.)
    let long = s.usual.map(|ms| whole(near(ms), ran));
    p.text(pos2(inside.right(), second), Align2::RIGHT_TOP, long.map_or(String::new(), nearly), look::read(0.95), look::SECOND);
    let who = laid(p, &s.who, look::read(1.0), look::CYAN, inside.right() - left - 14.0 * UNIT, 1);
    say(p, pos2(left, second), who);
    if s.timing || s.kept {
        p.text(pos2(left, second + if s.timing { 1.9 } else { 1.5 } * UNIT), Align2::LEFT_TOP, if s.play { YOURS } else if s.timing { ALL } else { OPEN }, look::strong(1.0), look::AMBER);
    }
    if let Some(long) = long {
        bar(p, Rect::from_min_max(pos2(inside.left(), inside.bottom() - 0.5 * UNIT), inside.max), filled(ran, long), look::AMBER);
    }
    ui.interact(r, ui.scope_id().with(("slot", &s.who, s.since)), Sense::hover()).on_hover_ui(|ui| tip(ui, &s.about));
}

/// One of the computer's four: its name, its figure, a word more, and its last two minutes.
struct Dial<'a> {
    name: &'a str,
    figure: String,
    more: String,
    of: fn(&Point) -> f32,
}

fn computer(ui: &mut Ui, r: Rect, v: &View, live: &Live) {
    let place = lower(heading(ui, r, "The computer, live"), 0.5);
    let last = live.points.last().copied().unwrap_or_default();
    let percent = |part: f32| format!("{:.0} %", 100.0 * part);
    let of = |[used, whole]: [f32; 2]| format!("{used:.1} of {whole:.0} GB");
    let card = live.card.clone().unwrap_or_default();
    let dials = [
        Dial { name: "Processor", figure: percent(last.processor), more: String::new(), of: |p| p.processor },
        Dial { name: "Memory", figure: percent(last.memory), more: of(live.memory), of: |p| p.memory },
        Dial { name: "Graphics card", figure: percent(last.card), more: format!("{} °C, {} W", card.heat, card.watts), of: |p| p.card },
        Dial { name: "Its memory", figure: percent(last.card_memory), more: of(card.memory), of: |p| p.card_memory },
    ];
    let shown = if live.card.is_some() || live.points.is_empty() { 4 } else { 2 };
    let high = 11.2;
    for (k, d) in dials.iter().enumerate().take(shown) {
        let half = columns(lower(place, (k / 2) as f32 * (high + 1.1)), [1.0, 1.0], 1.3)[k % 2];
        dial(ui.painter(), under(half, high).0, d, &live.points);
    }
    let below = lower(place, (shown / 2) as f32 * (high + 1.1) + 0.8);
    let [takes, holds] = columns(below, [36.0, 22.0], 2.6);
    let place = lower(heading(ui, takes, "What takes the most"), 0.3);
    scrolled(ui, place, "takers", |ui| {
        if live.takers.is_empty() {
            none(ui, "Looking.");
        }
        for t in &live.takers {
            taker(ui, t);
        }
    });
    holding(ui, holds, v, live);
}

fn dial(p: &Painter, r: Rect, d: &Dial, points: &[Point]) {
    p.rect_filled(r, 0.0, look::faded(look::DEEP, 0.4));
    p.rect_stroke(r, 0.0, Stroke::new(1.0, look::faded(look::LINE, 0.45)), StrokeKind::Inside);
    let inside = r.shrink2(vec2(1.1, 0.8) * UNIT);
    p.text(inside.min, Align2::LEFT_TOP, d.name, look::read(1.0), look::SECOND);
    p.text(inside.right_top(), Align2::RIGHT_TOP, &d.more, look::read(1.0), look::TEXT);
    let last = points.last().map_or(0.0, d.of);
    p.text(inside.min + vec2(0.0, 1.3 * UNIT), Align2::LEFT_TOP, &d.figure, look::strong(1.9), if last > 0.9 { look::AMBER } else { look::WHITE });
    trace(p, Rect::from_min_max(pos2(inside.left(), inside.top() + 4.1 * UNIT), inside.max), points, d.of);
}
/// Its last two minutes.
pub(super) fn trace(p: &Painter, g: Rect, points: &[Point], of: fn(&Point) -> f32) {
    for k in 0..=2 {
        p.hline(g.x_range(), g.top() + g.height() * k as f32 / 2.0, Stroke::new(1.0, look::faded(look::LINE, 0.18)));
    }
    let Some(now) = points.last().map(|p| p.at) else { return };
    let x = |at: i64| g.right() - (now - at) as f32 / SHOWN as f32 * g.width();
    for two in points.windows(2) {
        let (from, to, part) = (x(two[0].at).max(g.left()), x(two[1].at), of(&two[1]).clamp(0.0, 1.0));
        // (A gap is left where it was not looked at.)
        if to <= from || two[1].at - two[0].at > 3500 {
            continue;
        }
        let colour = if part > 0.9 { look::AMBER } else { look::CYAN };
        let top = g.bottom() - part * g.height();
        p.rect_filled(Rect::from_min_max(pos2(from, top), pos2(to, g.bottom())), 0.0, look::faded(colour, 0.22));
        p.rect_filled(Rect::from_min_max(pos2(from, top - 1.0), pos2(to, top + 1.0)), 0.0, colour);
    }
}

fn taker(ui: &mut Ui, t: &crate::live::Taker) {
    let wide = ui.available_width() - 0.6 * UNIT;
    let (r, _) = ui.allocate_exact_size(vec2(wide, 1.95 * UNIT), Sense::hover());
    let (p, y) = (ui.painter(), r.center().y);
    let name = if t.many > 1 { format!("{} ({})", t.name, t.many) } else { t.name.clone() };
    let words = laid(p, &name, look::read(1.02), look::TEXT, 13.6 * UNIT, 1);
    say(p, pos2(r.left(), y - words.size().y / 2.0), words);
    p.text(pos2(r.right(), y), Align2::RIGHT_CENTER, format!("{:.1} GB", t.memory), look::read(1.0), look::SECOND);
    p.text(pos2(r.right() - 5.2 * UNIT, y), Align2::RIGHT_CENTER, format!("{:.0} %", 100.0 * t.processor), look::strong(1.02), look::WHITE);
    bar(p, Rect::from_min_max(pos2(r.left() + 14.4 * UNIT, y - 0.2 * UNIT), pos2(r.right() - 9.0 * UNIT, y + 0.2 * UNIT)), lit(t.processor), look::CYAN);
    p.hline(r.x_range(), r.bottom(), Stroke::new(1.0, look::faded(look::LINE, 0.2)));
}

fn holding(ui: &mut Ui, r: Rect, v: &View, live: &Live) {
    let place = lower(heading(ui, r, "Disks"), 0.3);
    let p = ui.painter();
    let mut y = place.top();
    for d in &v.machine.disks {
        p.text(pos2(place.left(), y), Align2::LEFT_TOP, format!("{}:", d.name), look::read(1.02), look::TEXT);
        let few = d.free < 30;
        p.text(pos2(place.right(), y), Align2::RIGHT_TOP, format!("{} GB free of {}", d.free, d.whole), look::read(1.02), if few { look::AMBER } else { look::WHITE });
        let full = 1.0 - d.free as f32 / d.whole.max(1) as f32;
        bar(p, Rect::from_min_size(pos2(place.left(), y + 1.6 * UNIT), vec2(place.width(), 0.45 * UNIT)), lit(full), if few { look::AMBER } else { look::CYAN });
        y += 3.0 * UNIT;
    }
    p.text(pos2(place.left(), y), Align2::LEFT_TOP, format!("Read {:.0}, written {:.0} MB a second", live.disks[0], live.disks[1]), look::read(0.98), look::SECOND);
    let place = lower(heading(ui, Rect::from_min_max(pos2(place.left(), y + 2.8 * UNIT), place.max), "Games and tools open"), 0.2);
    scrolled(ui, place, "open", |ui| {
        if v.open.is_empty() {
            none(ui, "None.");
        }
        for o in &v.open {
            row(ui, o, Shape { when: 0.0, end: 0.0, rows: 1, pad: 0.0 }, false);
        }
    });
}
