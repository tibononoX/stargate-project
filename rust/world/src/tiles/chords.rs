use core::f64::consts::PI;

use base::num::V4;
use base::sums;

use super::Planes;
use super::beds::{Bare, Beds, Step, bent};
use super::bowls::Bowls;
use super::cones::Cones;
use super::streams::Streams;
use crate::map::crew::Crew;
use crate::map::ice::over_floor;
use crate::map::valleys::{MEANDER, Valleys, floor_by, side_of, width_of};
use crate::map::ways::{Grid, V3, angle, cross, dot, long, noise3, unit};
use crate::map::{GlobeMap, MapPlan};

/// A piece of a river's curve, from `a` to `b`: its bed at each end, its valley's side and half its floor, how far off it its valley reaches (m), half its
/// width (m), its pattern, its meanders' phase at its lower end and their wavelength (m; 0 none), its valley's steps (m); which river it is of, which it runs
/// into in its last stretch (0 none) and by which side (1 its left, looking downstream); whether it begins or ends there, and how much of its width it has at
/// once from a stream that feeds it (0 none); how far its water has still to go from its lower end to where it ends, in its sea or in a lake with no way out, m; on which side of it all lies past
/// each of its ends, where its river turns back there (`outer`); where it goes on past its mouth, under the one it runs into, and its bed there (`Chord::under`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Chord {
    pub a: V3,
    pub b: V3,
    pub bed_a: f64,
    pub bed_b: f64,
    pub side: f64,
    pub floor: f64,
    pub trough: f64,
    pub reach: f64,
    pub wide: f64,
    pub phase: f64,
    pub wave: f64,
    pub step: f64,
    pub fed: f64,
    pub far: f64,
    pub pattern: u8,
    pub stem: u16,
    pub into: u16,
    pub left: bool,
    pub head: bool,
    pub last: bool,
    pub turns: [i8; 2],
    pub goes: Option<(V3, f64)>,
}
/// What a piece past a mouth has for its second corner (`Chord::whole`): it is a river no more within a cell or so of it (`rules/tileRivers.wgsl` `riverKept`). As long as it went on, its own falls
/// stood 2 m off those of the one it lay under.
const GOES: i8 = 2;
impl Chord {
    /// Where it goes on past its mouth, one that runs into a river at a corner sharper than a right angle (`turns`: its outer side) from out there: half way down that one, on its bed, to `next`.
    /// By its own line gone on it came to no bank of that one again, and ran on into the grass, 200 m of it, by a meadow of world 4 (2026-12-27).
    pub fn under(&self, turns: i8, (next, bed): (V3, f64)) -> Option<(V3, f64)> {
        (self.last && turns != 0 && self.left == (turns > 0)).then(|| (mid(self.b, next), (self.bed_b + bed) / 2.0))
    }
    /// How high its valley leaves the land over its bed so far off it, m.
    pub fn over(&self, off: f64) -> f64 {
        over_floor(off - self.floor, self.side, self.trough)
    }
    /// Itself, and what goes on of it past its mouth.
    pub fn whole(&self, radius_m: f64) -> [Option<Chord>; 2] {
        let Some((to, bed)) = self.goes else { return [Some(*self), None] };
        let turns = outer(self.a, self.b, to);
        let on = Chord { a: self.b, b: to, bed_a: self.bed_b, bed_b: bed, reach: 1.0, head: false, fed: 0.0, turns: [turns, GOES], far: self.far - long(sub(to, self.b)) * radius_m, goes: None, ..*self };
        [Some(Chord { last: false, turns: [self.turns[0], turns], goes: None, ..*self }), Some(on)]
    }
}
/// How far a valley reaches off its river at most, of its level's cell; how far its rivers wander from its cells' middles.
pub const REACH: f64 = 0.6;
pub const WANDER: f64 = 0.3;
/// The same of a world's own land, whose valleys' sides all end at the next one's: as far as a cell's lists know its streams.
pub const NEXT: f64 = 1.05;
/// The narrowest river near one, half its width, m: a brook of three paces.
pub const NARROWEST: f64 = 1.5;

pub fn mid(a: V3, b: V3) -> V3 {
    unit([a[0] + b[0], a[1] + b[1], a[2] + b[2]])
}
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
/// A way off `p` along the ground, so far by two numbers of its own.
pub fn off_by(p: V3, a: f64, b: f64) -> V3 {
    let e1 = unit(cross(if p[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }, p));
    let e2 = cross(p, e1);
    unit(core::array::from_fn(|k| p[k] + a * e1[k] + b * e2[k]))
}
/// A cell's hash for where its river wanders, -0.5 to 0.5.
pub fn wandering(id: u32, k: u32) -> f64 {
    let h = (id.wrapping_add(1).wrapping_mul(0x9e37_79b1) ^ 2052u32.wrapping_add(k.wrapping_mul(0x632b_e5ab))).wrapping_mul(0x85eb_ca6b);
    f64::from(h) / 4_294_967_296.0 - 0.5
}
/// Where the way from a to b crosses that from p to q, on the ground: how far along each, 0 to 1.
pub fn crossing(a: V3, b: V3, p: V3, q: V3) -> Option<(f64, f64)> {
    let (r, w, s) = (sub(b, a), sub(q, p), sub(p, a));
    let over = dot(a, cross(r, w));
    if over.abs() < 1e-24 {
        return None;
    }
    let (t, u) = (dot(a, cross(s, w)) / over, dot(a, cross(s, r)) / over);
    (t > 0.0 && t < 1.0 && (0.0..=1.0).contains(&u)).then_some((t, u))
}
/// The side of a river all lies on past a corner sharper than a right angle, where the corner itself is the nearest of it: from `from` to `at`, on to `to`. 1 its left, -1 its right; 0 no such corner.
pub fn outer(from: V3, at: V3, to: V3) -> i8 {
    let (u, v) = (sub(at, from), sub(to, at));
    match () {
        () if dot(u, v) >= 0.0 => 0,
        () if dot(at, cross(u, v)) > 0.0 => -1,
        () => 1,
    }
}
/// Whether a place is on a river's left, by where it bends: from `from` to `at`, on to `to`.
pub fn left_of_bend(from: V3, at: V3, to: V3, place: V3) -> bool {
    let (u, v, q) = (sub(at, from), sub(to, at), sub(place, at));
    let (by_u, by_v) = (dot(at, cross(u, q)) > 0.0, dot(at, cross(v, q)) > 0.0);
    match () {
        // (One part alone: by that. Bending left, left of both; else left of either.)
        () if dot(v, v) < 1e-18 => by_u,
        () if dot(u, u) < 1e-18 => by_v,
        () if dot(at, cross(u, v)) > 0.0 => by_u && by_v,
        () => by_u || by_v,
    }
}

/// How many of the numbers up to 1,023 a world's own streams have (`Spot::number`): its map's rivers have the rest.
pub const STREAMS_NUMBERS: u16 = 432;

/// What its rivers are cut from: a map, its plan, its cells, where its rivers wander through each.
#[derive(Clone, Copy)]
pub struct Cutter<'a> {
    pub plan: &'a MapPlan,
    pub map: &'a GlobeMap,
    pub grid: &'a Grid,
    pub wander: &'a [V3],
    pub radius_m: f64,
    pub cell_rad: f64,
    /// Its rivers' beds as its land lets them be; its first level, as the rule reads it.
    pub beds: &'a Beds,
    pub cells: &'a [V4<f32>],
    pub cones: &'a Cones,
    pub bowls: &'a Bowls,
    /// Its cells' pieces told already, of its own land (`ours`).
    pub(super) streams: &'a Streams,
    /// The side of the tile's own cells, m: what its ways aside hang on.
    pub cell_m: f64,
    /// Whether it is a world's own land (`Facts::ranges`): its ridges what its streams leave (rust-plan/18, A5).
    pub ours: bool,
}
/// Where a cell's river leaves it: its middle, the way out, the next cell's middle, its bed there.
pub struct Leaving {
    pub from: V3,
    pub at: V3,
    pub next: V3,
    pub bed: f64,
}
/// Where each cell's river wanders through it.
pub fn wanders(grid: &Grid, crew: Crew<'_>) -> Vec<V3> {
    let by = 2.0 * WANDER * (PI / 2.0 / grid.size as f64);
    crew.fill(grid.len(), |c| off_by(grid.ways[c], by * wandering(c as u32, 1), by * wandering(c as u32, 2)))
}
/// The way the rivers of a place are read by (`world/rules/tile.wgsl` `asideOf`), its cells so wide, m. Not the map's own way aside (`map/ways.rs` `aside`), which is another.
pub fn warped(d: V3, radius_km: f64, cell_m: f64) -> V3 {
    let at = |k: f64, n: i32| {
        let m = f64::from(n);
        noise3(d[0] * k + m, d[1] * k - m, d[2] * k + 2.0 * m, 2053 + n) - 0.5
    };
    let way = |i: i32| {
        let some = if cell_m < 10_000.0 { 4.0 * at(radius_km / 8.0, i + 3) } else { 0.0 };
        let small = if cell_m < 3000.0 { 1.2 * at(radius_km / 2.5, i + 6) } else { 0.0 };
        (12.0 * at(radius_km / 30.0, i) + some + small) / radius_km
    };
    unit([d[0] + way(0), d[1] + way(1), d[2] + way(2)])
}
impl<'a> Cutter<'a> {
    /// A world's, for cells so wide, m.
    pub fn of(plan: &'a MapPlan, map: &'a GlobeMap, planes: &'a Planes, cell_m: f64, ours: bool) -> Cutter<'a> {
        Cutter {
            plan,
            map,
            grid: &planes.grid,
            wander: &planes.wander,
            radius_m: plan.ground.radius_km * 1000.0,
            cell_rad: PI / 2.0 / map.size as f64,
            beds: &planes.beds,
            cells: &planes.cells,
            cones: &planes.cones,
            bowls: &planes.bowls,
            streams: &planes.streams,
            cell_m,
            ours,
        }
    }
    /// Its land before any valley is cut in it.
    pub fn bare(&self) -> Bare<'a> {
        Bare { tile: &self.beds.tile, cells: self.cells, summers: &self.plan.summers, cones: self.cones, bowls: Some(self.bowls), lids: false }
    }
    fn valleys(&self) -> &Valleys {
        &self.plan.valleys
    }
    /// A way read a little aside, so that no river runs straight: each finer bend only where this level's cells are small enough to show it.
    pub fn warp(&self, d: V3) -> V3 {
        warped(d, self.plan.ground.radius_km, self.cell_m)
    }
    /// Its bed where a river meets a cell's water: the next river's, halfway to it, or a lake's level.
    fn bed_into(&self, c: usize, d: usize) -> f64 {
        let (v, bed) = (self.valleys(), f64::from(self.valleys().bed[c]));
        if v.runs(d) { (bed + f64::from(v.bed[d])) / 2.0 } else { self.plan.water.lake_of(d).map_or(bed, |l| l.level) }
    }
    pub fn leaving(&self, c: usize) -> Option<Leaving> {
        let (v, w) = (self.valleys(), &self.plan.water);
        let d = w.next(c);
        let next = d.or(usize::try_from(w.into[c]).ok()).filter(|_| v.runs(c))?;
        let (from, next) = (self.wander[c], self.wander[next]);
        let bed = if self.ours { f64::from(self.beds.leaves[c]) } else { d.map_or(f64::from(v.mouth[c]), |d| self.bed_into(c, d)) };
        Some(Leaving { from, at: mid(from, next), next, bed })
    }

    /// The bed of a cell's piece from place to place, on a volcano (`Beds::steps`).
    fn steps(&self, c: usize, piece: usize) -> Option<&'a [Step]> {
        self.beds.steps(c, piece).filter(|_| self.ours)
    }
    /// The chords of the rivers that run through a cell: each from one coming in (or its source) round its wandering middle to where it leaves.
    pub fn chords(&self, c: usize, out: &mut Vec<Chord>) {
        let (v, w) = (self.valleys(), &self.plan.water);
        let Some(Leaving { from: here, at: end, next: there, bed: end_bed }) = self.leaving(c) else { return };
        let (d, bed, flow) = (w.next(c), f64::from(v.bed[c]), |c: usize| f64::from(w.flow[c]));
        let wide = width_of(flow(c)) / 2.0;
        // (Its own land's: as steep as its rock holds, its finer streams' valleys what makes it gentler from afar.)
        let steep = side_of(f64::from(self.map.cells[4 * c + 3]), v.glacial[c] == 1);
        let all = Chord {
            side: if self.ours { steep } else { f64::from(v.side[c]) },
            floor: f64::from(v.floor[c]),
            trough: f64::from(v.trough[c]),
            reach: REACH * self.cell_rad * self.radius_m,
            wide,
            pattern: self.plan.shapes.pattern[c],
            step: f64::from(self.plan.marks.step[c]),
            wave: MEANDER * 2.0 * wide,
            left: true,
            ..Chord::default()
        };
        // (Its map's rivers' numbers, past its streams': `Spot::number`.)
        let number = |c: usize| if self.ours { STREAMS_NUMBERS + 1 + v.stem[c] % (1023 - STREAMS_NUMBERS) } else { v.stem[c] };
        // (Its meanders' phase where it leaves the cell, halfway to the next's; each piece's at its lower end, back up from there.)
        let phase = (v.phase[c] + d.map_or(0.0, |d| v.phase[d])) / 2.0;
        // (Where it runs into a lake, it ends in its middle, below; halfway to it on a land held to today's; into its sea, past its mouth.)
        let into = d.filter(|d| self.ours && self.leaving(*d).is_none());
        let ends = into.is_none() && d.is_some_and(|d| !v.runs(d));
        // (Which side of the one that goes on another comes in by: by where each comes from.)
        let from = v.main_of(c, &w.flow).map_or(here, |m| mid(self.wander[m], here));
        let ups: Vec<usize> = v.into_cell(c).iter().map(|u| *u as usize).filter(|u| self.ours || v.runs(*u)).collect();
        for (n, u) in ups.iter().copied().enumerate() {
            // (Out of a lake it runs from its middle, under its water: it comes to light at its shore, wherever that is.)
            let start = if v.runs(u) { mid(self.wander[u], here) } else { self.grid.ways[u] };
            let beds = if self.ours {
                let on = self.beds.on[u].map(f64::from);
                [f64::from(self.beds.leaves[u]), on[0], on[1], on[2], end_bed]
            } else {
                core::array::from_fn(|k| bent(k as f64 / 4.0, [(f64::from(v.bed[u]) + bed) / 2.0, bed, end_bed]))
            };
            let own = v.stem[u] == v.stem[c];
            let left = dot(cross(end, sub(end, here)), sub(start, from)) >= 0.0;
            let (its, way) = (width_of(flow(u)) / 2.0, Bent { start, here, end });
            let mut k = Chord { stem: number(u), into: if own { 0 } else { number(c) }, left, phase, far: self.beds.far[c], ..all };
            // (One that runs into the cell's own river is no wider than itself to its mouth, and bends on from the cell it comes from. As wide as that river, five brooks into one 1,750 m wide lay
            // on each other each as wide, more than a place keeps of: its water stood in teeth, 15 m high, ticket 233.)
            if self.ours && !own {
                k.wide = its.max(NARROWEST).min(wide);
                k.wave = MEANDER * 2.0 * k.wide;
                k.phase = (v.phase[u] + v.phase[c]) / 2.0 - (2.0 * PI * way.long(self.radius_m)) / k.wave;
            }
            way.cut(k, (beds, |k| self.steps(c, 4 * n + k)), (its < NARROWEST, !own || ends), self.radius_m, out);
        }
        if ups.is_empty() {
            let bed = if self.ours { f64::from(self.beds.begins[c]) } else { bed };
            let whole = Chord { a: here, b: end, bed_a: bed, bed_b: end_bed, phase, stem: number(c), head: true, last: ends, far: self.beds.far[c], ..all };
            match self.steps(c, 0) {
                None => out.push(whole),
                Some(steps) => {
                    let from = out.len();
                    stepped(&whole, steps, self.radius_m, out);
                    laid(&mut out[from..], &whole, self.radius_m);
                }
            }
        }
        // On to the middle of the lake it ends in, under its water; of a dry one, to its lowest ground.
        if let Some(d) = into {
            let way = Bent::straight(end, self.grid.ways[d]);
            let phase = phase - (2.0 * PI * (angle(way.start, way.end) * self.radius_m)) / all.wave;
            let on = self.beds.on[c].map(f64::from);
            let beds = [end_bed, on[0], on[1], on[2], f64::from(self.beds.begins[d])];
            let first = if ups.is_empty() { 1 } else { 4 * ups.len() };
            way.cut(Chord { stem: number(c), phase, far: self.beds.far[d], ..all }, (beds, |k| self.steps(c, first + k)), (false, true), self.radius_m, out);
        }
        // Its mouth: on under its sea, cut to its low sea of then.
        if d.is_none() {
            out.push(Chord { a: end, b: there, bed_a: end_bed, bed_b: f64::from(v.mouth[c]), stem: number(c), last: true, ..all });
        }
    }
}
/// A river's way through a cell, a curve round its middle.
pub struct Bent {
    pub start: V3,
    pub here: V3,
    pub end: V3,
}
impl Bent {
    pub fn straight(from: V3, to: V3) -> Bent {
        Bent { start: from, here: mid(from, to), end: to }
    }
    /// So far along it, 0 to 1.
    pub fn at(&self, t: f64) -> V3 {
        unit(core::array::from_fn(|i| bent(t, [self.start[i], self.here[i], self.end[i]])))
    }
    /// How long it is, cut in four, m.
    pub fn long(&self, radius_m: f64) -> f64 {
        (0..4).map(|n| long(sub(self.at((n + 1) as f64 / 4.0), self.at(n as f64 / 4.0))) * radius_m).sum()
    }
    /// Cut in four, its beds from one to the next, on a volcano each from place to place again (`steps`); `k`: what they all are, their phase where they end, how far they have still to go from there.
    fn cut<'s>(&self, k: Chord, (beds, steps): ([f64; 5], impl Fn(usize) -> Option<&'s [Step]>), (head, last): (bool, bool), radius_m: f64, out: &mut Vec<Chord>) {
        let from = out.len();
        let mut p = self.start;
        for n in 0..4 {
            let q = self.at((n + 1) as f64 / 4.0);
            let whole = Chord { a: p, b: q, bed_a: beds[n], bed_b: beds[n + 1], head: n == 0 && head, last: n == 3 && last, ..k };
            match steps(n) {
                None => out.push(whole),
                // (Along the straight way its land was asked.)
                Some(steps) => stepped(&whole, steps, radius_m, out),
            }
            p = q;
        }
        laid(&mut out[from..], &k, radius_m);
    }
}
/// A piece on a volcano, its bed from place to place: its floor no wider than itself where it is steep, for all its cell's flood plain; its trough as its old ice was there.
fn stepped(whole: &Chord, steps: &[Step], radius_m: f64, out: &mut Vec<Chord>) {
    // (Along the straight way its land was asked.)
    let on = |s: &Step| match s.along {
        0.0 => whole.a,
        1.0 => whole.b,
        t => unit(core::array::from_fn(|i| whole.a[i] + t * (whole.b[i] - whole.a[i]))),
    };
    out.extend(steps.windows(2).map(|s| {
        let (a, b) = (on(&s[0]), on(&s[1]));
        let fall = (s[0].bed - s[1].bed) / (long(sub(b, a)) * radius_m).max(1.0);
        Chord {
            a,
            b,
            bed_a: s[0].bed,
            bed_b: s[1].bed,
            floor: whole.floor.min(floor_by(whole.wide, fall)),
            trough: (s[0].trough + s[1].trough) / 2.0,
            head: s[0].along == 0.0 && whole.head,
            last: s[1].along == 1.0 && whole.last,
            ..*whole
        }
    }));
}
/// The pieces of one river, one after another: their outer sides, and back up from where they end (`k`) their meanders' phase and how far each has still to go.
fn laid(all: &mut [Chord], k: &Chord, radius_m: f64) {
    for n in 1..all.len() {
        let turns = outer(all[n - 1].a, all[n].a, all[n].b);
        (all[n - 1].turns[1], all[n].turns[0]) = (turns, turns);
    }
    let (mut phase, mut far) = (k.phase, k.far);
    for piece in all.iter_mut().rev() {
        (piece.phase, piece.far) = (phase, far);
        far += length(piece) * radius_m;
        phase += (2.0 * PI * (angle(piece.a, piece.b) * radius_m)) / k.wave;
    }
}
/// How long a chord is, as a share of the planet's radius.
pub fn length(k: &Chord) -> f64 {
    long(sub(k.b, k.a))
}
/// What its first level has there: its ground, m, and how mountainous.
pub fn coarse(map: &GlobeMap, d: V3) -> (f64, f64) {
    let m = crate::map::ways::map_at(&map.cells, map.size, d);
    (f64::from(m[0]), f64::from(m[3]))
}
/// How steep a river's bed is for what it drains, m², in land so mountainous.
pub fn steady(mountains: f64, young: bool, area: f64) -> f64 {
    crate::map::valleys::ks_of(mountains, young) * sums::pow(area, -crate::map::valleys::THETA)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// All past a corner sharper than a right angle is on its outer side: the right of a river that turns back to its left, the left of one to its right; none where it bends less.
    #[test]
    fn a_sharp_corner_has_an_outer_side() {
        let at = |east: f64, north: f64| unit([1.0, east, north]);
        let (from, corner) = (at(-0.01, 0.0), at(0.0, 0.0));
        assert_eq!(outer(from, corner, at(-0.01, 0.005)), -1);
        assert_eq!(outer(from, corner, at(-0.01, -0.005)), 1);
        assert_eq!(outer(from, corner, at(0.005, 0.01)), 0);
        assert_eq!(outer(corner, corner, from), 0);
    }
}
