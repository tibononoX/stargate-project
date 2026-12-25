//! A Nature Viewer page's trees, grown from their species whole on the pool and stood in rows by the gate (`crate::stood`): one, its seven ages or
//! twelve of it, for the pages whose family is grown as the world's trees are (the column cacti, the bamboos, what climbs its trees).
use base::jobs::{Asked, Need, Pool, State};
use egui::Ui;
use forms::age::AGES;
use forms::mesh::packed::Packed;
use forms::species::Whole;
use ui::look;

use crate::families::rows::{fact, words};
use crate::families::trees::{Facts, grown};
use crate::stood::Dressed;
use crate::view::{Grown, View};

/// Where they stand, m east and south of the gate; the world's own trees and things cleared so far round them, m.
pub const SPOT: [f64; 2] = [0.0, 60.0];
pub const CLEARING: f64 = 30.0;

/// One to grow: its place in the rows, its species, its tree's number, its age (`AGES`).
pub struct Want {
    pub at: usize,
    pub whole: Whole,
    pub tree: u32,
    pub age: usize,
}
/// A species' rows: one (0), its seven ages (1), twelve of it (2).
pub fn row_of(whole: &Whole, shown: usize, (age, tree): (usize, u32)) -> Vec<Want> {
    let want = |at: usize, age: usize, tree: u32| Want { at, whole: whole.clone(), tree, age };
    match shown {
        1 => (0..AGES.len()).map(|a| want(a, a, tree)).collect(),
        2 => (0..12).map(|k| want(k, age, tree.wrapping_add(k as u32))).collect(),
        _ => vec![want(0, age, tree)],
    }
}
/// The seven ages in words.
pub fn ages() -> Vec<String> {
    AGES.iter().map(|a| words(&format!("{a:?}"))).collect()
}

/// Those asked of the pool, and what the chosen one measured.
#[derive(Default)]
pub struct Standing {
    asked: Vec<(Want, Asked<(Facts, Packed)>)>,
    chosen: usize,
    facts: Option<Facts>,
}
impl Standing {
    /// The rows asked, the chosen first, those asked before dropped; stood as they come, or framed again once they all are there (`frame`).
    pub fn ask(&mut self, (pool, view): (&Pool, &mut View), row: Vec<Want>, (chosen, gravity, frame): (usize, f64, bool)) {
        view.stood.stand(&row.iter().map(|w| w.at).collect::<Vec<_>>());
        if frame {
            view.stood.reframe();
        }
        self.chosen = chosen;
        // (An `Asked` dropped is not begun.)
        self.asked = row
            .into_iter()
            .map(|w| {
                let (whole, tree, age) = (w.whole.clone(), w.tree, w.age);
                let need = if w.at == chosen { Need::UnderTheFeet } else { Need::Ahead };
                (w, pool.ask(need, move |_| grown(&whole, tree, age, gravity)))
            })
            .collect();
    }
    /// Each frame: the models come given to the view, stood at the pages' spot, the world's own cleared round them. Never waits.
    pub fn beat(&mut self, view: &mut View) {
        let mut k = 0;
        while k < self.asked.len() {
            match self.asked[k].1.take() {
                State::Waiting => k += 1,
                State::Failed => drop(self.asked.swap_remove(k)),
                State::Done((f, p)) => {
                    let (w, _) = self.asked.swap_remove(k);
                    if w.at == self.chosen {
                        self.facts = Some(f);
                    }
                    view.stood.model(w.at, p, Dressed { whole: w.whole, age: AGES[w.age], blossoms: false });
                }
            }
        }
        view.stood.at(SPOT);
        view.stood.clear_round(CLEARING);
        view.grown = Grown::ALL;
    }
    /// None of them any more.
    pub fn gone(&mut self) {
        (self.asked, self.facts) = (Vec::new(), None);
    }
    pub fn waits(&self) -> bool {
        !self.asked.is_empty()
    }
    pub fn facts(&self) -> Option<&Facts> {
        self.facts.as_ref()
    }
    /// What the chosen one measures, as it was made.
    pub fn measured(&self, ui: &mut Ui) {
        look::heading(ui, "Measured");
        let Some(f) = &self.facts else {
            fact(ui, "Growing", "…", look::SECOND);
            return;
        };
        fact(ui, "Height", &format!("{:.1} m", f.tall), look::TEXT);
        fact(ui, "Its foot", &format!("{:.2} m across", 2.0 * f.foot), look::TEXT);
        fact(ui, "Across", &format!("{:.1} m", f.across), look::TEXT);
        fact(ui, "Triangles", &format!("{} in full, {} at the middle level, {} at the far one", f.triangles[0], f.triangles[1], f.triangles[2]), look::TEXT);
        fact(ui, "Grown in", &format!("{:.1} ms, one thread", f.took), look::TEXT);
    }
}
