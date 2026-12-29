//! The laptop's place (the owner, 2026-12-29): on the pages of the turns, a band apart from the others, over the network, with how it is; and the page of its own
//! small overview, opened there: the job it has, those it did, how busy it is.
use egui::epaint::PathShape;
use egui::{Color32, Painter, Pos2, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::switches::{Switch, switch};
use super::turns::{CARD, column, lower};
use super::{Asked, Shown, computer, jobs, line, turns};
use crate::clock::now;
use crate::parts::{columns, heading, laid, none, say, tip, under};
use crate::read::laptop::Link;
use crate::view::View;
use crate::view::laptop::{Far, Stands};

/// How high the band is, whether it has a job or not: nothing under it moves; the part of it that says how the laptop is, units.
pub(super) const BAND: f32 = 5.2;
const NAME: f32 = 20.0;
/// What it is, under the mouse.
const ABOUT: &str = "A turn of its own on your laptop, beside those of this computer: it takes the jobs that only run tests, where nothing of them needs this computer. If it goes away in the middle of one, that job goes back in line here, at the place it had.";
const SWITCH: &str = "Off, it is given nothing more; the job it has goes on to its end.";

fn tone(f: &Far) -> Color32 {
    match f.stands() {
        Stands::Ready if f.link == Link::Asked => look::SECOND,
        Stands::Ready => look::GREEN,
        Stands::Off => look::SECOND,
        Stands::Gone => look::AMBER,
    }
}
/// A laptop open, seen from the front, `size` from its middle to its edge.
pub(super) fn icon(p: &Painter, c: Pos2, size: f32, colour: Color32) {
    let at = |x: f32, y: f32| c + size * vec2(x, y);
    p.rect_stroke(Rect::from_min_max(at(-0.72, -0.72), at(0.72, 0.3)), 0.0, Stroke::new(1.5, colour), StrokeKind::Middle);
    p.add(PathShape::convex_polygon(vec![at(-0.78, 0.46), at(0.78, 0.46), at(1.05, 0.78), at(-1.05, 0.78)], colour, Stroke::NONE));
}

/// The band on the page of the turns.
pub(super) fn band(ui: &mut Ui, r: Rect, f: &Far, v: &View, shown: &mut Shown) {
    let [name, rest] = [r.with_max_x(r.left() + NAME * UNIT), r.with_min_x(r.left() + (NAME + 1.2) * UNIT)];
    let p = ui.painter();
    let tone = tone(f);
    p.rect_stroke(name, 0.0, Stroke::new(1.0, look::faded(look::LINE, 0.4)), StrokeKind::Inside);
    p.rect_filled(name.with_max_x(name.left() + 0.25 * UNIT), 0.0, tone);
    ui.interact(name, ui.scope_id().with("laptop"), Sense::hover()).on_hover_ui(|ui| tip(ui, ABOUT));
    let left = name.left() + 1.1 * UNIT;
    let title = laid(ui.painter(), "Laptop, over the network", look::strong(1.05), look::TEXT, name.width() - 4.4 * UNIT, 1);
    let state = laid(ui.painter(), f.name(), look::read(1.0), tone, name.width() - 4.4 * UNIT, 1);
    let high = title.size().y + state.size().y + 0.15 * UNIT;
    let y = name.center().y - high / 2.0;
    let y = y + say(ui.painter(), pos2(left, y), title) + 0.15 * UNIT;
    say(ui.painter(), pos2(left, y), state);
    let place = Rect::from_center_size(pos2(name.right() - 1.7 * UNIT, name.center().y), vec2(2.0, 1.8) * UNIT);
    ui.scope_builder(egui::UiBuilder::new().max_rect(place), |ui| {
        let on = f.link != Link::Off;
        if switch(ui, Switch::Laptop, on, if on { "Laptop: on" } else { "Laptop: off" }, SWITCH) {
            shown.asked.push(Asked::Laptop(!on));
        }
    });
    match &f.slot {
        Some(s) => turns::slot(ui, rest, 0, Some(s), v),
        None => empty(ui.painter(), rest, &f.words(now())),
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
    let tone = tone(f);
    p.rect_stroke(r, 0.0, Stroke::new(1.0, look::faded(if f.slot.is_some() { look::AMBER } else { look::LINE }, if f.slot.is_some() { 0.9 } else { 0.4 })), StrokeKind::Inside);
    icon(p, pos2(r.left() + (1.1 + jobs::SIZE) * UNIT, r.center().y), 0.7 * UNIT, tone);
    let left = r.left() + (1.1 + jobs::ROOM) * UNIT;
    let words = f.words(now());
    let name = laid(p, &format!("Laptop {}{}", f.name().to_lowercase(), if words.is_empty() { "" } else { ":" }), look::strong(1.0), tone, r.width(), 1);
    let (wide, high) = (name.size().x, name.size().y);
    say(p, pos2(left, r.center().y - high / 2.0), name);
    let more = laid(p, &words, look::read(1.0), if f.slot.is_some() { look::WHITE } else { look::SECOND }, r.right() - left - wide - 1.6 * UNIT, 1);
    say(p, pos2(left + wide + 0.5 * UNIT, r.center().y - more.size().y / 2.0), more);
}

const PAUSES: &str = "The laptop takes no more jobs; the one it has goes on to its end. The desktop does them instead.";
const STARTS: &str = "The laptop takes jobs again.";

/// What the "?" says of the laptop's own overview.
pub(super) const HELP: &str = "What this laptop does for the sessions: a job at a time, sent by the desktop over your network, under what you do here yourself.\n\n\
Pause: it takes no more, the one it has goes on to its end, and the desktop does the others itself.\n\n\
Its bar goes by its steps and its time. A weight would mark a build alone: the jobs that come here are tests, which build what they need first.\n\n\
Ready: Windows lets the desktop in. Closed: its SSH service is stopped.";

/// The page of the laptop's own overview: all there is of it.
pub(super) fn page(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    if !v.slots.is_empty() || !v.done.is_empty() {
        ui.request_repaint_after(std::time::Duration::from_millis(1010 - now().rem_euclid(1000) as u64));
    }
    let (top, rest) = under(lower(heading(ui, r, "At work here"), 0.7), CARD);
    let takes = v.far.as_ref().is_none_or(|f| f.link != Link::Off);
    let place = Rect::from_min_size(pos2(r.right() - 2.4 * UNIT, r.top() - 0.3 * UNIT), vec2(2.0, 1.8) * UNIT);
    ui.scope_builder(egui::UiBuilder::new().max_rect(place), |ui| {
        if switch(ui, Switch::Runs, takes, if takes { "Pause" } else { "Start" }, if takes { PAUSES } else { STARTS }) {
            shown.asked.push(Asked::Laptop(!takes));
        }
    });
    match v.slots.first() {
        Some(s) => turns::slot(ui, top, 0, Some(s), v),
        None => idle(ui.painter(), top, v),
    }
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
fn idle(p: &Painter, r: Rect, v: &View) {
    let (name, why, tone) = match v.far.as_ref().map(|f| f.link) {
        Some(Link::Off) => ("Paused:", "it takes no job until you start it again", look::AMBER),
        Some(Link::Away(_)) => ("Closed:", "Windows' SSH service does not answer, so the desktop can send nothing here", look::AMBER),
        Some(Link::Here) => ("Ready:", "the desktop can send it a job", look::GREEN),
        _ => ("Free:", "no job for now", look::SECOND),
    };
    p.rect_stroke(r, 0.0, Stroke::new(1.0, look::faded(tone, 0.6)), StrokeKind::Inside);
    icon(p, pos2(r.left() + 2.8 * UNIT, r.center().y), 1.3 * UNIT, tone);
    let left = r.left() + 5.4 * UNIT;
    let wide = r.right() - left - 1.1 * UNIT;
    let name = laid(p, name, look::strong(1.12), tone, wide, 1);
    let more = laid(p, why, look::read(1.0), look::TEXT, wide, 2);
    let y = r.center().y - (name.size().y + more.size().y) / 2.0;
    let y = y + say(p, pos2(left, y), name);
    say(p, pos2(left, y), more);
}
