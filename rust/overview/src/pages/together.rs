//! All the game's runs of a time together: their frames as one run's, run by run; how long those frames took, what made some late; world by world and
//! session by session; what a frame is made of.
use egui::{Align2, Rect, Sense, Stroke, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use super::jobs;
use super::telemetry::{capital, counted, curves, part_of, parts, rates, shares};
use crate::parts::{columns, heading, laid, none, say, scrolled, under};
use crate::view::runs::{Group, Runs, named};

pub fn draw(ui: &mut Ui, r: Rect, of: &Runs) {
    let p = ui.painter();
    let below = r.top() + say(p, r.min, laid(p, "All the runs together", look::titled(1.3), look::WHITE, r.width(), 1)) + 0.4 * UNIT;
    let told = format!("{} \u{b7} since {} \u{b7} {} in all \u{b7} from the oldest to the newest", counted(of.each.len()), of.since, of.long);
    let below = below + say(p, pos2(r.left(), below), laid(p, &told, look::read(1.0), look::TEXT, r.width(), 1)) + 1.0 * UNIT;
    // (Runs from before the game told each frame's time have an average alone.)
    let more = if of.timed == of.each.len() { "a mark a run".into() } else { format!("lows from {}", counted(of.timed)) };
    let rest = curves(p, Rect::from_min_max(pos2(r.left(), below), r.max), &of.all, more);
    let [took, whose, made] = columns(rest, [1.0; 3], 2.4);
    let place = heading(ui, took, "How long their frames took");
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
    let place = heading(ui, whose, "Played, or tried by a session");
    scrolled(ui, place, "whose", |ui| {
        of.kinds.iter().for_each(|g| group(ui, g));
        ui.add_space(1.0 * UNIT);
        look::heading(ui, "World by world");
        of.worlds.iter().for_each(|g| group(ui, g));
        ui.add_space(1.0 * UNIT);
        look::heading(ui, "Session by session");
        of.people.iter().for_each(|g| group(ui, g));
    });
    let (card, cpu) = under(made, 0.5 * made.height() / UNIT);
    parts(ui, card.with_max_y(card.bottom() - 1.0 * UNIT), "On the graphics card", &of.all.card);
    parts(ui, cpu, "On the processor", &of.all.cpu);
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
