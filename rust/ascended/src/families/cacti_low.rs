//! The Nature Viewer's low cacti (docs/ascended-editor-plan/04-the-phases.md, A6): the plant maker's four low forms (`forms::flora::cacti`), the
//! world's own where it has the form, else made on its column's place from its seed; stood by the game's own door (`little`).
use base::jobs::Pool;
use desk::flown::Flown;
use egui::Ui;
use forms::flora::cacti::{LOW_FORMS, LowCactus};
use ui::look;

use crate::families::cacti::Read;
use crate::families::little::{Little, Show, Stand};
use crate::families::rows::fact;

/// What is shown of a low form: one, twelve of it at the sizes it stands at, the four forms side by side.
pub const SHOWN: [&str; 3] = ["One cactus", "Twelve of its form", "Its four forms"];
/// The same as it is stood.
pub const SHOWS: [Show; 3] = [Show::One, Show::Twelve, Show::Side];

impl Little for LowCactus {
    fn alone(&self) -> f64 {
        self.tall
    }
    fn at(&self, share: f64) -> f64 {
        self.sized[0] + share * self.sized[1]
    }
    fn across(&self, size: f64) -> f64 {
        self.wide * size / self.tall.max(0.01)
    }
    fn show(kinds: Vec<LowCactus>, flown: &mut Flown) {
        flown.sow_shown(kinds);
    }
}

/// The four low forms on a world, in `LOW_FORMS`' order: its own where it has that form (`tree` 0), else made there from its seed and `tree`.
pub fn lows_of(r: &Read, tree: u32) -> Vec<LowCactus> {
    let seed = r.seed.wrapping_add(tree.wrapping_mul(7919));
    LOW_FORMS
        .iter()
        .map(|(_, form)| match r.low.iter().find(|k| k.form == *form).filter(|_| tree == 0) {
            Some(own) => own.clone(),
            None => LowCactus::of_in(*form, seed, &r.place, &r.world, &r.lows[*form as usize]),
        })
        .collect()
}

/// The four forms asked and stood.
pub type Low = Stand<LowCactus>;

impl Low {
    /// The four forms of a world made on the pool, stood once made.
    pub fn ask_lows(&mut self, pool: &Pool, r: &Read, tree: u32) {
        let r = r.clone();
        self.ask(pool, move || lows_of(&r, tree));
    }
    /// The chosen form's facts.
    pub fn facts(&self, ui: &mut Ui, chosen: usize, own: bool) {
        look::heading(ui, "Measured");
        let Some(k) = self.kinds.get(chosen) else {
            fact(ui, "Growing", "…", look::SECOND);
            return;
        };
        fact(ui, "Of", if own { "this world's own" } else { "made on this world" }, look::TEXT);
        fact(ui, "Height", &format!("{:.2} m alone; {:.2} to {:.2} m as it stands", k.tall, k.sized[0], k.sized[0] + k.sized[1]), look::TEXT);
        fact(ui, "Across", &format!("{:.2} m", k.wide), look::TEXT);
        let parts = if k.parts == 1 { "1".to_string() } else { format!("{}", k.parts) };
        let ribs = if k.ribs == 0 { "no ribs".to_string() } else { format!("{} ribs", k.ribs) };
        fact(ui, "Parts", &format!("{parts}; {ribs}"), look::TEXT);
        fact(ui, "Spines", &format!("{:.0} % of it", 100.0 * k.spines), look::TEXT);
        fact(ui, "Lives through", &format!("{:.0} °C at the coldest", k.cold), look::TEXT);
    }
}
