//! What is in the game (docs/IN_THE_GAME.md), a page to read: an area after another down three columns, each thing one can do or see with its words under it, those new since
//! the owner last played in lime; then a quiet line for what is being built, and for what comes.
use egui::{Painter, Rect, Sense, Ui, pos2, vec2};
use ui::look::{self, UNIT};

use crate::parts::{columns, laid, none, say, sheet, tip};
use crate::view::{Area, first_large};

const COLUMNS: usize = 3;
/// What stands between two things, and between two areas, units.
const GAP: f32 = 0.55;
const APART: f32 = 2.2;

pub fn draw(ui: &mut Ui, r: Rect, all: &[Area], only: Option<usize>) {
    if all.is_empty() {
        ui.scope_builder(egui::UiBuilder::new().max_rect(r), |ui| none(ui, "Its page, docs/IN_THE_GAME.md, is not on the game's branch yet."));
        return;
    }
    let some: Vec<&Area> = all.iter().enumerate().filter(|(k, _)| only.is_none_or(|o| o == *k)).map(|a| a.1).collect();
    sheet(ui, r, "inside", None, |ui, r| {
        let wide = columns(r, [1.0; COLUMNS], 3.4);
        let highs: Vec<f32> = some.iter().map(|a| area(ui.painter(), wide[0], a, false)).collect();
        let mut low = r.top();
        let mut y = r.top();
        let places = spread(&highs);
        for (k, a) in some.iter().enumerate() {
            if k > 0 && places[k] != places[k - 1] {
                y = r.top();
            }
            let at = Rect::from_min_size(pos2(wide[places[k]].left(), y), vec2(wide[0].width(), highs[k]));
            area(ui.painter(), at, a, true);
            y += highs[k] + APART * UNIT;
            low = low.max(y);
            let steps = a.building.iter().map(|(plan, phase)| format!("{plan}: {phase}")).collect::<Vec<_>>().join("\n");
            if !steps.is_empty() {
                let foot = at.with_min_y(at.bottom() - 2.8 * UNIT);
                ui.interact(foot, ui.scope_id().with(("steps", k)), Sense::hover()).on_hover_ui(|ui| tip(ui, &format!("In hand:\n{steps}")));
            }
        }
        ui.allocate_rect(Rect::from_min_max(r.min, pos2(r.right(), low)), Sense::hover());
    });
}

/// Which column each stands in, in their order, so that the highest column is as low as can be.
pub fn spread(highs: &[f32]) -> Vec<usize> {
    let within = |most: f32| {
        let (mut out, mut k, mut full) = (Vec::new(), 0, 0.0);
        for h in highs {
            if full > 0.0 && full + h > most {
                (k, full) = (k + 1, 0.0);
            }
            full += h;
            out.push(k);
        }
        out
    };
    let sums = (0..highs.len()).flat_map(|a| (a + 1..=highs.len()).map(move |b| (a, b))).map(|(a, b)| highs[a..b].iter().sum::<f32>());
    let least = sums.filter(|s| within(*s).last().is_some_and(|k| *k < COLUMNS)).fold(f32::INFINITY, f32::min);
    within(least)
}

/// One area, drawn or only measured: how high it is.
fn area(p: &Painter, r: Rect, a: &Area, drawn: bool) -> f32 {
    let mut y = r.top();
    let mut put = |words: String, font, colour, rows: usize, after: f32| {
        let words = laid(p, &words, font, colour, r.width(), rows);
        y += after * UNIT + if drawn { say(p, pos2(r.left(), y), words) } else { words.size().y };
    };
    put(a.name.clone(), look::strong(1.35), look::HEADING, 1, 0.3);
    for f in &a.features {
        put(f.name.clone(), look::strong(1.05), if f.fresh { look::LIME } else { look::WHITE }, 1, 0.0);
        put(first_large(&f.words), look::read(0.95), look::SECOND, 3, GAP);
    }
    for (head, all, tone) in [("Being built", &a.now, look::AMBER), ("To come", &a.later, look::faded(look::SECOND, 0.8))] {
        if !all.is_empty() {
            put(format!("{head}: {}", all.join(", ")), look::read(0.95), tone, 2, 0.0);
        }
    }
    y - r.top()
}
