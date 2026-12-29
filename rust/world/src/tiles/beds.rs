//! Its rivers' beds as its land lets them be (rust-plan/24, RW1). A bed is told from its map's cells, some 104 km wide, mixed evenly from one to the next: where a range ends within one, or a
//! coast lies there, the land a river really crosses falls hundreds of metres under it, and its water stood on a dike or hung over the sea. Here each comes down to that land, asked of the
//! rule that makes the tiles (`world/rules/tile.wgsl` `bareAt`), and still falls all the way to where it ends.
use std::collections::HashMap;

use base::num::{M8, V2, V3 as Way, V4, Wide};

use super::chords::{Bent, mid, sub};
use super::cones::{Cones, GULLY, MOST};
use crate::given::Tile_;
use crate::map::crew::Crew;
use crate::map::ways::{Grid, V3, dot, long, unit};
use crate::map::{GlobeMap, MapPlan};
use crate::tile::eight::State;

/// So far under its land a river's line lies at the least, m: its banks.
pub const UNDER: f64 = 4.0;
/// How many times all its rivers are gone over.
const SWEEPS: usize = 4;
/// Two rivers on their way to one mouth: the one stands no higher over the other than so much of what lies between them. (Each by its own land, two ran side by side for 60 km of world 3000, one
/// 90 m over the other 100 m off it, and a brook that came down to the one was lifted by the other, by 33 m: 2026-12-27.)
const BESIDE: f64 = 0.05;

/// Its land as its tiles make it, its volcanoes over it, before any valley is cut in it.
#[derive(Clone, Copy)]
pub struct Bare<'a> {
    pub tile: &'a Tile_,
    pub cells: &'a [V4<f32>],
    pub summers: &'a [f32],
    pub cones: &'a Cones,
    /// Their craters filled to the brim: a great river's bed was brought down to the floor of one, and all below it with it, in a gorge through its rim.
    pub lids: bool,
}
impl Bare<'_> {
    /// How high it stands where a river told to run by these crosses it, m over its sea.
    pub fn high(&self, ways: &[V3; 8]) -> [f32; 8] {
        let at = |i: usize| f32::lanes(|k| ways[k][i] as f32);
        let q = Way::new(at(0), at(1), at(2));
        let (first, last) = (self.cones.near(ways[0]), self.cones.near(ways[7]));
        if first.is_empty() && last.is_empty() {
            let mut s = State::new(self.tile, self.cells, &[], self.summers);
            s.bareAt(M8::all(true), q);
            return s.g_h.array();
        }
        let mut lists = [V4::new(0.0, 0.0, 0.0, 0.0); 6 * MOST];
        let mut many = 0;
        for n in first.iter().chain(last.iter().filter(|n| !first.contains(n))) {
            lists[3 * many..][..3].copy_from_slice(&self.cones.told[usize::from(self.lids)][*n as usize]);
            many += 1;
        }
        let tile = Tile_ { volcanoes: V2::new(0, many as i32), ..*self.tile };
        let mut s = State::new(&tile, self.cells, &lists[..3 * many], self.summers);
        s.bareAt(M8::all(true), q);
        (s.g_h + s.g_rise).array()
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
    /// On a volcano, a piece's bed at the eight places its land is asked, m, by its cell and which of that cell's it is (`steps`).
    pub steps: HashMap<(u32, u32), [f32; 8]>,
}
impl Beds {
    /// Its bed at eight places of a cell's piece, where it runs over a volcano: the river that comes in the so manieth, in four (its source's way out, alone: 0); past them all, in four, on into the
    /// lake it ends in.
    pub fn steps(&self, c: usize, piece: usize) -> Option<&[f32; 8]> {
        self.steps.get(&(c as u32, piece as u32))
    }
}
/// A piece of a river: which beds it runs between (`Told`), its land along it from the one to the other.
#[derive(Clone, Copy, Default)]
struct Piece {
    from: usize,
    to: usize,
    land: [f32; 8],
    /// Whether it runs over a volcano: its bed goes by its land there from place to place, and not straight from the one end to the other. A piece is some 25 km long, and one that came down into the sea
    /// had all of it at the sea's level: up a volcano 13 km high that stands in the sea, a gorge 1,900 m deep (ticket 214).
    climbs: bool,
    /// Where it begins no lower than this: the lake it came out of, as it leaves its shore.
    from_least: f64,
}
impl Piece {
    /// The highest its bed may be by its land at one of its eight places, m, on a volcano: in a gully, the less deep the nearer its sea or its lake (`least`).
    fn under(&self, k: usize, least: f64) -> f64 {
        let land = f64::from(self.land[k]);
        (land - (0.1 * (land - least)).clamp(UNDER, GULLY)).max(least)
    }
    /// Its bed at each of the eight, down all the way between its two ends.
    fn steps(&self, [from, to]: [f64; 2], least: f64) -> [f32; 8] {
        let mut at = from;
        core::array::from_fn(|k| {
            at = if k == 7 { to } else { at.min(if k == 0 { from } else { self.under(k, least) }).max(to) };
            at as f32
        })
    }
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
    pub fn new(plan: &MapPlan, map: &GlobeMap, (grid, wander): (&Grid, &[V3]), (tile, cells, cones): (Tile_, &[V4<f32>], &Cones), crew: Crew<'_>) -> Beds {
        let (w, v) = (&plan.water, &plan.valleys);
        let n = w.down.len();
        let bare = Bare { tile: &tile, cells, summers: &plan.summers, cones, lids: true };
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
        let way_in = |u: usize, c: usize, d: usize| Bent { start: if v.runs(u) { mid(wander[u], wander[c]) } else { grid.ways[u] }, here: wander[c], end: mid(wander[c], wander[d]) };
        let mut all: Vec<Pieces> = crew.fill(n, |c| {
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
                    let (a, b) = (way.at(k as f64 / 4.0), way.at((k + 1) as f64 / 4.0));
                    let crossed = land(a, b);
                    Piece {
                        from: nodes[k],
                        to: nodes[k + 1],
                        land: if k == 0 { crossed.map(|v| v.max(still)) } else { crossed },
                        climbs: cones.on(a, b),
                        from_least: if k == 1 { f64::from(still) - UNDER - 3.0 } else { f64::NEG_INFINITY },
                    }
                }));
            };
            for u in ups.iter().map(|u| *u as usize) {
                lay(way_in(u, c, d), u, c);
            }
            if let Some(d) = ends(c) {
                lay(Bent::straight(end, grid.ways[d]), c, told.begins(d));
            }
            if ups.is_empty() {
                out.insert(0, Piece { from: told.begins(c), to: c, land: land(here, end), climbs: cones.on(here, end), from_least: f64::NEG_INFINITY });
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
        for c in down.iter().copied().filter(|c| v.into_cell(*c).len() > 1) {
            let Some(d) = next(c) else { continue };
            let ways: Vec<(Bent, bool)> = v.into_cell(c).iter().map(|u| (way_in(*u as usize, c, d), level(*u as usize).is_some())).collect();
            side_by_side(&mut all[c], &told.beds, &ways, plan.ground.radius_km * 1000.0);
        }
        settle(&mut told.beds, &all, (&down, &least));
        debug_assert_eq!(map.size * map.size * 6, n);
        let mut steps = HashMap::new();
        for c in &down {
            for (k, p) in all[*c].iter().enumerate().filter(|(_, p)| p.climbs) {
                steps.insert((*c as u32, k as u32), p.steps([told.beds[p.from], told.beds[p.to]], least[*c]));
            }
        }
        Beds {
            tile: Box::new(tile),
            leaves: told.beds[..n].iter().map(|v| *v as f32).collect(),
            begins: told.beds[n..2 * n].iter().map(|v| *v as f32).collect(),
            on: told.beds[2 * n..].chunks_exact(3).map(|v| core::array::from_fn(|k| v[k] as f32)).collect(),
            far: to_go(plan, (grid, wander)),
            steps,
        }
    }
}
/// The rivers that come into a cell, four pieces of each (`Piece`), held to one another (`BESIDE`): the land of each no higher than the line of any beside it lets it stand. Not under a lake one
/// comes out of (`ways`: each one's, whether it does).
fn side_by_side(pieces: &mut [Piece], beds: &[f64], ways: &[(Bent, bool)], radius_m: f64) {
    let nodes: Vec<[V3; 5]> = ways.iter().map(|w| core::array::from_fn(|k| w.0.at(k as f64 / 4.0))).collect();
    let lines: Vec<[f64; 2]> = pieces[..4 * ways.len()].iter().map(|p| [beds[p.from], beds[p.to]]).collect();
    let on = |a: V3, b: V3, t: f64| -> V3 { core::array::from_fn(|i| a[i] + t * (b[i] - a[i])) };
    for (n, k) in (0..4 * ways.len()).flat_map(|n| (0..8).map(move |k| (n, k))).filter(|(n, _)| !(ways[n / 4].1 && n % 4 == 0)) {
        let p = on(nodes[n / 4][n % 4], nodes[n / 4][n % 4 + 1], k as f64 / 7.0);
        for m in (0..4 * ways.len()).filter(|m| m / 4 != n / 4) {
            let (a, b) = (nodes[m / 4][m % 4], nodes[m / 4][m % 4 + 1]);
            let (ab, ap) = (sub(b, a), sub(p, a));
            let t = (dot(ap, ab) / dot(ab, ab).max(1e-30)).clamp(0.0, 1.0);
            let most = lines[m][0] + t * (lines[m][1] - lines[m][0]) + BESIDE * radius_m * long(sub(p, on(a, b, t))) + UNDER;
            pieces[n].land[k] = pieces[n].land[k].min(most as f32);
        }
    }
}
/// The rivers' beds brought down till each lies so far under its land all along (`all`, a cell's pieces; `down`, the cells as their water goes; `least`, never under this).
fn settle(beds: &mut [f64], all: &[Pieces], (down, least): (&[usize], &[f64])) {
    for _ in 0..SWEEPS {
        for (c, p) in down.iter().rev().flat_map(|c| all[*c].iter().map(move |p| (*c, p))) {
            let [mut a, mut b] = [beds[p.from], beds[p.to]];
            if p.climbs {
                // (Under its land where it begins; where it ends, under all it has crossed.)
                a = a.min(p.under(0, least[c]));
                b = (0..8).fold(b, |b, k| b.min(p.under(k, least[c])));
            }
            // (Its line's ends brought down as little as sets it so far under its land all along.)
            for (k, land) in p.land.iter().enumerate().filter(|_| !p.climbs) {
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
