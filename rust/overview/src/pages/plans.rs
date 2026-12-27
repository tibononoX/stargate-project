//! The plans (the owner, 2026-12-27: "navigation in plans can be a bit confusing right now"): at the left every one of them under its category, always in the
//! same place, any of them a click away; beside them a card for each, those in hand first, or the one opened, whole (`plan`).
use egui::{Align2, Color32, Painter, Rect, Response, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::home::dial;
use super::openers::pin;
use super::{Page, Shown, issues, plan};
use crate::parts::{Bit, bar, laid, lit, none, pointed, say, scrolled, square, tip, tone, under};
use crate::read::record::At;
use crate::read::told::{Phase, Plan, Under, WHOLE, percent};
use crate::view::View;
use crate::view::plans::{Planned, guessed};

/// The gate's side, units.
const GATE: f32 = 8.6;
/// How high a category's row is at the left, and a plan's: all of them have room on the owner's screen.
const ROWS: [f32; 2] = [2.4, 1.65];
/// The least a card is wide; and how many phases it names of those in hand.
const CARD: f32 = 34.0;
const NAMED: usize = 3;

/// What the plans stand under, in their order: the nine categories, each though it has no plan yet; then what is in none; those finished before.
pub struct Part<'a> {
    pub name: String,
    /// A category, as the sum has it.
    pub of: Option<&'a Phase>,
    pub plans: Vec<&'a Planned>,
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

/// What is looked at: all the plans, those of a category by its place, or one, with where it stands.
enum Seen<'a> {
    All,
    Category(usize),
    One(usize, &'a Planned),
}
fn seen<'a>(v: &'a View, parts: &[Part], shown: &Shown) -> Seen<'a> {
    let named = shown.plan.as_ref().and_then(|n| v.plans.iter().find(|p| p.plan.name == *n)).filter(|p| !p.sums());
    let place = |p: &Planned| parts.iter().position(|x| x.plans.iter().any(|o| o.plan.name == p.plan.name));
    match (named.and_then(|p| Some((place(p)?, p))), shown.phase) {
        (Some((k, p)), _) => Seen::One(k, p),
        (None, Some(k)) if parts.get(k).is_some_and(|x| x.of.is_some()) => Seen::Category(k),
        _ => Seen::All,
    }
}
/// Whether something is opened over all the plans; and all of them again.
pub fn inside(shown: &Shown) -> bool {
    shown.page == Page::Plans && (shown.phase.is_some() || shown.plan.as_ref().is_some_and(|p| p != WHOLE))
}
pub fn shut_one(shown: &mut Shown) -> bool {
    let was = inside(shown);
    if was {
        all(shown);
    }
    was
}
/// Whether that is one plan.
pub fn whole(shown: &Shown) -> bool {
    inside(shown) && shown.plan.as_ref().is_some_and(|p| p != WHOLE)
}
pub fn all(shown: &mut Shown) {
    (shown.plan, shown.phase) = (None, None);
}
pub fn category(shown: &mut Shown, k: usize) {
    (shown.plan, shown.phase) = (Some(WHOLE.into()), Some(k));
}
pub fn open(shown: &mut Shown, name: &str, phase: Option<usize>) {
    (shown.plan, shown.phase) = (Some(name.into()), phase);
}

pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let left = r.with_max_x(r.left() + (0.3 * r.width()).min(34.0 * UNIT));
    let rest = r.with_min_x(left.right() + 3.2 * UNIT);
    ui.painter().vline(rest.left() - 1.6 * UNIT, r.y_range(), Stroke::new(1.0, look::faded(look::LINE, 0.4)));
    let parts = parts(&v.plans);
    let at = seen(v, &parts, shown);
    index(ui, left, v, &parts, &at, shown);
    match at {
        Seen::One(k, one) => plan::draw(ui, rest, v, (k, &parts[k]), one, shown),
        Seen::Category(k) => {
            let place = plan::category(ui, rest, &parts[k], shown);
            cards(ui, place, &[&parts[k]], false, shown);
        }
        Seen::All => cards(ui, rest, &parts.iter().collect::<Vec<_>>(), true, shown),
    }
}

/// The gate of them all, which shows them all; the categories, each with its plans; what stands beside the plans.
fn index(ui: &mut Ui, r: Rect, v: &View, parts: &[Part], at: &Seen, shown: &mut Shown) {
    let (top, rest) = under(r, GATE + 0.4);
    let whole = v.plans.iter().find(|p| p.sums()).or(v.plans.iter().find(|p| p.told));
    if whole.is_some_and(|one| sum(ui, top, one, matches!(at, Seen::All)).clicked()) {
        all(shown);
    }
    let name = if let Seen::One(_, p) = at { p.plan.name.as_str() } else { "" };
    let turned = plan::turned(ui, "plan", name.to_string());
    scrolled(ui, under(rest, 0.5).1, "index", |ui| {
        if v.plans.is_empty() {
            none(ui, "None read yet.");
        }
        for (k, part) in parts.iter().enumerate() {
            match part.of {
                Some(c) => {
                    if counted(ui, c, &part.plans, matches!(at, Seen::Category(o) if *o == k)).clicked() {
                        category(shown, k);
                    }
                }
                None => {
                    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - 0.6 * UNIT, 1.9 * UNIT), Sense::hover());
                    ui.painter().text(r.min + vec2(0.6, 0.45) * UNIT, Align2::LEFT_TOP, &part.name, look::strong(1.0), look::TEXT);
                }
            }
            for p in &part.plans {
                let on = p.plan.name == name;
                let seen = listed(ui, p, on);
                if on && turned {
                    seen.scroll_to_me(None);
                }
                if seen.clicked() && !on {
                    open(shown, &p.plan.name, None);
                }
            }
            ui.add_space(0.3 * UNIT);
        }
        let (r, seen) = low(ui, 1.9, false);
        ui.painter().text(r.left_center(), Align2::LEFT_CENTER, "Put off, on the page Issues", look::strong(1.0), look::TEXT);
        ui.painter().text(r.right_center(), Align2::RIGHT_CENTER, v.later.len(), look::strong(1.0), look::SECOND);
        if seen.clicked() {
            (shown.page, shown.which) = (Page::Issues, 3);
            issues::pick(shown, None);
        }
    });
}
/// A row of the list at the left, close to the next: lit where pointed at, marked once chosen; where its words are.
fn low(ui: &mut Ui, high: f32, on: bool) -> (Rect, Response) {
    let (r, seen) = ui.allocate_exact_size(vec2(ui.available_width() - 0.6 * UNIT, high * UNIT), Sense::click());
    let seen = seen.on_hover_cursor(egui::CursorIcon::PointingHand);
    lights(ui.painter(), r, on, seen.hovered());
    (r.shrink2(vec2(0.6 * UNIT, 0.0)), seen)
}
fn lights(p: &Painter, r: Rect, on: bool, over: bool) {
    if on || over {
        p.rect_filled(r, 0.0, look::faded(look::LINE, if on { 0.2 } else { 0.08 }));
    }
    if on {
        p.rect_filled(r.with_max_x(r.left() + 0.25 * UNIT), 0.0, look::CYAN);
    }
}
fn sum(ui: &Ui, r: Rect, one: &Planned, on: bool) -> Response {
    let seen = ui.interact(r, ui.scope_id().with("sum"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    lights(p, r, on, seen.hovered());
    dial(p, r.min + vec2(0.5 * GATE + 0.6, 0.5 * GATE + 0.2) * UNIT, 0.5 * GATE * UNIT, &one.plan, 1.1);
    let x = r.left() + (GATE + 1.8) * UNIT;
    let words = [(one.plan.name.clone(), look::titled(1.05), look::WHITE), (format!("{} done", one.count), look::read(0.95), look::TEXT), (to_go(&one.left), look::read(0.95), look::TEXT)]
        .map(|(words, font, colour)| laid(p, &words, font, colour, r.right() - x - 0.4 * UNIT, 2));
    let mut y = r.center().y - (words.iter().map(|w| w.size().y).sum::<f32>() + 0.6 * UNIT) / 2.0;
    for (words, gap) in words.into_iter().zip([0.4, 0.2, 0.0]) {
        y += say(p, pos2(x, y), words) + gap * UNIT;
    }
    seen
}
/// "32 to 49 h left, 9 not guessed".
pub fn to_go(hours: &str) -> String {
    hours.replacen(" h", " h left", 1)
}
/// A category: its name, how much of it is done, its bar.
fn counted(ui: &mut Ui, one: &Phase, plans: &[&Planned], on: bool) -> Response {
    let (r, seen) = low(ui, ROWS[0], on);
    let p = ui.painter();
    let done = p.text(r.right_top() + vec2(0.0, 0.3 * UNIT), Align2::RIGHT_TOP, format!("{} %", percent(one.part())), look::strong(1.0), tone(one.at()));
    say(p, r.min + vec2(0.0, 0.3 * UNIT), laid(p, &format!("{}. {}", one.n, one.name), look::strong(1.05), look::WHITE, done.left() - r.left() - UNIT, 1));
    bar(p, Rect::from_min_max(pos2(r.left(), r.bottom() - 0.72 * UNIT), pos2(r.right(), r.bottom() - 0.37 * UNIT)), lit(one.part()), look::GREEN);
    let hours = to_go(&hours(one));
    let words = [if plans.is_empty() { "No plan of it yet".into() } else { String::new() }, hours].into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(", ");
    if words.is_empty() { seen } else { seen.on_hover_ui(|ui| tip(ui, &words)) }
}
/// A plan under its category: its state, its name, how many of its phases are done, a lamp while a session is at work on it.
fn listed(ui: &mut Ui, one: &Planned, on: bool) -> Response {
    let (r, seen) = low(ui, ROWS[1], on);
    let (p, y) = (ui.painter(), r.center().y);
    square(p, pos2(r.left() + 0.9 * UNIT, y), one.at);
    let colour = if on { look::WHITE } else if one.at == At::Done { look::SECOND } else { look::TEXT };
    p.text(pos2(r.right(), y), Align2::RIGHT_CENTER, done(one), look::read(0.9), look::SECOND);
    // (The same room for the figures, whatever they are.)
    let mut end = r.right() - 4.6 * UNIT;
    let busy: Vec<&str> = one.hands.iter().filter(|h| h.at_work()).map(|h| h.who.as_str()).collect();
    if !busy.is_empty() {
        dot(p, pos2(end, y), true);
    }
    end -= 0.8 * UNIT;
    if one.pinned {
        pin(p, pos2(end - 0.3 * UNIT, y), 0.5 * UNIT, Stroke::new(1.2, look::AMBER), true);
        end -= UNIT;
    }
    let name = laid(p, &one.plan.name, if on { look::strong(1.0) } else { look::read(1.0) }, colour, end - r.left() - 1.8 * UNIT, 1);
    say(p, pos2(r.left() + 1.7 * UNIT, y - name.size().y / 2.0), name);
    if busy.is_empty() { seen } else { seen.on_hover_ui(|ui| tip(ui, &format!("At work on it: {}", busy.join(", ")))) }
}
/// "7 of 25", its phases.
pub fn done(one: &Planned) -> String {
    format!("{} of {}", one.plan.phases.iter().filter(|p| p.at() == At::Done).count(), one.plan.phases.len())
}

/// The plans as cards, those in hand first; under a category, those done too.
fn cards(ui: &mut Ui, r: Rect, parts: &[&Part], every: bool, shown: &mut Shown) {
    let of = |at: At| parts.iter().flat_map(|x| x.plans.iter().filter(move |p| p.at == at).map(move |p| (*p, if every { x.of.map_or("", |c| c.name.as_str()) } else { "" }))).collect::<Vec<_>>();
    let mut groups = vec![("In hand", of(At::Now)), ("Not in hand now", of(At::Ahead))];
    if !every {
        groups.push(("Done", of(At::Done)));
    }
    scrolled(ui, r, if every { "all" } else { parts.first().map_or("", |p| p.name.as_str()) }, |ui| {
        if groups.iter().all(|g| g.1.is_empty()) {
            none(ui, if every { "Nothing is left." } else { "No plan of it yet." });
        }
        for (name, plans) in groups.into_iter().filter(|g| !g.1.is_empty()) {
            look::heading(ui, &format!("{name}: {}", plans.len()));
            ui.add_space(0.35 * UNIT);
            let width = ui.available_width() - 0.6 * UNIT;
            let gap = 1.2 * UNIT;
            let n = (((width + gap) / (CARD * UNIT + gap)) as usize).clamp(1, 4);
            let wide = (width - gap * (n - 1) as f32) / n as f32;
            for row in plans.chunks(n) {
                // (As high as the highest beside it.)
                let high = row.iter().map(|(p, area)| tall(p, area)).fold(0.0, f32::max) * UNIT;
                let (r, _) = ui.allocate_exact_size(vec2(width, high), Sense::hover());
                for (k, (one, area)) in row.iter().enumerate() {
                    card(ui, Rect::from_min_size(r.min + vec2(k as f32 * (wide + gap), 0.0), vec2(wide, high)), one, area, shown);
                }
                ui.add_space(gap);
            }
            ui.add_space(0.8 * UNIT);
        }
    });
}
/// What a card names of its plan: what is in hand, or done and not merged yet; how many more of those there are; what comes next.
fn told(one: &Planned) -> (Vec<(usize, &Phase)>, usize, Option<(usize, &Phase)>) {
    let every = || one.plan.phases.iter().enumerate();
    let mut hand: Vec<_> = every().filter(|(_, p)| p.at() == At::Now).chain(every().filter(|(_, p)| plan::waits(one, p))).collect();
    let more = hand.len().saturating_sub(NAMED);
    hand.truncate(NAMED);
    (hand, more, every().find(|(_, p)| p.at() == At::Ahead))
}
const ROW: f32 = 1.55;
/// Done, nobody's any more: nothing to say under its name.
fn unsaid(one: &Planned) -> bool {
    one.at == At::Done && one.hands.is_empty() && one.left.is_empty()
}
fn tall(one: &Planned, area: &str) -> f32 {
    let (hand, _, next) = told(one);
    let rows = hand.len() + usize::from(next.is_some());
    let head = if area.is_empty() { 5.6 } else { 6.9 } - if unsaid(one) { 1.55 } else { 0.0 };
    if rows == 0 { head } else { head + 0.4 + rows as f32 * ROW }
}
/// A plan: its name, whose it is, a piece a phase, what is in hand of it and what comes next. A click opens it, one on a phase at that phase.
fn card(ui: &mut Ui, r: Rect, one: &Planned, area: &str, shown: &mut Shown) {
    let name = one.plan.name.as_str();
    let seen = ui.interact(r, ui.scope_id().with(("card", name)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    p.rect_filled(r, 0.0, look::faded(look::DEEP, if seen.hovered() { 0.75 } else { 0.5 }));
    p.rect_stroke(r, 0.0, Stroke::new(1.0, look::faded(look::LINE, if seen.hovered() { 1.0 } else { 0.5 })), StrokeKind::Inside);
    let inside = r.shrink2(vec2(1.1, 0.85) * UNIT);
    let mut y = inside.top();
    if !area.is_empty() {
        p.text(pos2(inside.left(), y), Align2::LEFT_TOP, area, look::read(0.9), look::HEADING);
        y += 1.3 * UNIT;
    }
    let count = p.text(pos2(inside.right(), y + 0.1 * UNIT), Align2::RIGHT_TOP, done(one), look::strong(0.95), tone(one.at));
    say(p, pos2(inside.left(), y), laid(p, name, look::strong(1.15), look::WHITE, count.left() - inside.left() - UNIT, 1));
    y += 1.6 * UNIT;
    let hours = p.text(pos2(inside.right(), y), Align2::RIGHT_TOP, to_go(&one.left), look::read(0.9), look::SECOND);
    if let Some(h) = one.hands.first() {
        let more = if one.hands.len() > 1 { format!(", +{}", one.hands.len() - 1) } else { String::new() };
        dot(p, pos2(inside.left() + 0.28 * UNIT, y + 0.62 * UNIT), h.at_work());
        say(p, pos2(inside.left() + 0.95 * UNIT, y), laid(p, &format!("{}{more}", h.who), look::read(0.92), lively(h.at_work()), hours.left() - inside.left() - 2.0 * UNIT, 1));
    } else if one.at != At::Done {
        p.text(pos2(inside.left(), y), Align2::LEFT_TOP, "No session has it yet", look::read(0.92), look::SECOND);
    }
    if !unsaid(one) {
        y += 1.55 * UNIT;
    }
    let bits = pieces(p, Rect::from_min_size(pos2(inside.left(), y), vec2(inside.width(), 0.42 * UNIT)), &one.plan);
    y += 1.0 * UNIT;
    let (hand, more, next) = told(one);
    let last = hand.len().wrapping_sub(1);
    let mut at = None;
    for (n, (k, x)) in hand.into_iter().enumerate().chain(next.into_iter().map(|x| (usize::MAX, x))) {
        let row = Rect::from_min_size(pos2(r.left() + 0.5 * UNIT, y), vec2(r.width() - UNIT, ROW * UNIT));
        let seen = ui.interact(row, ui.scope_id().with(("phase", name, k)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let p = ui.painter();
        lights(p, row, false, seen.hovered());
        let mid = row.center().y;
        square(p, pos2(inside.left() + 0.28 * UNIT, mid), x.at());
        let words = if n == last && more > 0 { format!("+{more} more") } else if plan::waits(one, x) { "To be merged".into() } else if n == usize::MAX { "Next".into() } else { String::new() };
        let words = p.text(pos2(inside.right(), mid), Align2::RIGHT_CENTER, words, look::read(0.88), look::SECOND);
        let text = laid(p, plan::brief(&x.name), look::read(0.98), if n == usize::MAX { look::SECOND } else { look::TEXT }, words.left() - inside.left() - 1.7 * UNIT, 1);
        say(p, pos2(inside.left() + 0.95 * UNIT, mid - text.size().y / 2.0), text);
        if seen.clicked() {
            at = Some(k);
        }
        y += ROW * UNIT;
    }
    if at.is_some() || pointed(ui, seen, &bits, "").clicked() {
        open(shown, name, at);
    }
}

/// A session's mark: full while it is at work, a ring while it is not.
pub fn dot(p: &Painter, middle: egui::Pos2, at_work: bool) {
    if at_work {
        p.circle_filled(middle, 0.26 * UNIT, look::CYAN);
    } else {
        p.circle_stroke(middle, 0.22 * UNIT, Stroke::new(1.0, look::SECOND));
    }
}
pub fn lively(at_work: bool) -> Color32 {
    if at_work { look::CYAN } else { look::SECOND }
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
        bits.push((piece, format!("{}, {}: {}{}", number(one), plan::brief(&one.name), crate::parts::stands(one.at()), if steps.is_empty() { steps } else { format!(", {steps}") })));
    }
    bits
}

pub fn number(p: &Phase) -> String {
    if p.label.is_empty() { p.n.to_string() } else { p.label.clone() }
}
pub fn hours(p: &Phase) -> String {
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
/// How many of its steps are done, a category's being its plans' phases; what was not, in a phase closed, went on in the plan after it.
pub fn count(p: &Phase) -> String {
    let done = p.steps.iter().filter(|s| s.at == At::Done).count();
    let what = if p.sum.is_some() { "phases" } else { "steps" };
    match p.steps.len() {
        0 => String::new(),
        all if p.closed && done < all => format!("{done} of {all}, rest moved on"),
        all => format!("{done} of {all} {what}"),
    }
}
