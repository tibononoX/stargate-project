//! Trees stood in a viewer's view from outside the world's woods (docs/ascended-editor-plan/02-the-program.md §2, "Trees stood from outside"):
//! a tab's trees put on the card in the editor's own slots, stood in rows at a spot of the world's own ground (as the web's tree maker lines
//! them up), listed by the world's forest with its own trees (`desk::forest::Shown`), culled by the same sight and in the sun's near map; the
//! world's own trees cleared round them, or not. Near the gate (its chart).
use desk::card::Card;
use desk::flown::Flown;
use draw::scene::Scene;
use forms::mesh::packed::Packed;
use world::moment::gate_foot::GateFoot;

use crate::orbit::Aim;

/// The editor's slots on the card: after the world's pool (to 216), before the plants (`draw::trees::PLANTS_AT`, 448).
pub const FIRST: usize = 384;
pub const SLOTS: usize = 64;
/// The most trees a row; the room between two crowns, m (the web's tree maker's).
const ROW: usize = 7;
const ROOM: f64 = 2.0;
/// A crown's half width, in its model's ball (which holds the trunk's height too).
const WIDE: f64 = 0.6;
/// The glade reaches so far past the eye framed on them, m.
const GLADE: f64 = 12.0;

/// A model's ball in its own frame, whether it lies.
#[derive(Clone, Copy)]
struct Ball {
    centre: [f64; 3],
    radius: f64,
    lies: bool,
}

/// Whether the trees stood by the gate have the south's seasons: as the world's own there have (`world::moment::gate_foot::north_of`, its
/// latitude, or on a world locked to its sun how far it is from the way to that; the world's woods draw it tree by tree within a band of the
/// equator).
pub fn south(place: &world::worlds::Placed) -> bool {
    world::moment::gate_foot::north_of(place) < 0.5
}

/// What dresses a tree stood for the moment of its year: its species as grown (its numbers as tried), its age, whether it is the small
/// blossoming kind (`desk::blossom::KIND`), in flower a short while before its leaves.
pub struct Dressed {
    pub whole: forms::species::Whole,
    pub age: forms::age::Age,
    pub blossoms: bool,
}

/// Whose turn it is to stand its rows and things in a viewer's view, of the tabs that do (the Nature Viewer, the families'): one at a time, or
/// each would leave its own standing there, or put its models over another's.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Turn {
    /// It has just come to this one: what stood was let go of, its own to be stood anew.
    Taken,
    Its,
    /// Another tab's, seen beside it: nothing of the view is to be touched.
    Anothers,
}

#[derive(Default)]
pub struct Stood {
    /// The tab whose rows and things stand, the frame it was last seen in; the frames so far.
    holds: Option<(&'static str, u64)>,
    frames: u64,
    queued: Vec<(usize, Packed, Dressed)>,
    /// Each slot's numbers on the card and what dresses them: its species, its age, whether it blossoms; and the moment of its year they were
    /// last told at, its north's and its south's later (the game's trees': `desk::pool::dress`).
    dressed: Vec<Option<(draw::bound::made::Tree, Dressed)>>,
    told: Option<(f64, f64)>,
    balls: Vec<Option<Ball>>,
    /// The slots stood, in rows of seven at most (twelve in two of six), left to right, the first row nearest.
    row: Vec<usize>,
    /// Where they stand, on the gate's chart, m east and south of the gate: the middle of their rows.
    spot: Option<[f64; 2]>,
    /// The world's own trees left out so far round the spot, m, at least; 0, none.
    clearing: f64,
    /// The eye framed again on them once they all stand.
    reframe: bool,
    /// How the view is to look at them, once they stand (taken by the view).
    pub framing: Option<Aim>,
    reader: Option<GateFoot>,
    /// What was stood changed, to be told the forest.
    changed: bool,
    shown: Vec<desk::forest::Shown>,
}

impl Stood {
    /// A tree's model for slot `k` of the editor's, put on the card at the next frame, dressed for the moment of its year (`Dressed`).
    pub fn model(&mut self, k: usize, packed: Packed, dressed: Dressed) {
        if k < SLOTS {
            self.queued.push((k, packed, dressed));
        }
    }
    /// The numbers slot `k` was last told on the card, dressed for the moment of its year (`Dressed`); none till it is put.
    pub fn told(&self, k: usize) -> Option<&draw::bound::made::Tree> {
        self.dressed.get(k)?.as_ref().map(|d| &d.0)
    }
    /// These slots stood, as soon as each is on the card.
    pub fn stand(&mut self, row: &[usize]) {
        if self.row != row {
            self.row = row.to_vec();
            self.changed = true;
        }
    }
    /// Where they stand, on the gate's chart.
    pub fn at(&mut self, spot: [f64; 2]) {
        if self.spot != Some(spot) {
            self.spot = Some(spot);
            self.changed = true;
        }
    }
    pub fn clear_round(&mut self, reach: f64) {
        if self.clearing != reach {
            self.clearing = reach;
            self.changed = true;
        }
    }
    /// The eye framed on them again once they all stand: once their new models came, the ones there now another tab's or form's.
    pub fn reframe(&mut self) {
        (self.reframe, self.changed) = (true, true);
        self.balls.fill(None);
    }
    /// Whose turn it is, asked by `who` each frame its tab is seen, `front`: its tab was clicked last. The one there keeps it while it is seen,
    /// till another in front asks.
    pub fn turn(&mut self, who: &'static str, front: bool) -> Turn {
        match &mut self.holds {
            Some((there, seen)) if *there == who => {
                *seen = self.frames;
                Turn::Its
            }
            Some((_, seen)) if *seen + 1 >= self.frames && !front => Turn::Anothers,
            _ => {
                self.holds = Some((who, self.frames));
                Turn::Taken
            }
        }
    }
    /// The spot rows wait to be stood at, on the gate's chart; none, nothing waits.
    pub fn waits(&self) -> Option<[f64; 2]> {
        self.spot.filter(|_| self.changed && !self.row.is_empty())
    }
    /// A lost card: its models were the old card's; the tabs, made again, put them again.
    pub fn again(&mut self) {
        (self.queued, self.balls, self.reader, self.changed, self.reframe) = (Vec::new(), Vec::new(), None, true, true);
        (self.dressed, self.told, self.holds) = (Vec::new(), None, None);
    }

    /// Every slot on the card dressed again for the moment of its year once it moved (a day's worth at the least, as the game's own:
    /// `desk::pool::Grown::looks`), the north's and the south's: the year's bar, the date moved by hand, or the clock running.
    fn dress(&mut self, card: &Card, scene: &Scene, flown: &Flown, year: (f64, f64)) {
        if self.told.is_some_and(|t| (t.0 - year.0).abs() < 1e-4 && t.1 == year.1) {
            return;
        }
        self.told = Some(year);
        let colour = desk::blossom::colour(flown.over.place());
        for (k, slot) in self.dressed.iter_mut().enumerate() {
            let Some((numbers, d)) = slot else { continue };
            desk::pool::dress(numbers, (&d.whole, d.age), year, d.blossoms.then_some(colour));
            scene.tree_told(&card.queue, FIRST + k, numbers);
        }
    }

    /// Each frame, before the world's beat: the models come put on the card, the rows told the forest once something changed.
    pub fn beat(&mut self, card: &Card, scene: &mut Scene, flown: &mut Flown) {
        self.frames += 1;
        let year = (flown.over.light.hour.season + 0.25, flown.over.light.sky.tones.later());
        self.dress(card, scene, flown, year);
        for (k, p, dressed) in self.queued.drain(..) {
            let mut numbers = desk::pool::numbers_of(&p);
            let blossom = dressed.blossoms.then(|| desk::blossom::colour(flown.over.place()));
            desk::pool::dress(&mut numbers, (&dressed.whole, dressed.age), year, blossom);
            if self.dressed.len() <= k {
                self.dressed.resize_with(k + 1, || None);
            }
            let levels = [(&p.full.corners[..], &p.full.index[..], p.full.twigs), (&p.mid.corners[..], &p.mid.index[..], p.mid.twigs)];
            scene.tree((&card.device, &card.queue), FIRST + k, levels, &numbers);
            self.dressed[k] = Some((numbers, dressed));
            if self.balls.len() <= k {
                self.balls.resize(k + 1, None);
            }
            self.balls[k] = Some(Ball { centre: p.centre, radius: p.radius, lies: p.end.is_some() });
            self.changed = true;
        }
        let Some(spot) = self.spot.filter(|_| self.changed && flown.over.under.chart.at_gate) else { return };
        let balls: Vec<(usize, Ball)> = self.row.iter().filter_map(|k| Some((*k, self.balls.get(*k).copied().flatten()?))).collect();
        if balls.len() < self.row.len() && self.reframe {
            return; // (Framed once all are there; stood as they come else.)
        }
        let reader = self.reader.get_or_insert_with(|| GateFoot::new(flown.over.place()));
        let Some(placed) = placed(&balls, self.row.len()) else {
            flown.show(&[], (self.clearing > 0.0).then_some((spot, self.clearing)));
            (self.changed, self.reframe) = (false, false);
            return;
        };
        self.shown.clear();
        let south = south(flown.over.place());
        for (k, b, [x, z]) in &placed.trees {
            let at = [spot[0] + x, spot[1] + z];
            // (The land's height where it stands; none till its squares are there: asked again next frame.)
            let Some(foot) = land_at(flown, reader, at) else { return };
            self.shown.push(desk::forest::Shown { slot: FIRST + k, at, foot, size: 1.0, turn: 0.0, centre: b.centre, radius: b.radius, lies: b.lies, south });
        }
        // (The glade takes in the eye framed on them, a little more: what stands between hides them else.)
        let framed = placed.framed(spot);
        let reach = (placed.width.max(placed.depth) / 2.0 + placed.widest * 2.0).max(framed.far * framed.lift.cos() + GLADE);
        flown.show(&self.shown, (self.clearing > 0.0).then_some((spot, self.clearing.max(reach))));
        if std::mem::take(&mut self.reframe) {
            self.framing = Some(framed);
        }
        self.changed = false;
    }
}

/// How high the land is drawn at a place of the gate's chart (m east and south of the gate), once its squares are there; `reader` the asker's own.
pub fn land_at(flown: &Flown, reader: &mut GateFoot, at: [f64; 2]) -> Option<f64> {
    reader.high_at(flown.over.place(), flown.squares()?, at)
}

/// Where each stands, m from the rows' middle, by its ball: in one row, or in rows of seven at most (twelve in two of six), the first nearest
/// (south); how wide and deep they are, the widest crown, the tallest.
struct Placed {
    trees: Vec<(usize, Ball, [f64; 2])>,
    width: f64,
    depth: f64,
    widest: f64,
    tall: f64,
}
impl Placed {
    /// Far enough to see them all, as the web's tree maker frames its rows; one alone from nearer.
    fn framed(&self, at: [f64; 2]) -> Aim {
        let rows = self.depth > 0.0;
        let far = (self.tall * 2.0).max(self.width * if rows { 0.85 } else { 0.9 } + if rows { self.tall * 0.9 } else { 0.0 }).max(6.0);
        Aim { at, high: self.tall * if rows { 0.15 } else { 0.46 }, round: 0.0, lift: if rows { 0.26 } else { 0.1 }, far }
    }
}
fn placed(balls: &[(usize, Ball)], asked: usize) -> Option<Placed> {
    if balls.is_empty() {
        return None;
    }
    let per = if asked == 12 { 6 } else { ROW };
    let wide = |b: &Ball| 2.0 * b.radius * WIDE;
    let widest = balls.iter().map(|(_, b)| wide(b)).fold(0.0, f64::max);
    let tall = balls.iter().map(|(_, b)| b.centre[1] + b.radius).fold(0.0, f64::max);
    let rows: Vec<&[(usize, Ball)]> = balls.chunks(per).collect();
    let apart = if rows.len() > 1 { widest * 1.25 + 8.0 } else { 0.0 };
    let depth = apart * (rows.len() - 1) as f64;
    let (mut trees, mut width) = (Vec::new(), 0.0f64);
    for (r, row) in rows.iter().enumerate() {
        let across: f64 = row.iter().map(|(_, b)| wide(b) + ROOM).sum();
        width = width.max(across);
        let (mut x, z) = (-across / 2.0, depth / 2.0 - apart * r as f64);
        for (k, b) in row.iter() {
            trees.push((*k, *b, [x + (wide(b) + ROOM) / 2.0, z]));
            x += wide(b) + ROOM;
        }
    }
    Some(Placed { trees, width, depth, widest, tall })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The rows stand as the web's tree maker lines them: no crown in another, a row of seven at most, twelve in two of six, the first nearest.
    #[test]
    fn the_rows_stand_apart_twelve_in_two() {
        let ball = |r: f64| Ball { centre: [0.0, r, 0.0], radius: r, lies: false };
        for (asked, rows) in [(1, 1), (7, 1), (12, 2), (27, 4)] {
            let balls: Vec<(usize, Ball)> = (0..asked).map(|k| (k, ball(2.0 + k as f64 % 5.0))).collect();
            let p = placed(&balls, asked).expect("stood");
            let zs: std::collections::BTreeSet<i64> = p.trees.iter().map(|t| t.2[1].round() as i64).collect();
            assert_eq!(zs.len(), rows, "{asked} trees");
            assert!(p.trees[0].2[1] >= p.trees[p.trees.len() - 1].2[1], "the first row nearest the eye (south)");
            for (i, a) in p.trees.iter().enumerate() {
                for b in &p.trees[..i] {
                    let apart = (a.2[0] - b.2[0]).hypot(a.2[1] - b.2[1]);
                    assert!(apart >= (a.1.radius + b.1.radius) * WIDE, "{asked}: crowns {} and {} meet", a.0, b.0);
                }
            }
        }
        assert!(placed(&[], 7).is_none());
    }
}
