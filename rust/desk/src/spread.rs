//! What is kept by the tile round the eye, its far trees (`afield.rs`) and its far things (`specked.rs`): which tiles are within reach of it, which of
//! those are there or being made, and where each stands on the chart now.
//!
//! What no one can see costs a beat nothing (the owner's flight of 2026-12-25: 30 ms of every frame, high up and fast): the tiles are asked round the
//! eye's place on the ground by how high it is over the land there, none from higher than they are drawn; and the chart laid anew, only those within
//! reach are moved onto it.


use world::moment::{Chart, moved_by};
use world::patch::around::Around;
use world::patch::trees::{CELL, TILE, Tile, What};
use world::worlds::Placed;

use crate::fallen::Fallen;
use crate::sight::Sight;

/// How far round its place on the ground an eye `above` m over all the land there sees what is drawn to `reach` m; none: nothing of it.
pub fn over_the_ground(reach: f64, above: f64) -> Option<f64> {
    let above = above.max(0.0);
    (above < reach).then(|| (reach * reach - above * above).sqrt())
}

/// A tile that is there: the ball what it holds stands in, on the chart that was laid on, and its move from it onto the chart now (`Chart::moved`).
pub struct Spot {
    pub tile: Tile,
    laid: Chart,
    moved: [f64; 4],
    /// Which laying of the chart its move is for (`Spread::laid`); whether the card is still to be told it.
    on: u32,
    untold: bool,
    pub middle: [f64; 3],
    pub radius: f64,
    /// How high the highest of it reaches at the most, m over the gate's ground.
    pub top: f64,
    /// Whether some of it is within reach of the eye, this beat: what is not is neither drawn nor moved.
    pub near: bool,
}
impl Spot {
    /// A place (x, height, z) on the chart it was laid on, on the chart now.
    pub fn now(&self, [x, y, z]: [f64; 3]) -> [f64; 3] {
        let [x, z] = moved_by(&self.moved, [x, z]);
        [x, y, z]
    }
    pub fn moved(&self) -> [f64; 4] {
        self.moved
    }
    /// Its move, as the card is told it.
    pub fn told(&self) -> [f32; 4] {
        self.moved.map(|m| m as f32)
    }
    /// How far the nearest of its ball is from an eye on the chart now, m.
    pub fn off(&self, eye: [f64; 3]) -> f64 {
        self.off_ball(eye, self.middle, self.radius)
    }
    /// The same of a ball within it, told on the chart it was laid on.
    pub fn off_ball(&self, eye: [f64; 3], middle: [f64; 3], radius: f64) -> f64 {
        let middle = self.now(middle);
        ((0..3).map(|k| (middle[k] - eye[k]).powi(2)).sum::<f64>().sqrt() - radius).max(0.0)
    }
    /// And how far the farthest of it is, m.
    pub fn far(&self, eye: [f64; 3]) -> f64 {
        let middle = self.now(self.middle);
        base::sums::length([0, 1, 2].map(|k| middle[k] - eye[k])) + self.radius
    }
}

pub struct Spread {
    chart: Option<Chart>,
    /// How many times the chart was laid anew.
    laid: u32,
    around: Option<Around>,
    /// The tiles within reach, the nearest first.
    round: Vec<Tile>,
    /// Which of them the one view waited for (`Sight::alone`) cannot hold: neither asked for nor waited for. None: all are.
    aside: Vec<bool>,
    /// Those whose job fell once.
    fallen: Fallen<Tile>,
    /// Those that are there or being made.
    known: base::quick::QuickSet<Tile>,
}
impl Spread {
    /// Room for so many tiles, there or being made: none is asked for in a beat.
    pub fn with_room(many: usize) -> Spread {
        Spread { chart: None, laid: 0, around: None, round: Vec::with_capacity(2 * many), aside: Vec::new(), fallen: Fallen::default(), known: base::quick::QuickSet::with_capacity_and_hasher(2 * many, Default::default()) }
    }
    /// The chart is this one from now on.
    pub fn onto(&mut self, chart: &Chart) {
        if self.chart != Some(*chart) {
            (self.chart, self.laid) = (Some(*chart), self.laid.wrapping_add(1));
        }
    }
    /// The eye over `up`: the tiles of `what` within `reach` m of it over the ground (none: none is).
    pub fn look(&mut self, p: &Placed, up: [f64; 3], reach: Option<f64>, what: What) {
        let around = reach.map(|r| Around::of(p, up, r, what));
        if self.around != around {
            self.around = around;
            match &self.around {
                Some(a) => a.list(&mut self.round),
                None => self.round.clear(),
            }
        }
    }
    /// This beat, those alone that the view of `sight` may hold; none: all of them.
    pub fn only(&mut self, p: &Placed, chart: &Chart, sight: Option<&Sight>) {
        self.aside.clear();
        let Some(sight) = sight else { return };
        self.aside.extend(self.round.iter().map(|t| {
            let wide = f64::from(t.what.fine());
            let middle = |k: i32| (f64::from(k) + 0.5) * f64::from(TILE) / wide;
            let way = p.globe.from_map(p.lattice.way(t.face, middle(t.i), middle(t.j)));
            !sight.may_hold(chart.flat(way, p.globe.radius), f64::from(TILE) * CELL / wide)
        }));
    }
    /// The tiles within reach, the nearest first.
    pub fn round(&self) -> &[Tile] {
        &self.round
    }
    /// How many of them are waited for: all, or those alone that the one view may hold.
    pub fn awaited(&self) -> usize {
        self.round.len() - self.aside.iter().filter(|aside| **aside).count()
    }
    /// How many of them are neither there nor being made, waited for or not.
    pub fn unknown(&self) -> usize {
        self.round.iter().filter(|t| !self.known.contains(t)).count()
    }
    pub fn holds(&self, t: Tile) -> bool {
        self.around.as_ref().is_some_and(|a| a.holds(t))
    }
    /// The nearest tile within reach neither there nor being made, nor out of the one view waited for, from the `from`th on: its place among them, and it.
    pub fn lacks(&self, from: usize) -> Option<(usize, Tile)> {
        self.round.iter().copied().enumerate().skip(from).find(|(k, t)| !self.known.contains(t) && !self.aside.get(*k).is_some_and(|aside| *aside))
    }
    /// A tile there or being made from now on; no more.
    pub fn knows(&mut self, t: Tile) {
        self.known.insert(t);
    }
    pub fn forgets(&mut self, t: Tile) {
        self.known.remove(&t);
    }
    /// One whose job fell: asked for once more; fallen again, left bare, and no more waited for.
    pub fn fell(&mut self, t: Tile) {
        if self.fallen.again(t) {
            self.forgets(t);
        }
    }
    pub fn forgets_all(&mut self) {
        self.fallen.clear();
        self.known.clear();
    }
    /// A tile made, laid on `laid`, its ball there: where it stands on the chart now.
    pub fn stands(&self, tile: Tile, laid: Chart, (middle, radius, top): ([f64; 3], f64, f64), planet: f64) -> Spot {
        let moved = self.chart.map_or([1.0, 0.0, 0.0, 0.0], |c| c.moved(&laid, [middle[0], middle[2]], planet));
        Spot { tile, laid, moved, on: self.laid, untold: false, middle, radius, top, near: false }
    }
    /// It is on the chart now, moved onto it if it was not.
    pub fn moves(&self, s: &mut Spot, planet: f64) {
        if let Some(chart) = self.chart.filter(|_| s.on != self.laid) {
            (s.moved, s.on, s.untold) = (chart.moved(&s.laid, [s.middle[0], s.middle[2]], planet), self.laid, true);
        }
    }
    /// A beat's look at a tile that is there: whether some of it is within `reach` m of the `eye` (`Spot::near`), moved onto the chart now if so. True: the
    /// card is to be told where it stands.
    pub fn sees(&self, s: &mut Spot, planet: f64, (eye, reach): ([f64; 3], f64)) -> bool {
        s.near = self.holds(s.tile);
        if s.near {
            self.moves(s, planet);
            s.near = s.off(eye) <= reach;
        }
        s.near && std::mem::take(&mut s.untold)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// From high up less of the ground is within reach, by the right-angled triangle; from higher than the reach, none.
    #[test]
    fn from_high_up_less_ground_is_within_reach() {
        assert_eq!(over_the_ground(5000.0, -20.0), Some(5000.0));
        assert_eq!(over_the_ground(5000.0, 3000.0), Some(4000.0));
        assert_eq!((over_the_ground(5000.0, 5000.0), over_the_ground(5000.0, 3e5)), (None, None));
    }
}
