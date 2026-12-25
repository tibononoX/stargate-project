//! The computer as it runs, beside the turns: how busy it is over its last two minutes, what takes the most, its disks, the games and tools open.
use egui::{Align2, Painter, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::turns::{column, lower};
use crate::live::{Live, Point, SHOWN, Taker};
use crate::parts::{Shape, bar, columns, heading, laid, lit, none, row, say, under};
use crate::view::View;

/// How many of those that take the most stand here; how high one of the four figures is, units.
const TAKERS: usize = 6;
const HIGH: f32 = 5.6;

/// Draws it from the top of `r`, as far down as it needs; gives where it ends.
pub(super) fn draw(ui: &mut Ui, r: Rect, v: &View, live: &Live) -> f32 {
    let place = lower(heading(ui, r, "The computer, live"), 0.4);
    let last = live.points.last().copied().unwrap_or_default();
    let percent = |part: f32| format!("{:.0} %", 100.0 * part);
    let of = |[used, whole]: [f32; 2]| format!("{used:.1} of {whole:.0} GB");
    let card = live.card.clone().unwrap_or_default();
    let dials: [(&str, String, String, fn(&Point) -> f32); 4] = [
        ("Processor", percent(last.processor), String::new(), |p| p.processor),
        ("Memory", percent(last.memory), of(live.memory), |p| p.memory),
        ("Graphics card", percent(last.card), format!("{} °C, {} W", card.heat, card.watts), |p| p.card),
        ("Its memory", percent(last.card_memory), of(card.memory), |p| p.card_memory),
    ];
    let shown = if live.card.is_some() || live.points.is_empty() { 4 } else { 2 };
    for (k, d) in dials.iter().enumerate().take(shown) {
        let half = columns(lower(place, (k / 2) as f32 * (HIGH + 0.9)), [1.0; 2], 1.0)[k % 2];
        dial(ui.painter(), under(half, HIGH).0, d, &live.points);
    }
    let place = lower(heading(ui, lower(place, (shown / 2) as f32 * (HIGH + 0.9) + 0.6), "What takes the most"), 0.3);
    if live.takers.is_empty() {
        column(ui, place, |ui| none(ui, "Looking."));
    }
    column(ui, place, |ui| live.takers.iter().take(TAKERS).for_each(|t| taker(ui, t)));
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

/// One of the four: its name, its figure, a word more, and beside them its last two minutes.
fn dial(p: &Painter, r: Rect, (name, figure, more, of): &(&str, String, String, fn(&Point) -> f32), points: &[Point]) {
    p.rect_filled(r, 0.0, look::faded(look::DEEP, 0.4));
    p.rect_stroke(r, 0.0, Stroke::new(1.0, look::faded(look::LINE, 0.45)), StrokeKind::Inside);
    let inside = r.shrink2(vec2(0.9, 0.55) * UNIT);
    p.text(inside.min, Align2::LEFT_TOP, *name, look::read(1.0), look::SECOND);
    p.text(inside.right_top(), Align2::RIGHT_TOP, more, look::read(0.95), look::TEXT);
    let last = points.last().map_or(0.0, *of);
    p.text(inside.left_bottom() + vec2(0.0, 0.2 * UNIT), Align2::LEFT_BOTTOM, figure, look::strong(1.6), if last > 0.9 { look::AMBER } else { look::WHITE });
    trace(p, Rect::from_min_max(inside.min + vec2(5.2, 1.7) * UNIT, inside.max), points, *of);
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
        let few = d.free < 30;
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
    y
}
