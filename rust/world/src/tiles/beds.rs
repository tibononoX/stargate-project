//! Its rivers' beds as its land lets them be (rust-plan/24, RW1). A bed is told from its map's cells, some 104 km wide, mixed evenly from one to the next: where a range ends within one, or a
//! coast lies there, the land a river really crosses falls hundreds of metres under it, and its water stood on a dike or hung over the sea. Here each comes down to that land, asked of the
//! rule that makes the tiles (`world/rules/tile.wgsl` `bareAt`), and still falls all the way to where it ends.
use std::collections::HashMap;

use base::num::{M8, V2, V3 as Way, V4, Wide};

use super::bowls::{Bowls, Line, MOST as BOWLS};
use super::chords::{Bent, mid, sub};
use super::cones::{Cones, GULLY, MOST};
use crate::given::Tile_;
use crate::map::crew::Crew;
use crate::map::ice::{fed_of, trough_of};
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

/// None, as the rule reads one.
const NONE: [V4<f32>; 3] = [V4 { x: 0.0, y: 0.0, z: 0.0, w: 0.0 }; 3];

/// Its land as its tiles make it, its volcanoes over it, before any valley is cut in it.
#[derive(Clone, Copy)]
pub struct Bare<'a> {
    pub tile: &'a Tile_,
    pub cells: &'a [V4<f32>],
    pub summers: &'a [f32],
    pub cones: &'a Cones,
    /// The great craters its rivers fill, as shallow as they leave them; none, before that is told.
    pub bowls: Option<&'a Bowls>,
    /// Their craters filled to the brim, but the great ones once those are told: a great river's bed was brought down to the floor of one, and all below it with it, in a gorge through its rim.
    pub lids: bool,
}
impl Bare<'_> {
    /// How high it stands where a river told to run by these crosses it, m over its sea.
    pub fn high(&self, ways: &[V3; 8]) -> [f32; 8] {
        let at = |i: usize| f32::lanes(|k| ways[k][i] as f32);
        let q = Way::new(at(0), at(1), at(2));
        let (first, last) = (self.cones.near(ways[0]), self.cones.near(ways[7]));
        let here = self.bowls.map(|b| b.near(ways[0]));
        let there = self.bowls.map(|b| b.near(ways[7]));
        let mut dug = [(usize::MAX, &NONE); 2 * BOWLS];
        let mut many = 0;
        for (n, told) in here.into_iter().flatten().chain(there.into_iter().flatten()) {
            if !dug[..many].iter().any(|d| d.0 == n) {
                (dug[many], many) = ((n, told), many + 1);
            }
        }
        let dug = &dug[..many];
        if first.is_empty() && last.is_empty() && dug.is_empty() {
            let mut s = State::new(self.tile, self.cells, &[], self.summers);
            s.bareAt(M8::all(true), q);
            return s.g_h.array();
        }
        let mut lists = [NONE[0]; 6 * (MOST + BOWLS)];
        let mut many = 0;
        for n in first.iter().chain(last.iter().filter(|n| !first.contains(n))) {
            lists[3 * many..][..3].copy_from_slice(&self.cones.told[usize::from(self.lids)][*n as usize]);
            many += 1;
        }
        for (_, told) in dug {
            lists[3 * many..][..3].copy_from_slice(*told);
            many += 1;
        }
        let tile = Tile_ { volcanoes: V2::new(0, many as i32), ..*self.tile };
        let mut s = State::new(&tile, self.cells, &lists[..3 * many], self.summers);
        s.bareAt(M8::all(true), q);
        (s.g_h + s.g_rise).array()
    }
    /// How high at eight places of the way from the one to the other, both among them.
    fn along(&self, a: V3, b: V3) -> [f32; 8] {
        self.high(&core::array::from_fn(|k| part_way(a, b, k as f64 / 7.0)))
    }
}
/// So far from the one to the other, 0 to 1, straight.
fn part_way(a: V3, b: V3, t: f64) -> V3 {
    unit(core::array::from_fn(|i| a[i] + t * (b[i] - a[i])))
}

/// Each cell's river's bed where it leaves the cell, where it begins there (none comes in), and at a quarter, half and three quarters of its way through the next, m over the sea; how far
/// its water has still to go from where it leaves the cell (none runs there: from its middle) to where it ends, in its sea or in a lake with no way out, m.
pub struct Beds {
    pub tile: Box<Tile_>,
    pub leaves: Vec<f32>,
    pub begins: Vec<f32>,
    pub on: Vec<[f32; 3]>,
    pub far: Vec<f64>,
    /// On a volcano, a piece's bed from place to place (`Step`), by its cell and which of that cell's it is (`steps`).
    pub steps: HashMap<(u32, u32), Vec<Step>>,
}
impl Beds {
    /// Its bed from place to place along a cell's piece, where it runs over a volcano: the river that comes in the so manieth, in four (its source's way out, alone: 0); past them all, in four, on into the
    /// lake it ends in.
    pub fn steps(&self, c: usize, piece: usize) -> Option<&[Step]> {
        self.steps.get(&(c as u32, piece as u32)).map(Vec::as_slice)
    }
}
/// So far along a piece, 0 to 1, its bed there, m, and half the trough its old ice wore there, m.
#[derive(Clone, Copy, Debug, Default)]
pub struct Step {
    pub along: f64,
    pub bed: f64,
    pub trough: f64,
}
/// On a volcano, so many places of a piece have their land asked, some 800 m apart. (Eight, 4 km apart, missed a shore between two of them: the river stood 200 m over its lake there, and drew the
/// shore up with it, world 4, 29.287 N 76.820 E.)
const PLACES: usize = 32;
/// Of them those are kept that hold its bed so near what they all have, m: no more than so much over it, so much under.
const NEAR: [f64; 2] = [3.0, 12.0];
/// So much of a trough's half width a bed lies deeper for the ice that wore it, so much at the most, m: as thick as today's lies (`world/rules/glaciers.wgsl` `glacierThick`) and some.
/// In a gully alone it stood out of it as a slab with walls of its own.
const FOR_ICE: f64 = 0.6;
const ICED: f64 = 180.0;
/// Half a trough down a volcano's side at the most, m: as wide as today's ice lies there (`glacierWide`).
const TROUGH: f64 = 450.0;
/// How deep a gully old ice came down is, m, by half its trough.
pub fn gully_of(trough: f64) -> f64 {
    GULLY + (FOR_ICE * trough).min(ICED)
}
/// A piece's land from place to place on a volcano, m, and half the trough its old ice wore there.
#[derive(Clone)]
struct Fine {
    land: [f32; PLACES],
    trough: [f32; PLACES],
}
/// A piece of a river: which beds it runs between (`Told`), its land along it from the one to the other.
#[derive(Clone, Default)]
struct Piece {
    from: usize,
    to: usize,
    land: [f32; 8],
    /// Whether it runs over a volcano: its bed goes by its land there from place to place, and not straight from the one end to the other. A piece is some 25 km long, and one that came down into the sea
    /// had all of it at the sea's level: up a volcano 13 km high that stands in the sea, a gorge 1,900 m deep (ticket 214).
    climbs: Option<Box<Fine>>,
    /// Where it begins no lower than this: the lake it came out of, as it leaves its shore.
    from_least: f64,
}
impl Fine {
    /// A piece's from the one place to the other, where it runs over a volcano: with how wide a trough its old ice wore there, by how mountainous its cell is, what it drains, km², its ice's lines.
    fn of(bare: &Bare<'_>, (a, b): (V3, V3), (mountains, drains, ice): (f64, f64, [f32; 2])) -> Option<Box<Fine>> {
        if !bare.cones.on(a, b) {
            return None;
        }
        let ways: [V3; PLACES] = core::array::from_fn(|k| part_way(a, b, k as f64 / (PLACES - 1) as f64));
        let mut land = [0.0; PLACES];
        for (land, ways) in land.chunks_exact_mut(8).zip(ways.chunks_exact(8)) {
            land.copy_from_slice(&bare.high(&core::array::from_fn(|k| ways[k])));
        }
        let trough = core::array::from_fn(|k| {
            let (high, mountains) = (f64::from(land[k]), mountains.max(bare.cones.rough(ways[k])));
            trough_of(ice, high - GULLY, mountains, drains * fed_of(ice, high, mountains)).min(TROUGH) as f32
        });
        Some(Box::new(Fine { land, trough }))
    }
    /// The highest its bed may be by its land at one of its places, m: in a gully, the less deep the nearer its sea or its lake (`least`).
    fn under(&self, k: usize, least: f64) -> f64 {
        let own = |k: usize| {
            let land = f64::from(self.land[k]);
            (land - (0.1 * (land - least)).clamp(UNDER, gully_of(f64::from(self.trough[k])))).max(least)
        };
        // (Where the next place is in the water it runs to, half way down to it already: the shore lies between them.)
        let shore = k + 1 < PLACES && f64::from(self.land[k + 1]) - UNDER <= least;
        if shore { (own(k) + least) / 2.0 } else { own(k) }
    }
    /// Its bed from place to place, down all the way between its two ends; those places alone that it takes (`NEAR`).
    fn steps(&self, [from, to]: [f64; 2], least: f64) -> Vec<Step> {
        let mut bed = from;
        let all: [f64; PLACES] = core::array::from_fn(|k| {
            bed = if k == PLACES - 1 { to } else { bed.min(if k == 0 { from } else { self.under(k, least) }).max(to) };
            bed
        });
        let fits = |i: usize, j: usize| {
            (i + 1..j).all(|k| {
                let over = all[i] + (all[j] - all[i]) * (k - i) as f64 / (j - i) as f64 - all[k];
                (-NEAR[1]..=NEAR[0]).contains(&over)
            })
        };
        let mut kept = vec![0];
        let mut i = 0;
        while i < PLACES - 1 {
            i = (i + 2..PLACES).take_while(|j| fits(i, *j)).last().unwrap_or(i + 1);
            kept.push(i);
        }
        // (In as many figures as the beds it runs between are kept in, `Beds::leaves`: the one ends where the next begins, to the bit.)
        kept.into_iter().map(|k| Step { along: k as f64 / (PLACES - 1) as f64, bed: f64::from(all[k] as f32), trough: f64::from(self.trough[k]) }).collect()
    }
}
/// Where a piece runs, from the one place straight to the other, between which beds; how low its land may be told, m, out of a lake (`Piece::from_least`, where it begins).
#[derive(Clone, Copy)]
struct Crossing {
    way: (V3, V3),
    nodes: [usize; 2],
    still: f32,
    from_least: f64,
}
impl Crossing {
    /// The four of a river's way through a cell; out of a lake its first piece no lower than `still`, m.
    fn four(way: &Bent, nodes: [usize; 5], still: f32) -> [Crossing; 4] {
        core::array::from_fn(|k| Crossing {
            way: (way.at(k as f64 / 4.0), way.at((k + 1) as f64 / 4.0)),
            nodes: [nodes[k], nodes[k + 1]],
            still: if k == 0 { still } else { f32::NEG_INFINITY },
            from_least: if k == 1 { f64::from(still) - UNDER - 3.0 } else { f64::NEG_INFINITY },
        })
    }
    /// Its land along it; its ice as `Fine::of` asks it.
    fn crossed(&self, bare: &Bare<'_>, ice: (f64, f64, [f32; 2])) -> Piece {
        let (a, b) = self.way;
        let mut piece = Piece { from: self.nodes[0], to: self.nodes[1], land: bare.along(a, b), climbs: Fine::of(bare, (a, b), ice), from_least: self.from_least };
        piece.lands().iter_mut().for_each(|v| *v = v.max(self.still));
        piece.land.iter_mut().for_each(|v| *v = v.max(self.still));
        piece
    }
}
/// The beds from place to place of a cell's pieces that run over a volcano (`Beds::steps`), no lower than `least`, m.
fn steps_of(c: usize, pieces: &[Piece], beds: &[f64], least: f64) -> impl Iterator<Item = ((u32, u32), Vec<Step>)> {
    pieces.iter().enumerate().filter_map(move |(k, p)| Some(((c as u32, k as u32), p.climbs.as_ref()?.steps([beds[p.from], beds[p.to]], least))))
}
impl Piece {
    /// How high its line runs at eight places of it, where its land has to lie over it (`settle`); where it runs as low as it ever may, none is asked.
    fn line(&self, (a, b): (V3, V3), beds: &[f64], least: f64) -> Line {
        let [from, to] = [beds[self.from], beds[self.to]];
        let steps = self.climbs.as_ref().map(|f| f.steps([from, to], least));
        let high = core::array::from_fn(|k| {
            let t = k as f64 / 7.0;
            let high = steps.as_deref().and_then(|s| s.windows(2).find(|s| t <= s[1].along)).map_or(from + (to - from) * t, |s| {
                let [p, q] = [s[0], s[1]];
                p.bed + (q.bed - p.bed) * ((t - p.along) / (q.along - p.along)).clamp(0.0, 1.0)
            });
            if high > least + 0.5 { high } else { f64::NAN }
        });
        Line { ways: core::array::from_fn(|k| part_way(a, b, k as f64 / 7.0)), high }
    }
    /// Its land as it was asked: from place to place on a volcano, at eight places elsewhere.
    fn lands(&mut self) -> &mut [f32] {
        match &mut self.climbs {
            Some(fine) => &mut fine.land,
            None => &mut self.land,
        }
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

/// What its rivers' beds are told from: its map's water, where its rivers wander.
struct Laying<'a> {
    plan: &'a MapPlan,
    map: &'a GlobeMap,
    grid: &'a Grid,
    wander: &'a [V3],
    /// Each cell's bed by its map alone, m.
    mapped: Vec<f64>,
}
/// Each cell's bed by its map alone, m. On a world without water, which has no lakes to end one, over each hollow it crosses at that hollow's rim, and never under where it goes on: brought
/// down to the floors of its hollows, as deep as 25 km on a small moon, all below them were cut as deep through the land round them (ticket 285).
fn mapped(plan: &MapPlan, map: &GlobeMap) -> Vec<f64> {
    let (w, mut beds) = (&plan.water, plan.valleys.bed.iter().map(|v| f64::from(*v)).collect::<Vec<_>>());
    if map.kit.no_water > 0.5 {
        let mut full: Vec<f64> = w.ground.iter().map(|v| f64::from(*v)).collect();
        for (c, d) in w.order.iter().map(|c| *c as usize).filter_map(|c| Some((c, w.next(c)?))) {
            if full[d] > full[c] {
                full[c] = full[d];
                beds[c] = full[d];
            }
            beds[c] = beds[c].max(beds[d]);
        }
    }
    beds
}
impl Laying<'_> {
    fn bed(&self, c: usize) -> f64 {
        self.mapped[c]
    }
    /// Where it runs into a cell: that one's bed, its lake's level.
    fn under(&self, c: usize, d: usize) -> f64 {
        if self.plan.valleys.runs(d) { self.bed(d) } else { self.plan.water.lake_of(d).map_or(self.bed(c), |l| l.level) }
    }
    /// Where it leaves a cell: halfway to the next one's bed, or to its lake's level; its mouth.
    fn leaves(&self, c: usize) -> f64 {
        self.plan.water.next(c).map_or(f64::from(self.plan.valleys.mouth[c]), |d| (self.bed(c) + self.under(c, d)) / 2.0)
    }
    /// The cell its river goes to, one of its sea's too; none where none runs.
    fn next(&self, c: usize) -> Option<usize> {
        let w = &self.plan.water;
        w.next(c).or(usize::try_from(w.into[c]).ok()).filter(|_| self.plan.valleys.runs(c))
    }
    /// The lake it ends in, or the lowest of a dry one: on to its middle.
    fn ends(&self, c: usize) -> Option<usize> {
        self.plan.water.next(c).filter(|d| self.next(*d).is_none())
    }
    /// The level of the lake a river comes out of there: it begins under its middle.
    fn level(&self, u: usize) -> Option<f64> {
        self.plan.water.lake_of(u).filter(|_| !self.plan.valleys.runs(u)).map(|l| l.level)
    }
    fn way_in(&self, u: usize, c: usize, d: usize) -> Bent {
        let w = self.wander;
        Bent { start: if self.plan.valleys.runs(u) { mid(w[u], w[c]) } else { self.grid.ways[u] }, here: w[c], end: mid(w[c], w[d]) }
    }
    /// Their beds by its map alone.
    fn told(&self) -> Told {
        let (n, v) = (self.plan.water.down.len(), &self.plan.valleys);
        let runs = || (0..n).filter(|c| self.next(*c).is_some());
        let mut told = Told { n, beds: vec![f64::NAN; 5 * n] };
        for c in runs() {
            (told.beds[c], told.beds[n + c]) = (self.leaves(c), self.bed(c));
        }
        for (c, u) in runs().flat_map(|c| v.into_cell(c).iter().map(move |u| (c, *u as usize))) {
            let (level, bed, leaves) = (self.level(u), self.bed(c), self.leaves(c));
            if let Some(level) = level {
                told.beds[u] = level;
            }
            for k in 0..3 {
                let at = told.on(u, k);
                told.beds[at] = level.map_or_else(
                    || bent((k + 1) as f64 / 4.0, [(self.bed(u) + bed) / 2.0, bed, leaves]),
                    |l| [l, l + (0.45 * (bed - l)).clamp(-3.0, 0.0), (bed + leaves).min(2.0 * l) / 2.0][k],
                );
            }
        }
        for (c, d) in runs().filter_map(|c| self.ends(c).map(|d| (c, d))) {
            told.beds[n + d] = self.under(c, d);
            for k in 0..3 {
                let at = told.on(c, k);
                told.beds[at] = self.leaves(c) + (self.under(c, d) - self.leaves(c)) * (k + 1) as f64 / 4.0;
            }
        }
        told
    }
    /// Where a cell's pieces run: each river's that comes in, on into the lake it ends in; one from its source.
    fn crossings(&self, told: &Told, c: usize) -> Vec<Crossing> {
        let Some(d) = self.next(c) else { return Vec::new() };
        let (here, end, ups) = (self.wander[c], mid(self.wander[c], self.wander[d]), self.plan.valleys.into_cell(c));
        let nodes = |u: usize, to: usize| [u, told.on(u, 0), told.on(u, 1), told.on(u, 2), to];
        let mut out = Vec::with_capacity(4 * ups.len() + 5);
        if ups.is_empty() {
            out.push(Crossing { way: (here, end), nodes: [told.begins(c), c], still: f32::NEG_INFINITY, from_least: f64::NEG_INFINITY });
        }
        for u in ups.iter().map(|u| *u as usize) {
            // (Out of a lake its first piece is level with it: under its water, whatever its shore.)
            let still = self.level(u).map_or(f32::NEG_INFINITY, |l| (l + UNDER) as f32 + 0.5);
            out.extend(Crossing::four(&self.way_in(u, c, d), nodes(u, c), still));
        }
        if let Some(d) = self.ends(c) {
            out.extend(Crossing::four(&Bent::straight(end, self.grid.ways[d]), nodes(c, told.begins(d)), f32::NEG_INFINITY));
        }
        out
    }
    /// Its land along each piece of a cell.
    fn pieces(&self, bare: &Bare<'_>, told: &Told, c: usize) -> Pieces {
        let ice = (f64::from(self.map.cells[4 * c + 3]), f64::from(self.plan.water.drains[c]), self.plan.valleys.ice[c]);
        self.crossings(told, c).iter().map(|x| x.crossed(bare, ice)).collect()
    }
    /// Those that come into a cell held to one another.
    fn side_by_side(&self, all: &mut [Pieces], told: &Told, cells: impl Iterator<Item = usize>) {
        for c in cells.filter(|c| self.plan.valleys.into_cell(*c).len() > 1) {
            let Some(d) = self.next(c) else { continue };
            let ways: Vec<(Bent, bool)> = self.plan.valleys.into_cell(c).iter().map(|u| (self.way_in(*u as usize, c, d), self.level(*u as usize).is_some())).collect();
            side_by_side(&mut all[c], &told.beds, &ways, self.plan.ground.radius_km * 1000.0);
        }
    }
    /// Never under what each ends in: its lake's level, its mouth; on a world without water, the next one's bed (`mapped`).
    fn least(&self, down: &[usize]) -> Vec<f64> {
        let mut least = vec![f64::NAN; self.plan.water.down.len()];
        for c in down {
            least[*c] = match (self.ends(*c), self.plan.water.next(*c)) {
                (Some(d), _) => self.under(*c, d),
                (None, Some(d)) if self.map.kit.no_water > 0.5 => self.bed(d),
                (None, Some(d)) => least[d],
                (None, None) => self.leaves(*c),
            };
        }
        least
    }
    /// Its great craters as shallow as its rivers leave them; its cells' pieces by them told again, on that land. On a world without water each stays as deep as it was made: where water would run
    /// is told there too, and it filled 209 of the 259 craters of a small moon (`tests/rock.rs`, 2026-12-30).
    fn by_bowls(&self, all: &mut [Pieces], told: &Told, least: &[f64], land: &Ground<'_>, (cones, bowls): (&mut Cones, &mut Bowls), crew: Crew<'_>) -> bool {
        if self.map.kit.no_water > 0.5 {
            return false;
        }
        let cells: Vec<usize> = (0..told.n).filter(|c| bowls.any(*c) && self.next(*c).is_some()).collect();
        let lines: Vec<Line> = cells.iter().flat_map(|c| self.crossings(told, *c).into_iter().zip(&all[*c]).map(|(x, p)| p.line(x.way, &told.beds, least[*c])).collect::<Vec<_>>()).collect();
        bowls.filled(cones, &lines, |bowls, cones, which| {
            let bare = land.bare(cones, Some(bowls));
            crew.fill(which.len(), |n| bare.high(&lines[which[n]].ways))
        });
        let bare = land.bare(cones, Some(bowls));
        for (c, pieces) in cells.iter().zip(crew.fill(cells.len(), |n| self.pieces(&bare, told, cells[n]))) {
            // (As low as those beside them let them stand already: held to one another again, some came down 200 m further.)
            let was = core::mem::replace(&mut all[*c], pieces);
            for (mut was, now) in was.into_iter().zip(all[*c].iter_mut()) {
                now.lands().iter_mut().zip(was.lands()).for_each(|(now, was)| *now = now.min(*was));
            }
        }
        !cells.is_empty()
    }
}
/// What its land is made of, but what stands on it.
struct Ground<'a> {
    tile: &'a Tile_,
    cells: &'a [V4<f32>],
    summers: &'a [f32],
}
impl Ground<'_> {
    fn bare<'a>(&'a self, cones: &'a Cones, bowls: Option<&'a Bowls>) -> Bare<'a> {
        Bare { tile: self.tile, cells: self.cells, summers: self.summers, cones, bowls, lids: true }
    }
}

impl Beds {
    /// Its great craters are told with them (`bowls`): as shallow as its rivers leave them.
    pub fn new(plan: &MapPlan, map: &GlobeMap, (grid, wander): (&Grid, &[V3]), (tile, cells, cones, bowls): (Tile_, &[V4<f32>], &mut Cones, &mut Bowls), crew: Crew<'_>) -> Beds {
        let laying = Laying { plan, map, grid, wander, mapped: mapped(plan, map) };
        let land = Ground { tile: &tile, cells, summers: &plan.summers };
        let n = plan.water.down.len();
        debug_assert_eq!(map.size * map.size * 6, n);
        let mut told = laying.told();
        let bare = land.bare(cones, None);
        let mut all: Vec<Pieces> = crew.fill(n, |c| laying.pieces(&bare, &told, c));
        let down: Vec<usize> = plan.water.order.iter().map(|c| *c as usize).filter(|c| laying.next(*c).is_some()).collect();
        let least = laying.least(&down);
        settle(&mut told.beds, &all, (&down, &least));
        laying.side_by_side(&mut all, &told, down.iter().copied());
        settle(&mut told.beds, &all, (&down, &least));
        let by_any = laying.by_bowls(&mut all, &told, &least, &land, (cones, bowls), crew);
        if by_any {
            settle(&mut told.beds, &all, (&down, &least));
        }
        let steps = down.iter().flat_map(|c| steps_of(*c, &all[*c], &told.beds, least[*c])).collect();
        Beds {
            leaves: told.beds[..n].iter().map(|v| *v as f32).collect(),
            begins: told.beds[n..2 * n].iter().map(|v| *v as f32).collect(),
            on: told.beds[2 * n..].chunks_exact(3).map(|v| core::array::from_fn(|k| v[k] as f32)).collect(),
            far: to_go(plan, (grid, wander)),
            steps,
            tile: Box::new(tile),
        }
    }
}
/// The rivers that come into a cell, four pieces of each (`Piece`), held to one another (`BESIDE`): the land of each no higher than the line of any beside it lets it stand. Not under a lake one
/// comes out of (`ways`: each one's, whether it does).
fn side_by_side(pieces: &mut [Piece], beds: &[f64], ways: &[(Bent, bool)], radius_m: f64) {
    let nodes: Vec<[V3; 5]> = ways.iter().map(|w| core::array::from_fn(|k| w.0.at(k as f64 / 4.0))).collect();
    let lines: Vec<[f64; 2]> = pieces[..4 * ways.len()].iter().map(|p| [beds[p.from], beds[p.to]]).collect();
    let on = |a: V3, b: V3, t: f64| -> V3 { core::array::from_fn(|i| a[i] + t * (b[i] - a[i])) };
    let places = |n: usize| if pieces[n].climbs.is_some() { PLACES } else { 8 };
    let asked: Vec<(usize, usize, usize)> = (0..4 * ways.len()).filter(|n| !(ways[n / 4].1 && n % 4 == 0)).flat_map(|n| (0..places(n)).map(move |k| (n, k, places(n)))).collect();
    for (n, k, many) in asked {
        let p = on(nodes[n / 4][n % 4], nodes[n / 4][n % 4 + 1], k as f64 / (many - 1) as f64);
        for m in (0..4 * ways.len()).filter(|m| m / 4 != n / 4) {
            let (a, b) = (nodes[m / 4][m % 4], nodes[m / 4][m % 4 + 1]);
            let (ab, ap) = (sub(b, a), sub(p, a));
            let t = (dot(ap, ab) / dot(ab, ab).max(1e-30)).clamp(0.0, 1.0);
            let most = lines[m][0] + t * (lines[m][1] - lines[m][0]) + BESIDE * radius_m * long(sub(p, on(a, b, t))) + UNDER;
            let land = pieces[n].lands();
            land[k] = land[k].min(most as f32);
        }
    }
}
/// The rivers' beds brought down till each lies so far under its land all along (`all`, a cell's pieces; `down`, the cells as their water goes; `least`, never under this).
fn settle(beds: &mut [f64], all: &[Pieces], (down, least): (&[usize], &[f64])) {
    for _ in 0..SWEEPS {
        for (c, p) in down.iter().rev().flat_map(|c| all[*c].iter().map(move |p| (*c, p))) {
            let [mut a, mut b] = [beds[p.from], beds[p.to]];
            if let Some(fine) = &p.climbs {
                // (Under its land where it begins; where it ends, under all it has crossed.)
                a = a.min(fine.under(0, least[c]));
                b = (0..PLACES).fold(b, |b, k| b.min(fine.under(k, least[c])));
            }
            // (Its line's ends brought down as little as sets it so far under its land all along.)
            for (k, land) in p.land.iter().enumerate().filter(|_| p.climbs.is_none()) {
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
