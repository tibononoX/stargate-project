//! The lines a world's great rivers and its mountain ranges run along, for what is laid along them (the jumper's names on the land: `desk`'s `hud_names.rs`).
//! A river's from its mouth up, through where its water passes in each of its map's cells, put back where the finer squares draw it; a range's along its
//! crest, from each great peak both ways by the highest cells next to it. Worked out once a world, in some milliseconds.
use super::Planes;
use super::chords::{Cutter, mid, sub};
use crate::map::valleys::Valleys;
use crate::map::ways::{Grid, V3, angle, beside, dot, laid, unit};
use crate::map::{GlobeMap, MapPlan};

/// A river has a line where so much flows at its mouth, m³/s, as far up as a share of it still flows; at most so many of its cells.
const GREAT_RIVER: f32 = 3_000.0;
const STILL: f32 = 0.12;
const REACHES: usize = 60;
/// A range's cells stand so high, m over the sea, and are so mountainous; its crest goes on where it stands so much of its peak's height, no sharper round
/// than that (the cosine from one step to the next); so many cells each way at most, so many in all at least, so many ranges.
const HIGH: f32 = 2_000.0;
const RUGGED: f32 = 0.4;
const GOES_ON: f32 = 0.55;
const TURNS: f64 = 0.35;
const EACH_WAY: usize = 14;
const LEAST: usize = 4;
const MOST: usize = 48;

/// What a line is of.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    River,
    Range,
}
/// A line on the land: ways out from the planet's middle (the map's frame); how long it is, km (a river's: the longest way its water comes); its flow, m³/s,
/// or its highest cell, m.
#[derive(Clone, Debug)]
pub struct Course {
    pub of: Of,
    pub along: Vec<V3>,
    pub long: f64,
    pub great: f64,
}

/// A world's: its rivers, the greatest first, then its ranges, the highest first.
pub fn courses(plan: &MapPlan, map: &GlobeMap, planes: &Planes) -> Vec<Course> {
    let (w, grid) = (&plan.water, &planes.grid);
    let mut all: Vec<Course> = Vec::new();
    // (The finest squares' own way aside: what they ask of the river's curve at a place is read a little off it. Then where that land is laid: a map is read aside.)
    let radius_km = plan.ground.radius_km;
    let cut = Cutter::of(plan, map, planes, 500.0, true);
    let drawn = |p: V3| laid((0..8).fold(p, |d, _| back(p, d, cut.warp(d))), radius_km);
    for c in 0..w.down.len() {
        if w.down[c] == -1 && !w.is_ocean(c) && w.closed[c] == 0 && w.flow[c] >= GREAT_RIVER && plan.valleys.runs(c) {
            let cells = up_river(&plan.valleys, &w.flow, c);
            let along: Vec<V3> = curve(&cells, &planes.wander).into_iter().map(drawn).collect();
            all.push(Course { of: Of::River, along, long: f64::from(w.longest[c]), great: f64::from(w.flow[c]) });
        }
    }
    all.sort_by(|a, b| b.great.total_cmp(&a.great));
    let of = |k: usize| move |c: usize| map.cells[4 * c + k];
    all.extend(crests(grid, &of(0), &of(3)).into_iter().map(|cells| {
        let along: Vec<V3> = smoothed(&cells.iter().map(|c| grid.ways[*c]).collect::<Vec<_>>());
        let long = along.windows(2).map(|p| angle(p[0], p[1])).sum::<f64>() * radius_km;
        let along = along.into_iter().map(|d| laid(d, radius_km)).collect();
        Course { of: Of::Range, along, long, great: cells.iter().map(|c| f64::from(map.cells[4 * c])).fold(0.0, f64::max) }
    }));
    all
}
/// The place whose way aside leads to `p`, from the last guess `d` and where that one leads.
pub(super) fn back(p: V3, d: V3, led: V3) -> V3 {
    unit(core::array::from_fn(|k| p[k] + d[k] - led[k]))
}
/// A river's cells from its mouth up, the greatest that flows into each, while enough flows.
fn up_river(v: &Valleys, flow: &[f32], mouth: usize) -> Vec<usize> {
    let mut cells = vec![mouth];
    while let Some(u) = v.main_of(cells[cells.len() - 1], flow).filter(|u| v.runs(*u) && flow[*u] >= STILL * flow[mouth] && cells.len() < REACHES) {
        cells.push(u);
    }
    cells
}
/// A river's curve through its cells, as its chords have it (`Cutter::chords`): round each cell's own middle, halfway from one to the next.
fn curve(cells: &[usize], wander: &[V3]) -> Vec<V3> {
    let mut along = Vec::with_capacity(2 * cells.len());
    for (k, c) in cells.iter().enumerate() {
        let here = wander[*c];
        let end = k.checked_sub(1).map_or(here, |d| mid(wander[cells[d]], here));
        let start = cells.get(k + 1).map_or(here, |u| mid(wander[*u], here));
        along.push(end);
        along.push(unit(core::array::from_fn(|i| 0.25 * start[i] + 0.5 * here[i] + 0.25 * end[i])));
    }
    along.dedup();
    along
}
/// The crests of a world's ranges, each its cells one after another: from every great peak no other has, both ways along the highest.
fn crests(grid: &Grid, high: &dyn Fn(usize) -> f32, rugged: &dyn Fn(usize) -> f32) -> Vec<Vec<usize>> {
    let is = |c: usize| high(c) > HIGH && rugged(c) > RUGGED;
    let mut peaks: Vec<usize> = (0..grid.len()).filter(|c| is(*c) && beside(&grid.neighbours, *c).all(|n| high(n) <= high(*c))).collect();
    peaks.sort_by(|a, b| high(*b).total_cmp(&high(*a)).then(a.cmp(b)));
    let mut taken = vec![false; grid.len()];
    let mut all = Vec::new();
    for peak in peaks {
        if all.len() >= MOST {
            break;
        }
        if taken[peak] {
            continue;
        }
        let step = |from: usize, to: usize| unit(sub(grid.ways[to], grid.ways[from]));
        // (The next along it: of those ahead no other has, the highest.)
        let next = |c: usize, way: Option<V3>, taken: &[bool]| {
            let ahead = |n: &usize| !taken[*n] && is(*n) && high(*n) > GOES_ON * high(peak) && way.is_none_or(|w| dot(w, step(c, *n)) > TURNS);
            beside(&grid.neighbours, c).filter(ahead).max_by(|a, b| high(*a).total_cmp(&high(*b)).then(b.cmp(a)))
        };
        let walk = |mut way: Option<V3>, taken: &[bool]| {
            let (mut c, mut cells) = (peak, Vec::new());
            while let Some(n) = next(c, way, taken).filter(|_| cells.len() < EACH_WAY) {
                (way, c) = (Some(step(c, n)), n);
                cells.push(n);
            }
            cells
        };
        let one = walk(None, &taken);
        let other = one.first().map_or_else(Vec::new, |n| walk(Some(step(peak, *n).map(|v| -v)), &taken));
        let cells: Vec<usize> = other.into_iter().rev().chain([peak]).chain(one).collect();
        // (None other so near it.)
        for c in &cells {
            for n in beside(&grid.neighbours, *c) {
                taken[n] = true;
                beside(&grid.neighbours, n).for_each(|m| taken[m] = true);
            }
        }
        if cells.len() >= LEAST {
            all.push(cells);
        }
    }
    all
}
/// A line of cells with their corners taken off: each place between its two neighbours and itself.
fn smoothed(p: &[V3]) -> Vec<V3> {
    let at = |k: usize| p[k.min(p.len() - 1)];
    (0..p.len()).map(|k| unit(core::array::from_fn(|i| 0.25 * at(k.saturating_sub(1))[i] + 0.5 * p[k][i] + 0.25 * at(k + 1)[i]))).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::crew::Crew;

    /// A range along the equator is one crest along it, whole, no other beside it; level ground has none, nor a lone peak.
    #[test]
    fn a_range_has_one_crest_along_it() {
        let grid = Grid::new(24, Crew(None));
        // (A wall along the equator over a quarter of the way round, its height falling to its sides and a little to its ends.)
        let high = |c: usize| {
            let d = grid.ways[c];
            let (off, along) = (d[1].abs(), d[2].atan2(d[0]).abs());
            if along < 0.8 { (5_000.0 - 14_000.0 * off - 500.0 * along) as f32 } else { 100.0 }
        };
        let all = crests(&grid, &high, &|_| 1.0);
        assert_eq!(all.len(), 1, "{all:?}");
        let cells = &all[0];
        assert!(cells.len() > 12, "{}", cells.len());
        let line = smoothed(&cells.iter().map(|c| grid.ways[*c]).collect::<Vec<_>>());
        assert!(line.iter().all(|d| d[1].abs() < 0.08), "off its crest");
        // (From one end to the other, never back.)
        let round: Vec<f64> = line.iter().map(|d| d[2].atan2(d[0])).collect();
        assert!(round.windows(2).all(|w| w[1] > w[0]) || round.windows(2).all(|w| w[1] < w[0]));
        assert!(crests(&grid, &|_| 300.0, &|_| 1.0).is_empty());
        let peak = crate::map::ways::cell_of([1.0, 0.1, 0.1], 24);
        assert!(crests(&grid, &|c| if c == peak { 4_000.0 } else { 100.0 }, &|_| 1.0).is_empty());
    }

    /// A way read aside is put back: where the found place leads is the river's own.
    #[test]
    fn a_place_is_found_by_where_it_leads() {
        let led = |d: V3| unit([d[0] + 1e-3 * (40.0 * d[1]).sin(), d[1] + 1e-3 * (30.0 * d[2]).cos(), d[2]]);
        let p = unit([0.3, 0.8, -0.5]);
        let d = (0..2).fold(p, |d, _| back(p, d, led(d)));
        assert!(angle(led(d), p) < 1e-5 && angle(p, d) > 5e-4, "{} {}", angle(led(d), p), angle(p, d));
    }
}
