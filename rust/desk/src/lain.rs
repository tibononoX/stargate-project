//! Fallen trees laid from end to end (docs/seeded-trees-plan/10, phase 1; today's `forest.ts` `leanAt`): a tree that lies rests along the land
//! between its foot and its far end, over any hump between, not by the slope at its foot alone, which left a long log in a hump or over a hollow.
//! Worked out once a tree, as its tile is there, for the chart as it lies; its foot's slope till then.
use std::collections::HashMap;

use world::moment::Chart;
use world::patch::trees::Tile;
use world::woods::{Standing, Woods};
use world::worlds::Placed;

use crate::pool::Grown;

/// So many laid a beat at the most (each reads its tile's squares).
const EACH_BEAT: usize = 24;
/// So many kept at the most: forgotten all at once past it, worked out again as they are seen.
const KEPT: usize = 20_000;

/// Each lying tree's slope as laid, by its face and its cell; the chart they were laid on.
#[derive(Default)]
pub struct Lain {
    chart: Option<[f64; 3]>,
    kept: HashMap<(usize, u64, u64), [f64; 2]>,
    /// The room of a beat's own lists, kept so that a beat asks for no memory: those found, with their tile and their end; one tile's; as laid.
    found: Vec<(Tile, Standing, [f64; 2])>,
    one: Vec<(Standing, [f64; 2])>,
    laid: Vec<Option<[f64; 2]>>,
}

/// Its own place, exactly: two trees whose cells round alike are two (a standing one took a fallen one's slope so, its roots tilted up off one side).
fn key(t: &Standing) -> (usize, u64, u64) {
    (t.face, t.cell[0].to_bits(), t.cell[1].to_bits())
}

impl Lain {
    /// Those of the woods' tiles that lie, not laid yet: laid. Forgotten when the chart is laid anew, or past `KEPT`.
    pub fn lay(&mut self, woods: &mut Woods, grown: &Grown, p: &Placed, chart: &Chart) {
        let at = chart.way([0.0, 0.0], p.globe.radius);
        if self.chart != Some(at) || self.kept.len() > KEPT {
            self.chart = Some(at);
            self.kept.clear();
            // (Room for all of them at once.)
            self.kept.reserve(KEPT + EACH_BEAT);
            self.one.reserve(EACH_BEAT);
            self.found.reserve(EACH_BEAT);
            self.laid.reserve(EACH_BEAT);
        }
        self.found.clear();
        for (tile, trees) in woods.tiles() {
            for t in trees.iter().filter(|t| !self.kept.contains_key(&key(t))) {
                if self.found.len() >= EACH_BEAT {
                    break;
                }
                let Some((_, m)) = grown.model(t.tree) else { continue };
                if let Some(e) = m.end.filter(|_| m.lies) {
                    // (Its far end turned as it is, as big as it is.)
                    let (c, s) = (t.size * t.turn.cos(), t.size * t.turn.sin());
                    self.found.push((tile, *t, [e[0] * c - e[2] * s, e[0] * s + e[2] * c]));
                }
            }
        }
        // (A tile's at once: its squares read once.)
        self.found.sort_unstable_by_key(|n| (n.0.face, n.0.i, n.0.j));
        for one in self.found.chunk_by(|a, b| a.0 == b.0) {
            self.one.clear();
            self.one.extend(one.iter().map(|n| (n.1, n.2)));
            woods.lying(p, chart, one[0].0, &self.one, &mut self.laid);
            for (n, lean) in one.iter().zip(&self.laid) {
                if let Some(lean) = lean {
                    self.kept.insert(key(&n.1), *lean);
                }
            }
        }
    }
    /// How a tree is laid: as it lies along the land, once it is laid; its foot's slope, `foot`, else (and for every tree that stands).
    pub fn lean(&self, t: &Standing, foot: [f64; 2]) -> [f64; 2] {
        self.kept.get(&key(t)).copied().unwrap_or(foot)
    }
}

/// How many dead ones in one, of those broken or fallen, bear a young tree of their own kind (today's `treeStands.ts` `NURSE`, its first: today's
/// game reads it alone, a land's whose trees stand apart too; the owner, 2026-12-16: "maybe a new baby tree can grow out of a dead one").
pub const NURSE: f64 = 0.4;

/// The young tree that grows on a dead one (today's `forest.ts` `nursed`): where its wood is torn or on top of it (`perch`), its own kind's young,
/// 0.32 to 0.54 of its size, by its own draws; none on most. `t` the dead one, standing at `[x, z]` on the chart, laid by `lean`: which of the pool
/// the young one is, where it stands, its size.
pub fn nursed(grown: &Grown, t: &Standing, [x, z]: [f64; 2], lean: [f64; 2]) -> Option<(usize, [f64; 3], f64)> {
    let (_, m) = grown.model(t.tree)?;
    let perch = m.perch?;
    let n = world::woods::draw_of(t.place, 7);
    let byte = |at: u32| f64::from((n >> at) & 255) / 256.0;
    if byte(0) >= NURSE {
        return None;
    }
    let ages = forms::age::AGES.len();
    let (young, _) = grown.model(t.tree / ages * ages)?;
    let (c, s) = (t.size * t.turn.cos(), t.size * t.turn.sin());
    let [dx, dz] = [perch[0] * c - perch[2] * s, perch[0] * s + perch[2] * c];
    let lies = if m.lies { 1.0 } else { 0.0 };
    Some((young, [x + dx, t.foot + perch[1] * t.size + lies * (lean[0] * dx + lean[1] * dz), z + dz], 0.32 + 0.22 * byte(8)))
}
