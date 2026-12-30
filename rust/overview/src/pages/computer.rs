//! The computer as it runs, beside the turns: how busy it is over its last two minutes, what takes the most, its disks, the games and tools open.
use egui::{Align2, Color32, CursorIcon, Id, Painter, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::jobs::dimmed;
use super::turns::{column, lower};
use crate::live::{Live, Point, SHOWN, Taker};
use crate::parts::{Shape, bar, columns, heading, laid, lit, none, row, say, tip, under};
use crate::read::heat::Heat;
use crate::read::swept;
use crate::view::View;

/// How many of those that take the most stand here; how high one of the four figures is, units.
const TAKERS: usize = 6;
const HIGH: f32 = 5.6;
/// A thread's own curve is some forty pixels wide: a step of it is the mean of so long, ms, by the clock, so that it does not shimmer as it goes by.
const STEP: i64 = 4000;

/// Draws it from the top of `r`, as far down as it needs; gives where it ends. `each`, the processor's threads are shown one by one.
pub(super) fn draw(ui: &mut Ui, r: Rect, v: &View, live: &Live, each: &mut bool) -> f32 {
    let place = lower(heading(ui, r, "The computer, live"), 0.4);
    let last = live.points.last().cloned().unwrap_or_default();
    let percent = |part: f32| format!("{:.0} %", 100.0 * part);
    let of = |[used, whole]: [f32; 2]| format!("{used:.1} of {whole:.0} GB");
    let card = live.card.clone().unwrap_or_default();
    let dials: [(&str, String, String, fn(&Point) -> f32); 4] = [
        ("Processor", percent(last.processor), live.heat.map(warm).unwrap_or_default(), |p| p.processor),
        ("Memory", percent(last.memory), of(live.memory), |p| p.memory),
        ("Graphics card", percent(last.card), format!("{} °C, {} W", card.heat, card.watts), |p| p.card),
        ("Its memory", percent(last.card_memory), of(card.memory), |p| p.card_memory),
    ];
    let shown = if live.card.is_some() || live.points.is_empty() { 4 } else { 2 };
    for (k, d) in dials.iter().enumerate().take(shown) {
        let half = columns(lower(place, (k / 2) as f32 * (HIGH + 0.9)), [1.0; 2], 1.0)[k % 2];
        let half = under(half, HIGH).0;
        let switched = k == 0 && !last.threads.is_empty();
        let named = if switched && *each {
            threads(ui, half, &d.1, &live.points)
        } else {
            dial(ui.painter(), half, d, &live.points);
            half.left()
        };
        let mut corner = inside(half);
        if switched {
            ways(ui, corner, each);
            corner.max.x -= WAYS;
        }
        // (Beside the figure of all the threads there may be no room for the watts: under the mouse then.)
        let whole = laid(ui.painter(), &d.2, look::read(0.95), look::TEXT, f32::INFINITY, 1);
        let told = if corner.right() - whole.size().x < named + 0.8 * UNIT { d.2.split(',').next().unwrap_or_default() } else { d.2.as_str() };
        let more = ui.painter().text(corner.right_top(), Align2::RIGHT_TOP, told, look::read(0.95), look::TEXT);
        if k == 0 && live.heat.is_some() {
            ui.interact(more, Id::unique("the processor's heat"), Sense::hover()).on_hover_ui(|ui| tip(ui, &format!("{}: its hottest core and its watts, by Core Temp", d.2)));
        }
    }
    let place = lower(heading(ui, lower(place, (shown / 2) as f32 * (HIGH + 0.9) + 0.6), "What takes the most"), 0.3);
    if live.takers.is_empty() {
        column(ui, place, |ui| none(ui, "Looking."));
    }
    column(ui, place, |ui| live.takers.iter().take(TAKERS).for_each(|t| taker(ui, t)));
    if v.small {
        return disks(ui, lower(place, TAKERS as f32 * TAKER + 1.2), v, live);
    }
    // (Their room whatever they are, or what is under them would move.)
    let [open, holds] = columns(lower(place, TAKERS as f32 * TAKER + 1.2), [19.0, 15.0], 2.4);
    let place = lower(heading(ui, open, "Games and tools open"), 0.2);
    let ((), end) = column(ui, place, |ui| {
        if v.open.is_empty() {
            none(ui, "None.");
        }
        for o in &v.open {
            row(ui, o, Shape { when: 0.0, end: 0.0, rows: 1, pad: 0.0 }, false);
        }
    });
    end.max(disks(ui, holds, v, live))
}

/// The room in one of the four's frame.
fn inside(r: Rect) -> Rect {
    r.shrink2(vec2(0.9, 0.55) * UNIT)
}
fn framed(p: &Painter, r: Rect) -> Rect {
    p.rect_filled(r, 0.0, look::faded(look::DEEP, 0.4));
    p.rect_stroke(r, 0.0, Stroke::new(1.0, look::faded(look::LINE, 0.45)), StrokeKind::Inside);
    inside(r)
}
fn toned(part: f32) -> Color32 {
    if part > 0.9 { look::AMBER } else { look::WHITE }
}

/// The processor's heat and watts in words.
fn warm(h: Heat) -> String {
    h.watts.map_or_else(|| format!("{:.0} °C", h.heat), |w| format!("{:.0} °C, {w:.0} W", h.heat))
}

/// How much of the corner they take.
const WAYS: f32 = 3.3 * UNIT;
/// The two ways to see the processor, in its frame's corner: whole, or each thread; the one shown lit.
fn ways(ui: &mut Ui, r: Rect, each: &mut bool) {
    for (k, name) in ["All threads together", "Each thread"].into_iter().enumerate() {
        let one = Rect::from_center_size(pos2(r.right() - (2.05 - 1.6 * k as f32) * UNIT, r.top() + 0.6 * UNIT), vec2(1.6, 1.6) * UNIT);
        let seen = ui.interact(one, Id::unique(("the processor's ways", k)), Sense::click());
        seen.widget_info(|| egui::WidgetInfo::labeled(egui::Role::Button, true, name));
        let on = *each == (k == 1);
        let colour = if seen.hovered() { look::WHITE } else if on { look::CYAN } else { dimmed(look::SECOND, 0.6) };
        if k == 0 {
            ui.painter().rect_filled(Rect::from_center_size(one.center(), vec2(1.0, 0.86) * UNIT), 0.0, colour);
        } else {
            for (x, y) in [(-0.29, -0.255), (0.29, -0.255), (-0.29, 0.255), (0.29, 0.255)] {
                ui.painter().rect_filled(Rect::from_center_size(one.center() + vec2(x, y) * UNIT, vec2(0.42, 0.35) * UNIT), 0.0, colour);
            }
        }
        if seen.on_hover_cursor(CursorIcon::PointingHand).on_hover_ui(|ui| tip(ui, name)).clicked() {
            *each = k == 1;
        }
    }
}

/// The processor's threads in the frame of one of the four, no larger: two rows of curves, each over the same two minutes; pointed at, one says its figure. Where
/// the words over them end.
fn threads(ui: &mut Ui, r: Rect, figure: &str, points: &[Point]) -> f32 {
    let Some(last) = points.last() else { return r.left() };
    let r = framed(ui.painter(), r);
    let name = ui.painter().text(r.min, Align2::LEFT_TOP, "Processor", look::read(1.0), look::SECOND);
    let figure = ui.painter().text(name.right_center() + vec2(0.8 * UNIT, 0.0), Align2::LEFT_CENTER, figure, look::strong(1.2), toned(last.processor));
    let many = last.threads.len();
    let rows = if many > 4 { 2 } else { 1 };
    let place = Rect::from_min_max(r.min + vec2(0.0, 1.65 * UNIT), r.max + vec2(0.0, 0.1 * UNIT));
    let gap = 0.28 * UNIT;
    let across = many.div_ceil(rows);
    let size = vec2((place.width() + gap) / across as f32, (place.height() + gap) / rows as f32);
    for (k, now) in last.threads.iter().enumerate() {
        let one = Rect::from_min_size(place.min + size * vec2((k % across) as f32, (k / across) as f32), size - vec2(gap, gap));
        let seen = ui.interact(one, Id::unique(("a thread", k)), Sense::hover());
        ui.painter().rect_filled(one, 0.0, look::faded(look::LINE, if seen.hovered() { 0.3 } else { 0.13 }));
        curve(ui.painter(), one, &by_steps(points, k), STEP + 3500);
        seen.on_hover_ui(|ui| tip(ui, &format!("Thread {} of {many}: {:.0} %", k + 1, 100.0 * now)));
    }
    ui.interact(figure, Id::unique("the processor's figure"), Sense::hover());
    figure.right()
}
/// A thread's mean over each step of the clock.
pub fn by_steps(points: &[Point], thread: usize) -> Vec<(i64, f32)> {
    let mut out: Vec<(i64, f32)> = Vec::new();
    for step in points.chunk_by(|a, b| a.at / STEP == b.at / STEP) {
        let parts: Vec<f32> = step.iter().filter_map(|p| p.threads.get(thread).copied()).collect();
        if !parts.is_empty() {
            out.push((step[0].at / STEP * STEP, parts.iter().sum::<f32>() / parts.len() as f32));
        }
    }
    out
}

/// One of the four: its name, its figure, and beside them its last two minutes.
fn dial(p: &Painter, r: Rect, (name, figure, _, of): &(&str, String, String, fn(&Point) -> f32), points: &[Point]) {
    let inside = framed(p, r);
    p.text(inside.min, Align2::LEFT_TOP, *name, look::read(1.0), look::SECOND);
    let last = points.last().map_or(0.0, *of);
    p.text(inside.left_bottom() + vec2(0.0, 0.2 * UNIT), Align2::LEFT_BOTTOM, figure, look::strong(1.6), toned(last));
    trace(p, Rect::from_min_max(inside.min + vec2(5.2, 1.7) * UNIT, inside.max), points, *of);
}
/// Its last two minutes.
pub(super) fn trace(p: &Painter, g: Rect, points: &[Point], of: fn(&Point) -> f32) {
    for k in 0..=2 {
        p.hline(g.x_range(), g.top() + g.height() * k as f32 / 2.0, Stroke::new(1.0, look::faded(look::LINE, 0.18)));
    }
    curve(p, g, &points.iter().map(|p| (p.at, of(p))).collect::<Vec<_>>(), 3500);
}
/// What each moment was, up to the last one at the right; a gap is left where two are further apart than `apart`, ms.
fn curve(p: &Painter, g: Rect, points: &[(i64, f32)], apart: i64) {
    let Some(now) = points.last().map(|p| p.0) else { return };
    // (On whole pixels: two steps that share a part of one are seen through each other there, a stripe.)
    let ppp = p.ctx().pixels_per_point();
    let x = |at: i64| ((g.right() - (now - at) as f32 / SHOWN as f32 * g.width()) * ppp).round() / ppp;
    for two in points.windows(2) {
        let (from, to, part) = (x(two[0].0).max(g.left()), x(two[1].0), two[1].1.clamp(0.0, 1.0));
        if to <= from || two[1].0 - two[0].0 > apart {
            continue;
        }
        let colour = if part > 0.9 { look::AMBER } else { look::CYAN };
        let top = g.bottom() - part * g.height();
        p.rect_filled(Rect::from_min_max(pos2(from, top), pos2(to, g.bottom())), 0.0, look::faded(colour, 0.22));
        p.rect_filled(Rect::from_min_max(pos2(from, top - 1.0), pos2(to, top + 1.0)), 0.0, colour);
    }
}

/// How high its line is, units.
const TAKER: f32 = 1.95;
fn taker(ui: &mut Ui, t: &Taker) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width(), TAKER * UNIT), Sense::hover());
    let (p, y) = (ui.painter(), r.center().y);
    let name = if t.many > 1 { format!("{} ({})", t.name, t.many) } else { t.name.clone() };
    let words = laid(p, &name, look::read(1.02), look::TEXT, 13.6 * UNIT, 1);
    say(p, pos2(r.left(), y - words.size().y / 2.0), words);
    p.text(pos2(r.right(), y), Align2::RIGHT_CENTER, format!("{:.1} GB", t.memory), look::read(1.0), look::SECOND);
    p.text(pos2(r.right() - 5.2 * UNIT, y), Align2::RIGHT_CENTER, format!("{:.0} %", 100.0 * t.processor), look::strong(1.02), look::WHITE);
    bar(p, Rect::from_min_max(pos2(r.left() + 14.4 * UNIT, y - 0.2 * UNIT), pos2(r.right() - 9.0 * UNIT, y + 0.2 * UNIT)), lit(t.processor), look::CYAN);
    p.hline(r.x_range(), r.bottom(), Stroke::new(1.0, look::faded(look::LINE, 0.2)));
}

/// What is free of each disk, and what they do now; gives where it ends.
fn disks(ui: &mut Ui, r: Rect, v: &View, live: &Live) -> f32 {
    let place = lower(heading(ui, r, "Disks"), 0.3);
    let p = ui.painter();
    let mut y = place.top();
    for d in &v.machine.disks {
        p.text(pos2(place.left(), y), Align2::LEFT_TOP, format!("{}:", d.name), look::read(1.0), look::TEXT);
        let few = d.few();
        p.text(pos2(place.right(), y), Align2::RIGHT_TOP, format!("{} GB free", d.free), look::read(1.0), if few { look::AMBER } else { look::WHITE });
        let full = 1.0 - d.free as f32 / d.whole.max(1) as f32;
        bar(p, Rect::from_min_size(pos2(place.left(), y + 1.5 * UNIT), vec2(place.width(), 0.4 * UNIT)), lit(full), if few { look::AMBER } else { look::CYAN });
        y += 2.6 * UNIT;
    }
    for (word, mb) in [("Read", live.disks[0]), ("Written", live.disks[1])] {
        p.text(pos2(place.left(), y), Align2::LEFT_TOP, word, look::read(0.95), look::SECOND);
        p.text(pos2(place.right(), y), Align2::RIGHT_TOP, format!("{mb:.0} MB a second"), look::read(0.95), look::SECOND);
        y += 1.4 * UNIT;
    }
    if v.small {
        return y;
    }
    // (Its room is there with nothing cleared yet, or what is under it would move.)
    if let Some(words) = swept::told(v.machine.cleared) {
        say(p, pos2(place.left(), y), laid(p, &words, look::read(0.95), look::SECOND, place.width(), 1));
    }
    y + 1.4 * UNIT
}
