//! Walks along a world's rivers on the land as it is drawn near, both ways from where its map's finest squares say one runs (`beside`), each with its water's top at every step.
use std::collections::HashMap;
use std::sync::Arc;

use world::map::ways::{V3, aside, cell_of, cross, face_way, unit};
use world::patch::held;
use world::patch::trees::tile_at;
use world::tiles::{CELLS, Lists, SIDE, TileKey, TileNumbers, cell_km};
use world::worlds::{Bottom, Ground, Placed, River, Runs};

/// How far a walk goes each way, m; the shortest stretch of one river judged, m.
pub const FAR: f64 = 20_000.0;
pub const SHORT: f64 = 1000.0;
/// What a river may climb by: its bed is kept to an eighth of a metre, m.
pub const MAY: f64 = 0.5;

/// The number of a river its place does not tell.
const UNTOLD: u32 = 99;
/// How many squares a walker keeps, some 350 KB each.
const KEPT: usize = 60;
/// One who walks: what it reads of the land under it.
pub struct Walker<'a> {
    pub p: &'a Placed,
    pub ground: Ground,
    /// Its map's finest squares it has read: a line over the edge of two asked for both again at every step.
    pub kept: HashMap<TileKey, Arc<TileNumbers>>,
    pub keys: Vec<TileKey>,
    pub lists: Lists,
    pub radius: f64,
}
/// A step on a river: how far along, m, where, its water's top, half its width as its map keeps it, m, which river of those near; how it says it runs there.
#[derive(Clone, Copy)]
pub struct On {
    pub along: f64,
    pub at: V3,
    pub top: f64,
    pub half: f64,
    pub which: u32,
    pub seen: f64,
    pub runs: Runs,
}
pub enum Step {
    On(On),
    Ends(&'static str),
}
/// A stretch of one river: how long, how wide, how far it falls and climbs, over how much of it; the most it comes back up, between where.
pub struct Stretch {
    pub long: f64,
    pub half: f64,
    pub fall: f64,
    pub climb: f64,
    pub uphill: f64,
    pub back: f64,
    pub between: [V3; 2],
    pub high: f64,
    pub told: Said,
}
/// What a stretch's river says of itself on its way down: by how far it comes nearer its end, m; the most it is farther from it again further down, m, where; how swift it is at its swiftest, by how fast its own waves could run, there and a step further down; how far it falls by its own fall, m;
/// how fast it runs, the mean along it, m a second; then at each step by a bend, its curve as told and as walked, 1/m over 0 to its left, and half as wide as it is, m.
#[derive(Default)]
pub struct Said {
    pub nearer: f64,
    pub farther: f64,
    pub there: V3,
    pub swift: (f64, [V3; 2]),
    pub fall: f64,
    pub speed: f64,
    pub bends: Vec<[f64; 3]>,
}
/// From `c`, so far along `u` and aside of it, m.
pub fn moved(c: V3, u: V3, [along, aside]: [f64; 2], radius: f64) -> V3 {
    let p = unit(cross(c, u));
    unit(core::array::from_fn(|i| c[i] + (along * u[i] + aside * p[i]) / radius))
}
/// So many of these squares of its map, picked by their own numbers: one square more or less elsewhere leaves the others picked, so two lands are walked from the same places. (One in so
/// many down the list, a few squares gone near its equator had other rivers walked near its poles, and what those two walks met was no comparison: 2026-12-29.)
pub fn picked(mut cells: Vec<usize>, many: usize) -> Vec<usize> {
    let of = |c: &usize| {
        let h = (*c as u32 ^ 0x5bd1_e995).wrapping_mul(0x9e37_79b1);
        ((h ^ (h >> 15)).wrapping_mul(0x85eb_ca77), *c)
    };
    cells.sort_unstable_by_key(of);
    cells.truncate(many);
    cells
}
pub fn apart(a: V3, b: V3, radius: f64) -> f64 {
    (0..3).map(|i| (a[i] - b[i]).powi(2)).sum::<f64>().sqrt() * radius
}
impl<'a> Walker<'a> {
    pub fn of(p: &'a Placed) -> Walker<'a> {
        Walker { p, ground: Ground::new(96), kept: HashMap::new(), keys: Vec::new(), lists: Lists::default(), radius: f64::from(p.numbers.R_) }
    }
    fn hold(&mut self, d: V3) {
        self.p.lattice.reads(tile_at(self.p.lattice, self.p.globe.to_map(d)).0, &mut self.keys);
        if self.kept.len() > KEPT {
            self.kept.clear();
        }
        for k in &self.keys {
            self.kept.entry(*k).or_insert_with(|| self.p.mapped.square(*k, &mut self.lists));
        }
        self.ground.hold(self.p, d, |k| self.kept.get(&k).map(|s| &**s));
    }
    /// How the river nearest runs there; how high the water's top is there, or the ground.
    pub fn runs(&mut self, map: V3) -> Option<world::worlds::Runs> {
        let d = self.p.globe.from_map(map);
        self.hold(d);
        self.ground.runs(self.p, d)
    }
    pub fn top(&mut self, map: V3) -> f64 {
        let d = self.p.globe.from_map(map);
        self.hold(d);
        let b = self.ground.bottoms(self.p, &[d], 0.0)[0];
        b.bed + b.deep.max(0.0)
    }
    fn river(&mut self, map: V3) -> Option<(River, u32)> {
        let d = self.p.globe.from_map(map);
        self.hold(d);
        self.ground.river(self.p, d)
    }
    /// The land at each of these, eight at a time where they lie on one tile.
    fn read(&mut self, ways: &[V3], out: &mut Vec<Bottom>) {
        out.clear();
        for eight in ways.chunks(8) {
            let d: [V3; 8] = core::array::from_fn(|k| self.p.globe.from_map(eight[k.min(eight.len() - 1)]));
            if Ground::one_tile(self.p, &d) {
                self.hold(d[0]);
                out.extend_from_slice(&self.ground.bottoms(self.p, &d, 0.0)[..eight.len()]);
                continue;
            }
            for d in &d[..eight.len()] {
                self.hold(*d);
                out.push(self.ground.bottoms(self.p, &[*d], 0.0)[0]);
            }
        }
    }
    /// The water nearest the middle of a line across `u` through `c`, half as wide as it was before.
    pub fn across(&mut self, c: V3, u: V3, half: f64) -> Step {
        let by = (half / 8.0).clamp(1.0, 6.0);
        let n = ((2.5 * half + 15.0) / by) as i32;
        let ways: Vec<V3> = (-n..=n).map(|k| moved(c, u, [0.0, f64::from(k) * by], self.radius)).collect();
        let mut read = Vec::with_capacity(ways.len());
        self.read(&ways, &mut read);
        // (Each water met: from where to where, the deepest of it.)
        let mut spans: Vec<[i32; 3]> = Vec::new();
        for (k, b) in read.iter().enumerate() {
            let k = k as i32;
            match spans.last_mut() {
                _ if b.deep <= 0.0 => {}
                Some(s) if s[1] == k - 1 => {
                    s[1] = k;
                    if b.deep > read[s[2] as usize].deep {
                        s[2] = k;
                    }
                }
                _ => spans.push([k; 3]),
            }
        }
        let off = |s: &[i32; 3]| if s[0] <= n && s[1] >= n { 0 } else { (s[0] - n).abs().min((s[1] - n).abs()) };
        let Some([from, to, deepest]) = spans.into_iter().min_by_key(off) else { return Step::Ends("lost") };
        if from == 0 || to == 2 * n {
            return Step::Ends("wide water");
        }
        let (middle, deep) = (moved(c, u, [0.0, (f64::from(from + to) / 2.0 - f64::from(n)) * by], self.radius), read[deepest as usize]);
        match self.river(ways[deepest as usize]) {
            Some((r, which)) => {
                let d = self.p.globe.from_map(middle);
                self.hold(d);
                let runs = self.ground.runs(self.p, d).unwrap_or_default();
                // (On water that is none of the two a place keeps: past a mouth, up the river that one runs into.)
                let which = if r.away() > 5.0 { UNTOLD } else { which };
                Step::On(On {
                    along: 0.0,
                    at: middle,
                    top: deep.bed + deep.deep - self.p.globe.land[0],
                    half: f64::from(r.half),
                    which,
                    seen: f64::from(to - from + 1) * by / 2.0,
                    runs,
                })
            }
            None => Step::Ends("standing water"),
        }
    }
    /// From a place on a river one way, a step on each half width; why it ends there.
    pub fn walk(&mut self, first: On, u: V3) -> (Vec<On>, &'static str) {
        let (mut at, mut u, mut half, mut out) = (first, u, first.seen, Vec::new());
        while at.along < FAR {
            match self.across(moved(at.at, u, [half.clamp(10.0, 40.0), 0.0], self.radius), u, half) {
                Step::On(on) => {
                    let by = apart(on.at, at.at, self.radius);
                    let to = core::array::from_fn(|i| on.at[i] - at.at[i]);
                    // (Met again on its way back, or beside itself: no way on from there.)
                    if by < 2.0 || (0..3).map(|i| unit(to)[i] * u[i]).sum::<f64>() < 0.2 {
                        return (out, "turned back");
                    }
                    let along = at.along + by;
                    u = unit(to);
                    half = 0.6 * half + 0.4 * on.seen;
                    at = On { along, ..on };
                    out.push(at);
                }
                Step::Ends(why) => return (out, why),
            }
        }
        (out, "its length")
    }
    /// The land beside a walk's river.
    pub fn sides(&mut self, line: &[On], out: &mut Sides) {
        let mut next = f64::MIN;
        let mut read = Vec::new();
        for w in line.windows(2) {
            if w[1].along < next {
                continue;
            }
            next = w[1].along + EVERY;
            let u = unit(core::array::from_fn(|i| w[1].at[i] - w[0].at[i]));
            let ways: [V3; 8] = core::array::from_fn(|k| moved(w[1].at, u, [0.0, (w[1].seen + BESIDE[k / 2]) * if k % 2 == 0 { 1.0 } else { -1.0 }], self.radius));
            self.read(&ways, &mut read);
            let over = |k: usize| read[k].bed + read[k].deep.max(0.0) - self.p.globe.land[0] - w[1].top;
            (0..4).for_each(|k| out[k].push(over(2 * k).min(over(2 * k + 1))));
        }
    }
    /// A river its map's square says runs by there (`Begins`), met on the land.
    pub fn met(&mut self, b: &Begins) -> Option<(On, V3)> {
        [2.0 * b.half, 80.0, 240.0].into_iter().find_map(|half| match self.across(b.at, b.along, half.max(20.0)) {
            Step::On(on) => Some((on, b.along)),
            Step::Ends(_) => None,
        })
    }
}
/// What the river of a stretch says of itself, from its top down.
fn said(s: &[On]) -> Said {
    let (mut out, mut far, mut least, mut long) = (Said::default(), 0.0f64, 0.0f64, 0.0);
    for w in s.windows(2).filter(|w| w[0].runs.half > 0.0 && w[1].runs.half > 0.0 && w[0].runs.which == w[1].runs.which) {
        let (on, by) = (w[0].runs.further(&w[1].runs), (w[1].along - w[0].along).abs());
        far += on;
        least = least.min(far);
        if far - least > out.farther {
            (out.farther, out.there) = (far - least, w[1].at);
        }
        // (By how fast its own waves could run: at 1 it breaks.)
        let swift = f64::from(w[0].runs.speed) / (9.81 * f64::from(w[0].runs.deep.max(0.3))).sqrt();
        if swift > out.swift.0 {
            out.swift = (swift, [w[0].at, w[1].at]);
        }
        out.fall -= on * f64::from(w[0].runs.fall + w[1].runs.fall) / 2.0;
        out.speed += by * f64::from(w[0].runs.speed + w[1].runs.speed) / 2.0;
        long += by;
    }
    (out.nearer, out.speed) = (-far, out.speed / long.max(1.0));
    for (k, o) in s.iter().enumerate().filter(|(_, o)| o.runs.half >= 6.0) {
        // (Three places on it, three of its widths apart.)
        let by = f64::from(6.0 * o.runs.half);
        let (Some(a), Some(c)) = (s[..k].iter().rev().find(|p| (p.along - o.along).abs() >= by), s[k..].iter().find(|p| (p.along - o.along).abs() >= by)) else { continue };
        let to = |a: V3, b: V3| core::array::from_fn::<f64, 3, _>(|i| b[i] - a[i]);
        let (ab, bc, turned) = ((o.along - a.along).abs(), (c.along - o.along).abs(), cross(to(a.at, o.at), to(o.at, c.at)));
        let of = |v: V3| v.iter().map(|x| x * x).sum::<f64>().sqrt();
        let sin = (0..3).map(|i| turned[i] * o.at[i]).sum::<f64>() / (of(to(a.at, o.at)) * of(to(o.at, c.at)));
        out.bends.push([f64::from(o.runs.bend), 2.0 * sin.clamp(-1.0, 1.0).asin() / (ab + bc), f64::from(o.runs.half)]);
    }
    out
}
/// The stretches of one river in a walk: cut where another's begins (its number, its width kept).
pub fn stretches(line: &[On]) -> Vec<Stretch> {
    let same = |a: &On, b: &On| a.which == b.which && (a.half.max(0.05) / b.half.max(0.05)).ln().abs() < 0.26;
    let mut out = Vec::new();
    for s in line.chunk_by(same) {
        let (first, last) = (s[0], s[s.len() - 1]);
        let long = (last.along - first.along).abs();
        if long < SHORT {
            continue;
        }
        let mut s = s.to_vec();
        // (Down it; one held up level by its lake, by its own word.)
        let level = (first.top - last.top).abs() < 0.05;
        let up = if level { last.runs.further(&first.runs) < 0.0 } else { first.top < last.top };
        if up {
            s.reverse();
        }
        let mut one = Stretch {
            long,
            half: s.iter().map(|o| o.half).sum::<f64>() / s.len() as f64,
            fall: (first.top - last.top).abs(),
            climb: 0.0,
            uphill: 0.0,
            back: 0.0,
            between: [first.at; 2],
            high: s.iter().map(|o| o.top).sum::<f64>() / s.len() as f64,
            told: said(&s),
        };
        let mut low = s[0];
        for w in s.windows(2) {
            let up = w[1].top - w[0].top;
            if up > 0.02 {
                one.climb += up;
                one.uphill += (w[1].along - w[0].along).abs();
            }
            if w[1].top < low.top {
                low = w[1];
            }
            if w[1].top - low.top > one.back {
                one.back = w[1].top - low.top;
                one.between = [low.at, w[1].at];
            }
        }
        out.push(one);
    }
    out
}
/// The place whose land is read from the map at `q` (the map is read a little aside of each: `aside`).
pub fn read_from(q: V3, radius_km: f64) -> V3 {
    (0..6).fold(q, |d, _| {
        let at = aside(d, radius_km);
        unit(core::array::from_fn(|i| d[i] + q[i] - at[i]))
    })
}
/// How far off its banks the land beside a river is told, m; how far along it, one place and the next.
pub const BESIDE: [f64; 4] = [30.0, 100.0, 300.0, 1000.0];
const EVERY: f64 = 500.0;
/// How high the land there stands over its water, m, the lower of its two sides: under nought, it runs on a dike.
pub type Sides = [Vec<f64>; 4];
/// Where a river of a square runs, and which way, half as wide, m, its number.
pub struct Begins {
    pub at: V3,
    pub along: V3,
    pub half: f64,
    pub which: i32,
}
/// How many rivers a square's walks begin on, each half as wide at the least, m.
const EACH: usize = 2;
const LEAST: f32 = 3.0;
/// How far its finest squares' land lies over the beds of the rivers there, m, and where (`WHERE`); `begins`: rivers to walk along, taken from them.
pub type Lies = [Vec<(f32, V3)>; 4];
pub fn beside(p: &Placed, ways: impl Iterator<Item = V3>, out: &mut Lies, begins: &mut Vec<Begins>) {
    let mut keys = Vec::new();
    held::under(world::tiles::finest(p.mapped.map.radius_km), ways, &mut keys);
    keys.sort_unstable_by_key(|k| (k.face, k.j, k.i));
    keys.dedup();
    let (map, lakes) = (&p.mapped.map, &p.mapped.plan.water);
    let cell = 1000.0 * cell_km(world::tiles::LEVELS, map.radius_km) as f32;
    let mut lists = Lists::default();
    for key in keys {
        let tile = p.mapped.square(key, &mut lists);
        let across = f64::from(world::tiles::level_size(key.level));
        let at = |k: u32, n: f64| (f64::from(k * world::tiles::TILE) + n - 0.5) / across;
        let spot = |x: f64, y: f64| face_way(key.face as usize, at(key.i, x), at(key.j, y));
        let first = begins.len();
        for c in (0..CELLS).filter(|c| (1..SIDE - 1).contains(&(c % SIDE)) && (1..SIDE - 1).contains(&(c / SIDE))) {
            let (land, water) = (tile.land[4 * c], tile.water[4 * c]);
            let v = &tile.water[4 * (CELLS + c)..][..4];
            let wide = (v[1] / 128.0).floor();
            // (On dry land, by a river that is one: past its source, before the one it runs into.)
            if v[3] as i32 & 2047 == 0 || v[1] - 128.0 * wide < 120.0 || land < 5.0 || water > land - 2.0 {
                continue;
            }
            let (off, over) = (v[0].abs() - 0.1 * wide, land - ((v[2] / 64.0).floor() / 8.0 - 12000.0));
            let [x, y] = [c % SIDE, c / SIDE].map(|v| v as f64);
            let way = spot(x, y);
            let which = v[3] as i32 & 2047;
            if off < 0.4 * cell && 0.1 * wide > LEAST && begins.len() < first + EACH && begins[first..].iter().all(|b| b.which != which) {
                let to = |d: usize| tile.water[4 * (CELLS + d)];
                let [gx, gy] = [(c + 1, c - 1), (c + SIDE, c - SIDE)].map(|(a, b)| f64::from(to(a) - to(b)) / (2.0 * f64::from(cell)));
                let steep = gx.hypot(gy);
                if (0.7..1.4).contains(&steep) {
                    let by = -f64::from(v[0]) / f64::from(cell) / steep;
                    let (from, on) = ((x + by * gx / steep, y + by * gy / steep), 0.1);
                    let (a, b) = (spot(from.0, from.1), spot(from.0 - on * gy, from.1 + on * gx));
                    let [a, b] = [a, b].map(|q| read_from(q, map.radius_km));
                    begins.push(Begins { at: a, along: unit(core::array::from_fn(|i| b[i] - a[i])), half: 0.1 * f64::from(wide), which });
                }
            }
            let hollow = lakes.lake_of(cell_of(way, map.size)).is_some_and(|l| l.closed);
            for (k, reach) in [0.5 * cell, 1000.0].into_iter().enumerate() {
                if off < reach {
                    out[2 * k + usize::from(hollow)].push((over, way));
                }
            }
        }
    }
}
