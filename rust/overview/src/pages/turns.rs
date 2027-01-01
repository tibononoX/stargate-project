//! The turns at the computer: the places they run in, side by side; under them who waits and until when, what is done, and the computer itself, live; further
//! down, the turns looked back on.
use egui::epaint::{PathShape, PathStroke};
use egui::{Align2, Color32, Painter, Rect, Sense, Stroke, StrokeKind, Ui, UiBuilder, pos2, vec2};
use ui::look::{self, UNIT};

use super::switches::{Switch, switch};
use super::{Asked, Shown, computer, issues::at_right, jobs, laptop, line, past};
use crate::clock::{between, near, now, since};
use crate::parts::{ALL, OPEN, YOURS, bar, columns, counting, filled, heading, laid, say, sheet, tip, under};
use crate::read::guess::whole;
use crate::read::steps::{Way, part};
use crate::read::turns::{Mode, WITH_ROOM};
use crate::view::third::Told;
use crate::view::{Slot, View, places};

/// What the button does, under the mouse.
const PAUSES: &str = "What runs goes on to its end; nothing new starts until you press Start. Your own game still opens.";
const STARTS: &str = "Those in line start again, in their order.";
/// What "Show runs" does: what it cannot show too.
const SHOWS: &str = "The game's hidden runs open a window too, behind your others like the open copies, titled by whose it is and what for. Their results stay the same. A timing's window stands still while frames are timed. Tests that draw nothing have nothing to show.";
/// What "Sound" does.
const HEARS: &str = "The game or the editor a session has open plays its sound while you have its window in front: click it to hear it, click elsewhere and it is silent. One at a time, by itself. Hidden runs have no sound.";
/// What the timings' switch does, and the button beside it while they are off.
const TIMES: &str = "Off, no timing starts: those asked for gather in line and hold nobody back. One that runs goes on to its end. On again, they go first, as ever. In Slower none starts either way.";
const RUNS: &str = "The timings that wait now run one after another, once what runs is done. Until then only jobs short enough to be over by that time start. After the last, the others go on, and new timings gather again.";
/// How high a turn's place is here, units: two lines for what runs in it.
pub(super) const CARD: f32 = 7.4;
const NAMES: [&str; 3] = ["First turn", "Second turn", "Third turn"];
/// What a mode lets the sessions take.
fn takes(mode: Mode) -> &'static str {
    match mode {
        Mode::Slower => "Half of the processor for the sessions, the rest yours. One game at a time, no timing.",
        Mode::Slow => "Three quarters of the processor for the sessions. A third job while there is room.",
        Mode::Normal => "All of the processor for the sessions. A third job while the memory has room.",
    }
}

/// The page, all of it on one sheet that is scrolled: what goes on now takes the height of the window, what is looked back on stands under it.
pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    // (Drawn again as the clock passes to the next second, while something counts.)
    if !(v.slots.is_empty() && v.next.is_empty()) || v.far.is_some() {
        ui.request_repaint_after(std::time::Duration::from_millis(1010 - now().rem_euclid(1000) as u64));
    }
    let down = shown.down.take();
    shown.at = sheet(ui, r, "turns", down, |ui, r| page(ui, r, v, shown));
}
fn page(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    at_right(ui, Rect::from_min_size(pos2(r.right() - 54.0 * UNIT, r.top()), vec2(54.0, 1.8) * UNIT), |ui| {
        ui.spacing_mut().item_spacing.x = 0.25 * UNIT;
        if switch(ui, Switch::Runs, !v.paused, if v.paused { "Start" } else { "Pause" }, if v.paused { STARTS } else { PAUSES }) {
            shown.asked.push(Asked::Pause(!v.paused));
        }
        if switch(ui, Switch::Timings, v.timings, if v.timings { "Timings: on" } else { "Timings: off" }, TIMES) {
            shown.asked.push(Asked::Timings(!v.timings));
        }
        if switch(ui, Switch::Heard, v.heard, if v.heard { "Sound: on" } else { "Sound: off" }, HEARS) {
            shown.asked.push(Asked::Heard(!v.heard));
        }
        if switch(ui, Switch::Seen, v.seen, if v.seen { "Show runs: on" } else { "Show runs: off" }, SHOWS) {
            shown.asked.push(Asked::Seen(!v.seen));
        }
        ui.add_space(1.2 * UNIT);
        modes(ui, v, shown);
        // (The last of the row: it comes and goes, and moves none of the others.)
        if !v.timings && v.gathered > 0 {
            ui.add_space(1.2 * UNIT);
            let words = if v.gathered == 1 { "Run the timing".into() } else { format!("Run the {} timings", v.gathered) };
            if look::button(ui, &words, false, false).on_hover_ui(|ui| tip(ui, RUNS)).clicked() {
                shown.asked.push(Asked::RunTimings);
            }
        }
    });
    let rest = lower(heading(ui, r, if v.paused { "Turns at the computer: paused" } else { "Turns at the computer" }), 0.7);
    let (top, rest) = under(rest, CARD);
    cards(ui, top, v, shown);
    let rest = match &v.far {
        Some(f) => {
            let (one, rest) = under(lower(rest, 0.9), laptop::BAND);
            laptop::band(ui, one, f, v, shown);
            rest
        }
        None => rest,
    };
    let [left, right] = columns(lower(rest, 1.8), [70.0, 37.0], 3.6);
    let long = |r: Rect| Rect::from_min_max(r.min, pos2(r.right(), r.top() + 1000.0 * UNIT));
    let (_, low) = line::draw(ui, long(left), r.bottom(), v, shown);
    let low = low.max(computer::draw(ui, long(right), v, &shown.live, &mut shown.threads)).max(r.bottom());
    ui.painter().vline(right.left() - 1.8 * UNIT, left.top()..=low, Stroke::new(1.0, look::faded(look::LINE, 0.5)));
    let below = |y: f32| Rect::from_min_max(pos2(r.left(), y), pos2(r.right(), y + 1000.0 * UNIT));
    let end = past::draw(ui, below(low + 2.4 * UNIT), v, shown);
    ui.allocate_rect(Rect::from_min_max(r.min, pos2(r.right(), end + UNIT)), Sense::hover());
}
/// Things one under the other from the top of a place; what they give, and where they end.
pub(super) fn column<T>(ui: &mut Ui, r: Rect, inside: impl FnOnce(&mut Ui) -> T) -> (T, f32) {
    ui.scope_builder(UiBuilder::new().max_rect(r), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let gives = inside(ui);
        (gives, ui.cursor().top())
    })
    .inner
}
/// The rest of a place, `by` units lower.
pub(super) fn lower(r: Rect, by: f32) -> Rect {
    Rect::from_min_max(pos2(r.left(), (r.top() + by * UNIT).min(r.bottom())), r.max)
}

/// The places of the turns side by side, each always where it was: what runs in it, that it is free, or its padlock. A timing takes them all (the owner,
/// 2026-12-24: "make the timing card take the 3 slots").
fn cards(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    if let [s] = &v.slots[..]
        && s.timing
    {
        return slot(ui, r, 0, Some(s), v);
    }
    shown.places = places(&shown.places, &v.slots, WITH_ROOM);
    let (n, gap) = (shown.places.len() as f32, 1.2 * UNIT);
    let wide = (r.width() - gap * (n - 1.0)) / n;
    let third = v.third.told(&shown.live, now());
    let mut free = v.free;
    for (k, of) in shown.places.iter().enumerate() {
        let r = Rect::from_min_size(pos2(r.left() + k as f32 * (wide + gap), r.top()), vec2(wide, r.height()));
        let name = NAMES[k.min(NAMES.len() - 1)];
        match (of.as_ref().and_then(|(at, who)| v.slots.iter().find(|s| s.since == *at && s.who == *who)), &third) {
            // (That its copy is open goes with its name: what runs has the room.)
            (Some(s), _) if s.kept => slot(ui, r, k, Some(&Slot { who: format!("{}, its copy is open", s.who), about: format!("{}\n\n{OPEN}.", s.about), kept: false, ..s.clone() }), v),
            (Some(s), _) => slot(ui, r, k, Some(s), v),
            _ if free > 0 => {
                free -= 1;
                slot(ui, r, k, None, v);
            }
            (None, Some(t)) => place(ui.painter(), r, t.open, &format!("{name} {}:", if t.open { "open" } else { "locked" }), &t.words),
            (None, None) => place(ui.painter(), r, false, &format!("{name} locked:"), "what runs is alone"),
        }
    }
}

/// How much of the computer the sessions may take, three buttons side by side, Slower first, laid from the right (the owner, 2026-12-24: "Don't make dropdowns
/// for the mode but rather 3 buttons next to each other in the right order").
pub(super) fn modes(ui: &mut Ui, v: &View, shown: &mut Shown) {
    ui.spacing_mut().item_spacing.x = 0.25 * UNIT;
    for mode in Mode::ALL.into_iter().rev() {
        let on = mode == v.mode;
        if choice(ui, mode.name(), on, if v.small { laptop::takes(mode) } else { takes(mode) }) && !on {
            shown.asked.push(Asked::Mode(mode));
        }
    }
}

/// One of a row of choices, its edge drawn while it is not the one; whether it was clicked.
pub(super) fn choice(ui: &mut Ui, name: &str, on: bool, about: &str) -> bool {
    let seen = look::button(ui, name, true, on).on_hover_ui(|ui| tip(ui, about));
    if !on {
        let edge = PathShape::closed_line(look::cut_two(seen.rect.shrink(0.5), 0.4 * UNIT), PathStroke::new(1.0, look::faded(look::LINE, 0.6)));
        ui.painter().add(edge);
    }
    seen.clicked()
}
/// The kinds of sessions, those lit going sooner (the owner, 2026-12-24: "buttons next to "next in line" label to give more priority to specific categories
/// like "Auto, UI, Tool, Debug, World""): as many as they like, or Auto, laid from the right.
pub(super) fn kinds(ui: &mut Ui, v: &View, shown: &mut Shown) {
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
    let words = laid(ui.painter(), "Priority:", look::read(1.0), look::SECOND, 12.0 * UNIT, 1);
    let (r, _) = ui.allocate_exact_size(vec2(words.size().x + 0.5 * UNIT, 1.8 * UNIT), Sense::hover());
    say(ui.painter(), pos2(r.left(), r.center().y - words.size().y / 2.0), words);
}

/// The place of a third turn: its padlock, shut or open, and by what.
pub(super) fn third(ui: &Ui, r: Rect, t: &Told) {
    place(ui.painter(), r, t.open, if t.open { "Third turn open:" } else { "Third turn locked:" }, &t.words);
}
/// A turn's empty place with its padlock: its state, then by what, beside it or, where there is the room, under it.
pub(super) fn place(p: &Painter, r: Rect, open: bool, name: &str, why: &str) {
    let (tone, words) = if open { (look::GREEN, look::TEXT) } else { (look::SECOND, look::SECOND) };
    p.rect_stroke(r, 0.0, Stroke::new(1.0, look::faded(if open { look::GREEN } else { look::LINE }, if open { 0.7 } else { 0.4 })), StrokeKind::Inside);
    let at = pos2(r.left() + (1.1 + jobs::SIZE) * UNIT, r.center().y);
    jobs::padlock(p, at, 0.62 * UNIT, open, tone);
    let left = r.left() + (1.1 + jobs::ROOM) * UNIT;
    let name = laid(p, name, look::strong(1.0), tone, r.width(), 1);
    if r.height() > 5.0 * UNIT {
        let more = laid(p, why, look::read(1.0), words, r.right() - left - 1.1 * UNIT, 2);
        let y = r.center().y - (name.size().y + more.size().y) / 2.0;
        let y = y + say(p, pos2(left, y), name);
        say(p, pos2(left, y), more);
        return;
    }
    let (wide, high) = (name.size().x, name.size().y);
    say(p, pos2(left, r.center().y - high / 2.0), name);
    let more = laid(p, why, look::read(1.0), words, r.right() - left - wide - 1.6 * UNIT, 1);
    say(p, pos2(left + wide + 0.5 * UNIT, r.center().y - more.size().y / 2.0), more);
}

/// The turn `k` of those there are: what runs in it, or that it is free, or its padlock.
pub(super) fn slot(ui: &mut Ui, r: Rect, k: usize, s: Option<&Slot>, v: &View) {
    let p = ui.painter();
    if s.is_none() && v.shut {
        let (name, why) = v.idle.split_once(": ").map_or((v.idle.to_string(), ""), |(a, b)| (if a == "Locked" { format!("{} locked:", NAMES[k.min(2)]) } else { format!("{a}:") }, b));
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
    let two = r.height() >= CARD * UNIT - 1.0 && !s.timing;
    let second = inside.top() + 1.6 * UNIT;
    let time = p.text(pos2(inside.right(), second), Align2::RIGHT_TOP, s.usual.map_or(String::new(), |ms| between(ms, ran)), look::read(0.95), look::SECOND);
    // (The same room for the words whatever the time is, or they would move as it counts; their second row stands beside "for 10 to 35min (estimated)", which "for 21min to 1h 16min (estimated)" passes.)
    let words = inside.right() - left - if two { (time.width() + UNIT).max(13.0 * UNIT) } else { 9.4 * UNIT };
    let doing = laid(p, &s.doing, look::strong(1.12), look::WHITE, words, if two { 2 } else { 1 });
    let below = say(p, pos2(left, inside.top()), doing);
    // (Past its guess it is reckoned anew: the bar is never full of one that goes on.)
    let long = s.usual.map(|ms| whole(near(ms), ran));
    let who = laid(p, &s.who, look::read(1.0), look::CYAN, inside.right() - left - (time.width() + 2.3 * UNIT).max(15.3 * UNIT), 1);
    let y = second.max(inside.top() + below + 0.1 * UNIT);
    // (Under its job's icon; on a card with a line of words alone the bar is there: before its name.)
    let aside = if s.heavy && !two { 1.3 * UNIT } else { 0.0 };
    if s.heavy {
        let at = if two { inside.min + vec2(jobs::SIZE, 3.75) * UNIT } else { pos2(left + 0.5 * UNIT, y + 0.65 * UNIT) };
        jobs::weight(p, at, 0.5 * UNIT, false);
    }
    let who_wide = aside + who.size().x;
    say(p, pos2(left + aside, y), who);
    if s.timing || s.kept {
        p.text(pos2(left, second + if s.timing { 1.9 } else { 1.5 } * UNIT), Align2::LEFT_TOP, if s.play { YOURS } else if s.timing { ALL } else { OPEN }, look::strong(1.0), look::AMBER);
    }
    if let Some(w) = s.way.as_ref().filter(|_| !s.kept) {
        // (In the row of its name: at the right where that is under the time, else after it.)
        let low = y > second + 1.2 * UNIT;
        let room = if low { inside.right() - left - who_wide - UNIT } else { time.left() - left - who_wide - 1.8 * UNIT };
        if room > 6.0 * UNIT {
            let words = laid(p, &w.says, look::read(0.95), look::SECOND, room, 1);
            say(p, pos2(if low { inside.right() - words.size().x } else { left + who_wide + 0.8 * UNIT }, y), words);
        }
    }
    let left_for = |w: &Way| w.left(long.map(|l| l - ran), now());
    if let Some(of) = s.way.as_ref().filter(|_| !s.kept).map(left_for).or(long.map(|l| l - ran)) {
        // (Never back, whatever is learned meanwhile: kept from one picture to the next.)
        let id = egui::Id::NULL.with(("how far", s.since, s.who.as_str()));
        let shown = ui.data(|d| d.get_temp::<(f32, i64)>(id)).map(|(was, at)| (was, now() - at));
        let far = part(ran, of, shown);
        ui.data_mut(|d| d.insert_temp(id, (far, now())));
        bar(p, Rect::from_min_max(pos2(inside.left(), inside.bottom() - 0.5 * UNIT), inside.max), filled(far), look::AMBER);
    }
    ui.interact(r, ui.scope_id().with(("slot", &s.who, s.since)), Sense::hover()).on_hover_ui(|ui| tip(ui, &s.about));
}
