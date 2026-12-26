//! Its rivers' beds as its land lets them be (rust-plan/24, RW1). A bed is told from its map's cells, some 104 km wide, mixed evenly from one to the next: where a range ends within one, or a
//! coast lies there, the land a river really crosses falls hundreds of metres under it, and its water stood on a dike or hung over the sea. Here each comes down to that land, asked of the
//! rule that makes the tiles (`world/rules/tile.wgsl` `bareAt`), and still falls all the way to where it ends.
use base::num::{M8, V3 as Way, V4, Wide};

use super::chords::{Bent, mid};
use crate::given::Tile_;
use crate::map::crew::Crew;
use crate::map::ways::{V3, unit};
use crate::map::{GlobeMap, MapPlan};
use crate::tile::eight::State;

/// So far under its land a river's line lies at the least, m: its banks.
pub const UNDER: f64 = 4.0;
/// How many times all its rivers are gone over.
const SWEEPS: usize = 4;

/// Its land as its tiles make it, before any valley is cut in it.
#[derive(Clone, Copy)]
pub struct Bare<'a> {
    pub tile: &'a Tile_,
    pub cells: &'a [V4<f32>],
    pub summers: &'a [f32],
}
impl Bare<'_> {
    /// How high it stands where a river told to run by these crosses it, m over its sea.
    pub fn high(&self, ways: &[V3; 8]) -> [f32; 8] {
        let at = |i: usize| f32::lanes(|k| ways[k][i] as f32);
        let mut s = State::new(self.tile, self.cells, &[], self.summers);
        s.bareAt(M8::all(true), Way::new(at(0), at(1), at(2)));
        s.g_h.array()
    }
}

/// Each cell's river's bed where it leaves the cell, where it begins there (none comes in), and at a quarter, half and three quarters of its way through the next, m over the sea.
pub struct Beds {
    pub tile: Box<Tile_>,
    pub leaves: Vec<f32>,
    pub begins: Vec<f32>,
    pub on: Vec<[f32; 3]>,
}
/// A piece of a river: which beds it runs between (`Told`), its land along it from the one to the other.
#[derive(Clone, Copy, Default)]
struct Piece {
    from: usize,
    to: usize,
    land: [f32; 8],
}
/// Those of a cell: four of each river that comes in, or one from its source.
type Pieces = Vec<Piece>;
/// A list of them all: where they leave, where they begin, on their way.
struct Told {
    n: usize,
    beds: Vec<f64>,
}
impl Told {
    fn begins(&self, c: usize) -> usize {
        self.n + c
    }
    fn on(&self, u: usize, k: usize) -> usize {
        2 * self.n + 3 * u + k
    }
}

impl Beds {
    pub fn new(plan: &MapPlan, map: &GlobeMap, wander: &[V3], (tile, cells): (Tile_, &[V4<f32>]), crew: Crew<'_>) -> Beds {
        let (w, v) = (&plan.water, &plan.valleys);
        let n = w.down.len();
        let bare = Bare { tile: &tile, cells, summers: &plan.summers };
        let bed = |c: usize| f64::from(v.bed[c]);
        // (Where it meets a cell's water: halfway to the next river's bed, or a lake's level; its mouth.)
        let leaves = |c: usize| match w.next(c) {
            Some(d) if v.runs(d) => (bed(c) + bed(d)) / 2.0,
            Some(d) => w.lake_of(d).map_or(bed(c), |l| l.level),
            None => f64::from(v.mouth[c]),
        };
        let next = |c: usize| w.next(c).or(usize::try_from(w.into[c]).ok()).filter(|_| v.runs(c));
        let mut told = Told { n, beds: vec![f64::NAN; 5 * n] };
        for c in (0..n).filter(|c| next(*c).is_some()) {
            (told.beds[c], told.beds[n + c]) = (leaves(c), bed(c));
        }
        for (c, u) in (0..n).filter(|c| next(*c).is_some()).flat_map(|c| v.into_cell(c).iter().map(move |u| (c, *u as usize))) {
            for k in 0..3 {
                let at = told.on(u, k);
                told.beds[at] = bent((k + 1) as f64 / 4.0, [(bed(u) + bed(c)) / 2.0, bed(c), leaves(c)]);
            }
        }
        // Its land along each piece, eight places of it, both its ends among them.
        let all: Vec<Pieces> = crew.fill(n, |c| {
            let Some(d) = next(c) else { return Pieces::new() };
            let (here, end) = (wander[c], mid(wander[c], wander[d]));
            let land = |a: V3, b: V3| {
                bare.high(&core::array::from_fn(|k| {
                    let t = k as f64 / 7.0;
                    unit(core::array::from_fn(|i| a[i] + t * (b[i] - a[i])))
                }))
            };
            let ups = v.into_cell(c);
            if ups.is_empty() {
                return vec![Piece { from: told.begins(c), to: c, land: land(here, end) }];
            }
            let mut out = Pieces::with_capacity(4 * ups.len());
            for u in ups.iter().map(|u| *u as usize) {
                let way = Bent { start: mid(wander[u], here), here, end };
                let nodes = [u, told.on(u, 0), told.on(u, 1), told.on(u, 2), c];
                out.extend((0..4).map(|k| Piece { from: nodes[k], to: nodes[k + 1], land: land(way.at(k as f64 / 4.0), way.at((k + 1) as f64 / 4.0)) }));
            }
            out
        });
        // Never under what it ends in: its lake's level, its mouth.
        let mut least = vec![f64::NAN; n];
        let down: Vec<usize> = w.order.iter().map(|c| *c as usize).filter(|c| next(*c).is_some()).collect();
        for c in &down {
            least[*c] = w.next(*c).filter(|d| v.runs(*d)).map_or_else(|| leaves(*c), |d| least[d]);
        }
        for _ in 0..SWEEPS {
            for (c, p) in down.iter().rev().flat_map(|c| all[*c].iter().map(move |p| (*c, p))) {
                let [mut a, mut b] = [told.beds[p.from], told.beds[p.to]];
                // (Its line's ends brought down as little as sets it so far under its land all along.)
                for (k, land) in p.land.iter().enumerate() {
                    let t = k as f64 / 7.0;
                    let over = a + (b - a) * t - (f64::from(*land) - UNDER).max(least[c]);
                    if over > 0.0 {
                        let by = over / ((1.0 - t) * (1.0 - t) + t * t);
                        (a, b) = (a - by * (1.0 - t), b - by * t);
                    }
                }
                a = a.max(least[c]);
                (told.beds[p.from], told.beds[p.to]) = (a, told.beds[p.to].min(b).min(a).max(least[c]));
            }
        }
        // (Down all the way, whatever the last going over left.)
        for p in down.iter().rev().flat_map(|c| all[*c].iter()) {
            told.beds[p.to] = told.beds[p.to].min(told.beds[p.from]);
        }
        debug_assert_eq!(map.size * map.size * 6, n);
        Beds {
            tile: Box::new(tile),
            leaves: told.beds[..n].iter().map(|v| *v as f32).collect(),
            begins: told.beds[n..2 * n].iter().map(|v| *v as f32).collect(),
            on: told.beds[2 * n..].chunks_exact(3).map(|v| core::array::from_fn(|k| v[k] as f32)).collect(),
        }
    }
}
/// So far along a river's way through a cell, its bed, told where it comes in, in the middle and where it leaves.
pub fn bent(t: f64, beds: [f64; 3]) -> f64 {
    (1.0 - t) * (1.0 - t) * beds[0] + 2.0 * t * (1.0 - t) * beds[1] + t * t * beds[2]
}
