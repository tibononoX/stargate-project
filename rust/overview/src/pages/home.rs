//! The essentials of every page on one (the owner, 2026-12-23: "see it as a summup of the essentials of all tabs"): a block a page, its heading opens
//! it, a line opens what it tells of. Each has its own fixed place and room: nothing moves while one reads.
use egui::{Align2, Color32, Painter, Pos2, Rect, Response, Sense, Stroke, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::issues::at_right;
use super::openers::pin;
use super::plans::pieces;
use super::telemetry::rates;
use super::{Asked, Page, Shown, computer::trace, jobs, laptop, trends, turns};
use crate::clock::{left, now};
use crate::gate;
use crate::live::Point;
use crate::parts::{clicked, columns, heading, laid, none, over, pointed, say, scrolled, steps, tip, under, whens};
use crate::read::issues::State;
use crate::read::record::At;
use crate::read::swept;
use crate::read::told::{Plan, percent};
use crate::view::runs::Span;
use crate::view::tokens::{count, money};
use crate::view::trend::changes;
use crate::view::{Card, Doing, Kind, Slot, View, Wait, plans};

/// How many that wait stand here; how high one is, here and where all are shown; a session's line, any other: units.
const WAITS: usize = 3;
const WAIT: f32 = 3.4;
const WAIT_ALL: f32 = 4.7;
const LINE: f32 = 3.3;
const ROW: f32 = 2.25;
/// How high a turn is, and the place of a third; what they and those in line have together: two turns, that place and three lines.
const SLOT: f32 = 5.2;
const THIRD: f32 = 1.8;
const TURNS: f32 = 2.0 * (SLOT + 0.6) + THIRD + 0.6 + 3.0 * ROW;
/// How many of the sessions that use the most are told.
const MOST: usize = 3;
/// The room between two blocks.
const APART: f32 = 1.5;

pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    if shown.all {
        return waiting(ui, r, v, shown);
    }
    let [first, second, third] = columns(r, [38.0, 36.0, 34.0], 3.0);
    // (Those of a column by their height, the one that has the rest last or between.)
    let (place, rest) = under(first, 2.3 + (WAIT + 0.4) * WAITS as f32);
    part(ui, place, v, shown, ("Waits for you", Page::Issues), waiting);
    let rest = under(rest, APART).1;
    let (place, rest) = under(rest, rest.height() / UNIT - APART - 6.4 - ROW * MOST as f32);
    part(ui, place, v, shown, ("Sessions", Page::Sessions), working);
    part(ui, under(rest, APART).1, v, shown, ("Tokens", Page::Tokens), tokens);

    let (place, rest) = under(second, turns_high(v) + 4.0);
    part(ui, place, v, shown, ("Turns", Page::Turns), at_computer);
    let (place, rest) = under(under(rest, APART).1, 10.6);
    computer(ui, place, v, shown);
    part(ui, under(rest, APART).1, v, shown, ("Telemetry", Page::Telemetry), telemetry);

    let (place, rest) = under(third, 26.4);
    part(ui, place, v, shown, ("Plans", Page::Plans), plan);
    let (place, rest) = under(under(rest, APART).1, 6.2 + ROW * 3.0);
    part(ui, place, v, shown, ("Game", Page::Game), branches);
    part(ui, under(rest, APART).1, v, shown, ("Issues", Page::Issues), issues);
}

/// A block once what it tells has been read; till then its heading, in its place.
fn part(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown, (name, page): (&str, Page), draws: impl FnOnce(&mut Ui, Rect, &View, &mut Shown)) {
    if v.come >= page.needs() {
        return draws(ui, r, v, shown);
    }
    let place = block(ui, r, name, "", page, shown);
    ui.scope_builder(egui::UiBuilder::new().max_rect(place), |ui| none(ui, super::READING));
}

/// A word at a heading's right that does something.
fn aside(ui: &mut Ui, r: Rect, words: &str) -> bool {
    let at = Rect::from_min_size(pos2(r.right() - 16.0 * UNIT, r.top() - 0.25 * UNIT), vec2(16.0, 1.8) * UNIT);
    ui.scope_builder(egui::UiBuilder::new().max_rect(at).layout(egui::Layout::right_to_left(egui::Align::Min)), |ui| look::button(ui, words, true, false).clicked()).inner
}

/// A page's block: its heading opens it, `words` at the right sum it up; the room under it.
fn block(ui: &mut Ui, r: Rect, name: &str, words: &str, page: Page, shown: &mut Shown) -> Rect {
    let top = under(r, 1.9).0;
    let seen = ui.interact(top, ui.scope_id().with(("block", name)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    if seen.hovered() {
        ui.painter().rect_filled(top, 0.0, look::faded(look::LINE, 0.12));
    }
    if seen.clicked() {
        shown.page = page;
    }
    let rest = heading(ui, r, name);
    let p = ui.painter();
    let words = laid(p, words, look::read(1.0), look::TEXT, r.width() - 12.0 * UNIT, 1);
    say(p, pos2(r.right() - words.size().x, r.top() + 0.1 * UNIT), words);
    under(rest, 0.4).1
}
/// Figures side by side, a word under each.
pub(super) fn figures<const N: usize>(p: &Painter, r: Rect, all: [(String, &str, Color32); N]) {
    for ((figure, word, colour), r) in all.into_iter().zip(columns(r, [1.0; N], 0.8)) {
        p.text(r.min, Align2::LEFT_TOP, figure, look::strong(1.6), colour);
        p.text(r.min + vec2(0.0, 1.95 * UNIT), Align2::LEFT_TOP, word, look::read(0.95), look::SECOND);
    }
}
/// White where there are some, grey for none; amber where it is one to look at.
fn some(n: usize, look_at: bool) -> Color32 {
    match n {
        0 => look::SECOND,
        _ if look_at => look::AMBER,
        _ => look::WHITE,
    }
}
/// A thing in one line: when, whose, what; the room its last word takes at the right, which is the caller's.
fn row(ui: &mut Ui, (when, wide): (&str, f32), who: &str, what: &str, end: f32) -> (Rect, Response) {
    let (r, seen) = clicked(ui, ROW, false);
    let p = ui.painter();
    let mut x = r.left();
    if !when.is_empty() {
        p.text(r.min, Align2::LEFT_TOP, when, look::read(0.95), look::LIME);
        x += wide * UNIT;
    }
    let far = r.right() - end * UNIT;
    let all = far - x;
    if !who.is_empty() {
        // (Its name whole where there is room for both; else half of it at least.)
        let what = laid(p, what, look::read(0.95), look::TEXT, 0.5 * all, 1).size().x;
        // (The owner's own runs of the game stand out, here too.)
        let who = laid(p, who, look::strong(0.95), if who == "You" { look::AMBER } else { look::CYAN }, (all - what - UNIT).max(UNIT), 1);
        let wide = who.size().x;
        say(p, pos2(x, r.top()), who);
        x += wide + 0.8 * UNIT;
    }
    say(p, pos2(x, r.top()), laid(p, what, look::read(0.95), look::TEXT, (far - x).max(UNIT), 1));
    (r, seen)
}
/// Lines one under the other, nothing between them.
fn rows(ui: &mut Ui, r: Rect, inside: impl FnOnce(&mut Ui)) {
    ui.scope_builder(egui::UiBuilder::new().max_rect(r), |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        inside(ui);
    });
}
/// As many lines as there is room for.
fn room(r: Rect) -> usize {
    (r.height() / UNIT / ROW + 0.05) as usize
}

fn waiting(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let place = under(heading(ui, r, &format!("Waits for you: {}", v.waits.len())), 0.4).1;
    if (shown.all || v.waits.len() > WAITS) && aside(ui, r, if shown.all { "Back to the overview" } else { "Show all" }) {
        shown.all = !shown.all;
    }
    let all = shown.all;
    let one = |ui: &mut Ui, shown: &mut Shown, w: &Wait| {
        let wide = ui.available_width() - if all { 0.8 * UNIT } else { 0.0 };
        let (r, _) = ui.allocate_exact_size(vec2(wide, if all { WAIT_ALL } else { WAIT } * UNIT), Sense::hover());
        wait(ui, r, v, w, shown);
        ui.add_space(if all { 0.6 } else { 0.4 } * UNIT);
    };
    scrolled(ui, place, "waits", |ui| {
        if v.waits.is_empty() {
            none(ui, "Nothing.");
        }
        for w in v.waits.iter().take(if all { usize::MAX } else { WAITS }) {
            one(ui, shown, w);
        }
    });
}

fn wait(ui: &mut Ui, r: Rect, v: &View, w: &Wait, shown: &mut Shown) {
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
    let (left, top) = (r.left() + 1.5 * UNIT, r.top() + if shown.all { 0.75 } else { 0.35 } * UNIT);
    let tagged = p.text(pos2(left, top), Align2::LEFT_TOP, tag, look::strong(0.95), colour);
    p.text(pos2(cross.left() - 0.6 * UNIT, top), Align2::RIGHT_TOP, &w.since, look::read(0.95), look::SECOND);
    let who = laid(p, &w.who, look::read(0.95), look::TEXT, cross.left() - tagged.right() - 9.0 * UNIT, 1);
    say(p, pos2(tagged.right() + 1.2 * UNIT, top), who);
    let words = laid(p, &w.text, look::strong(if shown.all { 1.3 } else { 1.12 }), look::WHITE, cross.left() - left - UNIT, 1);
    say(p, pos2(left, top + if shown.all { 1.55 } else { 1.35 } * UNIT), words);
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
                super::issues::show(shown, v, n);
            }
            None => shown.asked.push(w.session.clone().map_or(Asked::Claude, Asked::Session)),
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
    let (mut busy, still): (Vec<&Card>, Vec<&Card>) = v.cards.iter().partition(|c| c.doing != Doing::Quiet);
    // (By name: a line stays where it is, whatever its session does.)
    busy.sort_by(|a, b| a.title.cmp(&b.title));
    let more = if still.is_empty() { String::new() } else { format!(", {} stopped with steps left", still.len()) };
    let place = block(ui, r, "Sessions", &format!("{} at work{more}", busy.len()), Page::Sessions, shown);
    scrolled(ui, place, "working", |ui| {
        if busy.is_empty() {
            none(ui, "No session at work.");
        }
        for c in &busy {
            if line(ui, c).clicked() {
                (shown.page, shown.session) = (Page::Sessions, Some(c.id.clone()));
            }
        }
    });
}
/// A session in one line: its name over the step in hand, how far along at the right.
fn line(ui: &mut Ui, c: &Card) -> Response {
    let wide = ui.available_width() - 0.6 * UNIT;
    let (r, seen) = ui.allocate_exact_size(vec2(wide, LINE * UNIT), Sense::click());
    let seen = seen.on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    if seen.hovered() {
        p.rect_filled(r, 0.0, look::faded(look::LINE, 0.08));
    }
    let far = 13.0 * UNIT;
    let words = r.width() - far - 1.4 * UNIT;
    say(p, r.min + vec2(0.0, 0.35 * UNIT), laid(p, &c.title, look::strong(1.08), look::WHITE, words, 1));
    // (Its list all done and a turn still running: what that does.)
    let step = c.now.first().or(c.ahead.first()).map_or(c.turn.as_str(), String::as_str);
    say(p, r.min + vec2(0.0, 1.7 * UNIT), laid(p, step, look::read(0.98), look::SECOND, words, 1));
    let (x, colour) = (r.right() - far, if c.doing == Doing::Work { look::CYAN } else { look::AMBER });
    say(p, pos2(x, r.top() + 0.4 * UNIT), laid(p, &c.tag, look::read(0.95), colour, 8.4 * UNIT, 1));
    if c.of > 0 {
        p.text(pos2(r.right(), r.top() + 0.4 * UNIT), Align2::RIGHT_TOP, format!("{} of {}", c.done, c.of), look::strong(0.95), look::WHITE);
        steps(p, Rect::from_min_max(pos2(x, r.top() + 2.05 * UNIT), pos2(r.right(), r.top() + 2.5 * UNIT)), c.done, c.of);
    }
    p.hline(r.x_range(), r.bottom(), Stroke::new(1.0, look::faded(look::LINE, 0.22)));
    seen
}

fn tokens(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let (u, all) = (&v.tokens, &v.tokens.all);
    let words = u.part.map_or_else(|| v.week.as_ref().map_or_else(|| format!("today at list prices, {} answers", all.answers), |w| format!("plan {:.0} % used: {}", w.used, w.says.to_lowercase())), |p| format!("records read so far, {p} %"));
    let place = block(ui, r, "Tokens", &words, Page::Tokens, shown);
    let (top, rest) = under(place, 3.9);
    let words = [("All", all.all()), ("Written", all.written), ("New", all.fresh()), ("Again", all.again)].map(|(w, n)| format!("{w}, {}", count(n)));
    figures(
        ui.painter(),
        top,
        [(money(u.cost.all()), &words[0], look::WHITE), (money(u.cost.written), &words[1], look::WHITE), (money(u.cost.new), &words[2], look::WHITE), (money(u.cost.again), &words[3], look::WHITE)],
    );
    rows(ui, rest, |ui| {
        if u.sessions.is_empty() {
            none(ui, "None today.");
        }
        for s in u.sessions.iter().take(MOST.min(room(rest))) {
            let (r, seen) = row(ui, ("", 1.4), "", &s.name, 9.0);
            ui.painter().text(r.right_top(), Align2::RIGHT_TOP, format!("{}, {}", money(s.cost.all()), count(s.spent.all())), look::read(0.95), look::SECOND);
            if seen.clicked() {
                shown.page = Page::Tokens;
            }
        }
    });
}

/// The room of the turns: a line more where the laptop has a place.
fn turns_high(v: &View) -> f32 {
    TURNS + if v.far.is_some() { THIRD + 0.6 } else { 0.0 }
}
fn at_computer(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let line = if v.next.is_empty() { "nobody in line".into() } else { format!("{} in line", v.next.len()) };
    let line = if v.paused { format!("paused, {line}") } else if !v.timings { format!("timings off, {line}") } else { line };
    // (The three modes at its right, as on the page Turns; its words before them.)
    let place = block(ui, r, "Turns", "", Page::Turns, shown);
    let right = at_right(ui, Rect::from_min_size(pos2(r.right() - 16.0 * UNIT, r.top() - 0.25 * UNIT), vec2(16.0, 1.8) * UNIT), |ui| {
        turns::modes(ui, v, shown);
        ui.min_rect().left()
    });
    let words = laid(ui.painter(), &line, look::read(1.0), look::TEXT, r.width() - 24.0 * UNIT, 1);
    say(ui.painter(), pos2(right - 1.0 * UNIT - words.size().x, r.top() + 0.1 * UNIT), words);
    // (One room for all of it, whatever runs: what the turns leave is the line's.)
    let foot = place.top() + turns_high(v) * UNIT;
    let mut rest = Rect::from_min_max(place.min, pos2(place.right(), foot));
    let mut put = |ui: &mut Ui, high: f32, k: usize, s: Option<&Slot>| {
        let (one, below) = under(rest, high);
        turns::slot(ui, one, k, s, v);
        rest = under(below, 0.6).1;
    };
    // (A timing takes the place of all three.)
    let timed = v.slots.iter().find(|s| s.timing);
    if timed.is_some() {
        put(ui, 2.0 * (SLOT + 0.6) + THIRD, 0, timed);
    }
    for k in 0..if timed.is_some() { 0 } else { v.slots.len().max(2) } {
        // (One room for every turn: that a copy is left open goes with its name.)
        let s = v.slots.get(k).map(|s| Slot { who: if s.kept { format!("{}, its copy is open", s.who) } else { s.who.clone() }, kept: false, ..s.clone() });
        put(ui, SLOT, k, s.as_ref());
    }
    if let Some(told) = v.third.told(&shown.live, now()) {
        let (one, below) = under(rest, THIRD);
        turns::third(ui, one, &told);
        rest = under(below, 0.6).1;
    }
    if let Some(far) = &v.far {
        let (one, below) = under(rest, THIRD);
        laptop::short(ui.painter(), one, far);
        rest = under(below, 0.6).1;
    }
    let lines = (rest.height() / (ROW * UNIT) + 0.01) as usize;
    rows(ui, rest, |ui| {
        for n in v.next.iter().take(lines) {
            // (Its icon after its place in line, in the room of a time.)
            let (r, seen) = row(ui, (&n.when, 3.6), &n.who, &n.text, 7.6);
            if let Some(job) = n.job {
                jobs::icon(ui.painter(), job, pos2(r.left() + 2.15 * UNIT, r.top() + 0.6 * UNIT), 0.6 * UNIT, false);
            }
            if let Some(at) = n.starts {
                ui.painter().text(r.right_top(), Align2::RIGHT_TOP, left(at - now()), look::read(0.95), look::SECOND);
            }
            if seen.on_hover_ui(|ui| over(ui, &n.tip)).clicked() {
                shown.page = Page::Turns;
            }
        }
    });
    let more = if v.next.len() > lines { format!("{} more in line. ", v.next.len() - lines) } else { String::new() };
    let p = ui.painter();
    let words = laid(p, &format!("{more}{}", v.today), look::read(0.95), look::SECOND, r.width(), 1);
    say(p, pos2(r.left(), foot + 0.45 * UNIT), words);
}

fn computer(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let games = match v.open.len() {
        0 => "no game open".into(),
        1 => "1 game or tool open".to_string(),
        n => format!("{n} games and tools open"),
    };
    let place = block(ui, r, "The computer", &games, Page::Turns, shown);
    let live = &shown.live;
    let dials: [(&str, fn(&Point) -> f32); 4] =
        [("Processor", |p| p.processor), ("Memory", |p| p.memory), ("Graphics card", |p| p.card), ("Its memory", |p| p.card_memory)];
    let (top, rest) = under(place, 6.2);
    let p = ui.painter();
    for (k, ((name, of), r)) in dials.into_iter().zip(columns(top, [1.0; 4], 0.9)).enumerate() {
        p.rect_filled(r, 0.0, look::faded(look::DEEP, 0.4));
        let inside = r.shrink2(vec2(0.6, 0.4) * UNIT);
        p.text(inside.min, Align2::LEFT_TOP, name, look::read(0.9), look::SECOND);
        let last = live.points.last().filter(|_| k < 2 || live.card.is_some()).map(of);
        let colour = if last.is_some_and(|l| l > 0.9) { look::AMBER } else { look::WHITE };
        p.text(inside.min + vec2(0.0, 1.15 * UNIT), Align2::LEFT_TOP, last.map_or("\u{2013}".into(), |l| format!("{:.0} %", 100.0 * l)), look::strong(1.4), colour);
        trace(p, Rect::from_min_max(pos2(inside.left(), inside.top() + 3.1 * UNIT), inside.max), &live.points, of);
    }
    let mut x = rest.left();
    for d in &v.machine.disks {
        let words = format!("{}: {} GB free", d.name, d.free);
        x = p.text(pos2(x, rest.top() + 0.4 * UNIT), Align2::LEFT_TOP, words, look::read(1.0), if d.few() { look::AMBER } else { look::TEXT }).right() + 2.0 * UNIT;
    }
    // (At the end of the line, where the disks' own figures move nothing; with no room, the page Turns has it.)
    if let Some(words) = swept::told(v.machine.cleared).map(|w| laid(p, &w, look::read(0.95), look::SECOND, f32::INFINITY, 1)).filter(|w| x + w.size().x <= rest.right()) {
        say(p, pos2(rest.right() - words.size().x, rest.top() + 0.4 * UNIT), words);
    }
}

fn telemetry(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    // (Those of another time, for a moment, as one comes back from their page.)
    let runs = v.runs.as_ref().filter(|r| r.span == Span::Today);
    let words = runs.map_or(String::new(), |r| if r.each.is_empty() { "today".into() } else { format!("today, {} of the game, {}", super::telemetry::counted(r.each.len()), r.long) });
    let place = block(ui, r, "Telemetry", &words, Page::Telemetry, shown);
    let Some(runs) = runs else { return };
    if runs.each.is_empty() {
        rows(ui, place, |ui| none(ui, "No run of the game today."));
        return;
    }
    let (top, rest) = under(place, 2.5);
    let all = rates(ui.painter(), top.min, Align2::LEFT_TOP, runs.all.rates(), 1.5);
    ui.painter().text(pos2(all.right() + 1.2 * UNIT, all.bottom() - 0.2 * UNIT), Align2::LEFT_BOTTOM, "all together", look::read(0.95), look::SECOND);
    // Its trend: each place's later runs against its earlier ones; a click opens it whole.
    let (place, rest) = under(rest, 4.2);
    let seen = ui.interact(place, ui.scope_id().with("trend"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    p.rect_filled(place.with_max_y(place.bottom() - 0.4 * UNIT), 0.0, look::faded(look::DEEP, if seen.hovered() { 1.0 } else { 0.55 }));
    let inside = place.shrink2(vec2(0.9, 0.35) * UNIT);
    let t = &runs.trend;
    if t.places.is_empty() {
        p.text(inside.min + vec2(0.0, 0.9 * UNIT), Align2::LEFT_TOP, "No trend yet: no place run twice alike today", look::read(0.95), look::SECOND);
    } else {
        let mut k = 0;
        figures(
            p,
            inside,
            changes(t.before, t.after).map(|c| {
                let (words, colour) = trends::changed(c);
                k += 1;
                (words, ["Average, today's trend", "1% low", "0.1% low"][k - 1], colour)
            }),
        );
    }
    if seen.clicked() {
        (shown.page, shown.span, shown.run, shown.place) = (Page::Telemetry, Span::Today, Some(super::telemetry::TRENDS.into()), None);
    }
    rows(ui, rest, |ui| {
        let all = runs.each.iter().take(room(rest));
        let wide = whens(ui.painter(), all.clone().map(|o| o.when.as_str()));
        for one in all {
            let (r, seen) = row(ui, (if one.going { "Now" } else { &one.when }, wide), &one.who, &one.place, 11.6);
            rates(ui.painter(), r.right_top(), Align2::RIGHT_TOP, one.run.rates(), 0.95);
            if seen.clicked() {
                (shown.page, shown.span, shown.run) = (Page::Telemetry, Span::Today, Some(one.run.path.to_string_lossy().into_owned()));
            }
        }
    });
}

/// The gate of a plan: as many chevrons locked as ninths of it are done, its share in the middle, in letters of this `size`.
pub fn dial(p: &Painter, middle: Pos2, radius: f32, plan: &Plan, size: f32) {
    gate::draw(p, middle, radius, plan.locked());
    p.text(middle, Align2::CENTER_CENTER, format!("{}%", percent(plan.part())), look::titled(size), look::WHITE);
}

/// The plan followed now, or the one pinned: as the gate, its figures beside it, what is in hand of it under.
fn plan(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let Some(d) = plans::first(&v.plans) else {
        block(ui, r, "Plans", "", Page::Plans, shown);
        return;
    };
    let others = v.plans.iter().filter(|o| o.at == At::Now && !o.sums() && o.plan.name != d.plan.name).count();
    let words = match others {
        0 => String::new(),
        _ if d.sums() => format!("{others} of them in hand"),
        _ => format!("{others} more in hand"),
    };
    let place = block(ui, r, "Plans", &words, Page::Plans, shown);
    let (top, rest) = under(place, 14.0);
    let round = Rect::from_min_size(top.min, vec2(top.height(), top.height()));
    let seen = ui.interact(top, ui.scope_id().with("dial"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    if seen.clicked() {
        (shown.page, shown.plan, shown.phase) = (Page::Plans, Some(d.plan.name.clone()), None);
    }
    dial(ui.painter(), round.center(), round.width() / 2.0, &d.plan, 1.7);
    let p = ui.painter();
    let x = round.right() + 1.6 * UNIT;
    let mut y = top.top() + 2.2 * UNIT;
    let name = laid(p, &d.plan.name, look::titled(1.15), look::WHITE, r.right() - x - 1.8 * UNIT, 3);
    if d.pinned {
        pin(p, pos2(r.right() - 0.7 * UNIT, y + 0.8 * UNIT), 0.6 * UNIT, Stroke::new(1.4, look::AMBER), true);
    }
    y += say(p, pos2(x, y), name) + 0.9 * UNIT;
    for words in [format!("{} done", d.count), d.left.clone()].iter().filter(|w| !w.is_empty()) {
        y += say(p, pos2(x, y), laid(p, words, look::read(1.02), look::TEXT, r.right() - x, 2)) + 0.4 * UNIT;
    }
    let along = Rect::from_min_size(pos2(r.left(), rest.top() + 0.7 * UNIT), vec2(r.width(), 0.55 * UNIT));
    let bits = pieces(p, along, &d.plan);
    pointed(ui, ui.interact(along.expand2(vec2(0.0, 0.3 * UNIT)), ui.scope_id().with("plan's bar"), Sense::hover()), &bits, "");
    let rest = under(rest, 2.0).1;
    let hand: Vec<_> = d.plan.phases.iter().enumerate().filter(|p| p.1.at() == At::Now).take(4).collect();
    rows(ui, rest, |ui| {
        if hand.is_empty() {
            none(ui, if d.next.is_empty() { "All of it is done." } else { &d.next });
        }
        for (k, h) in hand {
            let of = if h.steps.is_empty() { "In hand".into() } else { format!("{} of {}", h.steps.iter().filter(|s| s.at == At::Done).count(), h.steps.len()) };
            let label = if h.label.is_empty() { h.n.to_string() } else { h.label.clone() };
            let (r, seen) = row(ui, ("", 1.4), "", &format!("{label}. {}", super::plan::brief(&h.name)), 5.0);
            ui.painter().text(r.right_top(), Align2::RIGHT_TOP, of, look::strong(0.95), look::AMBER);
            if seen.clicked() {
                (shown.page, shown.plan, shown.phase) = (Page::Plans, Some(d.plan.name.clone()), Some(k));
            }
        }
    });
}

fn branches(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let n = |k: usize| v.tree.counts.get(k).map_or(0, |c| c.0);
    let words = if v.tree.trunk.tag.starts_with("Merging") { v.tree.trunk.tag.clone() } else { String::new() };
    let place = block(ui, r, "Game", &words, Page::Game, shown);
    let (top, rest) = under(place, 3.9);
    let all = [(n(0) + n(1), "To merge", false), (n(2), "Committed", false), (n(4), "Left, not merged", true), (n(5), "New to play", false)];
    figures(ui.painter(), top, all.map(|(n, word, look_at)| (n.to_string(), word, some(n, look_at))));
    rows(ui, rest, |ui| {
        let all = v.tree.knots.iter().filter(|k| k.front).take(room(rest));
        let wide = whens(ui.painter(), all.clone().map(|k| k.row.when.as_str()));
        for k in all {
            let (_, seen) = row(ui, (&k.row.when, wide), &k.features.join(", "), &k.row.who, 0.0);
            if seen.on_hover_ui(|ui| tip(ui, &k.row.whole)).clicked() {
                (shown.page, shown.branch) = (Page::Game, Some(k.id.clone()));
            }
        }
    });
}

fn issues(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let c = v.counts;
    let place = block(ui, r, "Issues", &format!("{} fixed today", c.fixed), Page::Issues, shown);
    let (top, rest) = under(place, 3.9);
    let all = [(c.hand, "In hand", false), (c.open, "Open", false), (c.review, "To review", true), (c.confirm, "Bugs to confirm", true)];
    figures(ui.painter(), top, all.map(|(n, word, look_at)| (n.to_string(), word, some(n, look_at))));
    let mut open: Vec<_> = v.tickets.iter().filter(|t| [State::Hand, State::Open].contains(&t.issue.state)).collect();
    open.sort_by_key(|t| (t.issue.state != State::Hand, -t.issue.last));
    rows(ui, rest, |ui| {
        for t in open.into_iter().take(room(rest)) {
            let (r, seen) = row(ui, ("", 1.4), "", &format!("{}. {}", t.issue.n, t.issue.title), 5.0);
            let (word, colour) = if t.issue.state == State::Hand { ("In hand", look::AMBER) } else { ("Open", look::SECOND) };
            ui.painter().text(r.right_top(), Align2::RIGHT_TOP, word, look::read(0.95), colour);
            if seen.clicked() {
                super::issues::show(shown, v, t.issue.n);
            }
        }
    });
}
