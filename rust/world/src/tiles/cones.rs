//! Its volcanoes as its rivers know them (ticket 214): which stand by each of its map's cells, how high they lift the land there. Its rivers' beds were told by the land without them: a stream ran at
//! its plain's height under a volcano 13 km high, its valley's sides pressed into walls. Now they run at the land's own height, go round one that stands in their way, and are none under one.
use core::cmp::Ordering;
use core::f64::consts::PI;

use base::num::V4;
use base::sums;

use super::bowls::is_great;
use super::chords::{Bent, WANDER, mid, off_by, sub, warped};
use crate::map::MapPlan;
use crate::map::crew::Crew;
use crate::map::lattices::span;
use crate::map::volcanoes::Volcano;
use crate::map::ways::{Grid, V3, angle, cell_of, cross, dot, unit};

/// The lowest that counts, m.
const LEAST: f64 = 150.0;
/// So many by one cell at the most, the highest; so far from a cell's middle one's foot may be and it stands by it, in cells.
pub const MOST: usize = 40;
const BY: f64 = 1.0;
/// A river is led round where one lifts the land on its way by more than so much, m; so many places aside are tried each way; what a metre further off its own way counts, m of its land.
const LED: f64 = 200.0;
const TRIED: i32 = 4;
const FURTHER: f64 = 0.01;
/// How deep under its land all along one down a volcano's side runs, m, at the most (`twigs.rs` `lay`); so far beside it, m, its side is looked at.
pub const GULLY: f64 = 60.0;
const BESIDE: f64 = 400.0;
/// One whose foot is no further from its middle than so many times as far as its streams lie apart has none on it, where it stands so high, m.
const NARROW: f64 = 3.0;
const STANDS: f64 = 250.0;

/// One: where a river told to run by crosses its top; whether its map's cells hold it themselves, spread over them.
pub struct Cone {
    pub of: Volcano,
    pub top: V3,
    pub on_map: bool,
}
/// Which of some stand by each of its map's cells.
#[derive(Default)]
pub(super) struct ByCell {
    /// Where those by each cell begin; which they are.
    rows: Vec<u32>,
    which: Vec<u32>,
    size: usize,
}
impl ByCell {
    /// Of `all`, where each is and how far round it reaches (radians); by one cell in this order.
    pub(super) fn new(grid: &Grid, all: impl Iterator<Item = (V3, f64)>, first: impl Fn(usize, usize) -> Ordering) -> ByCell {
        let size = grid.size;
        let cell = PI / 2.0 / size as f64;
        let mut by: Vec<(u32, u32)> = Vec::new();
        for (n, (at, reach)) in all.enumerate() {
            let reach = reach + BY * cell;
            let near = sums::cos(reach.min(PI));
            for (face, [i0, i1, j0, j1]) in (0..6).filter_map(|face| Some((face, span(face, at, reach, size as i32)?))) {
                for (i, j) in (j0..=j1).flat_map(|j| (i0..=i1).map(move |i| (i, j))) {
                    let k = (face * size + j as usize) * size + i as usize;
                    if dot(grid.ways[k], at) > near {
                        by.push((k as u32, n as u32));
                    }
                }
            }
        }
        by.sort_unstable_by(|a, b| a.0.cmp(&b.0).then(first(a.1 as usize, b.1 as usize)).then(a.1.cmp(&b.1)));
        let mut rows = vec![0; grid.len() + 1];
        by.iter().for_each(|(k, _)| rows[*k as usize + 1] += 1);
        (0..grid.len()).for_each(|k| rows[k + 1] += rows[k]);
        ByCell { rows, which: by.into_iter().map(|b| b.1).collect(), size }
    }
    /// Those by a cell.
    pub(super) fn of(&self, c: usize) -> &[u32] {
        &self.which[self.rows[c] as usize..self.rows[c + 1] as usize]
    }
    /// Those by a way, so many at the most.
    pub(super) fn near(&self, d: V3, most: usize) -> &[u32] {
        let row = self.of(cell_of(d, self.size));
        &row[..row.len().min(most)]
    }
}
/// One with no crater.
fn lid(v: &Volcano) -> Volcano {
    Volcano { deep: 0.0, crater: 0.0, ..*v }
}
#[derive(Default)]
pub struct Cones {
    pub all: Vec<Cone>,
    /// As the rule reads them (`world/rules/tilePlates.wgsl` `volcano`): with their craters, for its streams; without, for its rivers' beds.
    pub told: [Vec<[V4<f32>; 3]>; 2],
    /// By each cell, the highest first.
    by: ByCell,
    size: usize,
    radius_km: f64,
}
impl Cones {
    pub fn new<'a>(plan: &MapPlan, small: impl Iterator<Item = &'a Volcano>, grid: &Grid) -> Cones {
        let (size, radius_km) = (grid.size, plan.ground.radius_km);
        // (Of a low one a great crater counts by itself.)
        let counts = |v: &Volcano| !v.is_crater() && (v.high > LEAST || is_great(v, radius_km));
        let of = |v: &Volcano, on_map: bool| counts(v).then(|| Cone { of: *v, top: warped(v.at, radius_km, 0.0), on_map });
        let all: Vec<Cone> = plan.volcanoes.iter().filter_map(|v| of(v, true)).chain(small.filter_map(|v| of(v, false))).collect();
        Cones {
            told: [all.iter().map(|c| super::lists::told(&c.of)).collect(), all.iter().map(|c| super::lists::told(&lid(&c.of))).collect()],
            by: ByCell::new(grid, all.iter().map(|c| (c.of.at, c.of.wide)), |a, b| all[b].of.high.total_cmp(&all[a].of.high)),
            all,
            size,
            radius_km,
        }
    }
    /// Its great crater so deep, m, as its rivers leave it (`bowls.rs`): for its rivers' beds too.
    pub(super) fn dug(&mut self, n: usize, deep: f64) {
        self.all[n].of.deep = deep;
        self.told.iter_mut().for_each(|t| t[n] = super::lists::told(&self.all[n].of));
    }
    /// Those by a way.
    pub fn near(&self, d: V3) -> &[u32] {
        self.by.near(d, MOST)
    }
    /// How high they lift the land a river told to run by there crosses, m, as cells so wide (radians) show them; those its map's cells hold alone, or all.
    pub fn rise(&self, way: V3, cell: f64, on_map: bool) -> f64 {
        self.lifts(way, |v, off| v.rise(off, cell), on_map)
    }
    /// How rough they make it there, as mountains are, 0 to 1.
    pub fn rough(&self, way: V3) -> f64 {
        let near = self.near(way);
        if near.is_empty() {
            return 0.0;
        }
        let d = self.read(way);
        near.iter().map(|n| &self.all[*n as usize].of).map(|v| v.rough(angle(v.at, d), 0.0)).fold(0.0, f64::max)
    }
    /// The same, their craters filled to the brim.
    fn lidded(&self, way: V3) -> f64 {
        self.lifts(way, |v, off| lid(v).rise(off, 0.0), false)
    }
    fn lifts(&self, way: V3, by: impl Fn(&Volcano, f64) -> f64, on_map: bool) -> f64 {
        let near = self.near(way);
        if near.is_empty() {
            return 0.0;
        }
        let d = self.read(way);
        near.iter().map(|n| &self.all[*n as usize]).filter(|c| c.on_map || !on_map).map(|c| by(&c.of, angle(c.of.at, d))).sum()
    }
    /// Whether a piece of a river runs over one, the land lifted by it somewhere along it.
    pub fn on(&self, a: V3, b: V3) -> bool {
        [a, mid(a, b), b].into_iter().any(|p| self.rise(p, 0.0, false) > LEAST) || self.over(a, b).is_some_and(|(_, up)| up > LEAST)
    }
    /// Whether a piece of a stream runs over one too narrow for streams so far apart (m) to run down it: over its very top as likely as round it, with more water than ever fell there.
    pub fn narrow(&self, a: V3, b: V3, apart: f64) -> bool {
        let (first, last) = (self.near(a), self.near(b));
        let ab = sub(b, a);
        let wide = NARROW * apart / (self.radius_km * 1000.0);
        first.iter().chain(last.iter().filter(|n| !first.contains(n))).map(|n| &self.all[*n as usize]).filter(|c| c.of.wide < wide).any(|c| {
            let t = (dot(sub(c.top, a), ab) / dot(ab, ab).max(1e-30)).clamp(0.0, 1.0);
            lid(&c.of).rise(angle(c.top, unit(core::array::from_fn(|i| a[i] + t * ab[i]))), 0.0) > STANDS
        })
    }
    /// Where one stands highest over a piece of a river: how far along it, 0 to 1, and how high they lift the land there, m.
    pub fn over(&self, a: V3, b: V3) -> Option<(f64, f64)> {
        let (first, last) = (self.near(a), self.near(b));
        let ab = sub(b, a);
        let at = |t: f64| unit(core::array::from_fn(|i| a[i] + t * ab[i]));
        first
            .iter()
            .chain(last.iter().filter(|n| !first.contains(n)))
            .map(|n| {
                let c = &self.all[*n as usize];
                let t = (dot(sub(c.top, a), ab) / dot(ab, ab).max(1e-30)).clamp(0.0, 1.0);
                (t, lid(&c.of).rise(angle(c.top, at(t)), 0.0))
            })
            .max_by(|x, y| x.1.total_cmp(&y.1))
            .filter(|(_, up)| *up > 0.0)
            .map(|(t, _)| (t, self.lidded(at(t))))
    }
    /// Whether a stream from the one place towards the other runs across a volcano's side there, and not down it: the land so far beside it falls under it by more than its gully is deep.
    pub fn aslant(&self, p: V3, (from, to): (V3, V3)) -> bool {
        let here = self.rise(p, 0.0, false);
        if here < LEAST {
            return false;
        }
        let out = unit(cross(p, sub(to, from)));
        let by = BESIDE / (self.radius_km * 1000.0);
        [by, -by].into_iter().any(|by| here - self.rise(unit(core::array::from_fn(|i| p[i] + by * out[i])), 0.0, false) > GULLY)
    }
    /// The place whose rivers are read there (`warped`).
    pub(super) fn read(&self, way: V3) -> V3 {
        (0..2).fold(way, |d, _| {
            let at = warped(d, self.radius_km, 0.0);
            unit(core::array::from_fn(|i| d[i] + way[i] - at[i]))
        })
    }
    /// Its rivers led round those that stand in their way: each cell's place where its river runs through it (`wander`), moved no further than one wanders by itself.
    pub fn round(&self, plan: &MapPlan, grid: &Grid, wander: &mut Vec<V3>, crew: Crew<'_>) {
        let (w, v) = (&plan.water, &plan.valleys);
        let next = |c: usize| w.next(c).or(usize::try_from(w.into[c]).ok()).filter(|_| v.runs(c));
        let cell = PI / 2.0 / self.size as f64;
        let radius_m = self.radius_km * 1000.0;
        for _ in 0..2 {
            let was: &[V3] = wander;
            let led = crew.fill(grid.len(), |c| {
                let own = was[c];
                let Some(d) = next(c).filter(|d| !self.near(own).is_empty() || !self.near(was[*d]).is_empty()) else { return own };
                let ups = v.into_cell(c);
                // (The land lifted along its ways through the cell, were its place there: on the mean, and the most.)
                let lifted = |here: V3| {
                    let end = mid(here, was[d]);
                    let (mut sum, mut most, mut n) = (0.0, 0.0f64, 0);
                    let mut along = |way: Bent| {
                        // (As it is cut: four pieces.)
                        for k in 0..4 {
                            let up = self.over(way.at(f64::from(k) / 4.0), way.at(f64::from(k + 1) / 4.0)).map_or(0.0, |o| o.1);
                            (sum, most, n) = (sum + up, most.max(up), n + 1);
                        }
                    };
                    for u in ups.iter().map(|u| *u as usize) {
                        along(Bent { start: if v.runs(u) { mid(was[u], here) } else { grid.ways[u] }, here, end });
                    }
                    if ups.is_empty() {
                        along(Bent::straight(here, end));
                    }
                    (sum / f64::from(n.max(1)) + most, most)
                };
                let now = lifted(own);
                if now.1 < LED {
                    return own;
                }
                let step = 2.0 * WANDER * cell / 2.0 / f64::from(TRIED);
                (-TRIED..=TRIED)
                    .flat_map(|i| (-TRIED..=TRIED).map(move |j| (i, j)))
                    .map(|(i, j)| {
                        let at = off_by(grid.ways[c], f64::from(i) * step, f64::from(j) * step);
                        (lifted(at).0 + FURTHER * angle(at, own) * radius_m, at)
                    })
                    .fold((now.0, own), |best, to| if to.0 < best.0 { to } else { best })
                    .1
            });
            *wander = led;
        }
    }
}
