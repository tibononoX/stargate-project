//! Its rivers' beds as its land lets them be (rust-plan/24, RW1). A bed is told from its map's cells, some 104 km wide, mixed evenly from one to the next: where a range ends within one, or a
//! coast lies there, the land a river really crosses falls hundreds of metres under it, and its water stood on a dike or hung over the sea. Here each comes down to that land, asked of the
//! rule that makes the tiles (`world/rules/tile.wgsl` `bareAt`), and still falls all the way to where it ends.
use base::num::{M8, V3 as Way, V4, Wide};

use super::chords::{Bent, mid, sub};
use crate::given::Tile_;
use crate::map::crew::Crew;
use crate::map::ways::{Grid, V3, long, unit};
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

/// Each cell's river's bed where it leaves the cell, where it begins there (none comes in), and at a quarter, half and three quarters of its way through the next, m over the sea; how far
/// its water has still to go from where it leaves the cell (none runs there: from its middle) to where it ends, in its sea or in a lake with no way out, m.
pub struct Beds {
    pub tile: Box<Tile_>,
    pub leaves: Vec<f32>,
    pub begins: Vec<f32>,
    pub on: Vec<[f32; 3]>,
    pub far: Vec<f64>,
}
/// A piece of a river: which beds it runs between (`Told`), its land along it from the one to the other.
#[derive(Clone, Copy, Default)]
struct Piece {
    from: usize,
    to: usize,
    land: [f32; 8],
    /// Where it begins no lower than this: the lake it came out of, as it leaves its shore.
    from_least: f64,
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
    pub fn new(plan: &MapPlan, map: &GlobeMap, (grid, wander): (&Grid, &[V3]), (tile, cells): (Tile_, &[V4<f32>]), crew: Crew<'_>) -> Beds {
        let (w, v) = (&plan.water, &plan.valleys);
        let n = w.down.len();
        let bare = Bare { tile: &tile, cells, summers: &plan.summers };
        let bed = |c: usize| f64::from(v.bed[c]);
        // (Where it leaves a cell: halfway to the next one's bed, or to its lake's level; its mouth.)
        let under = |c: usize, d: usize| if v.runs(d) { bed(d) } else { w.lake_of(d).map_or(bed(c), |l| l.level) };
        let leaves = |c: usize| w.next(c).map_or(f64::from(v.mouth[c]), |d| (bed(c) + under(c, d)) / 2.0);
        let next = |c: usize| w.next(c).or(usize::try_from(w.into[c]).ok()).filter(|_| v.runs(c));
        // (The lake it ends in, or the lowest of a dry one: on to its middle.)
        let ends = |c: usize| w.next(c).filter(|d| next(*d).is_none());
        let mut told = Told { n, beds: vec![f64::NAN; 5 * n] };
        for c in (0..n).filter(|c| next(*c).is_some()) {
            (told.beds[c], told.beds[n + c]) = (leaves(c), bed(c));
        }
        // (Out of a lake it begins at its level, under its middle.)
        let level = |u: usize| w.lake_of(u).filter(|_| !v.runs(u)).map(|l| l.level);
        for (c, u) in (0..n).filter(|c| next(*c).is_some()).flat_map(|c| v.into_cell(c).iter().map(move |u| (c, *u as usize))) {
            if let Some(level) = level(u) {
                told.beds[u] = level;
            }
            for k in 0..3 {
                let at = told.on(u, k);
                told.beds[at] = level(u).map_or_else(
                    || bent((k + 1) as f64 / 4.0, [(bed(u) + bed(c)) / 2.0, bed(c), leaves(c)]),
                    |l| [l, l + (0.45 * (bed(c) - l)).clamp(-3.0, 0.0), (bed(c) + leaves(c)).min(2.0 * l) / 2.0][k],
                );
            }
        }
        for (c, d) in (0..n).filter(|c| next(*c).is_some()).filter_map(|c| ends(c).map(|d| (c, d))) {
            told.beds[n + d] = under(c, d);
            for k in 0..3 {
                let at = told.on(c, k);
                told.beds[at] = leaves(c) + (under(c, d) - leaves(c)) * (k + 1) as f64 / 4.0;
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
            let mut out = Pieces::with_capacity(4 * ups.len() + 4);
            let mut lay = |way: Bent, u: usize, to: usize| {
                let nodes = [u, told.on(u, 0), told.on(u, 1), told.on(u, 2), to];
                // (Out of a lake its first piece is level with it: under its water, whatever its shore.)
                let still = level(u).filter(|_| to == c).map_or(f32::NEG_INFINITY, |l| (l + UNDER) as f32 + 0.5);
                out.extend((0..4).map(|k| {
                    let crossed = land(way.at(k as f64 / 4.0), way.at((k + 1) as f64 / 4.0));
                    Piece {
                        from: nodes[k],
                        to: nodes[k + 1],
                        land: if k == 0 { crossed.map(|v| v.max(still)) } else { crossed },
                        from_least: if k == 1 { f64::from(still) - UNDER - 3.0 } else { f64::NEG_INFINITY },
                    }
                }));
            };
            for u in ups.iter().map(|u| *u as usize) {
                lay(Bent { start: if v.runs(u) { mid(wander[u], here) } else { grid.ways[u] }, here, end }, u, c);
            }
            if let Some(d) = ends(c) {
                lay(Bent::straight(end, grid.ways[d]), c, told.begins(d));
            }
            if ups.is_empty() {
                out.insert(0, Piece { from: told.begins(c), to: c, land: land(here, end), from_least: f64::NEG_INFINITY });
            }
            out
        });
        // Never under what it ends in: its lake's level, its mouth.
        let mut least = vec![f64::NAN; n];
        let down: Vec<usize> = w.order.iter().map(|c| *c as usize).filter(|c| next(*c).is_some()).collect();
        for c in &down {
            least[*c] = match (ends(*c), w.next(*c)) {
                (Some(d), _) => under(*c, d),
                (None, Some(d)) => least[d],
                (None, None) => leaves(*c),
            };
        }
        settle(&mut told.beds, &all, (&down, &least));
        debug_assert_eq!(map.size * map.size * 6, n);
        Beds {
            tile: Box::new(tile),
            leaves: told.beds[..n].iter().map(|v| *v as f32).collect(),
            begins: told.beds[n..2 * n].iter().map(|v| *v as f32).collect(),
            on: told.beds[2 * n..].chunks_exact(3).map(|v| core::array::from_fn(|k| v[k] as f32)).collect(),
            far: to_go(plan, (grid, wander)),
        }
    }
}
/// The rivers' beds brought down till each lies so far under its land all along (`all`, a cell's pieces; `down`, the cells as their water goes; `least`, never under this).
fn settle(beds: &mut [f64], all: &[Pieces], (down, least): (&[usize], &[f64])) {
    for _ in 0..SWEEPS {
        for (c, p) in down.iter().rev().flat_map(|c| all[*c].iter().map(move |p| (*c, p))) {
            let [mut a, mut b] = [beds[p.from], beds[p.to]];
            // (Its line's ends brought down as little as sets it so far under its land all along.)
            for (k, land) in p.land.iter().enumerate() {
                let t = k as f64 / 7.0;
                let over = a + (b - a) * t - (f64::from(*land) - UNDER).max(least[c]);
                if over > 0.0 {
                    let by = over / ((1.0 - t) * (1.0 - t) + t * t);
                    (a, b) = (a - by * (1.0 - t), b - by * t);
                }
            }
            a = a.max(least[c]).max(p.from_least);
            (beds[p.from], beds[p.to]) = (a, beds[p.to].min(b).min(a).max(least[c]));
        }
    }
    // (Down all the way, whatever the last going over left.)
    for p in down.iter().rev().flat_map(|c| all[*c].iter()) {
        beds[p.to] = beds[p.to].min(beds[p.from]);
    }
}
/// How far each cell's river has still to go (`Beds::far`), those nearest their end first: through the next cell as its line is laid there (`Cutter::chords`); from the middle of a lake it
/// runs through, on by the river out of it.
fn to_go(plan: &MapPlan, (grid, wander): (&Grid, &[V3])) -> Vec<f64> {
    let (w, v, radius_m) = (&plan.water, &plan.valleys, plan.ground.radius_km * 1000.0);
    let next = |c: usize| w.next(c).or(usize::try_from(w.into[c]).ok()).filter(|_| v.runs(c));
    let apart = |a: V3, b: V3| long(sub(b, a)) * radius_m;
    let mut far = vec![0.0; w.down.len()];
    for c in w.order.iter().map(|c| *c as usize) {
        far[c] = match (next(c), w.next(c)) {
            (Some(to), None) => apart(mid(wander[c], wander[to]), wander[to]),
            (Some(_), Some(d)) => {
                let end = mid(wander[c], wander[d]);
                let way = next(d).map_or(Bent::straight(end, grid.ways[d]), |on| Bent { start: end, here: wander[d], end: mid(wander[d], wander[on]) });
                far[d] + way.long(radius_m)
            }
            (None, Some(d)) => far[d] + next(d).map_or(apart(grid.ways[c], grid.ways[d]), |on| apart(grid.ways[c], wander[d]) + apart(wander[d], mid(wander[d], wander[on]))),
            (None, None) => 0.0,
        };
    }
    far
}
/// So far along a river's way through a cell, its bed, told where it comes in, in the middle and where it leaves.
pub fn bent(t: f64, beds: [f64; 3]) -> f64 {
    (1.0 - t) * (1.0 - t) * beds[0] + 2.0 * t * (1.0 - t) * beds[1] + t * t * beds[2]
}
