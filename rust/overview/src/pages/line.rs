//! Those in line, one a row: whose, what, and on one measure of time for all of them how long each has waited, when it should start and how long it should
//! take; under them, those done, the last first.
use egui::{Align2, CursorIcon, LayerId, Order, Painter, Rect, Response, Sense, Stroke, Ui, UiBuilder, Vec2, pos2, vec2};
use ui::look::{self, UNIT};

use super::turns::{column, kinds, lower};
use super::{Asked, Shown, issues::at_right, jobs, laptop, openers};
use crate::clock::{DAY, HOUR, MINUTE, left, near, now, since, took};
use crate::paint::FADES;
use crate::parts::{ALL, Bit, YOURS, heading, laid, none, pointed, say, scrolled, tip, under, whens};
use crate::view::{Row, View};

/// A row's height, the room at its ends, whose it is, the measure of time, in how long it starts, what is said at the end of one done: units.
const HIGH: f32 = 2.4;
const PAD: f32 = 0.6;
const WHO: f32 = 11.4;
const TRACK: f32 = 16.0;
const SOON: f32 = 7.0;
const TOOK: f32 = 9.4;
/// Where a wait longer than the measure of time comes out of the dark, units.
const DARK: f32 = 1.6;
/// Rows of the line seen at once in the lowest window, and those done that stand under it at least.
const SEEN: usize = 3;
const LEAST: usize = 8;

/// How high the line stands, its `rows` in the `room` there is down to the foot of the window (the owner, 2026-12-29: "should have its height clamped to fit the
/// screen at all times", then "go down to the bottom, it's okay if finished is only visible when you scroll"): clear of where the page fades, never too low to be read.
fn high(rows: usize, room: f32) -> f32 {
    (rows as f32 * HIGH * UNIT).min((room - FADES * UNIT).max(SEEN as f32 * HIGH * UNIT))
}

/// Draws them from the top of `r`, those done down to `bottom`, `LEAST` at least: how many of these stand here, and where it all ends.
pub(super) fn draw(ui: &mut Ui, r: Rect, bottom: f32, v: &View, shown: &mut Shown) -> (usize, f32) {
    at_right(ui, Rect::from_min_max(pos2(r.left() + 20.0 * UNIT, r.top() - 0.25 * UNIT), pos2(r.right(), r.top() + 1.55 * UNIT)), |ui| kinds(ui, v, shown));
    let place = heading(ui, r, &format!("Next in line: {}", v.next.len()));
    let (told, place) = under(place, 1.7);
    let time = Time::of(&v.next, now());
    let track = track(told);
    if let Some(words) = &v.gather {
        let words = laid(ui.painter(), words, look::read(0.95), look::AMBER, track.left() - told.left() - (PAD + 1.0) * UNIT, 1);
        let (at, cut) = (pos2(told.left() + PAD * UNIT, told.top() + 0.1 * UNIT), words.elided);
        let all = Rect::from_min_size(at, words.size());
        say(ui.painter(), at, words);
        if cut {
            ui.interact(all, ui.scope_id().with("gather"), Sense::hover()).on_hover_ui(|ui| tip(ui, v.gather.as_deref().unwrap_or_default()));
        }
    }
    if v.next.iter().any(|n| n.starts.is_some()) {
        time.told(ui.painter(), track, told.bottom() - 0.15 * UNIT);
    }
    let mut end = place.top() + high(v.next.len(), bottom - place.top());
    if v.next.is_empty() {
        end = column(ui, place, |ui| none(ui, "Nobody waits.")).1;
    }
    // (Its bar beside the rows, which are as wide with it as without.)
    let list = Rect::from_min_max(place.min, pos2(place.right() + 1.5 * UNIT, end));
    scrolled(ui, list, "in line", |ui| {
        ui.set_max_width(place.width());
        let mut rows = Vec::new();
        let mut held = None;
        for (k, n) in v.next.iter().enumerate() {
            let (r, seen) = waits(ui, n, &time, shown);
            rows.push(r);
            held = held.or(seen.filter(|s| s.dragged() || s.drag_stopped()).map(|s| (k, s)));
        }
        if let Some((from, seen)) = held {
            carried(ui, &v.next, &rows, from, &seen, shown);
        }
    });
    // (Over it, one that is scrolled keeps the wheel, at its ends too: "should prevent you from scrolling the main page".)
    if v.next.len() as f32 * HIGH * UNIT > list.height() + 0.5 && ui.rect_contains_pointer(list) {
        ui.input_mut(|i| i.smooth_scroll_delta.y = 0.0);
    }
    let place = lower(heading(ui, Rect::from_min_max(pos2(r.left(), end + 1.4 * UNIT), r.max), &format!("Finished: {}", v.today)), 0.3);
    column(ui, place, |ui| {
        if v.done.is_empty() {
            none(ui, "Nothing yet.");
        }
        // (Clear of where the page fades.)
        done(ui, &v.done, bottom - FADES * UNIT)
    })
}

/// A row held by the mouse (the owner, 2026-12-25: "if I could drag and drop the next in lines to rearrange them manually (while keeping the buttons)"): the others
/// stay where they are, a line says where it would go, and it goes there once it is let go.
fn carried(ui: &Ui, all: &[Row], rows: &[Rect], from: usize, seen: &Response, shown: &mut Shown) {
    let Some(at) = seen.interact_pointer_pos().or(ui.ctx().pointer_latest_pos()) else { return };
    let to = rows.iter().enumerate().filter(|(k, r)| *k != from && r.center().y < at.y).count();
    let to = allowed(all, from, to);
    if seen.drag_stopped() {
        if let Some(ids) = moved(all, from, to) {
            shown.asked.push(Asked::Order(ids));
        }
        return;
    }
    let n = &all[from];
    let (p, r) = lifted(ui, rows, (from, to), at.y, HIGH);
    if let Some(job) = n.job {
        jobs::icon(&p, job, pos2(r.left() + (PAD + jobs::SIZE) * UNIT, r.center().y), 0.7 * UNIT, false);
    }
    let mut x = r.left() + (PAD + jobs::ROOM) * UNIT;
    for (text, font, colour) in [(&n.who, look::strong(0.95), look::CYAN), (&n.text, look::read(0.95), look::TEXT)] {
        let words = laid(&p, text, font, colour, r.right() - PAD * UNIT - x, 1);
        let size = words.size();
        say(&p, pos2(x, r.center().y - size.y / 2.0), words);
        x += size.x + 0.8 * UNIT;
    }
}
/// A list's row held by the mouse at `y`: where it was, dimmed; a line where it would go; and over all, what the row is to be drawn on.
pub(super) fn lifted(ui: &Ui, rows: &[Rect], (from, to): (usize, usize), y: f32, high: f32) -> (Painter, Rect) {
    // (Held at an end of what is seen of a longer list, that goes on under it.)
    let clip = ui.clip_rect();
    let past = if y < clip.top() + UNIT { 1.0 } else if y > clip.bottom() - UNIT { -1.0 } else { 0.0 };
    if past != 0.0 {
        ui.scroll_with_delta(vec2(0.0, 0.5 * past * UNIT));
        ui.ctx().request_repaint();
    }
    let r = rows[from];
    ui.painter().rect_filled(r, 0.0, look::faded(look::DEEP, 0.7));
    if to != from {
        let y = if to < from { rows[to].top() } else { rows[to].bottom() };
        ui.painter().hline(r.x_range(), y, Stroke::new(0.2 * UNIT, look::CYAN));
    }
    let p = ui.ctx().layer_painter(LayerId::new(Order::Tooltip, ui.scope_id().with("carried")));
    let r = Rect::from_min_size(pos2(r.left() + 2.0 * UNIT, y - 0.5 * high * UNIT), vec2((r.width() / UNIT).min(44.0), high) * UNIT);
    p.rect_filled(r, 0.0, look::DEEP);
    p.rect_stroke(r, 0.0, Stroke::new(1.0, look::CYAN), egui::StrokeKind::Inside);
    (p, r)
}
/// The nearest place to `to` that the one at `from` may go to: after what it waits for of its own session, before what waits for it; those that cannot be
/// moved, the owner's own game before all, keep theirs.
fn allowed(all: &[Row], from: usize, to: usize) -> usize {
    let me = &all[from];
    let first = (0..from).rev().find(|k| all[*k].id.is_empty() || me.needs.contains(&all[*k].id)).map_or(0, |k| k + 1);
    let last = (from + 1..all.len()).find(|k| all[*k].id.is_empty() || all[*k].needs.contains(&me.id)).unwrap_or(all.len()) - 1;
    to.clamp(first, last)
}
/// Those then put first by hand, in their order: all down to its new place, or it would not stay there, and those put before.
fn moved(all: &[Row], from: usize, to: usize) -> Option<Vec<String>> {
    if from == to {
        return None;
    }
    let mut order: Vec<&Row> = all.iter().collect();
    let me = order.remove(from);
    order.insert(to, me);
    let last = order.iter().rposition(|n| n.put.as_ref().is_some_and(|p| p.1)).map_or(to, |k| k.max(to));
    Some(order[..=last].iter().filter(|n| !n.id.is_empty()).map(|n| n.id.clone()).collect())
}

/// Where the measure of time is in a row.
fn track(r: Rect) -> Rect {
    let right = r.right() - (PAD + openers::SIDE + SOON + 0.8) * UNIT;
    Rect::from_min_max(pos2(right - TRACK * UNIT, r.top()), pos2(right, r.bottom()))
}
/// One measure of time for all in line: as far on as the last that has a time should end, and no further back than that. (The owner, 2026-12-30: it "becomes useless when some
/// items in the list are here since a long time": eight hours in line left the next ten minutes a line's width.) One that waited longer is cut there, with how long written on it.
struct Time {
    now: i64,
    back: i64,
    on: i64,
}
impl Time {
    fn of(all: &[Row], now: i64) -> Time {
        // (By the quarter of a minute: it is not to be drawn again at each second.)
        let now = now - now.rem_euclid(MINUTE / 4);
        let far = |ms: Option<i64>| {
            let ms = ms.unwrap_or(0);
            [5 * MINUTE, 10 * MINUTE, 20 * MINUTE, 30 * MINUTE, HOUR, 2 * HOUR, 3 * HOUR, 6 * HOUR, 12 * HOUR].into_iter().find(|m| *m >= ms).unwrap_or(DAY)
        };
        let back = far(all.iter().filter_map(|n| n.since).map(|at| now - at).max());
        let on = far(all.iter().filter_map(|n| Some(n.starts? + n.long.unwrap_or(0) - now)).max());
        // (Nor so little back beside it that it can't be read.)
        Time { now, back: back.clamp(on / 6, on), on }
    }
    fn x(&self, g: Rect, at: i64) -> f32 {
        let part = (at - self.now + self.back) as f32 / (self.back + self.on) as f32;
        g.left() + part.clamp(0.0, 1.0) * g.width()
    }
    /// Its words, over the rows: now, and how far it goes.
    fn told(&self, p: &Painter, g: Rect, foot: f32) {
        let x = self.x(g, self.now);
        let say = |x: f32, side: Align2, words: &str, colour| p.text(pos2(x, foot), side, words, look::read(0.88), colour);
        let now = say(x, Align2::CENTER_BOTTOM, "now", look::LIME);
        if now.left() - g.left() > 5.0 * UNIT {
            say(g.left(), Align2::LEFT_BOTTOM, &format!("{} ago", took(self.back)), look::SECOND);
        }
        if g.right() - now.right() > 4.0 * UNIT {
            say(g.right(), Align2::RIGHT_BOTTOM, &format!("in {}", took(self.on)), look::SECOND);
        }
    }
}

/// One in line. Its button puts it before all the others, one put there before too (the owner, 2026-12-24: "a button for me to do that manually when needed";
/// the next day: "This shouldn't put them back to their place, but rather put them on top as well"); lit, it was put forward by hand. What it waits for of its own session goes with it (`turns::lifted`).
fn waits(ui: &mut Ui, n: &Row, time: &Time, shown: &mut Shown) -> (Rect, Option<Response>) {
    let (r, seen) = one(ui, n, 1.6, TRACK + SOON + openers::SIDE + 1.6);
    // (By its number: it is held on to while the line changes.)
    let held = (!n.id.is_empty()).then(|| ui.interact(r, ui.scope_id().with(("in line", &n.id)), Sense::drag()).on_hover_and_drag_cursor(CursorIcon::Grab));
    let seen = held.clone().unwrap_or(seen);
    let (p, g) = (ui.painter(), track(r));
    let (y, x) = (r.center().y, time.x(g, time.now));
    let mut bits: Vec<Bit> = Vec::new();
    let mut bar = |from: f32, to: f32, colour, says: String| {
        let one = Rect::from_min_max(pos2(from, y - 0.35 * UNIT), pos2(to.max(from + 2.0), y + 0.35 * UNIT));
        p.rect_filled(one, 0.0, colour);
        bits.push((one, says));
    };
    if let Some(asked) = n.since {
        let cut = time.now - asked > time.back;
        // (Cut, it comes out of the dark.)
        let from = if cut { g.left() + DARK * UNIT } else { time.x(g, asked).min(x - 2.0) };
        bar(from, x, look::BLUE, format!("Has waited {}", since(asked, now())));
        if cut {
            const STEPS: u8 = 12;
            for k in 0..STEPS {
                let at = |k: u8| g.left() + DARK * UNIT * f32::from(k) / f32::from(STEPS);
                p.rect_filled(Rect::from_min_max(pos2(at(k), y - 0.35 * UNIT), pos2(at(k + 1), y + 0.35 * UNIT)), 0.0, look::faded(look::BLUE, (f32::from(k) + 0.5) / f32::from(STEPS)));
            }
            p.text(pos2(0.5 * (from + x), y), Align2::CENTER_CENTER, took(time.now - asked), look::strong(0.72), look::WHITE);
        }
    }
    if let Some(at) = n.starts {
        let from = time.x(g, at.max(time.now));
        p.hline(x..=from, y, Stroke::new(1.0, look::faded(look::LINE, 0.45)));
        bar(from, time.x(g, at.max(time.now) + n.long.unwrap_or(0)), if n.timing { look::AMBER } else { look::LINE }, format!("Should run {}{}", left(at - now()), n.long.map_or(String::new(), |l| format!(", for {}", took(near(l))))));
        p.text(pos2(g.right() + (0.8 + SOON) * UNIT, y), Align2::RIGHT_CENTER, left(at - now()), look::read(0.95), look::TEXT);
    } else if !n.end.is_empty() {
        p.text(pos2(g.right() + (0.8 + SOON) * UNIT, y), Align2::RIGHT_CENTER, &n.end, look::read(0.95), look::SECOND);
    }
    p.vline(x, r.y_range(), Stroke::new(1.0, look::faded(look::LIME, 0.6)));
    if !seen.dragged() {
        pointed(ui, seen, &bits, &told(n));
    }
    if let Some((id, on)) = &n.put {
        let at = Rect::from_center_size(pos2(r.right() - (PAD + 0.5 * openers::SIDE) * UNIT, y), Vec2::splat(openers::SIDE * UNIT));
        // (Its own place, or every row's would be one and the same button.)
        let mut own = ui.new_child(UiBuilder::new().max_rect(at).id_salt(id));
        if openers::clicked(&mut own, at, "Go first", *on, |p, pen| openers::to_top(p, at.center(), 0.36 * openers::SIDE * UNIT, pen)) {
            shown.asked.push(Asked::First(id.clone()));
        }
    }
    (r, held)
}
/// What it is for, how long it has waited, when it should start and for how long.
fn told(n: &Row) -> String {
    let mut out = n.whole.clone();
    if let Some(at) = n.since {
        out.push_str(&format!("\n\nIn line for {}.", since(at, now())));
    }
    if let Some(at) = n.starts {
        out.push_str(&format!(" It should start {}", left(at - now())));
        if let Some(long) = n.long {
            out.push_str(&format!(" and take {}", took(near(long))));
        }
        out.push('.');
    }
    out
}

/// The turns done, as many as stand whole above `bottom`, `LEAST` at least; how many.
pub(super) fn done(ui: &mut Ui, all: &[Row], bottom: f32) -> usize {
    let when = whens(ui.painter(), all.iter().map(|d| d.when.as_str()));
    for (k, d) in all.iter().enumerate() {
        if k >= LEAST && ui.cursor().top() + HIGH * UNIT > bottom {
            return k;
        }
        let (r, seen) = one(ui, d, when, TOOK);
        ui.painter().text(pos2(r.right() - PAD * UNIT, r.center().y), Align2::RIGHT_CENTER, &d.end, look::read(0.95), if d.good { look::SECOND } else { look::AMBER });
        if !d.whole.is_empty() {
            seen.on_hover_ui(|ui| tip(ui, &d.whole));
        }
    }
    all.len()
}

/// A row: its first word in `when` units, its icon, whose, what; `end` units at its right are the caller's.
fn one(ui: &mut Ui, n: &Row, when: f32, end: f32) -> (Rect, Response) {
    let (r, seen) = ui.allocate_exact_size(vec2(ui.available_width(), HIGH * UNIT), Sense::click());
    let (p, y) = (ui.painter(), r.center().y);
    if seen.hovered() {
        p.rect_filled(r, 0.0, look::faded(look::LINE, 0.08));
    }
    if n.timing {
        p.rect_filled(r, 0.0, look::faded(look::AMBER, 0.1));
        p.rect_filled(r.with_max_x(r.left() + 0.25 * UNIT), 0.0, look::AMBER);
    }
    let mut x = r.left() + PAD * UNIT;
    p.text(pos2(x, y), Align2::LEFT_CENTER, &n.when, look::read(0.95), if n.timing { look::AMBER } else { look::LIME });
    x += when * UNIT;
    if let Some(job) = n.job {
        // (Over, once it has no time that counts.)
        jobs::icon(p, job, pos2(x + jobs::SIZE * UNIT, y), 0.7 * UNIT, n.since.is_none());
    }
    x += jobs::ROOM * UNIT;
    let far = r.right() - (end + PAD + 0.8) * UNIT;
    let put = |x: f32, text: &str, font, colour, wide: f32| {
        let words = laid(p, text, font, colour, wide.max(UNIT), 1);
        let size = words.size();
        say(p, pos2(x, y - size.y / 2.0), words);
        x + size.x
    };
    put(x, &n.who, look::strong(0.95), look::CYAN, WHO * UNIT);
    x += (WHO + 1.0) * UNIT;
    // (A column of its own: no words move for it.)
    if n.heavy {
        jobs::weight(p, pos2(x, y), 0.5 * UNIT, n.since.is_none());
    }
    x += 1.1 * UNIT;
    // (The same, for the laptop, brighter on one that waits and may go there than on one done: the owner, 2026-12-29, "Add a laptop icon to the jobs that ran on the laptop".)
    let by = Rect::from_center_size(pos2(x + 0.3 * UNIT, y), Vec2::splat(1.5 * UNIT));
    if n.laptop.is_some() {
        laptop::icon(p, by.center(), 0.6 * UNIT, if n.since.is_some() { look::CYAN } else { look::SECOND });
    }
    x += 1.6 * UNIT;
    if n.timing {
        x = put(x, if n.play { YOURS } else { ALL }, look::read(0.95), look::AMBER, far - x) + 0.8 * UNIT;
    }
    if far - x > 2.0 * UNIT {
        put(x, &n.text, look::read(0.95), look::TEXT, far - x);
    }
    p.hline(r.x_range(), r.bottom(), Stroke::new(1.0, look::faded(look::LINE, 0.25)));
    if let Some(what) = n.laptop {
        ui.interact(by, seen.id.with("laptop"), Sense::hover()).on_hover_ui(|ui| tip(ui, what));
    }
    (r, seen)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The line stands whole while it has the room; longer, it goes down to the foot of the window, and in a low one it is still read.
    #[test]
    fn the_line_stands_within_the_window() {
        let units = |rows: usize, room: f32| (high(rows, room * UNIT) / UNIT * 10.0).round() / 10.0;
        assert_eq!([units(0, 50.0), units(5, 50.0), units(30, 50.0), units(30, 10.0)], [0.0, 12.0, 47.8, 7.8]);
    }

    /// Dragged, one goes where it is let go, but never before what it waits for, nor after what waits for it.
    #[test]
    fn one_in_line_is_moved_where_it_may_go() {
        let of = |id: &str, needs: &[&str], put: bool| Row { id: id.into(), needs: needs.iter().map(|n| n.to_string()).collect(), put: Some((id.into(), put)), ..Row::default() };
        let all = [of("a", &[], false), of("b", &[], false), of("c", &["b"], false), of("d", &[], false)];
        let to = |from: usize, to: usize| moved(&all, from, allowed(&all, from, to)).map(|ids| ids.concat());
        assert_eq!([to(3, 0), to(3, 2), to(0, 1), to(0, 3)], ["d", "abd", "ba", "bcda"].map(|s| Some(s.to_string())));
        assert_eq!([to(2, 0), to(1, 3), to(1, 1)], [None, None, None], "after what it waits for, before what waits for it");
        // Those put by hand before stay so; the owner's own game keeps its place, before all.
        let all = [of("", &[], false), of("b", &[], true), of("c", &[], true), of("d", &[], false)];
        assert_eq!(moved(&all, 2, allowed(&all, 2, 0)).map(|ids| ids.concat()), Some("cb".into()));
        assert_eq!(moved(&all, 3, allowed(&all, 3, 1)).map(|ids| ids.concat()), Some("dbc".into()));
    }

    /// One measure for all: from the first that asked to the last that should end; now stands between, and what comes after it is drawn after it.
    #[test]
    fn all_in_line_stand_on_one_measure_of_time() {
        let at = 1_800_000_000_000;
        let of = |waited: i64, starts: Option<i64>, long: Option<i64>| Row { since: Some(at - waited * MINUTE), starts: starts.map(|s| at + s * MINUTE), long: long.map(|l| l * MINUTE), ..Row::default() };
        let g = Rect::from_min_max(pos2(100.0, 0.0), pos2(400.0, 10.0));
        let t = Time::of(&[of(18, Some(0), Some(6)), of(3, Some(6), Some(30)), of(1, None, None)], at);
        assert_eq!((t.back, t.on), (20 * MINUTE, HOUR));
        let x = |minutes: i64| t.x(g, at + minutes * MINUTE).round();
        assert_eq!([x(-20), x(0), x(20), x(60), x(600)], [100.0, 175.0, 250.0, 400.0, 400.0]);
        // One held for hours takes nothing from what starts in minutes, nor does it make the measure go on further.
        let late = Time::of(&[of(5, Some(3), Some(2)), of(526, None, None)], at);
        assert_eq!((late.back, late.on), (5 * MINUTE, 5 * MINUTE));
        assert_eq!(late.x(g, at - 526 * MINUTE), g.left());
        // Neither side is ever too small to be read.
        let long = Time::of(&[of(1, Some(0), Some(170))], at);
        assert_eq!((long.back, long.on), (30 * MINUTE, 3 * HOUR));
        assert_eq!(Time::of(&[], at).back, 5 * MINUTE);
    }
}
