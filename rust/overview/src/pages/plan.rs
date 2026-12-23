//! The plan: its phases as a list, the one opened with its steps, what it brings, what came of it, what is left. The first dial, finished, by the menu.
use egui::{Align2, Rect, Sense, Stroke, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::Shown;
use crate::clock::Clock;
use crate::gate;
use crate::parts::{Shape, bar, columns, dropdown, heading, laid, lit, none, row, say, scrolled, square, step, tone, under};
use crate::read::record::At;
use crate::read::told::{Dial, Phase};
use crate::view::View;

pub fn draw(ui: &mut Ui, r: Rect, v: &View, shown: &mut Shown) {
    // (What the plan brought a player is a line more of its menu.)
    let names: Vec<String> = v.told.dials.iter().map(|d| d.name.clone()).chain(["New for a player".to_string()]).collect();
    if shown.dial >= names.len() {
        shown.dial = 0;
    }
    let Some(d) = v.told.dials.get(shown.dial) else {
        return news(ui, r, v, &names, shown);
    };
    let [left, middle, right] = columns(r, [40.0, 38.0, 38.0], 2.2);
    let (menu, list) = under(left, 2.8);
    let was = shown.dial;
    dropdown(ui, Rect::from_min_size(menu.min, vec2(16.0, 2.0) * UNIT), "dial", &names, &mut shown.dial);
    if shown.dial != was {
        shown.phase = None;
    }
    whole(ui, menu, d);
    let hand = d.phases.iter().position(|p| p.at() == At::Now).unwrap_or(0);
    let opened = shown.phase.filter(|k| *k < d.phases.len()).unwrap_or(hand);
    scrolled(ui, list, "phases", |ui| {
        for (k, p) in d.phases.iter().enumerate() {
            if phase(ui, p, k == opened).clicked() {
                shown.phase = Some(k);
            }
        }
    });
    let Some(p) = d.phases.get(opened) else { return };
    about(ui, middle, p);
    came(ui, right, (p, opened), d, v.clock);
}

/// What is new for a player, in plain words, the newest first.
fn news(ui: &mut Ui, r: Rect, v: &View, names: &[String], shown: &mut Shown) {
    let (menu, list) = under(r, 2.8);
    dropdown(ui, Rect::from_min_size(menu.min, vec2(16.0, 2.0) * UNIT), "dial", names, &mut shown.dial);
    let [list, _] = columns(list, [76.0, 40.0], 2.2);
    scrolled(ui, list, "news", |ui| {
        if v.news.is_empty() {
            none(ui, "Nothing was told yet.");
        }
        for n in &v.news {
            row(ui, n, Shape { when: 6.0, end: 0.0, rows: 4 }, false);
        }
    });
}

fn number(p: &Phase) -> String {
    if p.label.is_empty() { p.n.to_string() } else { p.label.clone() }
}
fn hours(p: &Phase) -> String {
    match (p.took, p.hours) {
        (Some(t), _) => format!("took {t} h"),
        (None, Some((lo, hi))) => format!("{}{lo} to {hi} h", if p.at() == At::Done { "guessed " } else { "" }),
        _ => "Not yet".into(),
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

fn whole(ui: &Ui, r: Rect, d: &Dial) {
    let hours = d.phases.iter().filter(|p| p.at() != At::Done).filter_map(|p| p.hours.map(|h| (h, 1.0 - p.part())));
    let left = hours.fold((0.0, 0.0), |a, ((lo, hi), part)| (a.0 + lo as f32 * part, a.1 + hi as f32 * part));
    let words = if left.1 > 0.0 { format!("{:.0} %, some {:.0} to {:.0} h left", 100.0 * d.part(), left.0, left.1) } else { format!("{:.0} %", 100.0 * d.part()) };
    ui.painter().text(pos2(r.right(), r.top() + 0.95 * UNIT), Align2::RIGHT_CENTER, words, look::read(1.0), look::TEXT);
}

fn phase(ui: &mut Ui, p: &Phase, on: bool) -> egui::Response {
    let width = ui.available_width() - 0.6 * UNIT;
    let (r, seen) = ui.allocate_exact_size(vec2(width, 4.1 * UNIT), Sense::click());
    let seen = seen.on_hover_cursor(egui::CursorIcon::PointingHand);
    let at = p.at();
    let p2 = ui.painter();
    if on || seen.hovered() {
        p2.rect_filled(r, 0.0, look::faded(look::LINE, if on { 0.2 } else { 0.08 }));
    }
    if on {
        p2.rect_filled(Rect::from_min_size(r.min, vec2(0.25 * UNIT, r.height())), 0.0, look::CYAN);
    }
    let x = r.left() + 0.9 * UNIT;
    square(p2, pos2(x + 0.3 * UNIT, r.top() + 1.15 * UNIT), at);
    p2.text(pos2(x + 1.1 * UNIT, r.top() + 0.5 * UNIT), Align2::LEFT_TOP, number(p), look::strong(1.1), look::SECOND);
    p2.text(pos2(x + 4.6 * UNIT, r.top() + 0.5 * UNIT), Align2::LEFT_TOP, &p.name, look::strong(1.15), if at == At::Ahead { look::TEXT } else { look::WHITE });
    let state = match at {
        At::Done => "Done",
        At::Now => "In hand",
        At::Ahead => "Ahead",
    };
    let end = r.right() - 0.6 * UNIT;
    p2.text(pos2(end, r.top() + 0.5 * UNIT), Align2::RIGHT_TOP, state, look::strong(1.0), tone(at));
    p2.text(pos2(end, r.top() + 2.05 * UNIT), Align2::RIGHT_TOP, hours(p), look::read(0.9), look::SECOND);
    p2.text(pos2(x + 4.6 * UNIT, r.top() + 2.05 * UNIT), Align2::LEFT_TOP, count(p), look::read(0.9), look::SECOND);
    bar(
        p2,
        Rect::from_min_size(pos2(x + 15.0 * UNIT, r.top() + 2.45 * UNIT), vec2(end - x - 23.5 * UNIT, 0.42 * UNIT)),
        lit(p.part()),
        if at == At::Done { look::GREEN } else { look::AMBER },
    );
    p2.hline(r.x_range(), r.bottom(), Stroke::new(1.0, look::faded(look::LINE, 0.25)));
    seen
}

fn about(ui: &mut Ui, r: Rect, p: &Phase) {
    let title = laid(ui.painter(), &p.name, look::titled(1.35), look::WHITE, r.width(), 2);
    let mut y = r.top() + say(ui.painter(), r.min, title) + 0.4 * UNIT;
    let plain = laid(ui.painter(), &p.plain, look::read(1.1), look::TEXT, r.width(), 4);
    y += say(ui.painter(), pos2(r.left(), y), plain) + 1.1 * UNIT;
    let place = heading(ui, Rect::from_min_max(pos2(r.left(), y), r.max), "Its steps");
    scrolled(ui, place, "steps", |ui| {
        if p.steps.is_empty() {
            none(ui, "None told yet.");
        }
        for s in &p.steps {
            step(ui, place.width() - 0.8 * UNIT, &s.name, s.at, 3, 1.05);
            if s.at == At::Now && !s.note.is_empty() {
                let words = laid(ui.painter(), &s.note, look::read(0.95), look::AMBER, place.width() - 2.4 * UNIT, 3);
                let (at, _) = ui.allocate_exact_size(vec2(place.width() - 0.8 * UNIT, words.size().y + 0.4 * UNIT), Sense::hover());
                say(ui.painter(), at.min + vec2(1.1 * UNIT, 0.0), words);
            }
            ui.add_space(0.25 * UNIT);
        }
    });
}

fn came(ui: &mut Ui, r: Rect, (p, opened): (&Phase, usize), d: &Dial, clock: Clock) {
    // (The gate of nine chevrons is the plan's of nine phases: the first dial's parts of the ninth stand in the list alone.)
    let mains: Vec<At> = (1..=9).map(|n| d.phases.iter().find(|p| p.n == n && p.label.is_empty()).map_or(At::Ahead, Phase::at)).collect();
    let side = 15.0 * UNIT;
    let (top, rest) = under(r, 16.4);
    let middle = pos2(top.right() - side / 2.0, top.top() + side / 2.0);
    gate::draw(ui.painter(), middle, side / 2.0, &mains, Some(opened));
    ui.painter().text(middle, Align2::CENTER_CENTER, number(p), look::titled(2.4), look::WHITE);
    let facts = Rect::from_min_max(top.min, pos2(top.right() - side - 1.2 * UNIT, top.bottom()));
    let mut y = facts.top();
    let mut fact = |name: &str, figure: String| {
        ui.painter().text(pos2(facts.left(), y), Align2::LEFT_TOP, name, look::read(0.9), look::SECOND);
        ui.painter().text(pos2(facts.left(), y + 1.15 * UNIT), Align2::LEFT_TOP, figure, look::strong(1.25), look::WHITE);
        y += 3.3 * UNIT;
    };
    fact(
        if p.took.is_some() { "Time it took" } else { "Hours guessed" },
        match (p.took, p.hours) {
            (Some(t), _) => format!("{t} h"),
            (None, Some((lo, hi))) => format!("{lo} to {hi} h"),
            _ => "Not yet".into(),
        },
    );
    if let Some(at) = p.began {
        fact("Begun", format!("{}, {}", clock.day(at), clock.hour(at)));
    }
    if let Some(at) = p.ended {
        fact("Ended", format!("{}, {}", clock.day(at), clock.hour(at)));
    }
    let parts = [("What it brings", &p.brings, look::SECOND), ("What came of it", &p.results, look::GREEN), ("Left, or to watch", &p.left, look::AMBER)];
    scrolled(ui, rest, "came", |ui| {
        let width = ui.available_width() - 0.8 * UNIT;
        for (name, lines, colour) in parts.into_iter().filter(|x| !x.1.is_empty()) {
            look::heading(ui, name);
            ui.add_space(0.3 * UNIT);
            for l in lines {
                let words = laid(ui.painter(), l, look::read(1.0), look::TEXT, width - 1.1 * UNIT, 4);
                let (at, _) = ui.allocate_exact_size(vec2(width, words.size().y + 0.35 * UNIT), Sense::hover());
                ui.painter().rect_filled(Rect::from_center_size(at.min + vec2(0.35, 0.65) * UNIT, vec2(0.3, 0.3) * UNIT), 0.0, colour);
                say(ui.painter(), at.min + vec2(1.1 * UNIT, 0.0), words);
            }
            ui.add_space(0.8 * UNIT);
        }
    });
}
