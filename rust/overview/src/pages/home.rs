//! The overview itself, calm: what waits for the owner, a line a session at work, the plan as the gate, and four large tiles that open their pages.
//! All that is known of each is on its own page.
use egui::{Align2, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::issues::Picked;
use super::{Asked, Page, Shown};
use crate::gate;
use crate::parts::{bar, columns, heading, laid, lit, none, say, scrolled, tip, under};
use crate::read::record::At;
use crate::view::{Card, Doing, Kind, Tile, View, Wait};

/// How many that wait stand here, and how high a line is, units.
const WAITS: usize = 3;
const WAIT: f32 = 4.7;
const LINE: f32 = 4.4;

pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    if shown.all {
        return waiting(ui, r, v, shown);
    }
    let (body, foot) = under(r, r.height() / UNIT - 7.0);
    tiles(ui, foot, v, shown);
    let body = Rect::from_min_max(body.min, body.max - vec2(0.0, 1.8 * UNIT));
    let [left, right] = columns(body, [64.0, 41.0], 5.0);
    let high = if v.waits.is_empty() { 0.0 } else { 2.6 + (WAIT + 0.6) * v.waits.len().min(WAITS) as f32 + 1.2 };
    let (first, rest) = under(left, high);
    if !v.waits.is_empty() {
        waiting(ui, first, v, shown);
    }
    working(ui, rest, v, shown);
    plan(ui, right, v, shown);
}

/// A heading, larger than on the pages that hold more; what is under it.
fn titled(ui: &mut Ui, r: Rect, text: &str) -> Rect {
    let rest = heading(ui, r, text);
    Rect::from_min_max(rest.min + vec2(0.0, 0.7 * UNIT), rest.max)
}
/// A word at a heading's right that does something.
fn aside(ui: &mut Ui, r: Rect, words: &str) -> bool {
    let at = Rect::from_min_size(pos2(r.right() - 16.0 * UNIT, r.top() - 0.25 * UNIT), vec2(16.0, 1.8) * UNIT);
    ui.scope_builder(egui::UiBuilder::new().max_rect(at).layout(egui::Layout::right_to_left(egui::Align::Min)), |ui| look::button(ui, words, true, false).clicked()).inner
}

fn waiting(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let place = titled(ui, r, &format!("Waits for you: {}", v.waits.len()));
    if (shown.all || v.waits.len() > WAITS) && aside(ui, r, if shown.all { "Back to the overview" } else { "Show all" }) {
        shown.all = !shown.all;
    }
    let all = shown.all;
    let one = |ui: &mut Ui, shown: &mut Shown, w: &Wait| {
        let wide = ui.available_width() - if all { 0.8 * UNIT } else { 0.0 };
        let (r, _) = ui.allocate_exact_size(vec2(wide, WAIT * UNIT), Sense::hover());
        wait(ui, r, w, shown);
        ui.add_space(0.6 * UNIT);
    };
    scrolled(ui, place, "waits", |ui| {
        for w in v.waits.iter().take(if all { usize::MAX } else { WAITS }) {
            one(ui, shown, w);
        }
    });
}

fn wait(ui: &mut Ui, r: Rect, w: &Wait, shown: &mut Shown) {
    let id = ui.scope_id().with(&w.id);
    let seen = ui.interact(r, id, Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let (colour, tag) = match w.kind {
        Kind::Blocked => (look::AMBER, "A question, its work stops for it"),
        Kind::Question => (look::AMBER, "A question"),
        Kind::Review => (look::CYAN, "To review"),
        Kind::Try => (look::CYAN, "To try"),
        Kind::Stopped => (look::SECOND, "Not at work"),
    };
    let p = ui.painter();
    p.rect_filled(r, 0.0, look::faded(look::DEEP, if seen.hovered() { 1.0 } else { 0.55 }));
    p.rect_filled(Rect::from_min_size(r.min, vec2(0.3 * UNIT, r.height())), 0.0, colour);
    let cross = Rect::from_center_size(pos2(r.right() - 1.5 * UNIT, r.center().y), vec2(2.0, 2.0) * UNIT);
    let (left, top) = (r.left() + 1.5 * UNIT, r.top() + 0.75 * UNIT);
    let tagged = p.text(pos2(left, top), Align2::LEFT_TOP, tag, look::strong(0.95), colour);
    p.text(pos2(cross.left() - 0.6 * UNIT, top), Align2::RIGHT_TOP, &w.since, look::read(0.95), look::SECOND);
    let who = laid(p, &w.who, look::read(0.95), look::TEXT, cross.left() - tagged.right() - 9.0 * UNIT, 1);
    say(p, pos2(tagged.right() + 1.2 * UNIT, top), who);
    let words = laid(p, &w.text, look::strong(1.3), look::WHITE, cross.left() - left - UNIT, 1);
    say(p, pos2(left, top + 1.55 * UNIT), words);
    let shut = ui.interact(cross, id.with("shut"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let pen = Stroke::new(1.4, if shut.hovered() { look::CYAN } else { look::SECOND });
    let x = Rect::from_center_size(cross.center(), vec2(0.6, 0.6) * UNIT);
    ui.painter().line_segment([x.left_top(), x.right_bottom()], pen);
    ui.painter().line_segment([x.right_top(), x.left_bottom()], pen);
    if shut.clicked() {
        shown.asked.push(Asked::Settle(w.id.clone()));
    } else if seen.clicked() {
        match w.ticket {
            Some(n) => {
                (shown.page, shown.which, shown.draft) = (Page::Issues, 1, None);
                super::issues::pick(shown, Some(Picked::Ticket(n)));
            }
            None => shown.asked.push(Asked::Claude),
        }
    }
    if shut.hovered() {
        shut.on_hover_text("Take it away from here");
    } else {
        let mut words = w.text.clone();
        for more in [w.answers.join("  /  "), w.more.clone()] {
            if !more.is_empty() {
                words.push_str("\n\n");
                words.push_str(&more);
            }
        }
        seen.on_hover_ui(|ui| tip(ui, &words));
    }
}

fn working(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let place = titled(ui, r, "At work");
    let (busy, still): (Vec<&Card>, Vec<&Card>) = v.cards.iter().partition(|c| c.doing != Doing::Quiet);
    if aside(ui, r, "Every session") {
        shown.page = Page::Sessions;
    }
    scrolled(ui, place, "working", |ui| {
        if busy.is_empty() {
            none(ui, "No session at work.");
        }
        for c in &busy {
            if line(ui, c).clicked() {
                shown.page = Page::Sessions;
            }
        }
        if !still.is_empty() {
            ui.add_space(0.9 * UNIT);
            none(ui, &format!("{} stopped with steps left.", still.len()));
        }
    });
}
/// A session in one line: its name over the step in hand, how far along at the right.
fn line(ui: &mut Ui, c: &Card) -> Response {
    let wide = ui.available_width() - 0.4 * UNIT;
    let (r, seen) = ui.allocate_exact_size(vec2(wide, LINE * UNIT), Sense::click());
    let seen = seen.on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    if seen.hovered() {
        p.rect_filled(r, 0.0, look::faded(look::LINE, 0.08));
    }
    let far = 17.0 * UNIT;
    let room = r.width() - far - 2.0 * UNIT;
    let title = laid(p, &c.title, look::strong(1.2), look::WHITE, room, 1);
    say(p, r.min + vec2(0.0, 0.7 * UNIT), title);
    // (Its list all done and a turn still running: what that does.)
    let step = c.now.first().or(c.ahead.first()).map_or(c.turn.as_str(), String::as_str);
    let words = laid(p, step, look::read(1.08), look::SECOND, room, 1);
    say(p, r.min + vec2(0.0, 2.25 * UNIT), words);
    let (x, colour) = (r.right() - far, if c.doing == Doing::Work { look::CYAN } else { look::AMBER });
    p.text(pos2(x, r.top() + 0.75 * UNIT), Align2::LEFT_TOP, &c.tag, look::read(1.0), colour);
    if c.of > 0 {
        p.text(pos2(r.right(), r.top() + 0.75 * UNIT), Align2::RIGHT_TOP, format!("{} of {}", c.done, c.of), look::strong(1.0), look::WHITE);
        let far = Rect::from_min_max(pos2(x, r.top() + 2.6 * UNIT), pos2(r.right(), r.top() + 3.1 * UNIT));
        bar(p, far, lit(c.done as f32 / c.of as f32), look::GREEN);
    }
    p.hline(r.x_range(), r.bottom(), Stroke::new(1.0, look::faded(look::LINE, 0.22)));
    seen
}

fn plan(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let Some(d) = v.told.plans.first() else { return };
    let hand: Vec<_> = d.phases.iter().filter(|p| p.at() == At::Now).collect();
    let foot = 2.3 * hand.len().min(4) as f32 + 2.0;
    let side = r.width().min(r.height() - foot * UNIT);
    let round = Rect::from_center_size(pos2(r.center().x, r.top() + side / 2.0), vec2(side, side));
    let seen = ui.interact(r, ui.scope_id().with("dial"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    if seen.clicked() {
        (shown.page, shown.plan, shown.phase) = (Page::Plans, None, None);
    }
    let phases: Vec<At> = d.phases.iter().map(|p| p.at()).collect();
    gate::draw(ui.painter(), round.center(), side / 2.0, &phases, None);
    let (p, c, deep) = (ui.painter(), round.center(), side / UNIT / 34.0);
    let (steps, done) = d.phases.iter().flat_map(|p| &p.steps).fold((0, 0), |(a, b), s| (a + 1, b + usize::from(s.at == At::Done)));
    p.text(c - vec2(0.0, 3.4 * deep * UNIT), Align2::CENTER_CENTER, "THE PLAN", look::titled(0.95 * deep), look::HEADING);
    p.text(c, Align2::CENTER_CENTER, format!("{:.0}%", 100.0 * d.part()), look::titled(3.6 * deep), look::WHITE);
    p.text(c + vec2(0.0, 3.6 * deep * UNIT), Align2::CENTER_CENTER, format!("{done} of {steps} steps done"), look::read(1.2 * deep), look::TEXT);
    let mut y = round.bottom() + 1.4 * UNIT;
    for h in hand.iter().take(4) {
        let of =
            p.text(pos2(r.right(), y), Align2::RIGHT_TOP, format!("{} of {}", h.steps.iter().filter(|s| s.at == At::Done).count(), h.steps.len()), look::strong(1.05), look::AMBER);
        let words = laid(p, &format!("{}. {}", h.n, h.name), look::strong(1.15), look::WHITE, of.left() - r.left() - UNIT, 1);
        say(p, pos2(r.left(), y), words);
        y += 2.3 * UNIT;
    }
}

fn tiles(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let places = columns(r, [1.0; 4], 1.6);
    for (t, (r, page)) in v.tiles.iter().zip(places.into_iter().zip([Page::Turns, Page::Issues, Page::Branches, Page::Turns])) {
        if tile(ui, r, t).clicked() {
            shown.page = page;
        }
    }
}
fn tile(ui: &mut Ui, r: Rect, t: &Tile) -> Response {
    let seen = ui.interact(r, ui.scope_id().with(t.name), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    p.rect_filled(r, 0.0, look::faded(look::DEEP, if seen.hovered() { 1.0 } else { 0.6 }));
    let edge = if t.marked { look::AMBER } else { look::faded(look::LINE, if seen.hovered() { 1.0 } else { 0.5 }) };
    p.rect_stroke(r, 0.0, Stroke::new(1.0, edge), StrokeKind::Inside);
    let inside = r.shrink2(vec2(1.4, 0.95) * UNIT);
    p.text(inside.min, Align2::LEFT_TOP, t.name, look::read(1.0), look::SECOND);
    p.text(pos2(inside.left(), inside.top() + 1.35 * UNIT), Align2::LEFT_TOP, &t.figure, look::strong(1.75), look::WHITE);
    let words = laid(p, &t.under, look::read(1.0), if t.marked { look::AMBER } else { look::TEXT }, inside.width(), 1);
    say(p, pos2(inside.left(), inside.bottom() - words.size().y), words);
    seen
}
