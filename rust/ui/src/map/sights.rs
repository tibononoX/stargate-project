//! The sights of a world on the star map (what stands out on it, as a ship's glass tells them): an icon a kind, told apart by their lines alone, quiet under the gate and the ships; the name and
//! the one figure of each as it is pointed at.
use egui::{Color32, Pos2, Ui};

use super::marked::{self, Marked, Pin};
use super::stands::What;
use crate::look::{self, TEXT, WHITE};

/// One: its kind, what it is called, its one figure; its latitude and longitude, degrees.
#[derive(Clone, Debug, PartialEq)]
pub struct Sight {
    pub kind: Kind,
    pub what: &'static str,
    pub fact: String,
    pub at: [f64; 2],
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Burning,
    Volcano,
    Caldera,
    Crater,
    Basin,
    Canyon,
    Peak,
    Glacier,
    Delta,
    Fjord,
    Lake,
    SaltLake,
    FrozenLake,
    SaltFlat,
    Springs,
    Cave,
}
impl Kind {
    pub const ALL: [Kind; 16] = [
        Kind::Burning,
        Kind::Volcano,
        Kind::Caldera,
        Kind::Crater,
        Kind::Basin,
        Kind::Canyon,
        Kind::Peak,
        Kind::Glacier,
        Kind::Delta,
        Kind::Fjord,
        Kind::Lake,
        Kind::SaltLake,
        Kind::FrozenLake,
        Kind::SaltFlat,
        Kind::Springs,
        Kind::Cave,
    ];
}
/// A water's shore.
const SHORE: &[[f32; 2]] = &[[-0.95, 0.0], [-0.6, -0.5], [0.1, -0.6], [0.7, -0.4], [0.95, 0.1], [0.5, 0.55], [-0.2, 0.6], [-0.75, 0.42], [-0.95, 0.0]];
/// A kind's lines, as a mark's icon's (`marked::Lines`).
fn lines(k: Kind) -> marked::Lines {
    match k {
        Kind::Burning => (&[&[[-0.95, 0.85], [-0.35, 0.05], [0.35, 0.05], [0.95, 0.85], [-0.95, 0.85]], &[[-0.3, -0.2], [-0.4, -0.55], [0.0, -0.95], [0.4, -0.55], [0.3, -0.2]]], &[]),
        Kind::Volcano => (&[&[[-0.95, 0.75], [-0.35, -0.6], [0.0, -0.25], [0.35, -0.6], [0.95, 0.75], [-0.95, 0.75]]], &[]),
        Kind::Caldera => (&[&[[-0.95, 0.6], [-0.6, -0.4], [-0.35, 0.1], [0.35, 0.1], [0.6, -0.4], [0.95, 0.6]]], &[]),
        Kind::Crater => (&[], &[[0.0, 0.0, 0.9], [0.0, 0.0, 0.22]]),
        Kind::Basin => (&[], &[[0.0, 0.0, 0.92], [0.0, 0.0, 0.55]]),
        Kind::Canyon => (&[&[[-0.95, -0.65], [-0.4, -0.65], [-0.2, 0.75], [0.2, 0.75], [0.4, -0.65], [0.95, -0.65]]], &[]),
        Kind::Peak => (&[&[[-0.85, 0.75], [0.0, -0.85], [0.85, 0.75], [-0.85, 0.75]], &[[-0.4, -0.1], [-0.12, 0.16], [0.1, -0.08], [0.4, -0.1]]], &[]),
        Kind::Glacier => (&[&[[0.0, -0.95], [0.0, 0.95]], &[[-0.82, -0.47], [0.82, 0.47]], &[[-0.82, 0.47], [0.82, -0.47]]], &[]),
        Kind::Delta => (&[&[[0.0, -0.95], [0.0, 0.85]], &[[0.0, -0.25], [-0.8, 0.85]], &[[0.0, -0.25], [0.8, 0.85]]], &[]),
        Kind::Fjord => (&[&[[-0.95, -0.8], [-0.4, -0.8], [-0.1, -0.25], [-0.35, 0.2], [0.0, 0.9], [0.3, 0.2], [0.2, -0.3], [0.45, -0.8], [0.95, -0.8]]], &[]),
        Kind::Lake => (&[SHORE, &[[-0.45, 0.02], [-0.2, -0.14], [0.05, 0.02], [0.3, 0.18], [0.55, 0.02]]], &[]),
        Kind::SaltLake => (&[SHORE, &[[0.0, -0.32], [0.3, 0.0], [0.0, 0.32], [-0.3, 0.0], [0.0, -0.32]]], &[]),
        Kind::FrozenLake => (&[SHORE, &[[0.0, -0.35], [0.0, 0.35]], &[[-0.3, -0.18], [0.3, 0.18]], &[[-0.3, 0.18], [0.3, -0.18]]], &[]),
        Kind::SaltFlat => (
            &[&[[-0.5, -0.85], [0.5, -0.85], [0.98, 0.0], [0.5, 0.85], [-0.5, 0.85], [-0.98, 0.0], [-0.5, -0.85]], &[[0.0, 0.0], [-0.5, -0.85]], &[[0.0, 0.0], [0.98, 0.0]], &[[0.0, 0.0], [-0.5, 0.85]]],
            &[],
        ),
        Kind::Springs => (
            &[
                &[[-0.95, 0.4], [-0.55, 0.85], [0.55, 0.85], [0.95, 0.4]],
                &[[-0.45, 0.35], [-0.3, 0.0], [-0.5, -0.35], [-0.35, -0.75]],
                &[[0.05, 0.35], [0.2, 0.0], [0.0, -0.35], [0.15, -0.75]],
                &[[0.5, 0.35], [0.65, 0.0], [0.45, -0.35], [0.6, -0.75]],
            ],
            &[],
        ),
        // (A hill, and the way into it.)
        Kind::Cave => (&[&[[-0.95, 0.8], [-0.8, -0.1], [-0.35, -0.75], [0.3, -0.8], [0.8, -0.2], [0.95, 0.8], [-0.95, 0.8]], &[[-0.4, 0.8], [-0.36, 0.25], [0.0, -0.1], [0.36, 0.25], [0.4, 0.8]]], &[]),
    }
}
pub fn icon(p: &egui::Painter, at: Pos2, size: f32, k: Kind, colour: Color32) {
    marked::lined(p, at, size, lines(k), colour);
}

/// How large one is on a map, points.
const SIZE: f32 = 13.0;
/// These on a map, each by its place in the list, where it is, how clear: those over one another shown as one, with how many more are under it; one clicked is picked.
pub(super) fn on_map(ui: &Ui, mut all: Vec<(usize, &Sight, Pos2, f32)>, marked: &mut Marked) {
    // (The one picked is never the one hidden.)
    all.sort_by_key(|s| ![marked.stood.picked, marked.goes.0].contains(&Some(What::Sight(s.0))));
    for (k, under) in marked::apart(all.iter().map(|s| s.2), SIZE * 1.5) {
        let (nth, s, at, alpha) = all[k];
        let what = What::Sight(nth);
        let draws = |p: &egui::Painter, at: Pos2, size: f32, c: Color32| icon(p, at, size, s.kind, c);
        let name = format!("{}, {}", s.what, s.fact);
        let pin = Pin { id: egui::Id::NULL.with(("sight", nth)), name: &name, size: SIZE, draws: &draws, colours: [look::faded(TEXT, 0.85), WHITE], named: false, alpha };
        let hit = pin.at(ui, at, [marked.stood.picked, marked.goes.0].contains(&Some(what)));
        marked::more(ui.painter(), at, under, SIZE);
        marked.over |= hit.hovered();
        if hit.clicked() {
            marked.picks((marked.stood.picked != Some(what)).then_some(what));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every kind is drawn, inside its box, each its own.
    #[test]
    fn every_kind_has_its_own_icon() {
        let all = Kind::ALL.map(|k| format!("{:?}", lines(k)));
        for (n, k) in Kind::ALL.into_iter().enumerate() {
            let (open, rings) = lines(k);
            assert!(!open.is_empty() || !rings.is_empty(), "{k:?}");
            assert!(open.iter().flat_map(|l| l.iter()).flatten().all(|v| v.abs() <= 1.0) && rings.iter().all(|[x, y, r]| x.abs().max(y.abs()) + r <= 1.0), "{k:?}");
            assert!(!all[..n].contains(&all[n]), "{k:?}");
        }
    }
}
