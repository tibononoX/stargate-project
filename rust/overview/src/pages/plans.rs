//! The plans: "Finishing the game", the sum of all those left, then each category's own in a list, each with a bar of its phases; the one opened with
//! its phases, or its nine categories; the phase opened with what it brings, its steps, what came of it, what is left; the category, with its plans.
use egui::{Align2, Color32, Painter, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::openers::{self, SIDE, pin};
use super::{Asked, Page, Shown, issues};
use crate::clock::Clock;
use crate::gate;
use crate::parts::{Shape, bar, clicked, columns, heading, laid, lit, none, row, say, scrolled, square, step, tone};
use crate::read::record::At;
use crate::read::told::{Gone, Phase, Plan, Under};
use crate::view::View;
use crate::view::plans::{Hand, Planned, guessed, standing};

/// What stands among the plans by this name: what they brought a player.
const NEWS: &str = "New for a player";

pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let [left, middle, right] = columns(r, [50.0, 46.0, 50.0], 3.2);
    for x in [middle.left(), right.left()] {
        ui.painter().vline(x - 1.6 * UNIT, r.y_range(), Stroke::new(1.0, look::faded(look::LINE, 0.4)));
    }
    let news = shown.plan.as_deref() == Some(NEWS);
    let opened = shown.plan.as_ref().and_then(|n| v.plans.iter().position(|p| p.plan.name == *n)).unwrap_or(0);
    scrolled(ui, left, "plans", |ui| {
        let mut part = None;
        for (k, p) in v.plans.iter().enumerate() {
            let under = under(p, &v.plans);
            if part.as_ref() != Some(&under) {
                ui.add_space(if part.is_none() { 0.0 } else { 1.0 * UNIT });
                look::heading(ui, &under);
                part = Some(under);
            }
            if listed(ui, p, !news && k == opened).clicked() {
                (shown.plan, shown.phase) = (Some(p.plan.name.clone()), None);
            }
        }
        if v.plans.is_empty() {
            none(ui, "None read yet.");
        }
        ui.add_space(1.0 * UNIT);
        look::heading(ui, "Beside them");
        if beside(ui, NEWS, v.news.len(), news).clicked() {
            (shown.plan, shown.phase) = (Some(NEWS.into()), None);
        }
        if beside(ui, "Put off, on the page Issues", v.later.len(), false).clicked() {
            (shown.page, shown.which) = (Page::Issues, 3);
            issues::pick(shown, None);
        }
    });
    if news {
        return told(ui, Rect::from_min_max(middle.min, right.max), v);
    }
    let Some(p) = v.plans.get(opened) else { return };
    let hand = p.plan.phases.iter().position(|p| p.at() == At::Now).or_else(|| p.plan.phases.iter().position(|p| p.at() == At::Ahead));
    let at = shown.phase.filter(|k| *k < p.plan.phases.len()).unwrap_or(hand.unwrap_or(0));
    let list = whole(ui, middle, p, shown);
    let pinned = Rect::from_min_size(pos2(middle.right() - (SIDE + 0.9) * UNIT, middle.top()), vec2(SIDE, SIDE) * UNIT);
    let name = if p.pinned { "Take it off the overview" } else { "Pin it to the overview" };
    if openers::clicked(ui, pinned, name, p.pinned, |g, pen| pin(g, pinned.center(), 0.38 * SIDE * UNIT, pen, p.pinned)) {
        shown.asked.push(Asked::Pin((!p.pinned).then(|| p.plan.name.clone())));
    }
    scrolled(ui, list, "phases", |ui| {
        for (k, one) in p.plan.phases.iter().enumerate() {
            if phase(ui, one, p, k == at).clicked() {
                shown.phase = Some(k);
            }
        }
        if p.plan.phases.is_empty() {
            none(ui, "Its page lists no phase.");
        }
        p.plan.gone.iter().for_each(|one| gone(ui, one));
    });
    let Some(one) = p.plan.phases.get(at) else { return };
    let rest = if p.told { dialled(ui, right, (one, at), &p.plan, v.clock) } else { right };
    if p.sums() {
        return held(ui, rest, one, v, shown);
    }
    came(ui, rest, one);
}
/// What a plan stands under in the list: its category; where there are none, how it stands.
fn under(p: &Planned, all: &[Planned]) -> String {
    let Some(sum) = all.iter().find(|p| p.sums()) else { return ["Finished", "In hand", "Ahead"][p.at as usize].into() };
    match p.plan.under {
        _ if p.sums() => "All of it".into(),
        Under::Category(n) => sum.plan.phases.iter().find(|c| c.n == n).map_or_else(|| format!("{n}"), |c| format!("{n}. {}", c.name)),
        Under::Nothing if !p.told => "In no category yet".into(),
        _ => "Finished before".into(),
    }
}

/// What is new for a player, in plain words, the newest first.
fn told(ui: &mut Ui, r: Rect, v: &View) {
    let list = heading(ui, r, NEWS);
    scrolled(ui, list, "news", |ui| {
        if v.news.is_empty() {
            none(ui, "Nothing was told yet.");
        }
        for n in &v.news {
            row(ui, n, Shape { when: 6.0, end: 0.0, rows: 4, pad: 0.0 }, false);
        }
    });
}

fn beside(ui: &mut Ui, name: &str, many: usize, on: bool) -> Response {
    let (r, seen) = clicked(ui, 2.3, on);
    ui.painter().text(r.min, Align2::LEFT_TOP, name, look::strong(1.0), look::TEXT);
    ui.painter().text(r.right_top(), Align2::RIGHT_TOP, many, look::strong(1.0), look::SECOND);
    seen
}

/// A session's mark: full while it is at work, a ring while it is not.
fn dot(p: &Painter, middle: egui::Pos2, at_work: bool) {
    if at_work {
        p.circle_filled(middle, 0.26 * UNIT, look::CYAN);
    } else {
        p.circle_stroke(middle, 0.22 * UNIT, Stroke::new(1.0, look::SECOND));
    }
}
fn lively(at_work: bool) -> Color32 {
    if at_work { look::CYAN } else { look::SECOND }
}

/// A plan in the list: its name, how many of its phases are done, what is in hand or next, its sessions, its bar.
fn listed(ui: &mut Ui, one: &Planned, on: bool) -> Response {
    let more = !one.next.is_empty();
    let high = if more { 4.5 } else { 3.1 } + if one.hands.is_empty() { 0.0 } else { 1.45 };
    let (r, seen) = clicked(ui, high, on);
    let p = ui.painter();
    let count = p.text(r.right_top(), Align2::RIGHT_TOP, &one.count, look::strong(0.95), tone(one.at));
    let name = laid(p, &one.plan.name, look::strong(1.15), look::WHITE, count.left() - r.left() - 2.6 * UNIT, 1);
    if one.pinned {
        pin(p, r.min + vec2(name.size().x + 1.1 * UNIT, 0.75 * UNIT), 0.6 * UNIT, Stroke::new(1.2, look::AMBER), true);
    }
    say(p, r.min, name);
    if more {
        let y = r.top() + 1.5 * UNIT;
        let left = p.text(pos2(r.right(), y), Align2::RIGHT_TOP, &one.left, look::read(0.9), look::SECOND);
        let end = if one.left.is_empty() { r.right() } else { left.left() - UNIT };
        say(p, pos2(r.left(), y), laid(p, &one.next, look::read(0.9), look::TEXT, end - r.left(), 1));
    }
    let (mut x, y) = (r.left(), r.top() + if more { 2.95 } else { 1.55 } * UNIT);
    for (k, h) in one.hands.iter().enumerate() {
        // (As many as there is room for, those at work the first; how many more.)
        if r.right() - x < 6.0 * UNIT {
            p.text(pos2(r.right(), y), Align2::RIGHT_TOP, format!("+{}", one.hands.len() - k), look::read(0.9), look::SECOND);
            break;
        }
        dot(p, pos2(x + 0.3 * UNIT, y + 0.62 * UNIT), h.at_work());
        let name = laid(p, &h.who, look::read(0.9), lively(h.at_work()), r.right() - x - 3.0 * UNIT, 1);
        let wide = name.size().x;
        say(p, pos2(x + 0.9 * UNIT, y), name);
        x += wide + 2.1 * UNIT;
    }
    pieces(p, Rect::from_min_max(pos2(r.left(), r.bottom() - 0.42 * UNIT), r.max), &one.plan);
    seen
}

/// A plan's bar, a piece a phase: full once done; in hand, lit by its steps done, or edged where it has none.
pub fn pieces(p: &Painter, r: Rect, plan: &Plan) {
    let n = plan.phases.len().max(1) as f32;
    let gap = (0.22 * UNIT).min(r.width() / n * 0.3);
    let wide = (r.width() - gap * (n - 1.0)) / n;
    for (k, one) in plan.phases.iter().enumerate() {
        let piece = Rect::from_min_size(pos2(r.left() + k as f32 * (wide + gap), r.top()), vec2(wide, r.height()));
        p.rect_filled(piece, 0.0, if one.at() == At::Done { look::GREEN } else { look::DEEP });
        // (A category begun, nothing of it in hand now.)
        if one.at() == At::Ahead {
            p.rect_filled(piece.with_max_x(piece.left() + wide * one.part()), 0.0, look::faded(look::GREEN, 0.6));
        }
        if one.at() == At::Now {
            p.rect_filled(piece, 0.0, look::faded(look::AMBER, 0.3));
            p.rect_filled(piece.with_max_x(piece.left() + wide * one.part()), 0.0, look::AMBER);
            p.rect_stroke(piece, 0.0, Stroke::new(1.0, look::AMBER), StrokeKind::Inside);
        }
    }
}

/// The head of the plan opened: what it is, how far along, the sessions it is given to; what is left under it.
fn whole(ui: &Ui, r: Rect, one: &Planned, shown: &mut Shown) -> Rect {
    // (As wide as the phases under it, which leave their bar's room.)
    let (p, r) = (ui.painter(), r.with_max_x(r.right() - 0.9 * UNIT));
    let mut y = r.top();
    // (Its pin's room left beside it.)
    let wide = r.width() - (SIDE + 1.0) * UNIT;
    let mut put = |text: &str, font, colour, rows, gap: f32| {
        if !text.is_empty() {
            y += say(p, pos2(r.left(), y), laid(p, text, font, colour, wide, rows)) + gap * UNIT;
        }
    };
    put(&one.plan.name, look::titled(1.35), look::WHITE, 2, 0.4);
    put(&one.plan.line, look::read(1.1), look::TEXT, 3, 0.5);
    put(&one.plan.said, look::read(0.95), look::SECOND, 3, 0.5);
    y += 0.4 * UNIT;
    let words = if one.told { format!("{:.0} %, {}", 100.0 * one.plan.part(), one.count) } else { one.count.clone() };
    p.text(pos2(r.left(), y), Align2::LEFT_TOP, words, look::strong(1.15), tone(one.at));
    let left = if one.left.is_empty() { String::new() } else { format!("Left: {}", one.left) };
    p.text(pos2(r.right(), y), Align2::RIGHT_TOP, left, look::read(1.0), look::SECOND);
    y += 1.9 * UNIT;
    pieces(p, Rect::from_min_size(pos2(r.left(), y), vec2(r.width(), 0.7 * UNIT)), &one.plan);
    y += 1.5 * UNIT;
    // (Nearly every session has a part in the sum: each category names its own.)
    let hands = if one.sums() { &[][..] } else { &one.hands };
    for h in hands {
        if hand(ui, Rect::from_min_size(pos2(r.left(), y), vec2(r.width(), HAND * UNIT)), h).clicked() {
            shown.page = Page::Sessions;
        }
        y += HAND * UNIT;
    }
    Rect::from_min_max(pos2(r.left(), y + if hands.is_empty() { 0.2 } else { 0.7 } * UNIT), r.max + vec2(0.9 * UNIT, 0.0))
}
/// A session the plan opened is given to, and what it does now; a click goes to the sessions.
const HAND: f32 = 1.75;
fn hand(ui: &Ui, r: Rect, h: &Hand) -> Response {
    let seen = ui.interact(r, ui.scope_id().with(("hand", &h.who)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    if seen.hovered() {
        p.rect_filled(r, 0.0, look::faded(look::LINE, 0.08));
    }
    let (y, colour) = (r.top() + 0.25 * UNIT, lively(h.at_work()));
    dot(p, pos2(r.left() + 0.3 * UNIT, r.top() + 0.93 * UNIT), h.at_work());
    let tag = p.text(pos2(r.right(), y), Align2::RIGHT_TOP, &h.tag, look::read(0.95), colour);
    let name = if h.at_work() { look::WHITE } else { look::TEXT };
    say(p, pos2(r.left() + 1.1 * UNIT, y), laid(p, &h.who, look::strong(1.0), name, tag.left() - r.left() - 2.1 * UNIT, 1));
    seen
}

fn number(p: &Phase) -> String {
    if p.label.is_empty() { p.n.to_string() } else { p.label.clone() }
}
fn hours(p: &Phase) -> String {
    let none = p.sum.map_or(0, |s| s.none);
    match (p.took, p.hours) {
        (Some(t), _) => format!("took {t} h"),
        (None, Some(h)) if none > 0 => format!("{}, {none} not guessed", guessed(h)),
        (None, None) if none > 0 => format!("{none} not guessed"),
        // (What was guessed of one done says nothing any more.)
        (None, Some(h)) if p.at() != At::Done => guessed(h),
        _ => String::new(),
    }
}
/// How many of its steps are done; what was not, in a phase closed, went on in the plan after it.
fn count(p: &Phase) -> String {
    let done = p.steps.iter().filter(|s| s.at == At::Done).count();
    match p.steps.len() {
        0 => String::new(),
        all if p.closed && done < all => format!("{done} of {all}, rest moved on"),
        all => format!("{done} of {all} steps"),
    }
}

/// A phase of the plan opened: its name, whose it is and its state; under them its steps and hours, where it has any.
fn phase(ui: &mut Ui, one: &Phase, of: &Planned, on: bool) -> Response {
    let (at, steps, hours) = (one.at(), count(one), hours(one));
    let more = !(steps.is_empty() && hours.is_empty());
    // (A category's bar has a line of its own: its hours, with the steps nobody guessed, leave it no room beside them.)
    let whole = one.sum.is_some();
    let (r, seen) = clicked(ui, if whole { 4.5 } else if more { 3.9 } else { 2.3 }, on);
    let p = ui.painter();
    square(p, pos2(r.left() + 0.3 * UNIT, r.top() + 0.65 * UNIT), at);
    p.text(pos2(r.left() + 1.1 * UNIT, r.top()), Align2::LEFT_TOP, number(one), look::strong(1.0), look::SECOND);
    // (Done on a session's branch, and not in the game yet: said, or the owner would look for it there.)
    let state = p.text(r.right_top(), Align2::RIGHT_TOP, if one.early && at == At::Done && !of.plan.early { "Done, to be merged" } else { standing(one) }, look::strong(0.95), tone(at));
    let x = r.left() + 3.8 * UNIT;
    let name = laid(p, &one.name, look::strong(1.05), if at == At::Ahead { look::TEXT } else { look::WHITE }, state.left() - x - UNIT, 1);
    let from = x + name.size().x + 1.6 * UNIT;
    say(p, pos2(x, r.top()), name);
    // (What its name leaves room for.)
    let mut end = state.left() - 1.2 * UNIT;
    for (who, now) in of.of(one) {
        if end - from < 6.0 * UNIT {
            break;
        }
        let who = laid(p, who, look::read(0.9), lively(now), end - from, 1);
        end -= who.size().x;
        say(p, pos2(end, r.top() + 0.1 * UNIT), who);
        end -= 1.2 * UNIT;
    }
    let y = r.top() + 1.6 * UNIT;
    p.text(pos2(x, y), Align2::LEFT_TOP, &steps, look::read(0.9), look::SECOND);
    p.text(pos2(r.right(), y), Align2::RIGHT_TOP, hours, look::read(0.9), look::SECOND);
    if !steps.is_empty() {
        let along = if whole {
            Rect::from_min_max(pos2(x, y + 1.5 * UNIT), pos2(r.right(), y + 1.9 * UNIT))
        } else {
            Rect::from_min_max(pos2(x + 10.5 * UNIT, y + 0.4 * UNIT), pos2(r.right() - 8.5 * UNIT, y + 0.8 * UNIT))
        };
        bar(p, along, lit(one.part()), if at == At::Done || (whole && at == At::Ahead) { look::GREEN } else { look::AMBER });
    }
    seen
}

/// A phase that counts no more: faint, where it went.
fn gone(ui: &mut Ui, one: &Phase) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - 0.6 * UNIT, 2.0 * UNIT), Sense::hover());
    let (p, r, faint) = (ui.painter(), r.shrink2(vec2(0.9, 0.4) * UNIT), look::faded(look::SECOND, 0.75));
    let word = if one.gone == Some(Gone::Moved) { "Moved" } else { "Dropped" };
    let state = p.text(r.right_top(), Align2::RIGHT_TOP, word, look::read(0.95), faint);
    p.text(pos2(r.left() + 1.1 * UNIT, r.top()), Align2::LEFT_TOP, number(one), look::read(0.95), faint);
    let x = r.left() + 3.8 * UNIT;
    say(p, pos2(x, r.top()), laid(p, &one.name, look::read(0.95), faint, state.left() - x - UNIT, 1));
}

/// The gate of a plan told by phases, the one opened named in it, with its hours and days; what is left under it.
fn dialled(ui: &Ui, r: Rect, (one, opened): (&Phase, usize), plan: &Plan, clock: Clock) -> Rect {
    // (The gate of nine chevrons is the plan's of nine phases: the first dial's parts of the ninth stand in the list alone.)
    let mains: Vec<At> = (1..=9).map(|n| plan.phases.iter().find(|p| p.n == n && p.label.is_empty()).map_or(At::Ahead, Phase::at)).collect();
    let (p, side) = (ui.painter(), 14.0 * UNIT);
    let middle = pos2(r.right() - side / 2.0, r.top() + side / 2.0);
    gate::draw(p, middle, side / 2.0, &mains, Some(opened));
    p.text(middle, Align2::CENTER_CENTER, number(one), look::titled(2.4), look::WHITE);
    let mut y = r.top();
    let mut fact = |name: &str, figure: String| {
        p.text(pos2(r.left(), y), Align2::LEFT_TOP, name, look::read(0.9), look::SECOND);
        p.text(pos2(r.left(), y + 1.15 * UNIT), Align2::LEFT_TOP, figure, look::strong(1.25), look::WHITE);
        y += 3.3 * UNIT;
    };
    match (one.took, one.hours) {
        (Some(t), _) => fact("Time it took", format!("{t} h")),
        (None, Some(h)) => fact(if one.sum.is_some() { "Hours left" } else { "Hours guessed" }, guessed(h)),
        _ => {}
    }
    if let Some(sum) = one.sum {
        fact("Of its work, done", format!("{:.0} %", 100.0 * one.part()));
        if sum.none > 0 {
            fact("Steps with no guess", sum.none.to_string());
        }
    }
    for (name, at) in [("Begun", one.began), ("Ended", one.ended)] {
        if let Some(at) = at {
            fact(name, format!("{}, {}", clock.day(at), clock.hour(at)));
        }
    }
    Rect::from_min_max(pos2(r.left(), r.top() + side + 1.4 * UNIT), r.max)
}

/// The plans of a category, each with its steps under its name; a click on one opens it.
fn held(ui: &mut Ui, r: Rect, one: &Phase, v: &View, shown: &mut Shown) {
    scrolled(ui, r, "held", |ui| {
        let width = ui.available_width() - 0.8 * UNIT;
        let words = laid(ui.painter(), &one.name, look::titled(1.15), look::WHITE, width, 2);
        let (at, _) = ui.allocate_exact_size(vec2(width, words.size().y + 0.4 * UNIT), Sense::hover());
        say(ui.painter(), at.min, words);
        let words = laid(ui.painter(), &one.plain, look::read(1.0), look::TEXT, width, 4);
        let (at, _) = ui.allocate_exact_size(vec2(width, words.size().y + 0.8 * UNIT), Sense::hover());
        say(ui.painter(), at.min, words);
        let mut any = false;
        for p in v.plans.iter().filter(|p| p.plan.under == Under::Category(one.n)) {
            any = true;
            if listed(ui, p, false).clicked() {
                (shown.plan, shown.phase) = (Some(p.plan.name.clone()), None);
            }
            ui.add_space(0.5 * UNIT);
            for s in &p.plan.phases {
                let hours = if s.at() == At::Done { String::new() } else { s.hours.map_or("not guessed".into(), guessed) };
                let r = step(ui, width - 7.0 * UNIT, &format!("{}. {}", number(s), s.name), s.at(), 2, 1.0).rect;
                ui.painter().text(pos2(r.left() + width - 0.4 * UNIT, r.top()), Align2::RIGHT_TOP, hours, look::read(0.9), look::SECOND);
            }
            ui.add_space(1.0 * UNIT);
        }
        if !any {
            none(ui, "No plan of it yet.");
        }
    });
}

/// All that is known of a phase.
fn came(ui: &mut Ui, r: Rect, one: &Phase) {
    scrolled(ui, r, "came", |ui| {
        let width = ui.available_width() - 0.8 * UNIT;
        let words = |ui: &mut Ui, text: &str, font, colour, inset: f32, gap: f32| {
            let words = laid(ui.painter(), text, font, colour, width - inset * UNIT, 60);
            let (at, _) = ui.allocate_exact_size(vec2(width, words.size().y + gap * UNIT), Sense::hover());
            say(ui.painter(), at.min + vec2(inset * UNIT, 0.0), words);
            at.min
        };
        words(ui, &one.name, look::titled(1.15), look::WHITE, 0.0, 0.5);
        for l in one.plain.lines() {
            words(ui, l, look::read(1.05), look::TEXT, 0.0, 0.5);
        }
        ui.add_space(0.6 * UNIT);
        if !one.ends.is_empty() {
            look::heading(ui, "Done when");
            words(ui, &one.ends, look::read(1.0), look::TEXT, 0.0, 1.0);
        }
        if !one.steps.is_empty() {
            look::heading(ui, "Its steps");
            for s in &one.steps {
                step(ui, width, &s.name, s.at, 3, 1.05);
                if s.at == At::Now && !s.note.is_empty() {
                    words(ui, &s.note, look::read(0.95), look::AMBER, 1.1, 0.4);
                }
                ui.add_space(0.25 * UNIT);
            }
            ui.add_space(0.8 * UNIT);
        }
        let parts = [("What it brings", &one.brings, look::SECOND), ("What came of it", &one.results, look::GREEN), ("Left, or to watch", &one.left, look::AMBER)];
        for (name, lines, colour) in parts.into_iter().filter(|x| !x.1.is_empty()) {
            look::heading(ui, name);
            for l in lines {
                let at = words(ui, l, look::read(1.0), look::TEXT, 1.1, 0.35);
                ui.painter().rect_filled(Rect::from_center_size(at + vec2(0.35, 0.65) * UNIT, vec2(0.3, 0.3) * UNIT), 0.0, colour);
            }
            ui.add_space(0.8 * UNIT);
        }
    });
}
