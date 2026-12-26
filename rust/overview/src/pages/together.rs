//! How the game ran over a time, the answer first: the owner's own play, the sessions' runs, what changed; then every run, a mark each; then what slows it:
//! how long the frames took, what made some late, which worlds are the slowest, what a frame is made of.
use egui::{Align2, Color32, Painter, Rect, Sense, Stroke, StrokeKind, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::telemetry::{RED, TRENDS, capital, counted, part_of, parts, rates, shares};
use super::{Shown, home::figures, jobs, trends};
use crate::parts::{columns, heading, laid, none, say, scrolled, tip, under};
use crate::view::Job;
use crate::view::runs::{Group, Ran, Runs, named};
use crate::view::trend::changes;

/// The least room a run's mark has, the most, units.
const MARK: [f32; 2] = [0.62, 2.6];

pub fn draw(ui: &mut Ui, r: Rect, of: &Runs, shown: &mut Shown) {
    let p = ui.painter();
    let below = r.top() + say(p, r.min, laid(p, "How the game runs", look::titled(1.3), look::WHITE, r.width(), 1)) + 0.3 * UNIT;
    let told = format!("{} \u{b7} since {} \u{b7} {} in all", counted(of.each.len()), of.since, of.long);
    let below = below + say(p, pos2(r.left(), below), laid(p, &told, look::read(1.0), look::TEXT, r.width(), 1)) + 0.9 * UNIT;
    let (top, rest) = under(Rect::from_min_max(pos2(r.left(), below), r.max), 6.8);
    let [yours, theirs, better] = columns(top, [1.0, 1.0, 1.15], 1.2);
    whose(ui.painter(), yours, "Played by you", Job::Yours, of.whose[0].as_ref());
    whose(ui.painter(), theirs, "Run by the sessions", Job::Copy, of.whose[1].as_ref());
    changed(ui, better, of, shown);
    let (place, rest) = under(under(rest, 1.4).1, 15.0);
    every(ui, place, of, shown);
    let [took, worlds, made] = columns(under(rest, 1.4).1, [1.0; 3], 2.4);
    let place = heading(ui, took, "How long the frames took");
    scrolled(ui, place, "took", |ui| {
        if of.timed == 0 {
            none(ui, "None of these runs tells it.");
        } else {
            shares(ui, &of.all);
        }
        ui.add_space(1.0 * UNIT);
        look::heading(ui, "What made frames late");
        if of.all.causes.is_empty() {
            none(ui, "None over 100 ms.");
        }
        let most = of.all.causes.first().map_or(1, |c| c.1) as f32;
        for (name, n) in &of.all.causes {
            part_of(ui, &capital(named(name)), &n.to_string(), *n as f32 / most, look::AMBER);
        }
    });
    let place = heading(ui, worlds, "Worlds, the slowest first");
    scrolled(ui, place, "worlds", |ui| {
        slowest(&of.worlds).into_iter().for_each(|g| group(ui, g));
        for (name, all) in [("Session by session", &of.people), ("What they ran for", &of.kinds)] {
            ui.add_space(1.0 * UNIT);
            look::heading(ui, name);
            all.iter().for_each(|g| group(ui, g));
        }
    });
    let (card, cpu) = under(made, 0.5 * made.height() / UNIT);
    parts(ui, card.with_max_y(card.bottom() - 1.0 * UNIT), "On the graphics card", &of.all.card);
    parts(ui, cpu, "On the processor", &of.all.cpu);
}

/// By the slowest hundredth of their frames, else by the mean of them; one that tells neither, last.
pub fn slowest(of: &[Group]) -> Vec<&Group> {
    let mut all: Vec<&Group> = of.iter().collect();
    let slow = |g: &Group| g.rates[1].or(g.rates[0]).unwrap_or(f32::MAX);
    all.sort_by(|a, b| slow(a).total_cmp(&slow(b)));
    all
}

fn framed(p: &Painter, r: Rect, over: bool, edge: Color32) -> Rect {
    p.rect_filled(r, 0.0, look::faded(look::DEEP, if over { 1.0 } else { 0.5 }));
    p.rect_stroke(r, 0.0, Stroke::new(1.0, edge), StrokeKind::Inside);
    r.shrink2(vec2(1.2, 0.8) * UNIT)
}
/// The runs of one side: their three rates, how many, how long.
fn whose(p: &Painter, r: Rect, name: &str, job: Job, of: Option<&Group>) {
    let inside = framed(p, r, false, look::faded(if job == Job::Yours { look::AMBER } else { look::LINE }, 0.6));
    jobs::icon(p, job, inside.min + vec2(0.7, 0.65) * UNIT, 0.7 * UNIT, false);
    p.text(inside.min + vec2(2.1 * UNIT, 0.0), Align2::LEFT_TOP, name, look::strong(1.0), if job == Job::Yours { look::AMBER } else { look::CYAN });
    let Some(g) = of else {
        p.text(inside.left_center() + vec2(0.0, 0.6 * UNIT), Align2::LEFT_CENTER, "Not in that time", look::read(1.0), look::SECOND);
        return;
    };
    p.text(inside.right_top(), Align2::RIGHT_TOP, format!("{}, {}", counted(g.runs), g.long), look::read(0.95), look::SECOND);
    rates(p, inside.min + vec2(0.0, 1.65 * UNIT), Align2::LEFT_TOP, g.rates, 1.55);
    p.text(inside.left_bottom(), Align2::LEFT_BOTTOM, "average / 1% low / 0.1% low", look::read(0.9), look::SECOND);
}
/// What the later runs changed on the earlier ones, like for like; a click opens it whole.
fn changed(ui: &mut Ui, r: Rect, of: &Runs, shown: &mut Shown) {
    let seen = ui.interact(r, ui.scope_id().with("trend"), Sense::click()).on_hover_cursor(egui::CursorIcon::PointingHand);
    let (p, t) = (ui.painter(), &of.trend);
    let inside = framed(p, r, seen.hovered(), look::faded(look::LINE, if seen.hovered() { 1.0 } else { 0.6 }));
    p.text(inside.min, Align2::LEFT_TOP, "Now against before", look::strong(1.0), look::CYAN);
    if t.places.is_empty() {
        p.text(inside.left_center() + vec2(0.0, 0.6 * UNIT), Align2::LEFT_CENTER, "No place was run twice alike", look::read(1.0), look::SECOND);
    } else {
        p.text(inside.right_top(), Align2::RIGHT_TOP, format!("{} compared", counted(t.runs)), look::read(0.95), look::SECOND);
        let mut of = changes(t.before, t.after).into_iter().map(trends::changed);
        let all = trends::NAMES.map(|name| {
            let (words, colour) = of.next().unwrap_or_default();
            (words, name, colour)
        });
        figures(p, inside.with_min_y(inside.top() + 1.75 * UNIT), all);
    }
    if seen.clicked() {
        shown.run = Some(TRENDS.into());
    }
}

/// Every run, from the oldest: a bar from its slowest hundredth up to its average, the owner's own in amber; a click opens it.
fn every(ui: &mut Ui, r: Rect, of: &Runs, shown: &mut Shown) {
    let place = heading(ui, r, "Every run, from its 1% low up to its average");
    let p = ui.painter();
    let mut x = r.right();
    for (word, colour) in [("The sessions'", look::LINE), ("Yours", look::AMBER)] {
        x = p.text(pos2(x, r.top() + 0.2 * UNIT), Align2::RIGHT_TOP, word, look::read(0.95), look::SECOND).left() - 0.9 * UNIT;
        p.rect_filled(Rect::from_min_size(pos2(x, r.top() + 0.6 * UNIT), vec2(0.6, 0.6) * UNIT), 0.0, colour);
        x -= 1.2 * UNIT;
    }
    let g = Rect::from_min_max(place.min + vec2(3.0, 0.7) * UNIT, place.max - vec2(0.0, 1.6) * UNIT);
    let mut all: Vec<&Ran> = of.each.iter().collect();
    all.sort_by_key(|r| r.run.at);
    // (Those that fit, the last ones: how many are left out is said.)
    let most = (g.width() / (MARK[0] * UNIT)) as usize;
    let out = all.len().saturating_sub(most.max(1));
    let all = &all[out..];
    let mut rates: Vec<f32> = all.iter().filter_map(|r| r.run.rates()[0]).collect();
    rates.sort_by(f32::total_cmp);
    // (Never so high that one free of any limit flattens the rest: it is cut at the top.)
    let top = (rates.get(rates.len() * 9 / 10).copied().unwrap_or(0.0) * 1.15).max(72.0);
    let y = |rate: f32| g.bottom() - (rate / top).clamp(0.0, 1.0) * g.height();
    for (rate, colour, part) in [(60.0, look::GREEN, 0.6), (30.0, RED, 0.6), (0.0, look::LINE, 0.5)] {
        p.hline(g.x_range(), y(rate), Stroke::new(1.0, look::faded(colour, part)));
        p.text(pos2(g.left() - 0.6 * UNIT, y(rate)), Align2::RIGHT_CENTER, format!("{rate:.0}"), look::read(0.9), look::SECOND);
    }
    let each = (g.width() / all.len().max(1) as f32).min(MARK[1] * UNIT);
    let seen = ui.interact(g, ui.scope_id().with("every"), Sense::click());
    let over = seen.hover_pos().map(|m| ((m.x - g.left()) / each).max(0.0) as usize).filter(|k| *k < all.len());
    let wide = (0.62 * each).clamp(3.0, 0.8 * UNIT);
    for (k, one) in all.iter().enumerate() {
        let (from, [average, low, _]) = (g.left() + k as f32 * each, one.run.rates());
        if over == Some(k) {
            p.rect_filled(Rect::from_min_max(pos2(from, g.top()), pos2(from + each, g.bottom())), 0.0, look::faded(look::LINE, 0.2));
        }
        let Some(average) = average else { continue };
        let colour = if one.job == Job::Yours { look::AMBER } else { look::LINE };
        let bar = Rect::from_center_size(pos2(from + 0.5 * each, 0.0), vec2(wide, 0.0));
        p.rect_filled(Rect::from_min_max(pos2(bar.left(), y(average)), pos2(bar.right(), y(low.unwrap_or(average)))), 0.0, look::faded(colour, 0.45));
        p.rect_filled(Rect::from_min_max(pos2(bar.left(), y(average) - 1.5), pos2(bar.right(), y(average) + 1.5)), 0.0, colour);
    }
    let foot = place.bottom();
    let say = |x: f32, side: Align2, words: &str| p.text(pos2(x, foot), side, words, look::read(0.9), look::SECOND);
    if let (Some(first), Some(last)) = (all.first(), all.last()) {
        let words = if out > 0 { format!("{}, {out} before it left out", first.when) } else { first.when.clone() };
        let from = say(g.left(), Align2::LEFT_BOTTOM, &words);
        let end = g.left() + all.len() as f32 * each;
        if end - from.right() > 6.0 * UNIT {
            say(end, Align2::RIGHT_BOTTOM, &last.when);
        }
    }
    if let Some(one) = over.map(|k| all[k]) {
        if seen.clicked() {
            shown.run = Some(one.run.path.to_string_lossy().into_owned());
        }
        let [average, low, least] = one.run.rates().map(|v| v.map_or("\u{2013}".into(), |v| format!("{v:.0}fps")));
        let words = format!("{}\n{}, {}, {}\n\nAverage {average}\n1% low {low}\n0.1% low {least}", one.place, one.who, one.when, one.long);
        seen.on_hover_cursor(egui::CursorIcon::PointingHand).on_hover_ui_at_pointer(|ui| tip(ui, &words));
    }
}

/// Runs together: whose, their frames a second, how many, how long.
fn group(ui: &mut Ui, g: &Group) {
    let (r, _) = ui.allocate_exact_size(vec2(ui.available_width() - 0.6 * UNIT, 2.9 * UNIT), Sense::hover());
    let (p, mut r) = (ui.painter(), r.shrink2(vec2(0.0, 0.3 * UNIT)));
    let wide = r.x_range();
    if let Some(job) = g.job {
        jobs::before(p, job, r.min, 2.3 * UNIT, false);
        r.min.x += jobs::ROOM * UNIT;
    }
    let count = rates(p, r.right_top(), Align2::RIGHT_TOP, g.rates, 0.95);
    say(p, r.min, laid(p, &g.name, look::strong(0.98), look::TEXT, count.left() - r.left() - UNIT, 1));
    p.text(r.min + vec2(0.0, 1.15 * UNIT), Align2::LEFT_TOP, format!("{}, {}", counted(g.runs), g.long), look::read(0.88), look::SECOND);
    p.hline(wide, r.bottom() + 0.3 * UNIT, Stroke::new(1.0, look::faded(look::LINE, 0.25)));
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_slowest_world_stands_first_by_its_low_and_one_that_tells_none_last() {
        let of = |name: &str, rates: [Option<f32>; 3]| Group { name: name.into(), job: None, runs: 1, long: String::new(), rates };
        let all = [of("a", [Some(70.0), Some(50.0), None]), of("b", [None; 3]), of("c", [Some(60.0), Some(20.0), None]), of("d", [Some(35.0), None, None])];
        assert_eq!(slowest(&all).iter().map(|g| g.name.as_str()).collect::<Vec<_>>(), ["c", "d", "a", "b"]);
    }
}
