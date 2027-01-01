//! The Nature Viewer's low cacti (docs/ascended-editor-plan/04-the-phases.md, A6): the plant maker's four low forms (`forms::flora::cacti`), the
//! world's own where it has the form, else made on its column's place from its seed; stood by the game's own door (`little`).
use base::jobs::Pool;
use desk::flown::Flown;
use egui::Ui;
use forms::flora::cacti::{HABITS, LOW_FORMS, LowCactus, LowForm};
use forms::flora::shrubs::GROWN;
use ui::look;

use crate::families::cacti::Read;
use crate::families::small::names_facts;
use crate::families::little::{Little, Show, Stand};
use crate::families::rows::fact;

/// What is shown of a low form: one, twelve of it at the sizes it stands at, the four forms side by side; a cholla's alone, its four plants, its five
/// ways of growing.
pub const SHOWN: [(&str, Show); 5] = [
    ("One cactus", Show::One),
    ("Twelve of its form", Show::Twelve),
    ("The four forms", Show::Side),
    ("Its four plants, young to old", Show::Forms),
    ("The five ways of growing", Show::Side),
];
/// Which of them stands the five ways.
pub const WAYS: usize = 4;
/// How many of them a form has.
pub fn shown_of(form: usize) -> usize {
    if LOW_FORMS[form].1 == LowForm::Cholla { SHOWN.len() } else { 3 }
}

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
    fn forms(&self) -> usize {
        self.stands()
    }
    fn itself(&self) -> Option<usize> {
        self.cholla.map(|_| GROWN)
    }
    fn show(kinds: Vec<LowCactus>, flown: &mut Flown) {
        flown.sow_shown(kinds);
    }
}

/// The four low forms on a world, in `LOW_FORMS`' order: its own where it has that form (`tree` 0), else made there from its seed and `tree`; the
/// cholla growing in the way asked (`HABITS`), if one is.
pub fn lows_of(r: &Read, tree: u32, way: Option<usize>) -> Vec<LowCactus> {
    LOW_FORMS
        .iter()
        .map(|(_, form)| {
            let way = way.filter(|_| *form == LowForm::Cholla);
            let own = r.low.iter().find(|k| k.form == *form && way.is_none_or(|w| k.cholla.is_some_and(|c| c.habit == w)));
            match (own.filter(|_| tree == 0), way) {
                (Some(own), _) => own.clone(),
                (None, Some(way)) => LowCactus::cholla_of(way, seed_of(r, tree), &r.place, &r.world, &r.lows[*form as usize]),
                (None, None) => LowCactus::of_in(*form, seed_of(r, tree), &r.place, &r.world, &r.lows[*form as usize]),
            }
        })
        .collect()
}
/// A cholla in each of its ways of growing, from one seed; the world's own in its own way (`tree` 0).
pub fn ways_of(r: &Read, tree: u32) -> Vec<LowCactus> {
    (0..HABITS.len()).map(|way| lows_of(r, tree, Some(way)).swap_remove(LowForm::Cholla as usize)).collect()
}
fn seed_of(r: &Read, tree: u32) -> u32 {
    r.seed.wrapping_add(tree.wrapping_mul(7919))
}

/// What is made: from which seed; the cholla in which way of growing, its seed's own if none; its five ways in place of the four forms.
pub type Asks = (u32, Option<usize>, bool);
/// The four forms asked and stood.
pub type Low = Stand<LowCactus>;

impl Low {
    /// The four forms of a world made on the pool, or the cholla's five ways, stood once made.
    pub fn ask_lows(&mut self, pool: &Pool, r: &Read, (tree, way, ways): Asks) {
        let r = r.clone();
        self.ask(pool, move || if ways { ways_of(&r, tree) } else { lows_of(&r, tree, way) });
    }
    /// The chosen form's facts; `r`: its world, whose own low cacti it is named among.
    pub fn facts(&self, ui: &mut Ui, r: Option<&Read>, (chosen, own): (usize, bool)) {
        look::heading(ui, "Measured");
        let Some(k) = self.kinds.get(chosen) else {
            fact(ui, "Growing", "…", look::SECOND);
            return;
        };
        fact(ui, "Of", if own { "this world's own" } else { "made on this world" }, look::TEXT);
        let name = r.and_then(|r| {
            let at = r.low.iter().position(|o| o == k);
            let of: Vec<&LowCactus> = if at.is_some() { r.low.iter().collect() } else { vec![k] };
            forms::names::cacti::names_of(&of, r.seed).into_iter().nth(at.unwrap_or(0))
        });
        names_facts(name.as_ref()).iter().for_each(|(what, n)| fact(ui, what, n, look::TEXT));
        if let Some(c) = &k.cholla {
            fact(ui, "Grows as", &format!("a {} cholla, {} plants of it", c.habit().name, k.stands()), look::TEXT);
        }
        fact(ui, "Height", &format!("{:.2} m alone; {:.2} to {:.2} m as it stands", k.tall, k.sized[0], k.sized[0] + k.sized[1]), look::TEXT);
        fact(ui, "Across", &format!("{:.2} m", k.wide), look::TEXT);
        let parts = if k.parts == 1 { "1".to_string() } else { format!("{}", k.parts) };
        let ribs = if k.ribs == 0 { "no ribs".to_string() } else { format!("{} ribs", k.ribs) };
        fact(ui, "Parts", &format!("{parts}; {ribs}"), look::TEXT);
        fact(ui, "Spines", &format!("{:.0} % of it", 100.0 * k.spines), look::TEXT);
        fact(ui, "Lives through", &format!("{:.0} °C at the coldest", k.cold), look::TEXT);
    }
}
