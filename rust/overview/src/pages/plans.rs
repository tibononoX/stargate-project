//! The plans: at the left the gate of them all, "Finishing the game", and its nine categories; beside them what is in hand of every plan and what comes
//! next, or, with a category picked, its plans, the one opened with its phases, and the phase opened: what it brings, its steps, what came of it.
use egui::{Align2, Color32, Painter, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::home::dial;
use super::openers::{self, SIDE, pin};
use super::{Asked, Page, Shown, issues};
use crate::clock::Clock;
use crate::parts::{Bit, Shape, bar, clicked, columns, heading, laid, lit, none, pointed, row, say, scrolled, square, step, step_bits, tip, tone, under};
use crate::read::record::At;
use crate::read::told::{Gone, Phase, Plan, Under, WHOLE, percent};
use crate::view::View;
use crate::view::plans::{Hand, Planned, guessed, standing};

/// What stands among the plans by this name: what they brought a player.
const NEWS: &str = "New for a player";
/// The gate's side, units.
const GATE: f32 = 12.4;

/// What the plans stand under, in their order: the nine categories, each though it has no plan yet; then what is in none; those finished before.
struct Part<'a> {
    name: String,
    /// A category, as the sum has it.
    of: Option<&'a Phase>,
    plans: Vec<&'a Planned>,
}
fn parts(all: &[Planned]) -> Vec<Part<'_>> {
    let sum = all.iter().find(|p| p.sums());
    let mut out: Vec<Part> = sum.into_iter().flat_map(|s| &s.plan.phases).map(|c| Part { name: format!("{}. {}", c.n, c.name), of: Some(c), plans: Vec::new() }).collect();
    for p in all.iter().filter(|p| !p.sums()) {
        let name = match (sum, p.plan.under) {
            (None, _) => ["Finished", "In hand", "Ahead"][p.at as usize].to_string(),
            (Some(s), Under::Category(n)) => s.plan.phases.iter().find(|c| c.n == n).map_or_else(|| format!("{n}"), |c| format!("{n}. {}", c.name)),
            (_, Under::Nothing) if !p.told => "In no category yet".to_string(),
            _ => "Finished before".to_string(),
        };
        match out.iter_mut().find(|x| x.name == name) {
            Some(x) => x.plans.push(p),
            None => out.push(Part { name, of: None, plans: vec![p] }),
        }
    }
    out
}

pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let [left, middle, right] = columns(r, [31.0, 40.0, 36.0], 3.2);
    let parts = parts(&v.plans);
    let sum = v.plans.iter().find(|p| p.sums());
    let news = shown.plan.as_deref() == Some(NEWS);
    let named = shown.plan.as_ref().and_then(|n| v.plans.iter().find(|p| p.plan.name == *n)).filter(|p| !p.sums());
    // (By the plan opened; else the category picked, a phase of the sum.)
    let part = match named {
        Some(p) => parts.iter().position(|x| x.plans.iter().any(|o| o.plan.name == p.plan.name)),
        None => shown.phase.filter(|k| !news && sum.is_some_and(|s| *k < s.plan.phases.len())),
    };
    categories(ui, left, v, &parts, part, shown);
    let line = |ui: &Ui, x: f32| ui.painter().vline(x - 1.6 * UNIT, r.y_range(), Stroke::new(1.0, look::faded(look::LINE, 0.4)));
    line(ui, middle.left());
    if news {
        return told(ui, Rect::from_min_max(middle.min, right.max), v);
    }
    line(ui, right.left());
    let Some(of) = part.and_then(|k| parts.get(k)) else {
        in_hand(ui, middle, v, shown);
        return ahead(ui, right, v, shown);
    };
    let opened = named.or_else(|| of.plans.iter().copied().find(|p| p.at == At::Now)).or(of.plans.first().copied());
    let phases = opened.map_or(&[][..], |p| &p.plan.phases);
    let hand = [At::Now, At::Ahead].into_iter().find_map(|at| phases.iter().position(|p| p.at() == at));
    let at = shown.phase.filter(|k| named.is_some() && *k < phases.len()).or(hand).unwrap_or(0);
    category(ui, middle, v, of, opened, at, shown);
    if let Some(one) = phases.get(at) {
        came(ui, right, one, v.clock);
    }
}

/// The gate of them all with its figures, a click shows what is in hand; the categories, how far along each is; what stands beside the plans.
fn categories(ui: &mut Ui, r: Rect, v: &View, parts: &[Part], picked: Option<usize>, shown: &mut Shown) {
    let (top, rest) = under(r, GATE + 0.4);
    if let Some(sum) = v.plans.iter().find(|p| p.sums()).or(v.plans.iter().find(|p| p.told)) {
        let seen = ui.interact(top, ui.scope_id().with("sum"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let on = picked.is_none() && shown.plan.as_deref() != Some(NEWS);
        let p = ui.painter();
        if on || seen.hovered() {
            p.rect_filled(top, 0.0, look::faded(look::LINE, if on { 0.14 } else { 0.08 }));
        }
        if on {
            p.rect_filled(top.with_max_x(top.left() + 0.25 * UNIT), 0.0, look::CYAN);
        }
        dial(p, top.min + vec2(0.5 * GATE + 0.6, 0.5 * GATE + 0.2) * UNIT, 0.5 * GATE * UNIT, &sum.plan, 1.55);
        let x = top.left() + (GATE + 1.8) * UNIT;
        let left = sum.left.replacen(" h", " h left", 1);
        let words = [(sum.plan.name.clone(), look::titled(1.05), look::WHITE), (format!("{} done", sum.count), look::read(1.0), look::TEXT), (left, look::read(1.0), look::TEXT)]
            .map(|(words, font, colour)| laid(p, &words, font, colour, top.right() - x - 0.4 * UNIT, 3));
        let mut y = top.center().y - (words.iter().map(|w| w.size().y).sum::<f32>() + 0.7 * UNIT) / 2.0;
        for (words, gap) in words.into_iter().zip([0.5, 0.2, 0.0]) {
            y += say(p, pos2(x, y), words) + gap * UNIT;
        }
        if seen.clicked() {
            (shown.plan, shown.phase) = (None, None);
        }
    }
    scrolled(ui, under(rest, 0.6).1, "categories", |ui| {
        for (k, one) in parts.iter().enumerate() {
            let on = picked == Some(k);
            let clicked = match one.of {
                Some(c) => counted(ui, c, &one.plans, on),
                None => beside(ui, &one.name, one.plans.len(), on),
            };
            if clicked.clicked() {
                // (A category by its place in the sum; what is none, by its first plan.)
                (shown.plan, shown.phase) = if one.of.is_some() { (Some(WHOLE.into()), Some(k)) } else { (one.plans.first().map(|p| p.plan.name.clone()), None) };
            }
        }
        if v.plans.is_empty() {
            none(ui, "None read yet.");
        }
        if beside(ui, NEWS, v.news.len(), shown.plan.as_deref() == Some(NEWS)).clicked() {
            (shown.plan, shown.phase) = (Some(NEWS.into()), None);
        }
        if beside(ui, "Put off, on the page Issues", v.later.len(), false).clicked() {
            (shown.page, shown.which) = (Page::Issues, 3);
            issues::pick(shown, None);
        }
    });
}
/// A category: its name, how much of it is done, its bar, the hours left; a lamp for each session at work on a plan of it.
fn counted(ui: &mut Ui, one: &Phase, plans: &[&Planned], on: bool) -> Response {
    let (r, seen) = clicked(ui, 3.7, on);
    let p = ui.painter();
    let mut busy: Vec<&str> = plans.iter().flat_map(|p| &p.hands).filter(|h| h.at_work()).map(|h| h.who.as_str()).collect();
    busy.sort_unstable();
    busy.dedup();
    let done = p.text(r.right_top(), Align2::RIGHT_TOP, format!("{} %", percent(one.part())), look::strong(1.05), tone(one.at()));
    // (The same room for the figure, whatever it is.)
    let mut x = done.right() - 3.4 * UNIT;
    for _ in busy.iter().take(5) {
        dot(p, pos2(x, r.top() + 0.68 * UNIT), true);
        x -= 0.75 * UNIT;
    }
    say(p, r.min, laid(p, &format!("{}. {}", one.n, one.name), look::strong(1.05), if one.at() == At::Ahead { look::TEXT } else { look::WHITE }, x - r.left() - 0.2 * UNIT, 1));
    let y = r.top() + 1.5 * UNIT;
    let hours = p.text(pos2(r.right(), y), Align2::RIGHT_TOP, hours(one), look::read(0.9), look::SECOND);
    let along = Rect::from_min_max(pos2(r.left(), y + 0.4 * UNIT), pos2((r.right() - 9.0 * UNIT).min(hours.left() - UNIT), y + 0.85 * UNIT));
    bar(p, along, lit(one.part()), look::GREEN);
    if busy.is_empty() { seen } else { seen.on_hover_ui(|ui| tip(ui, &format!("At work on it: {}", busy.join(", ")))) }
}

/// All that is in hand, a plan after the other in their order, and what is done and waits to be merged.
fn in_hand(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let every = || v.plans.iter().filter(|p| !p.sums()).flat_map(|p| p.plan.phases.iter().enumerate().map(move |(k, one)| (p, k, one)));
    let hand: Vec<_> = every().filter(|(_, _, one)| one.at() == At::Now).collect();
    let early: Vec<_> = every().filter(|(p, _, one)| one.at() == At::Done && one.early && !p.plan.early).collect();
    let place = heading(ui, r, &format!("In hand now: {}", hand.len()));
    scrolled(ui, place, "in hand", |ui| {
        if hand.is_empty() {
            none(ui, "Nothing is in hand.");
        }
        for (p, k, one) in hand {
            stands(ui, p, k, one, shown);
        }
        if !early.is_empty() {
            ui.add_space(1.2 * UNIT);
            look::heading(ui, "Done, to be merged");
        }
        for (p, k, one) in early {
            stands(ui, p, k, one, shown);
        }
    });
}
/// What comes next: of the plans in hand, then of those not begun, the first phase ahead.
fn ahead(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let of = |at: At| {
        let first = |p: &'_ Planned| p.plan.phases.iter().position(|one| one.at() == At::Ahead);
        v.plans.iter().filter(|p| !p.sums() && p.at == at).filter_map(|p| first(p).map(|k| (p, k))).collect::<Vec<_>>()
    };
    let all = [("Then, in the same plans", of(At::Now)), ("Plans not begun", of(At::Ahead))];
    let place = heading(ui, r, "What comes next");
    scrolled(ui, place, "ahead", |ui| {
        if all.iter().all(|a| a.1.is_empty()) {
            none(ui, "Nothing is left.");
        }
        for (name, of) in all.into_iter().filter(|a| !a.1.is_empty()) {
            ui.label(egui::RichText::new(format!("{name}: {}", of.len())).font(look::strong(1.0)).color(look::LIME));
            ui.add_space(0.3 * UNIT);
            for (p, k) in of {
                stands(ui, p, k, &p.plan.phases[k], shown);
            }
            ui.add_space(1.2 * UNIT);
        }
    });
}
/// A phase away from its plan: its name, whose; its plan, its steps, its hours. A click opens it there.
fn stands(ui: &mut Ui, of: &Planned, k: usize, one: &Phase, shown: &mut Shown) {
    let (r, seen) = clicked(ui, 3.6, false);
    let (p, at) = (ui.painter(), one.at());
    let (steps, y) = (count(one), r.top() + 1.45 * UNIT);
    // (Whose it is; else whose the plan is.)
    let own: Vec<(&str, bool)> = of.of(one).collect();
    let whose = if own.is_empty() { of.hands.iter().map(|h| (h.who.as_str(), h.at_work())).collect() } else { own };
    let mut end = r.right();
    if at != At::Done && let Some((who, now)) = whose.first() {
        let more = if whose.len() > 1 { format!(", +{}", whose.len() - 1) } else { String::new() };
        let who = laid(p, &format!("{who}{more}"), look::read(0.95), lively(*now), 13.0 * UNIT, 1);
        end -= who.size().x;
        say(p, pos2(end, r.top() + 0.05 * UNIT), who);
        end -= 0.55 * UNIT;
        dot(p, pos2(end, r.top() + 0.68 * UNIT), *now);
        end -= 1.0 * UNIT;
    }
    say(p, r.min, laid(p, &one.name, look::strong(1.05), if at == At::Ahead { look::TEXT } else { look::WHITE }, end - r.left(), 1));
    let words = [if at == At::Ahead { String::new() } else { steps }, hours(one)].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(", ");
    let words = p.text(pos2(r.right(), y), Align2::RIGHT_TOP, words, look::read(0.9), look::SECOND);
    let (mut end, mut bits) = (words.left() - UNIT, Vec::new());
    if at == At::Now && !one.steps.is_empty() {
        let along = Rect::from_min_max(pos2(end - 7.0 * UNIT, y + 0.4 * UNIT), pos2(end, y + 0.8 * UNIT));
        crate::parts::steps(p, along, one.steps.iter().filter(|s| s.at == At::Done).count(), one.steps.len());
        bits = step_bits(along, one.steps.iter().map(|s| (s.name.as_str(), s.at)));
        end = along.left() - UNIT;
    }
    say(p, pos2(r.left(), y), laid(p, &of.plan.name, look::read(0.9), look::SECOND, end - r.left(), 1));
    if pointed(ui, seen, &bits, "").clicked() {
        (shown.plan, shown.phase) = (Some(of.plan.name.clone()), Some(k));
    }
}

/// A category's plans one under the other, the one opened with its phases.
fn category(ui: &mut Ui, r: Rect, v: &View, of: &Part, opened: Option<&Planned>, at: usize, shown: &mut Shown) {
    scrolled(ui, r, "plans", |ui| {
        let width = ui.available_width() - 0.8 * UNIT;
        let mut put = |text: &str, font, colour, rows, gap: f32| {
            let words = laid(ui.painter(), text, font, colour, width, rows);
            let (r, _) = ui.allocate_exact_size(vec2(width, words.size().y + gap * UNIT), Sense::hover());
            say(ui.painter(), r.min, words);
        };
        put(&of.name, look::titled(1.25), look::WHITE, 2, 0.4);
        if let Some(c) = of.of {
            put(&c.plain, look::read(1.0), look::TEXT, 4, 0.5);
            let left = if c.hours.is_some() && c.at() != At::Done { format!(", {} left", hours(c)) } else { String::new() };
            put(&format!("{} % done, {}{left}", percent(c.part()), count(c)), look::strong(1.0), tone(c.at()), 1, 0.9);
        }
        if of.plans.is_empty() {
            none(ui, "No plan of it yet.");
        }
        for p in &of.plans {
            let on = opened.is_some_and(|o| o.plan.name == p.plan.name);
            if listed(ui, p, on).clicked() && !on {
                (shown.plan, shown.phase) = (Some(p.plan.name.clone()), None);
            }
            if on {
                plan(ui, p, at, v, shown);
            }
            ui.add_space(0.5 * UNIT);
        }
    });
}
/// Under the plan opened: what it is, its pin, the sessions it is given to, its phases.
fn plan(ui: &mut Ui, one: &Planned, at: usize, v: &View, shown: &mut Shown) {
    ui.add_space(0.5 * UNIT);
    let width = ui.available_width() - 0.6 * UNIT;
    let texts = [(&one.plan.line, look::TEXT), (&one.plan.said, look::SECOND)].into_iter().filter(|t| !t.0.is_empty());
    let texts: Vec<_> = texts.map(|(t, colour)| laid(ui.painter(), t, look::read(0.95), colour, width - (SIDE + 2.4) * UNIT, 3)).collect();
    let high = texts.iter().map(|t| t.size().y).sum::<f32>().max(SIDE * UNIT);
    let (r, _) = ui.allocate_exact_size(vec2(width, high + 0.5 * UNIT), Sense::hover());
    let mut y = r.top();
    for text in texts {
        y += say(ui.painter(), pos2(r.left() + 0.9 * UNIT, y), text);
    }
    let pinned = Rect::from_min_size(pos2(r.right() - (SIDE + 0.4) * UNIT, r.top()), vec2(SIDE, SIDE) * UNIT);
    let name = if one.pinned { "Take it off the overview" } else { "Pin it to the overview" };
    if openers::clicked(ui, pinned, name, one.pinned, |g, pen| pin(g, pinned.center(), 0.38 * SIDE * UNIT, pen, one.pinned)) {
        shown.asked.push(Asked::Pin((!one.pinned).then(|| one.plan.name.clone())));
    }
    for h in &one.hands {
        let (r, _) = ui.allocate_exact_size(vec2(width, HAND * UNIT), Sense::hover());
        if hand(ui, r.with_min_x(r.left() + 0.9 * UNIT).with_max_x(r.right() - 0.6 * UNIT), h).clicked() {
            shown.page = Page::Sessions;
            if let Some(s) = v.sessions.iter().find(|s| s.title == h.who) {
                shown.session = Some(s.id.clone());
            }
        }
    }
    ui.add_space(0.4 * UNIT);
    for (k, x) in one.plan.phases.iter().enumerate() {
        if phase(ui, x, one, k == at).clicked() {
            (shown.plan, shown.phase) = (Some(one.plan.name.clone()), Some(k));
        }
    }
    if one.plan.phases.is_empty() {
        none(ui, "Its page lists no phase.");
    }
    one.plan.gone.iter().for_each(|x| gone(ui, x));
    ui.add_space(0.8 * UNIT);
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

/// A plan of a category: its name, how many of its phases are done, what is in hand or next, its bar; its sessions, but where it is opened: they are told
/// under it, with what each does.
fn listed(ui: &mut Ui, one: &Planned, on: bool) -> Response {
    let more = !one.next.is_empty();
    let hands = if on { &[][..] } else { &one.hands };
    let high = if more { 4.5 } else { 3.1 } + if hands.is_empty() { 0.0 } else { 1.45 };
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
    for (k, h) in hands.iter().enumerate() {
        // (As many as there is room for, those at work the first; how many more.)
        if r.right() - x < 6.0 * UNIT {
            p.text(pos2(r.right(), y), Align2::RIGHT_TOP, format!("+{}", hands.len() - k), look::read(0.9), look::SECOND);
            break;
        }
        dot(p, pos2(x + 0.3 * UNIT, y + 0.62 * UNIT), h.at_work());
        let name = laid(p, &h.who, look::read(0.9), lively(h.at_work()), r.right() - x - 3.0 * UNIT, 1);
        let wide = name.size().x;
        say(p, pos2(x + 0.9 * UNIT, y), name);
        x += wide + 2.1 * UNIT;
    }
    let bits = pieces(p, Rect::from_min_max(pos2(r.left(), r.bottom() - 0.42 * UNIT), r.max), &one.plan);
    pointed(ui, seen, &bits, "")
}

/// A plan's bar, a piece a phase: full once done; in hand, lit by its steps done, or edged where it has none. What each is.
pub fn pieces(p: &Painter, r: Rect, plan: &Plan) -> Vec<Bit> {
    let n = plan.phases.len().max(1) as f32;
    let gap = (0.22 * UNIT).min(r.width() / n * 0.3);
    let wide = (r.width() - gap * (n - 1.0)) / n;
    let mut bits = Vec::new();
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
        let steps = count(one);
        bits.push((piece, format!("{}, {}: {}{}", number(one), one.name, crate::parts::stands(one.at()), if steps.is_empty() { steps } else { format!(", {steps}") })));
    }
    bits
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
    let (r, seen) = clicked(ui, if more { 3.7 } else { 2.3 }, on);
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
    let y = r.top() + 1.45 * UNIT;
    p.text(pos2(x, y), Align2::LEFT_TOP, &steps, look::read(0.9), look::SECOND);
    p.text(pos2(r.right(), y), Align2::RIGHT_TOP, hours, look::read(0.9), look::SECOND);
    if !steps.is_empty() {
        let along = Rect::from_min_max(pos2(x + 10.5 * UNIT, y + 0.4 * UNIT), pos2(r.right() - 8.5 * UNIT, y + 0.8 * UNIT));
        bar(p, along, lit(one.part()), if at == At::Done { look::GREEN } else { look::AMBER });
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

/// All that is known of a phase.
fn came(ui: &mut Ui, r: Rect, one: &Phase, clock: Clock) {
    scrolled(ui, r, "came", |ui| {
        let width = ui.available_width() - 0.8 * UNIT;
        let words = |ui: &mut Ui, text: &str, font, colour, inset: f32, gap: f32| {
            let words = laid(ui.painter(), text, font, colour, width - inset * UNIT, 60);
            let (at, _) = ui.allocate_exact_size(vec2(width, words.size().y + gap * UNIT), Sense::hover());
            say(ui.painter(), at.min + vec2(inset * UNIT, 0.0), words);
            at.min
        };
        words(ui, &one.name, look::titled(1.15), look::WHITE, 0.0, 0.4);
        let day = |name: &str, at: Option<i64>| at.map_or(String::new(), |at| format!("{name} {}, {}", clock.day(at), clock.hour(at)));
        let facts = [standing(one).to_string(), count(one), hours(one), day("begun", one.began), day("ended", one.ended)];
        words(ui, &facts.into_iter().filter(|f| !f.is_empty()).collect::<Vec<_>>().join(" \u{b7} "), look::strong(1.0), tone(one.at()), 0.0, 0.7);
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
