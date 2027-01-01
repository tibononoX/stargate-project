//! The map's finer levels, a tile at a time: what each is worked out from, then the rule (`world/rules/tile.wgsl`), eight cells at once.
mod beds;
mod chords;
pub mod bowls;
pub mod cones;
pub mod courses;
pub mod finest;
mod lakes;
pub mod laid;
pub mod levels;
pub mod lists;
pub(crate) mod near;
pub mod sights;
pub mod streams;
mod twigs;

use core::f64::consts::PI;

use base::num::{F8, I8, M8, V4, Wide};
use base::sums;

pub use chords::{Chord, Cutter, NARROWEST};
pub use lakes::Kind as LakeKind;
pub use lists::{Lists, set_up};

use crate::map::crew::Crew;
use crate::map::lattices::{Lattice, SmallFacts, Spot, span};
use crate::map::volcanoes::Volcano;
use crate::map::ways::{Grid, V3, dot};
use crate::map::{FACE, GlobeMap, MapPlan, small_facts};
use crate::tile::eight::State;

/// How many levels finer than the first there are, each cell a quarter of the last's side.
pub const LEVELS: u32 = 4;
/// Cells along a tile's side; it holds one more all round, read between its cells at its edges.
pub const TILE: u32 = 64;
pub const SIDE: usize = TILE as usize + 2;
pub const CELLS: usize = SIDE * SIDE;
/// How many rivers near it a cell keeps.
pub const RIVERS_KEPT: usize = 3;

/// Cells along a face's side at a level (0: the map's).
pub const fn level_size(level: u32) -> u32 {
    FACE as u32 * 4u32.pow(level)
}
/// About how big a level's cells are, km.
pub fn cell_km(level: u32, radius_km: f64) -> f64 {
    (1.5 * radius_km) / f64::from(level_size(level))
}
/// So wide, km, a level's squares are at the least on the mean, for a place to read no more of them than there is room for (`patch::held::SLOTS`): it reads 3.3 km round it
/// (`patch::trees::Lattice::reads`), and by a face's corner they are half as wide.
const SQUARE_KM: f64 = 4.8;
/// The finest level a world has: all of them from 1,170 km in radius on; a smaller one only those whose squares are wide enough. None, if not the first. (All of them from
/// 300 km on till 2026-12-31: a moon of 370 km had its ground told at one place in four, and none to land on at the others, ticket 288.)
pub fn finest(radius_km: f64) -> u32 {
    let square_km = |l: u32| PI / 2.0 * radius_km / f64::from(level_size(l)) * f64::from(TILE);
    (1..=LEVELS).rev().find(|l| square_km(*l) >= SQUARE_KM).unwrap_or(0)
}
/// A piece of a finer level: its level (1 to `LEVELS`), its face, which along it and down it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct TileKey {
    pub level: u32,
    pub face: u32,
    pub i: u32,
    pub j: u32,
}

/// A lattice's volcanoes, all its world's, in its places' order.
struct Standing {
    lattice: Lattice,
    /// Places along a face's side; where each face's each row begins.
    across: i32,
    rows: Vec<u32>,
    /// Which down its row each stands at.
    down: Vec<i32>,
    all: Vec<Volcano>,
}
/// What all its tiles read of a world, worked out once and never changed, so that any number of them may be made at the same time: its first level as the rule
/// reads it (cells, waters, salts, benches, mantle, shelves, how far it came down, one after another), its cells, where its rivers wander through them, its small volcanoes.
pub struct Planes {
    pub cells: Vec<V4<f32>>,
    pub(crate) grid: Grid,
    pub(crate) wander: Vec<V3>,
    /// Its volcanoes as its rivers know them.
    pub cones: cones::Cones,
    /// Its great craters as its rivers leave them.
    pub bowls: bowls::Bowls,
    /// Its rivers' beds as its land lets them be.
    pub(crate) beds: beds::Beds,
    /// Whether it has lake districts at all.
    pub(crate) ponds: bool,
    /// Whether tarns lie in its mountains.
    pub(crate) tarns: bool,
    standing: Vec<Standing>,
    /// Its cells' rivers and streams, kept for the squares round those they were worked out for.
    pub streams: streams::Streams,
    /// Its coarser tiles' heights, kept for the levels under them.
    pub levels: levels::Levels,
    /// Its finest tiles round whoever stands on it, for its trees and its things.
    pub(crate) near: near::Near,
}
impl Planes {
    pub fn new(map: &GlobeMap, plan: &MapPlan, crew: Crew<'_>) -> Planes {
        let grid = Grid::new(map.size, crew);
        let n = grid.len();
        let four = |v: &[f32]| -> Vec<V4<f32>> { v.chunks_exact(4).map(|v| V4::new(v[0], v[1], v[2], v[3])).collect() };
        let mixed = |v: [&[f32]; 4]| -> Vec<V4<f32>> { (0..n).map(|c| V4::new(v[0][c], v[1][c], v[2][c], v[3][c])).collect() };
        let district: Vec<f32> = plan.shapes.district.iter().map(|d| f32::from(*d)).collect();
        let mut cells = four(&map.cells);
        cells.extend(mixed([&plan.raised, &plan.settled, &plan.lakes, &plan.surface]));
        cells.extend(mixed([&plan.salt, &plan.base_rain, &plan.shapes.lake_share, &district]));
        [&plan.benches, &plan.mantle, &plan.shelves].into_iter().for_each(|v| cells.extend(four(v)));
        cells.extend(plan.lowered.iter().map(|v| V4::new(*v, 0.0, 0.0, 0.0)));
        // (A lid's small shields are too many to keep and ask nothing of the map: each tile draws its own.)
        let kept = Lattice::of(plan.ground.land.regime).iter().filter(|l| **l != Lattice::Shields);
        let standing: Vec<Standing> = kept.map(|l| Standing::new(*l, &small_facts(plan), crew)).collect();
        let mut cones = cones::Cones::new(plan, standing.iter().flat_map(|s| &s.all), &grid);
        let mut wander = chords::wanders(&grid, crew);
        cones.round(plan, &grid, &mut wander, crew);
        // (Its land as its finest squares have it.)
        let mut bare = lists::numbers(plan, map, TileKey { level: finest(plan.ground.radius_km).max(1), face: 0, i: 0, j: 0 });
        bare.meant = 1;
        let mut bowls = bowls::Bowls::new(plan, &cones, &grid);
        Planes {
            beds: beds::Beds::new(plan, map, (&grid, &wander), (bare, &cells, &mut cones, &mut bowls), crew),
            cells,
            wander,
            cones,
            bowls,
            grid,
            ponds: plan.shapes.lake_share.iter().any(|v| *v > 0.0),
            tarns: plan.shapes.tarns.iter().any(|v| *v > 0.0),
            standing,
            streams: streams::Streams::new(),
            levels: levels::Levels::new(),
            near: near::Near::new(),
        }
    }
    /// Its small volcanoes within `reach` radians of a way, those a level shows whose cells are so wide.
    fn small(&self, plan: &MapPlan, middle: V3, reach: f64, cell_km: f64, mut put: impl FnMut(&Volcano)) {
        let reach = reach + 60.0 / plan.ground.radius_km;
        let near = sums::cos(reach.min(PI));
        let mut put = |v: &Volcano| {
            if dot(v.at, middle) > near {
                put(v);
            }
        };
        for lattice in Lattice::of(plan.ground.land.regime).iter().filter(|l| cell_km <= l.spacing().1) {
            let kept = self.standing.iter().find(|s| s.lattice == *lattice);
            let across = lattice.across(plan.ground.radius_km);
            for (face, [i0, i1, j0, j1]) in (0..6).filter_map(|face| Some((face, span(face, middle, reach, across)?))) {
                for i in i0..=i1 {
                    if let Some(s) = kept {
                        s.row(face, i).filter(|(j, _)| (j0..=j1).contains(j)).for_each(|(_, v)| put(v));
                        continue;
                    }
                    let facts = small_facts(plan);
                    (j0..=j1).filter_map(|j| facts.at(Spot { lattice: *lattice, face, i, j })).for_each(|v| put(&v));
                }
            }
        }
    }
}
impl Standing {
    fn new(lattice: Lattice, facts: &SmallFacts<'_, MapPlan>, crew: Crew<'_>) -> Standing {
        let across = lattice.across(facts.radius_km);
        let n = across as usize;
        let all = crew.fill(6 * n, |k| -> Vec<(i32, Volcano)> {
            let (face, i) = (k / n, (k % n) as i32);
            (0..across).filter_map(|j| Some((j, facts.at(Spot { lattice, face, i, j })?))).collect()
        });
        let rows = core::iter::once(0).chain(all.iter().scan(0, |sum, row| (*sum += row.len() as u32, Some(*sum)).1)).collect();
        let (down, all) = all.into_iter().flatten().unzip();
        Standing { lattice, across, rows, down, all }
    }
    fn row(&self, face: usize, i: i32) -> impl Iterator<Item = (i32, &Volcano)> {
        let row = face * self.across as usize + i as usize;
        let (from, to) = (self.rows[row] as usize, self.rows[row + 1] as usize);
        self.down[from..to].iter().copied().zip(&self.all[from..to])
    }
}

/// A tile: its land (height, m over the sea, warmth, °C, rain, m a year, mountains) and its water (its surface, m, how much of it a river covers, its salt, its
/// gravel; then the three rivers beside each cell, one after another) and how it lies (the way up its slope on its map's frame, rise over run; how high it
/// stands over its stream's bed, 0 to 1; nothing for a land held to today's) and how those three rivers run (`world/rules/tileRivers.wgsl` `runsKept`), four
/// numbers a cell, `SIDE` by `SIDE` of them.
#[derive(Clone, Debug, Default)]
pub struct TileNumbers {
    pub land: Vec<f32>,
    pub water: Vec<f32>,
    pub lies: Vec<f32>,
    pub runs: Vec<f32>,
}
/// The kinds of four numbers a tile has of each cell.
pub const KINDS: usize = 4 + RIVERS_KEPT;
impl TileNumbers {
    /// As many as a tile has.
    fn room(&mut self) {
        for (v, kinds) in [(&mut self.land, 1), (&mut self.water, 1 + RIVERS_KEPT), (&mut self.lies, 1), (&mut self.runs, 1)] {
            v.resize(4 * CELLS * kinds, 0.0);
        }
    }
    /// Each kind's, as the rules read them one after another.
    pub fn kinds(&self) -> impl Iterator<Item = &[f32]> {
        [&self.land, &self.water, &self.lies, &self.runs].into_iter().flat_map(|v| v.chunks_exact(4 * CELLS))
    }
}
/// Makes a tile: its lists, then the rule over all its cells; each of its parent's its cells' mean (`levels.rs`) if `held` (a world's own new land,
/// `Facts::ranges`; not one held to today's). Asks for no memory once `lists` and `out` have held one as large.
pub fn make(plan: &MapPlan, map: &GlobeMap, planes: &Planes, key: TileKey, lists: &mut Lists, out: &mut TileNumbers, held: bool) {
    if held {
        return levels::make(levels::Of { plan, map, planes }, key, lists, out);
    }
    let t = set_up(plan, map, planes, key, lists);
    out.room();
    let (seen, beside) = out.water.split_at_mut(4 * CELLS);
    let mut s = State::new(&t, &planes.cells, &lists.texels, &plan.summers);
    for b in 0..SIDE {
        for a in (0..SIDE).step_by(8) {
            let lanes = (SIDE - a).min(8);
            let along: I8 = i32::lanes(|k| (a + k.min(lanes - 1)) as i32);
            s.tileCell(M8::of(core::array::from_fn(|k| k < lanes)), along, b as i32);
            let c = b * SIDE + a;
            put(&mut out.land, c, lanes, s.land_);
            put(seen, c, lanes, s.water_);
            put(&mut out.runs, c, lanes, s.runs_);
            for (k, v) in s.beside_.into_iter().enumerate() {
                put(beside, k * CELLS + c, lanes, v);
            }
        }
    }
}
fn put(out: &mut [f32], c: usize, lanes: usize, v: V4<F8>) {
    for (n, part) in [v.x, v.y, v.z, v.w].map(F8::array).into_iter().enumerate() {
        for k in 0..lanes {
            out[4 * (c + k) + n] = part[k];
        }
    }
}
