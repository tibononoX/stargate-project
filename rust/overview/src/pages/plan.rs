//! One plan opened, or a category: where it stands among the others on top, each a click back; the plan's phases, what is in hand first, and beside them the
//! one picked: what it brings, its steps, what came of it.
use egui::{Align2, Color32, Key, Painter, Pos2, Rect, Response, Sense, Stroke, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::openers::{self, SIDE, pin};
use super::plans::{self, Part, count, dot, hours, lively, number, to_go};
use super::{Asked, Page, Shown};
use crate::clock::Clock;
use crate::parts::{clicked, columns, laid, none, pointed, say, scrolled, square, step, tip, tone, under};
use crate::read::record::At;
use crate::read::told::{Gone, Phase, percent};
use crate::view::{View, first_large};
use crate::view::plans::{Hand, Planned, standing};

/// A phase's name, up to what its page says beside it: "Rays between peaks. Left out, 2026-12-25" is "Rays between peaks".
pub fn brief(name: &str) -> &str {
    let ends = [" (", ": ", "; ", ". "].iter().filter_map(|e| name.match_indices(e).map(|m| m.0).find(|at| name[..*at].contains(' '))).min();
    name[..ends.unwrap_or(name.len())].trim_end_matches(['.', ':'])
}
/// Done on a session's branch, and not in the game yet: said, or the owner would look for it there.
pub fn waits(of: &Planned, one: &Phase) -> bool {
    one.early && one.at() == At::Done && !of.plan.early
}
/// Whether this is not what it was as it was last drawn: its row is then brought in sight.
pub fn turned(ui: &Ui, what: &str, to: String) -> bool {
    let id = ui.scope_id().with(("turned", what));
    ui.data_mut(|d| std::mem::replace(d.get_temp_mut_or_default::<String>(id), to.clone()) != to)
}

/// Where one is: each place before this one, a click away. Gives what is left under it.
fn path(ui: &mut Ui, r: Rect, category: Option<(usize, &str)>, shown: &mut Shown) -> Rect {
    let (top, rest) = under(r, 2.0);
    let mut x = top.left();
    let mut to = None;
    for (at, name) in std::iter::once((None, "All plans")).chain(category.map(|(k, name)| (Some(k), name))) {
        let words = laid(ui.painter(), name, look::strong(1.0), look::CYAN, top.right() - x, 1);
        let place = Rect::from_min_size(pos2(x, top.top()), words.size());
        let seen = ui.interact(place.expand(0.3 * UNIT), ui.scope_id().with(("path", name)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
        let p = ui.painter();
        say(p, place.min, words);
        if seen.hovered() {
            p.hline(place.x_range(), place.bottom(), Stroke::new(1.0, look::CYAN));
        }
        if seen.clicked() {
            to = Some(at);
        }
        let c = pos2(place.right() + 0.95 * UNIT, place.center().y);
        let pen = Stroke::new(1.4, look::SECOND);
        for up in [-1.0, 1.0] {
            p.line_segment([c + vec2(-0.16, 0.32 * up) * UNIT, c + vec2(0.16, 0.0) * UNIT], pen);
        }
        x = place.right() + 1.9 * UNIT;
    }
    match to {
        Some(Some(k)) => plans::category(shown, k),
        Some(None) => plans::all(shown),
        None => {}
    }
    rest
}
/// Some words from the top of a place, so many rows of them at most, `gap` units under them; gives what is left under it.
fn put(ui: &Ui, r: Rect, text: &str, (font, colour): (egui::FontId, Color32), rows: usize, gap: f32) -> Rect {
    if text.is_empty() {
        return r;
    }
    let words = laid(ui.painter(), text, font, colour, r.width(), rows);
    let cut = words.elided;
    let high = say(ui.painter(), r.min, words);
    if cut {
        let place = r.with_max_y(r.top() + high);
        ui.interact(place, ui.scope_id().with(("whole", text)), Sense::hover()).on_hover_ui(|ui| tip(ui, text));
    }
    r.with_min_y(r.top() + high + gap * UNIT)
}

/// The head of a category's page: its name, what it is, how far along. Gives the place of its plans.
pub fn category(ui: &mut Ui, r: Rect, of: &Part, shown: &mut Shown) -> Rect {
    let r = path(ui, r, None, shown);
    let r = put(ui, r, &of.name, (look::titled(1.35), look::WHITE), 1, 0.4);
    let Some(c) = of.of else { return r };
    let r = put(ui, r, &c.plain, (look::read(1.0), look::TEXT), 2, 0.4);
    let words = [format!("{} % done", percent(c.part())), count(c), if c.at() == At::Done { String::new() } else { to_go(&hours(c)) }];
    put(ui, r, &words.into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(", "), (look::strong(1.0), tone(c.at())), 1, 1.0)
}

/// A plan whole, `within` its category.
pub fn draw(ui: &mut Ui, r: Rect, v: &View, (k, within): (usize, &Part), one: &Planned, shown: &mut Shown) {
    let r = path(ui, r, within.of.map(|_| (k, within.name.as_str())), shown);
    let phases = &one.plan.phases;
    // (As they are listed: what is in hand, what is left, what is done.)
    let order: Vec<usize> = [At::Now, At::Ahead, At::Done].into_iter().flat_map(|at| (0..phases.len()).filter(move |k| phases[*k].at() == at)).collect();
    let mut at = shown.phase.filter(|k| *k < phases.len()).or(order.first().copied()).unwrap_or(0);
    let by = ui.input(|i| [(Key::ArrowUp, -1), (Key::ArrowDown, 1)].iter().filter(|k| i.key_pressed(k.0)).map(|k| k.1).sum::<isize>());
    if let (true, Some(place)) = (by != 0, order.iter().position(|k| *k == at)) {
        at = order[place.saturating_add_signed(by).min(order.len() - 1)];
    }
    let mut pick = (by != 0).then_some(at);
    let rest = head(ui, r, v, one, &mut pick, shown);
    let [left, right] = columns(rest, [45.0, 55.0], 3.2);
    ui.painter().vline(right.left() - 1.6 * UNIT, rest.y_range(), Stroke::new(1.0, look::faded(look::LINE, 0.4)));
    let turned = turned(ui, "phase", format!("{} {at}", one.plan.name));
    scrolled(ui, left, &format!("phases of {}", one.plan.name), |ui| {
        for (state, name) in [(At::Now, "In hand"), (At::Ahead, "Still ahead"), (At::Done, "Done")] {
            let of: Vec<usize> = order.iter().copied().filter(|k| phases[*k].at() == state).collect();
            group(ui, name, of.len());
            for k in of {
                let seen = phase(ui, &phases[k], one, k == at);
                if k == at && turned {
                    seen.scroll_to_me(None);
                }
                if seen.clicked() {
                    pick = Some(k);
                }
            }
        }
        if phases.is_empty() {
            none(ui, "Its page lists no phase.");
        }
        group(ui, "Moved or dropped", one.plan.gone.len());
        one.plan.gone.iter().for_each(|x| gone(ui, x));
    });
    if let Some(x) = phases.get(at) {
        came(ui, right, one, x, v.clock);
    }
    if let Some(k) = pick {
        plans::open(shown, &one.plan.name, Some(k));
    }
}
/// Its name and its pin, what it is, how far along, whose it is, and a piece a phase, each a click away. Gives what is left under it.
fn head(ui: &mut Ui, r: Rect, v: &View, one: &Planned, pick: &mut Option<usize>, shown: &mut Shown) -> Rect {
    let side = Rect::from_min_size(pos2(r.right() - (SIDE + 0.6) * UNIT, r.top() - 0.3 * UNIT), vec2(SIDE, SIDE) * UNIT);
    let name = if one.pinned { "Take it off the overview" } else { "Pin it to the overview" };
    if openers::clicked(ui, side, name, one.pinned, |g, pen| pin(g, side.center(), 0.38 * SIDE * UNIT, pen, one.pinned)) {
        shown.asked.push(Asked::Pin((!one.pinned).then(|| one.plan.name.clone())));
    }
    let words = r.with_max_x(side.left() - UNIT);
    let words = put(ui, words, &one.plan.name, (look::titled(1.35), look::WHITE), 1, 0.4);
    let words = put(ui, words, &one.plan.line, (look::read(1.0), look::TEXT), 2, 0.1);
    let words = put(ui, words, &one.plan.said, (look::read(0.95), look::SECOND), 1, 0.5);
    let facts = [format!("{} phases done", plans::done(one)), if one.at == At::Done { String::new() } else { to_go(&one.left) }];
    let facts = facts.into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(", ");
    let facts = ui.painter().text(words.min, Align2::LEFT_TOP, facts, look::strong(1.0), tone(one.at));
    let mut x = facts.right() + 2.0 * UNIT;
    for h in &one.hands {
        let Some(end) = hand(ui, pos2(x, facts.top()), r.right(), h) else { break };
        if end.1.clicked() {
            shown.page = Page::Sessions;
            if let Some(s) = v.sessions.iter().find(|s| s.title == h.who) {
                shown.session = Some(s.id.clone());
            }
        }
        x = end.0 + 1.8 * UNIT;
    }
    let along = Rect::from_min_size(pos2(r.left(), facts.bottom() + 0.7 * UNIT), vec2(r.width() - 0.6 * UNIT, 0.6 * UNIT));
    let bits = plans::pieces(ui.painter(), along, &one.plan);
    let seen = ui.interact(along.expand2(vec2(0.0, 0.35 * UNIT)), ui.scope_id().with("its phases"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    if let Some(m) = seen.interact_pointer_pos().filter(|_| seen.clicked()) {
        *pick = (0..bits.len()).min_by(|a, b| bits[*a].0.distance_to_pos(m).total_cmp(&bits[*b].0.distance_to_pos(m)));
    }
    pointed(ui, seen, &bits, "");
    r.with_min_y(along.bottom() + 1.2 * UNIT)
}
/// A session it is given to, and what it does now; a click goes to it. None, where there is no room for it. Where it ends.
fn hand(ui: &Ui, at: Pos2, end: f32, h: &Hand) -> Option<(f32, Response)> {
    let name = laid(ui.painter(), &h.who, look::strong(1.0), if h.at_work() { look::WHITE } else { look::TEXT }, f32::INFINITY, 1);
    let tag = laid(ui.painter(), &h.tag, look::read(0.95), lively(h.at_work()), f32::INFINITY, 1);
    let r = Rect::from_min_size(at, vec2(name.size().x + tag.size().x + 1.5 * UNIT, name.size().y));
    if r.right() > end {
        return None;
    }
    let seen = ui.interact(r.expand(0.3 * UNIT), ui.scope_id().with(("hand", &h.who)), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let p = ui.painter();
    if seen.hovered() {
        p.rect_filled(r.expand(0.3 * UNIT), 0.0, look::faded(look::LINE, 0.12));
    }
    dot(p, pos2(r.left() + 0.28 * UNIT, r.center().y), h.at_work());
    let x = r.left() + 0.9 * UNIT + name.size().x + 0.6 * UNIT;
    say(p, pos2(r.left() + 0.9 * UNIT, r.top()), name);
    say(p, pos2(x, r.top() + 0.03 * UNIT), tag);
    Some((r.right(), seen))
}
fn group(ui: &mut Ui, name: &str, n: usize) {
    if n > 0 {
        let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - 0.6 * UNIT, 2.2 * UNIT), Sense::hover());
        ui.painter().text(r.left_bottom() - vec2(0.0, 0.35 * UNIT), Align2::LEFT_BOTTOM, format!("{name}: {n}"), look::strong(1.0), look::LIME);
    }
}
/// A phase: its name, whose it is where the plan is several sessions', its steps, its hours.
fn phase(ui: &mut Ui, one: &Phase, of: &Planned, on: bool) -> Response {
    let (r, seen) = clicked(ui, 2.3, on);
    let (p, at) = (ui.painter(), one.at());
    square(p, pos2(r.left() + 0.3 * UNIT, r.top() + 0.65 * UNIT), at);
    let label = p.text(pos2(r.left() + 1.1 * UNIT, r.top()), Align2::LEFT_TOP, number(one), look::strong(1.0), look::SECOND);
    let x = (r.left() + 3.8 * UNIT).max(label.right() + 0.6 * UNIT);
    let facts = [if at == At::Now { count(one) } else { String::new() }, if waits(of, one) { "To be merged".into() } else { hours(one) }];
    let facts = facts.into_iter().filter(|w| !w.is_empty()).collect::<Vec<_>>().join(", ");
    let mut end = p.text(r.right_top() + vec2(0.0, 0.1 * UNIT), Align2::RIGHT_TOP, facts, look::read(0.9), look::SECOND).left() - UNIT;
    if of.hands.len() > 1 {
        for (who, now) in of.of(one).take(2) {
            let who = laid(p, who, look::read(0.9), lively(now), 11.0 * UNIT, 1);
            end -= who.size().x;
            say(p, pos2(end, r.top() + 0.1 * UNIT), who);
            end -= UNIT;
        }
    }
    let colour = match at {
        At::Now => look::WHITE,
        At::Ahead => look::TEXT,
        At::Done => look::SECOND,
    };
    say(p, pos2(x, r.top()), laid(p, brief(&one.name), look::strong(1.03), if on { look::WHITE } else { colour }, end - x, 1));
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
    say(p, pos2(x, r.top()), laid(p, brief(&one.name), look::read(0.95), faint, state.left() - x - UNIT, 1));
}

/// All that is known of a phase.
fn came(ui: &mut Ui, r: Rect, of: &Planned, one: &Phase, clock: Clock) {
    // (Each its own list, or one opened stands as far down as the one before it was.)
    scrolled(ui, r, &format!("came {} {}", of.plan.name, one.name), |ui| {
        let width = ui.available_width() - 0.8 * UNIT;
        let words = |ui: &mut Ui, text: &str, font, colour, inset: f32, gap: f32| {
            let words = laid(ui.painter(), text, font, colour, width - inset * UNIT, 60);
            let (at, _) = ui.allocate_exact_size(vec2(width, words.size().y + gap * UNIT), Sense::hover());
            say(ui.painter(), at.min + vec2(inset * UNIT, 0.0), words);
            at.min
        };
        let name = brief(&one.name);
        words(ui, name, look::titled(1.15), look::WHITE, 0.0, 0.4);
        let day = |name: &str, at: Option<i64>| at.map_or(String::new(), |at| format!("{name} {}, {}", clock.day(at), clock.hour(at)));
        let state = if waits(of, one) { "Done, to be merged" } else { standing(one) };
        let facts = [number(one), state.to_string(), count(one), hours(one), day("begun", one.began), day("ended", one.ended)];
        words(ui, &facts.into_iter().filter(|f| !f.is_empty()).collect::<Vec<_>>().join(" \u{b7} "), look::strong(1.0), tone(one.at()), 0.0, 0.3);
        whose(ui, width, of.of(one));
        ui.add_space(0.4 * UNIT);
        let more = one.name[name.len()..].trim_start_matches(['.', ':', ';', ' ']);
        for l in std::iter::once(more).chain(one.plain.lines()).filter(|l| !l.is_empty()) {
            words(ui, &first_large(l), look::read(1.05), look::TEXT, 0.0, 0.5);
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
/// The sessions a phase is given to by its name, a lamp before those on it now.
fn whose<'a>(ui: &mut Ui, width: f32, all: impl Iterator<Item = (&'a str, bool)>) {
    for (who, now) in all {
        let (r, _) = ui.allocate_exact_size(vec2(width, 1.4 * UNIT), Sense::hover());
        let p: &Painter = ui.painter();
        dot(p, pos2(r.left() + 0.28 * UNIT, r.center().y), now);
        p.text(pos2(r.left() + 0.95 * UNIT, r.center().y), Align2::LEFT_CENTER, who, look::read(1.0), lively(now));
    }
}
