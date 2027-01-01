//! The sessions (the owner, 2026-12-24: "rethink/improve the sessions tab fully"): all of them at the left, by name, so that none ever moves; the one picked at
//! the right in full: what it is at or asks, its day, its steps, its plans and tickets, what it last answered, what it committed.
use egui::emath::GuiRounding as _;
use egui::text::LayoutJob;
use egui::{Align2, Color32, Key, Painter, Rect, Response, Sense, Shape, Stroke, StrokeKind, TextFormat, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::home::figures;
use super::issues;
use super::{Asked, Page, Shown, jobs, openers, order, turns};
use crate::clock::{HOUR, ago, left, now, since};
use crate::parts::{self, clicked, columns, counting, heading, laid, none, over, pointed, say, scrolled, step, step_bits, steps, tip, under};
use crate::read::sessions::unlinked;
use crate::view::order::Stands;
use crate::view::sessions::{Day, How, One, To};
use crate::view::{Row, View};

/// A line of the list; what a session is at, in its page's place for it; its day: units.
const HIGH: f32 = 3.62;
const BAND: f32 = 5.4;
const DAY: f32 = 11.4;

pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    let [list, one] = columns(r, [43.0, 58.0], 4.4);
    ui.painter().vline(one.left() - 2.2 * UNIT, r.y_range(), Stroke::new(1.0, look::faded(look::LINE, 0.5)));
    if v.sessions.is_empty() {
        let place = heading(ui, list, "Sessions");
        ui.scope_builder(egui::UiBuilder::new().max_rect(place), |ui| none(ui, "No session yet."));
        return;
    }
    // (By name, or in the owner's order.)
    let ranked = order::places(v);
    let ordered = shown.ordered && !ranked.is_empty();
    let all: Vec<&One> = if ordered { ranked.iter().map(|p| p.1).collect() } else { v.sessions.iter().collect() };
    let mut at = all.iter().position(|s| shown.session.as_ref() == Some(&s.id)).unwrap_or_else(|| first(&all));
    let before = at;
    ui.input(|i| {
        for (key, by) in [(Key::ArrowUp, -1), (Key::ArrowDown, 1)] {
            if i.key_pressed(key) {
                at = at.saturating_add_signed(by).min(all.len() - 1);
            }
        }
    });
    let by_key = at != before;
    let of = |how: &[How]| v.sessions.iter().filter(|s| how.contains(&s.how)).count();
    let words = if ordered { order::words(v) } else { format!("{} at work, {} stopped with steps left", of(&[How::Turn, How::Line, How::Work]), of(&[How::Stopped])) };
    ui.painter().text(list.right_top() + vec2(-0.6, 0.1) * UNIT, Align2::RIGHT_TOP, words, look::read(1.0), look::TEXT);
    let place = heading(ui, list, "Sessions");
    if !ranked.is_empty() {
        let beside = Rect::from_min_size(list.min + vec2(9.0, -0.2) * UNIT, vec2(16.0, 1.8) * UNIT);
        ui.scope_builder(egui::UiBuilder::new().max_rect(beside).layout(egui::Layout::left_to_right(egui::Align::Min)), |ui| {
            ui.spacing_mut().item_spacing.x = 0.25 * UNIT;
            for (name, on, about) in [("By name", false, "Always in the same place."), ("Your order", true, "Who goes on first when the plan has not enough for all: drag one to move it.")] {
                if turns::choice(ui, name, shown.ordered == on, about) {
                    shown.ordered = on;
                }
            }
        });
    }
    scrolled(ui, place, if ordered { "sessions in order" } else { "sessions" }, |ui| {
        ui.spacing_mut().item_spacing.y = 0.0;
        let (mut rows, mut held, mut n) = (Vec::new(), None, 0);
        for (k, s) in all.iter().enumerate() {
            let whole = ui.available_rect_before_wrap();
            let seen = if ordered { ui.horizontal(|ui| { ui.add_space(order::ROOM * UNIT); line(ui, s, k == at) }).inner } else { line(ui, s, k == at) };
            if ordered {
                let r = Rect::from_min_max(pos2(whole.left(), seen.rect.top()), seen.rect.max);
                let stands = ranked[k].0.stands;
                n += usize::from(stands != Stands::Always);
                order::number(ui, r, n, ranked[k].0, order::counts(v));
                rows.push(r);
                let hold = (stands != Stands::Always).then(|| order::hold(&seen));
                held = held.or(hold.filter(|h| h.dragged() || h.drag_stopped()).map(|h| (k, h)));
            }
            if seen.clicked() {
                at = k;
            }
            if by_key && k == at {
                seen.scroll_to_me(None);
            }
        }
        if let Some((from, seen)) = held {
            order::carried(ui, &ranked, &rows, from, &seen, shown);
        }
    });
    // (The one shown first is picked as if it was clicked: it stays, whatever the others do.)
    shown.session = Some(all[at].id.clone());
    ui.push_id(&all[at].id, |ui| page(ui, one, v, all[at], shown));
}

/// The one that asks something, else one at work.
fn first(all: &[&One]) -> usize {
    [How::Asks, How::Turn, How::Work, How::Line].iter().find_map(|h| all.iter().position(|s| s.how == *h)).unwrap_or(0)
}

fn tone(how: How) -> Color32 {
    match how {
        How::Asks | How::Turn | How::Line => look::AMBER,
        How::Work => look::CYAN,
        How::Stopped | How::Quiet => look::SECOND,
    }
}

/// How it is, as an icon: what its turn does, else a word to answer, an hourglass, a lamp lit, two bars, a tick.
fn icon(p: &Painter, s: &One, c: egui::Pos2, size: f32) {
    let at = |x: f32, y: f32| c + size * vec2(x, y);
    let (colour, pen) = (tone(s.how), Stroke::new(1.5, tone(s.how)));
    match s.how {
        How::Asks => {
            p.add(Shape::closed_line([[-1.0, -0.85], [1.0, -0.85], [1.0, 0.5], [0.0, 0.5], [-0.5, 1.0], [-0.5, 0.5], [-1.0, 0.5]].map(|[x, y]| at(x, y)).to_vec(), pen));
            p.text(at(0.0, -0.17), Align2::CENTER_CENTER, "?", look::strong(1.15 * size / UNIT), colour);
        }
        How::Turn => {
            if let Some(t) = &s.turn {
                jobs::icon(p, t.job, c, size, false);
            }
        }
        How::Line => {
            p.add(Shape::closed_line([[-0.65, -0.9], [0.65, -0.9], [-0.65, 0.9], [0.65, 0.9]].map(|[x, y]| at(x, y)).to_vec(), pen));
            p.add(Shape::convex_polygon(vec![at(-0.5, 0.9), at(0.5, 0.9), at(0.0, 0.3)], colour, Stroke::NONE));
        }
        How::Work => {
            p.circle_stroke(c, 0.8 * size, pen);
            p.circle_filled(c, 0.42 * size, colour);
        }
        How::Stopped => {
            for x in [-0.5, 0.18] {
                // (On whole pixels, both as wide.)
                let ppp = p.pixels_per_point();
                p.rect_filled(Rect::from_min_size(at(x, -0.65).round_to_pixels(ppp), (size * vec2(0.32, 1.3)).round_to_pixels(ppp)), 0.0, colour);
            }
        }
        How::Quiet => {
            p.add(Shape::line(vec![at(-0.7, 0.05), at(-0.2, 0.55), at(0.75, -0.55)], pen));
        }
    }
}

/// A session of the list: its icon, its name over what it is at; at the right how it is, and its steps, a piece each.
fn line(ui: &mut Ui, s: &One, on: bool) -> Response {
    let (r, seen) = clicked(ui, HIGH, on);
    let p = ui.painter();
    let quiet = s.how == How::Quiet;
    icon(p, s, pos2(r.left() + 0.8 * UNIT, r.center().y), 0.72 * UNIT);
    let (x, far) = (r.left() + 2.5 * UNIT, 13.4 * UNIT);
    let words = r.right() - x - far - 1.0 * UNIT;
    say(p, pos2(x, r.top()), laid(p, &s.title, look::strong(1.08), if quiet { look::TEXT } else { look::WHITE }, words, 1));
    let low = r.top() + 1.36 * UNIT;
    say(p, pos2(x, low), laid(p, &s.now, look::read(0.98), look::SECOND, if s.list.is_empty() || quiet { r.right() - x } else { words }, 1));
    if quiet {
        p.text(r.right_top(), Align2::RIGHT_TOP, &s.tag, look::read(0.95), look::SECOND);
        return seen;
    }
    let from = r.right() - far;
    say(p, pos2(from, r.top()), laid(p, &s.tag, look::read(0.95), tone(s.how), 9.4 * UNIT, 1));
    if !s.list.is_empty() {
        p.text(r.right_top(), Align2::RIGHT_TOP, format!("{} of {}", s.done, s.list.len()), look::strong(0.95), look::WHITE);
        let bar = Rect::from_min_size(pos2(from, low + 0.42 * UNIT), vec2(far, 0.45 * UNIT));
        steps(p, bar, s.done, s.list.len());
        if on {
            // (The pieces ahead are of the colour the picked line is lit with: darker there.)
            let ahead = bar.left() + bar.width() * s.done as f32 / s.list.len() as f32;
            p.rect_filled(Rect::from_min_max(pos2(ahead, bar.top()), bar.max), 0.0, look::faded(look::GROUND, 0.6));
        }
        let bits = step_bits(bar, s.list.iter().map(|s| (s.text.as_str(), s.at)));
        return pointed(ui, seen, &bits, "");
    }
    seen
}

fn page(ui: &mut Ui, r: Rect, v: &View, s: &One, shown: &mut Shown) {
    let (top, rest) = under(r, 3.1);
    let p = ui.painter();
    say(p, top.min - vec2(0.0, 0.35 * UNIT), laid(p, &s.title, look::strong(1.7), look::WHITE, top.width() - 4.0 * UNIT, 1));
    let side = openers::SIDE * UNIT;
    let place = Rect::from_center_size(pos2(top.right() - side, top.top() + 0.75 * UNIT), vec2(side, side));
    if openers::clicked(ui, place, "Open in Claude", false, |p, pen| window(p, place.center(), 0.4 * side, pen)) {
        shown.asked.push(Asked::Session(s.id.clone()));
    }
    let (place, rest) = under(rest, BAND);
    band(ui, place, s, v);
    let (_, rest) = under(rest, 1.3);
    let (place, rest) = under(rest, DAY);
    today(ui, place, &s.day);
    let (_, rest) = under(rest, 1.3);
    let [near, far] = columns(rest, [25.0, 31.0], 2.4);

    // (As much room as its steps take, the rest for what it works on.)
    let long = if s.work.is_empty() { near.height() / UNIT } else { (2.4 + 1.75 * s.list.len() as f32 + 1.2).clamp(6.0, 0.6 * near.height() / UNIT) };
    let (place, below) = under(near, long);
    let place = heading(ui, place, &if s.list.is_empty() { "Steps".into() } else { format!("Steps, {} of {}", s.done, s.list.len()) });
    scrolled(ui, place, "steps", |ui| {
        if s.list.is_empty() {
            none(ui, "It keeps no list.");
        }
        let wide = ui.available_width() - 0.8 * UNIT;
        for one in &s.list {
            step(ui, wide, &one.text, one.at, 2, 1.0);
        }
    });
    if !s.work.is_empty() {
        let place = heading(ui, below, "Its work");
        scrolled(ui, place, "work", |ui| {
            for (row, to) in &s.work {
                go(ui, row, to, v, shown);
            }
        });
    }

    let (place, below) = under(far, if s.lately.is_empty() { far.height() / UNIT } else { 0.62 * far.height() / UNIT });
    answer(ui, place, s);
    if !s.lately.is_empty() {
        let place = heading(ui, Rect::from_min_max(below.min + vec2(0.0, 1.0 * UNIT), below.max), "Lately");
        scrolled(ui, place, "lately", |ui| {
            for (row, to) in &s.lately {
                go(ui, row, to, v, shown);
            }
        });
    }
}

/// A window, an arrow out of it.
fn window(p: &Painter, c: egui::Pos2, size: f32, pen: Stroke) {
    let at = |x: f32, y: f32| c + size * vec2(x, y);
    p.add(Shape::line(vec![at(0.0, -0.75), at(-0.95, -0.75), at(-0.95, 0.95), at(0.75, 0.95), at(0.75, 0.0)], pen));
    p.line_segment([at(-0.2, 0.2), at(0.95, -0.95)], Stroke::new(pen.width, look::AMBER));
    p.add(Shape::line(vec![at(0.35, -0.95), at(0.95, -0.95), at(0.95, -0.35)], Stroke::new(pen.width, look::AMBER)));
}

/// What it is at, or asks: always in the same place and room.
fn band(ui: &mut Ui, r: Rect, s: &One, v: &View) {
    if let Some(t) = s.turn.as_ref().filter(|_| s.how == How::Turn) {
        return turns::slot(ui, r, 0, Some(t), v);
    }
    let p = ui.painter();
    let asks = s.how == How::Asks;
    let edge = if asks { Stroke::new(2.0, look::AMBER) } else { Stroke::new(1.0, look::faded(tone(s.how), 0.55)) };
    p.rect_filled(r, 0.0, look::faded(look::DEEP, if matches!(s.how, How::Stopped | How::Quiet) { 0.25 } else { 0.6 }));
    p.rect_stroke(r, 0.0, edge, StrokeKind::Inside);
    let inside = r.shrink2(vec2(1.3, 0.8) * UNIT);
    icon(p, s, pos2(inside.left() + 0.95 * UNIT, inside.center().y), 0.95 * UNIT);
    let left_at = inside.left() + 3.0 * UNIT;
    let words = inside.right() - left_at - 9.0 * UNIT;
    // (What it asks may take two lines; the rest is under the mouse.)
    let first = laid(p, if s.now.is_empty() { "Nothing told of what it does" } else { &s.now }, look::strong(1.12), look::WHITE, words, if asks { 2 } else { 1 });
    let under = match (&s.line, &s.ask) {
        (Some(l), _) if s.how == How::Line => format!("{}, {} in line", s.tag, nth(&l.when)),
        (_, Some(a)) if asks => if a.answers.is_empty() { s.tag.clone() } else { a.answers.join("  /  ") },
        _ if s.how == How::Quiet => "All its steps are done".into(),
        _ => s.tag.clone(),
    };
    let under = laid(p, &under, look::read(1.0), tone(s.how), words, 1);
    let mut y = inside.center().y - (first.size().y + under.size().y + 0.3 * UNIT) / 2.0;
    let top = y;
    y += say(p, pos2(left_at, y), first) + 0.3 * UNIT;
    say(p, pos2(left_at, y), under);
    match (&s.line, &s.ask) {
        (Some(l), _) if s.how == How::Line => {
            if let Some(at) = l.since {
                counting(p, pos2(inside.right(), top), &since(at, now()), look::strong(1.12), look::WHITE);
            }
            if let Some(at) = l.starts {
                p.text(pos2(inside.right(), y), Align2::RIGHT_TOP, left(at - now()), look::read(1.0), look::SECOND);
            }
        }
        (_, Some(a)) if asks => {
            p.text(pos2(inside.right(), top), Align2::RIGHT_TOP, ago(now() - a.at), look::read(1.0), look::SECOND);
        }
        _ => {}
    }
    let seen = ui.interact(r, ui.scope_id().with("band"), Sense::hover());
    if let Some(l) = s.line.as_ref().filter(|_| s.how == How::Line) {
        seen.on_hover_ui(|ui| over(ui, &l.tip));
        return;
    }
    let more = match (&s.line, &s.ask) {
        (_, Some(a)) if asks => format!("{}\n\n{}", a.text, a.answers.join("  /  ")),
        _ => s.now.clone(),
    };
    if !more.trim().is_empty() {
        seen.on_hover_ui(|ui| tip(ui, more.trim()));
    }
}
fn nth(n: &str) -> String {
    match n {
        "1" => "1st".into(),
        "2" => "2nd".into(),
        "3" => "3rd".into(),
        n => format!("{n}th"),
    }
}

/// Its day in figures, and by the hour: what it wrote over when it had the computer, and when it waited for it.
fn today(ui: &mut Ui, r: Rect, d: &Day) {
    let place = heading(ui, r, "Today");
    let (top, rest) = under(place, 3.7);
    let colour = |k: usize| if k == 0 && d.figures[0].1.contains("failed") { look::AMBER } else { look::WHITE };
    figures(ui.painter(), top, std::array::from_fn::<_, 4, _>(|k| (d.figures[k].0.clone(), d.figures[k].1.as_str(), colour(k))));
    // (Six hours at least, or its first minutes would fill it.)
    let till = d.now.max(d.from + 6 * HOUR);
    let x = |at: i64| rest.left() + rest.width() * ((at - d.from) as f32 / (till - d.from) as f32).clamp(0.0, 1.0);
    let (bars, lane) = (rest.top() + 2.7 * UNIT, rest.top() + 3.0 * UNIT);
    let p = ui.painter();
    p.hline(rest.x_range(), bars, Stroke::new(1.0, look::faded(look::LINE, 0.4)));
    p.rect_filled(Rect::from_min_max(pos2(rest.left(), lane), pos2(rest.right(), lane + 0.7 * UNIT)), 0.0, look::faded(look::DEEP, 0.6));
    let most = d.hours.iter().map(|h| h.1).max().unwrap_or(0).max(1) as f32;
    for (at, wrote) in &d.hours {
        let one = Rect::from_min_max(pos2(x(*at) + 1.0, bars - 2.5 * UNIT * *wrote as f32 / most), pos2(x(at + HOUR) - 1.0, bars));
        p.rect_filled(one, 0.0, look::faded(look::LINE, 0.75));
    }
    for t in &d.turns {
        let part = |a: i64, b: i64, least: f32| Rect::from_min_max(pos2(x(a), lane), pos2(x(b).max(x(a) + least), lane + 0.7 * UNIT));
        p.rect_filled(part(t.asked, t.from, 0.0), 0.0, look::faded(look::AMBER, 0.22));
        p.rect_filled(part(t.from, t.to, 1.5), 0.0, if t.good { look::AMBER } else { look::WHITE });
    }
    let each = if till - d.from > 12 * HOUR { 3 } else { 1 };
    for k in (0..=(till - d.from) / HOUR).step_by(each) {
        let to = pos2(x(d.from + k * HOUR), lane + 0.85 * UNIT);
        let side = if k == 0 { Align2::LEFT_TOP } else if to.x > rest.right() - UNIT { Align2::RIGHT_TOP } else { Align2::CENTER_TOP };
        p.text(to, side, format!("{k:02}"), look::read(0.85), look::SECOND);
    }
    let seen = ui.interact(Rect::from_min_max(rest.min, pos2(rest.right(), lane + 0.9 * UNIT)), ui.scope_id().with("day"), Sense::hover());
    let Some(at) = seen.hover_pos() else { return };
    let words = if at.y >= lane - 0.15 * UNIT {
        if let Some(ran) = d.turns.iter().rev().find(|t| at.x >= x(t.from) - 2.0 && at.x <= x(t.to) + 2.0) {
            seen.on_hover_ui_at_pointer(|ui| over(ui, &ran.tip));
            return;
        }
        d.turns.iter().rev().find(|t| at.x >= x(t.asked) && at.x <= x(t.from)).map(|t| format!("Waited {} in line", crate::clock::took(t.from - t.asked)))
    } else {
        let hour = |h: &&(i64, i64)| at.x >= x(h.0) && at.x < x(h.0 + HOUR);
        d.hours.iter().find(hour).map(|h| format!("{} tokens written from {:02} to {:02} h", crate::view::tokens::count(h.1), (h.0 - d.from) / HOUR, (h.0 - d.from) / HOUR + 1))
    };
    if let Some(words) = words {
        seen.on_hover_ui_at_pointer(|ui| tip(ui, &words));
    }
}

/// What the owner last told it, then its last answer.
fn answer(ui: &mut Ui, r: Rect, s: &One) {
    let place = heading(ui, r, "What it last answered");
    if let Some((at, _)) = &s.said {
        ui.painter().text(r.right_top() + vec2(-0.6, 0.1) * UNIT, Align2::RIGHT_TOP, ago(now() - at), look::read(1.0), look::SECOND);
    }
    scrolled(ui, place, "answer", |ui| {
        let wide = ui.available_width() - 1.0 * UNIT;
        if let Some((at, text)) = &s.told {
            let p = ui.painter();
            let who = laid(p, &format!("You, {}", ago(now() - at)), look::strong(0.95), look::LIME, wide, 1);
            let words = laid(p, text, look::read(1.0), look::TEXT, wide - 1.6 * UNIT, 3);
            let cut = words.elided;
            let (one, seen) = ui.allocate_exact_size(vec2(wide, who.size().y + words.size().y + 1.0 * UNIT), Sense::hover());
            let p = ui.painter();
            p.rect_filled(one, 0.0, look::faded(look::LINE, 0.1));
            p.rect_filled(Rect::from_min_size(one.min, vec2(0.2 * UNIT, one.height())), 0.0, look::LIME);
            let y = one.top() + 0.5 * UNIT + say(p, one.min + vec2(0.8, 0.5) * UNIT, who);
            say(p, pos2(one.left() + 0.8 * UNIT, y), words);
            if cut {
                seen.on_hover_ui(|ui| tip(ui, text));
            }
            ui.add_space(0.7 * UNIT);
        }
        match &s.said {
            Some((_, text)) => written(ui, text, wide),
            None => none(ui, "Nothing yet."),
        }
    });
}

/// A session's words as it marks them up: its paragraphs, what is in bold, its lists, its tables' cells side by side.
pub fn written(ui: &mut Ui, text: &str, wide: f32) {
    ui.spacing_mut().item_spacing.y = 0.25 * UNIT;
    let mut code = false;
    for raw in text.lines() {
        let l = raw.trim();
        if l.starts_with("```") {
            code = !code;
        } else if l.is_empty() {
            ui.add_space(0.3 * UNIT);
        } else if let Some(cells) = cells(l) {
            if !cells.is_empty() {
                let each = wide / cells.len() as f32;
                let p = ui.painter();
                let all: Vec<_> = cells.iter().map(|c| p.layout_job(job(c, false, each - 0.6 * UNIT))).collect();
                let high = all.iter().map(|g| g.size().y).fold(0.0, f32::max);
                let (r, _) = ui.allocate_exact_size(vec2(wide, high + 0.35 * UNIT), Sense::hover());
                for (k, g) in all.into_iter().enumerate() {
                    ui.painter().galley(r.min + vec2(k as f32 * each, 0.0), g, look::TEXT);
                }
                ui.painter().hline(r.x_range(), r.bottom(), Stroke::new(1.0, look::faded(look::LINE, 0.25)));
            }
        } else {
            let head = !code && l.starts_with('#');
            let l = if head { l.trim_start_matches('#').trim() } else { l };
            let item = (!code).then(|| l.strip_prefix("- ").or_else(|| l.strip_prefix("* "))).flatten();
            let deep = if item.is_some() { 1.1 + 0.5 * ((raw.len() - raw.trim_start().len()) / 2) as f32 } else { 0.0 } * UNIT;
            let words = ui.painter().layout_job(job(item.unwrap_or(l), head, wide - deep));
            let (r, _) = ui.allocate_exact_size(vec2(wide, words.size().y), Sense::hover());
            if item.is_some() {
                ui.painter().circle_filled(pos2(r.left() + deep - 0.6 * UNIT, r.top() + 0.62 * UNIT), 0.14 * UNIT, look::CYAN);
            }
            ui.painter().galley(r.min + vec2(deep, 0.0), words, look::TEXT);
        }
    }
}
/// The cells of a table's line, none of them where it only parts its head from the rest; no such line, None.
pub fn cells(line: &str) -> Option<Vec<&str>> {
    let inside = line.strip_prefix('|')?.trim_end().trim_end_matches('|');
    let all: Vec<&str> = inside.split('|').map(str::trim).collect();
    Some(if all.iter().all(|c| c.chars().all(|c| "-: ".contains(c))) { Vec::new() } else { all })
}
fn job(line: &str, head: bool, wide: f32) -> LayoutJob {
    let mut out = LayoutJob::default();
    out.wrap.max_width = wide.max(UNIT);
    for (k, part) in unlinked(line).replace('`', "").split("**").enumerate() {
        let bold = head || k % 2 == 1;
        let (font, colour) = if bold { (look::strong(1.0), look::WHITE) } else { (look::read(1.0), look::TEXT) };
        out.append(part, 0.0, TextFormat { font_id: font, color: colour, ..TextFormat::default() });
    }
    out
}

/// A row that opens what it tells of.
fn go(ui: &mut Ui, row: &Row, to: &To, v: &View, shown: &mut Shown) {
    let shape = parts::Shape { when: if row.when.is_empty() { 0.0 } else { 5.9 }, end: 6.2, rows: if row.who.is_empty() { 2 } else { 1 }, pad: 0.0 };
    let seen = parts::row(ui, row, shape, false);
    let seen = if *to == To::Nothing { seen } else { seen.on_hover_cursor(egui::CursorIcon::PointingHand) };
    if !seen.clicked() {
        return;
    }
    match to {
        To::Nothing => {}
        To::Plan(name) => (shown.page, shown.plan, shown.phase) = (Page::Plans, Some(name.clone()), None),
        To::Branch(name) => (shown.page, shown.branch) = (Page::Game, Some(name.clone())),
        To::Ticket(n) => issues::show(shown, v, *n),
    }
}
