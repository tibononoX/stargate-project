//! What one sees as one comes out of a gate, and how fine a sight it is (docs/rust-plan/29-where-gates-stand.md): the land read along rays round it, what of it shows over
//! what stands before it, and eight things that please in a view, each 0 to 1. The same sums on every machine, its score told to a thousandth.
use std::collections::{HashMap, HashSet};
use std::sync::{Arc, Mutex, PoisonError};

use base::sums;

use super::{Ground, Placed};
use crate::glade::within;
use crate::map::crew::Crew;
use crate::map::ways::{V3, aside, dot, unit};
use crate::numbers::covers::Cover;
use crate::patch::trees::tile_at;
use crate::patch::{off_map, turned};
use crate::tiles::finest::Afar;
use crate::tiles::sights::{Kind, Sight};
use crate::tiles::{Lists, TileKey, TileNumbers};

/// How high one's eyes are, m.
const EYES: f64 = 1.7;
/// How wide what is before one is, degrees, and how far aside the sight itself may stand to be before one.
pub const WIDE: f64 = 100.0;
const BESIDE: f64 = 25.0;
/// How a view is looked at: over so many degrees round the way out, so many rays. As it is told of a gate; all round one.
#[derive(Clone, Copy, Debug)]
pub struct Rays {
    pub over: f64,
    pub many: usize,
}
pub const AHEAD: Rays = Rays { over: WIDE, many: 48 };
pub const ROUND: Rays = Rays { over: 360.0, many: 48 };
/// Where along a ray the land is read, m from the gate.
const STEPS: [f64; 36] = [
    15.0, 30.0, 50.0, 80.0, 120.0, 170.0, 200.0, 300.0, 450.0, 650.0, 900.0, 1200.0, 1600.0, 2000.0, 2600.0, 3300.0, 4100.0, 5000.0, 6200.0, 7600.0, 9000.0, 10_500.0, 12_000.0,
    14_000.0, 16_000.0, 18_500.0, 21_000.0, 24_000.0, 27_000.0, 30_500.0, 34_000.0, 38_000.0, 42_000.0, 47_000.0, 52_000.0, 60_000.0,
];
const FAR: f64 = STEPS[STEPS.len() - 1];
/// At which of them its cover is read too: 50, 120, 300 and 1,200 m, 5 and 27 km. The first so many of them for its woods as well, which hide what is behind them: as high
/// as their trees stand, m, where so much of the land is a wood's.
const COVERS_AT: [usize; 6] = [2, 4, 7, 11, 17, 28];
const WOODS: usize = 4;
const TREES: f64 = 14.0;
pub(super) const WOODED: f64 = 0.5;
/// The ground nearer than the first is not looked at: nothing lower than so many degrees counts.
const LOWEST: f64 = -15.0;

/// The parts of a view, in `Parts`' order, and what each weighs: set on twenty arrivals looked at in the game (2026-12-27), where high land made every fine one. The owner's
/// word on the plan's GP7 may move them.
pub const PARTS: [(&str, f64); 8] = [("sight", 3.0), ("high", 4.0), ("skyline", 1.0), ("depth", 1.0), ("falls", 1.5), ("water", 1.5), ("covers", 0.5), ("shut", -3.0)];
/// The sight among its planet's shown; how high and how broad the land stands; how uneven its skyline is; how much is near, to 5 km and past 10; how it falls away; its water; its unlike
/// covers; how shut in one is. Each 0 to 1.
pub type Parts = [f64; PARTS.len()];
/// What its parts are worth together, told to a thousandth: so that two machines tell the same of two views alike.
pub fn score(parts: &Parts) -> f64 {
    sums::round(parts.iter().zip(PARTS).fold(0.0, |s, (v, (_, w))| s + v * w) * 1000.0) / 1000.0
}

/// A view out of a gate: its parts, which kind the sight is that it shows best (none: none shows), how high its skyline's highest stands, degrees.
#[derive(Clone, Copy, Debug, Default)]
pub struct View {
    pub parts: Parts,
    pub sight: Option<Kind>,
    pub highest: f64,
}

/// The land as a view reads it: as it is drawn, by its map's finest squares; or so near the gate alone, past that straight off a coarser level's squares, far fewer to make and
/// a thousand times sooner read. Each made once, all that a view asks for made and read by the crew at once.
pub struct Land<'a> {
    crew: Crew<'a>,
    far_by: Option<u32>,
    /// Up to where from the gate its finest are read, where others are past it, m.
    by_it: f64,
    /// Who reads it: one a share of the rays.
    readers: Vec<Mutex<Ground>>,
    kept: HashMap<TileKey, Arc<TileNumbers>>,
    /// The peaks looked for already (`summit`), by where the map has them.
    summits: Vec<(V3, Sight)>,
    /// The squares asked for since `afresh`.
    asked: HashSet<TileKey>,
}
/// So many shares its rays are read in.
const SHARES: usize = 8;
/// How far from the gate its finest squares are read, where others are past it, m.
const BY_IT: f64 = 12_000.0;
/// What is seen at a place: its height, its water's top where it has some, m over the gate's; whether it is wet.
#[derive(Clone, Copy, Debug)]
struct Seen {
    top: f64,
    wet: bool,
}
impl<'a> Land<'a> {
    /// `far_by`: the level it is read by past `BY_IT` (none: by its finest).
    pub fn new(size: usize, far_by: Option<u32>, crew: Crew<'a>) -> Land<'a> {
        Land { crew, far_by, by_it: BY_IT, readers: (0..SHARES).map(|_| Mutex::new(Ground::new(size))).collect(), kept: HashMap::new(), summits: Vec::new(), asked: HashSet::new() }
    }
    /// By its coarser level all over, or its finest near the gate: the first for what is told quickly of many places.
    pub(super) fn coarsely(&mut self, so: bool) {
        self.by_it = if so { 0.0 } else { BY_IT };
        self.moved();
    }
    /// From now on is told what it is asked for (`asked`).
    pub(super) fn afresh(&mut self) {
        self.asked.clear();
    }
    pub(super) fn is_coarse(&self) -> bool {
        self.by_it <= 0.0
    }
    /// A square made already.
    pub(super) fn keep(&mut self, key: TileKey, tile: &TileNumbers) {
        self.kept.entry(key).or_insert_with(|| Arc::new(tile.clone()));
    }
    /// Which were asked for since `afresh`.
    pub(super) fn asked(&mut self) -> HashSet<TileKey> {
        std::mem::take(&mut self.asked)
    }
    /// These of its squares.
    pub(super) fn into_these(self, asked: HashSet<TileKey>) -> impl Iterator<Item = (TileKey, Arc<TileNumbers>)> {
        self.kept.into_iter().filter(move |t| asked.contains(&t.0))
    }
    /// The gate stands elsewhere, or faces another way: the squares are kept, the land is read again.
    pub(super) fn moved(&mut self) {
        for r in &mut self.readers {
            r.get_mut().unwrap_or_else(PoisonError::into_inner).moved();
        }
    }
    /// The place as a coarser level has it, where it is read so; none: as it is drawn.
    fn afar(&self, p: &Placed, d: V3) -> Option<Afar> {
        let level = self.far_by.map(|l| l.min(p.lattice.finest)).filter(|l| *l > 0);
        level.filter(|_| (d[0] * d[0] + d[2] * d[2]) * p.globe.radius * p.globe.radius >= self.by_it * self.by_it).map(|l| Afar::new(p.globe.to_map(d), p.mapped.map.radius_km, l))
    }
    /// The squares these places are read by made, those that are not.
    fn make(&mut self, p: &Placed, ways: impl Iterator<Item = V3>) {
        let (mut keys, mut all) = (Vec::with_capacity(8), Vec::<TileKey>::new());
        for d in ways {
            match self.afar(p, d) {
                Some(a) => {
                    keys.clear();
                    keys.push(a.tile);
                }
                None => p.lattice.reads(tile_at(p.lattice, p.globe.to_map(d)).0, &mut keys),
            }
            all.extend(keys.iter().filter(|key| !self.kept.contains_key(*key) || !self.asked.contains(*key)));
        }
        self.made(p, all);
    }
    fn made(&mut self, p: &Placed, mut all: Vec<TileKey>) {
        let mut seen = HashSet::with_capacity(all.len());
        all.retain(|key| seen.insert(*key));
        self.asked.extend(&all);
        all.retain(|key| !self.kept.contains_key(key));
        let made = self.crew.few(all.len(), |k| Some(p.mapped.square(all[k], &mut Lists::default())));
        self.kept.extend(all.iter().copied().zip(made).filter_map(|(k, t)| Some((k, t?))));
    }
    /// These squares, made if they are not.
    pub(super) fn squares(&mut self, p: &Placed, keys: &[TileKey]) -> Vec<Arc<TileNumbers>> {
        self.made(p, keys.to_vec());
        keys.iter().filter_map(|k| self.kept.get(k).cloned()).collect()
    }
    /// How steep the land is at each of these ways of the map by its coarser level, rise over run; none where water lies, nor on a square but the first way's
    /// that is not made yet.
    pub(super) fn leans(&mut self, p: &Placed, ways: &[V3]) -> Vec<Option<f64>> {
        let Some(level) = self.far_by.map(|l| l.min(p.lattice.finest)).filter(|l| *l > 0) else { return vec![Some(0.0); ways.len()] };
        let radius = p.mapped.map.radius_km;
        let there: Vec<Afar> = ways.iter().map(|d| Afar::new(*d, radius, level)).collect();
        self.made(p, there.iter().take(1).map(|a| a.tile).collect());
        there.iter().zip(ways).map(|(a, d)| a.leans(self.kept.get(&a.tile)?, aside(*d, radius))).collect()
    }
    /// How high the land or its water stands at each of these ways of the map by its coarser level, m; none told where it is read by its finest alone.
    pub(super) fn heights(&mut self, p: &Placed, ways: &[V3]) -> Vec<f64> {
        let Some(level) = self.far_by.map(|l| l.min(p.lattice.finest)).filter(|l| *l > 0) else { return Vec::new() };
        let there: Vec<Afar> = ways.iter().map(|d| Afar::new(*d, p.mapped.map.radius_km, level)).collect();
        self.made(p, there.iter().map(|a| a.tile).collect());
        let high = |a: &Afar| self.kept.get(&a.tile).map(|t| a.read(t)).map(|[bed, top]| bed.max(top));
        there.iter().map(high).collect::<Option<Vec<f64>>>().unwrap_or_default()
    }
    /// So many things of its land worked out, each by a reader of its own share.
    fn each<T: Clone + Send>(&self, n: usize, f: impl Fn(&mut Reads<'_, 'a>, usize) -> Option<T> + Sync) -> Option<Vec<T>> {
        let share = n.div_ceil(SHARES).max(1);
        let shares = self.crew.few(n.div_ceil(share), |s| {
            let mut ground = self.readers[s].lock().unwrap_or_else(PoisonError::into_inner);
            let mut reads = Reads { ground: &mut ground, land: self };
            (s * share..((s + 1) * share).min(n)).map(|k| f(&mut reads, k)).collect::<Option<Vec<T>>>()
        });
        Some(shares.into_iter().collect::<Option<Vec<Vec<T>>>>()?.concat())
    }
}
/// One of a land's readers at work.
struct Reads<'r, 'a> {
    ground: &'r mut Ground,
    land: &'r Land<'a>,
}
impl Reads<'_, '_> {
    /// The ground there held; none: it cannot be.
    fn hold(&mut self, p: &Placed, d: V3) -> Option<&Ground> {
        let kept = &self.land.kept;
        self.ground.hold(p, d, |k| kept.get(&k).map(|t| &**t)).then_some(&*self.ground)
    }
    fn at(&mut self, p: &Placed, d: V3) -> Option<Seen> {
        if let Some(a) = self.land.afar(p, d) {
            let ([bed, top], dry) = (a.read(self.land.kept.get(&a.tile)?), p.mapped.map.kit.no_water > 0.5);
            return Some(Seen { top: if dry { bed } else { bed.max(top) }, wet: !dry && top > bed });
        }
        let (bed, deep) = self.hold(p, d)?.wet(p, d);
        Some(Seen { top: bed + deep.max(0.0), wet: deep > 0.0 })
    }
    /// None where it is not read as it is drawn.
    fn cover(&mut self, p: &Placed, d: V3) -> Option<Cover> {
        if self.land.afar(p, d).is_some() {
            return None;
        }
        Some(self.hold(p, d)?.here(p, d)).filter(|h| h.water <= 0.0).map(|h| h.cover)
    }
}

const UP: V3 = [0.0, 1.0, 0.0];
/// The way of the gate's chart so far from it, m, so far round from the way out of it, radians.
fn way(p: &Placed, round: f64, off: f64) -> V3 {
    let ((s, c), (a, b)) = (sums::sin_cos(off / p.globe.radius), sums::sin_cos(round));
    [s * a, c, s * b]
}
/// How high something so high over the gate's ground, so far off, stands in the view, degrees over level: its planet bends away under it.
fn stands(radius: f64, high: f64, off: f64) -> f64 {
    let (s, c) = sums::sin_cos(off / radius);
    sums::atan(((radius + high) * c - radius - EYES) / ((radius + high) * s)).to_degrees()
}

/// The land along a ray as it lies: the way it goes, radians from the way out; at each step how high its ground stands in the view, degrees, and over the gate's, m, and
/// whether it is water; what covers it, and how high the wood there stands, degrees (none: no wood).
#[derive(Clone)]
struct Lies {
    round: f64,
    up: [f64; STEPS.len()],
    high: [f64; STEPS.len()],
    wet: [bool; STEPS.len()],
    covers: [Option<Cover>; COVERS_AT.len()],
    trees: [Option<f64>; WOODS],
}
impl Lies {
    /// What is seen along it, over what it is seen; no wood stands at the steps that are `open`.
    fn seen(&self, open: impl Fn(usize) -> bool) -> Ray {
        let none = [0.0; STEPS.len()];
        // (How high all that is nearer hides: its land, its woods.)
        let mut over = LOWEST;
        let mut r = Ray { round: self.round, hidden: none, shows: none, high: self.high, wet: self.wet, covers: [None; COVERS_AT.len()], top: LOWEST };
        for (k, up) in self.up.into_iter().enumerate() {
            r.hidden[k] = over;
            r.shows[k] = (up - over).max(0.0);
            if up >= over {
                (r.top, over) = (up, up);
            }
            let Some(c) = COVERS_AT.iter().position(|c| *c == k) else { continue };
            r.covers[c] = self.covers[c].filter(|_| r.shows[k] > 0.02);
            if let Some(trees) = self.trees.get(c).copied().flatten().filter(|t| *t > over && !open(k)) {
                (r.top, over) = (0.0, trees);
            }
        }
        r
    }
    /// Whether a step of it is in a glade so long along a way out.
    fn in_glade(&self, k: usize, out: f64, glade: f64) -> bool {
        let (s, c) = sums::sin_cos(self.round - out);
        within(glade, s * STEPS[k], c * STEPS[k])
    }
}
/// A ray as it is seen: the way it goes, radians from the way out; at each step how high what stands before it hides, degrees; what shows of each step, degrees; what lies there.
#[derive(Clone)]
struct Ray {
    round: f64,
    hidden: [f64; STEPS.len()],
    shows: [f64; STEPS.len()],
    high: [f64; STEPS.len()],
    wet: [bool; STEPS.len()],
    covers: [Option<Cover>; COVERS_AT.len()],
    /// How high the land's skyline stands there; a wood's edge, over all the land: level.
    top: f64,
}
/// One of a world's sights near enough to be seen, about the gate: which way, how far, its middle; for what stands up its top there, m; else places in it.
#[derive(Clone, Copy)]
struct Near {
    kind: Kind,
    at: V3,
    round: f64,
    off: f64,
    wide: f64,
    top: Option<f64>,
}
/// All that is seen round a gate, facing as it does; every way out of it may then be asked.
pub struct Panorama {
    rays: Vec<Lies>,
    near: Vec<Near>,
    radius: f64,
}
/// So far off at the most a sight is looked for, m; how wide its top is, at the most.
const SIGHT_FAR: f64 = 60_000.0;
const TOP_WIDE: f64 = 5_000.0;
/// One that lies is seen well where so much of it shows, degrees from its near side to its far one, past so far off, m: what is at one's feet is no sight.
const LIES_WELL: f64 = 1.5;
const LIES_PAST: f64 = 300.0;
/// Whether what a ray sees at a step, within the round a sight is told by, is the sight itself: a lake's round holds its shores too, a glacier's the plain before its
/// mountains. A salt flat looks as any other plain does, a delta, hot springs and a canyon are told by the ground round them: none is one from where one
/// stands (how a canyon falls away is told apart).
fn is_it(kind: Kind, r: &Ray, k: usize) -> bool {
    match kind {
        Kind::Lake | Kind::SaltLake | Kind::FrozenLake | Kind::Fjord => r.wet[k],
        Kind::Glacier | Kind::Crater | Kind::Basin => r.top >= STANDS_OVER,
        Kind::SaltFlat | Kind::Delta | Kind::Springs | Kind::Canyon => false,
        _ => true,
    }
}
/// So high at the least a glacier's mountains or a crater's rim, degrees.
const STANDS_OVER: f64 = 3.0;
/// The kinds that stand up: seen by their tops; the rest by how much of them shows.
fn stands_up(kind: Kind) -> bool {
    matches!(kind, Kind::Burning | Kind::Volcano | Kind::Peak | Kind::Caldera)
}
/// Which way a place of the gate's chart is, radians from the way out of it, and how far, m.
fn round_of(p: &Placed, d: V3) -> (f64, f64) {
    let flat = sums::sqrt(d[0] * d[0] + d[2] * d[2]);
    (half(d[0], d[2]), half(flat, d[1]) * p.globe.radius)
}
fn half(y: f64, x: f64) -> f64 {
    2.0 * sums::atan(y / (sums::sqrt(x * x + y * y) + x).max(1e-12))
}
/// Which way a gate that stands at `up` faces when its way out goes to another place of its map, radians.
pub(super) fn facing_to(up: V3, to: V3) -> f64 {
    let d = off_map(&turned(up, 0.0), to);
    -half(d[0], d[2])
}
/// How far apart two ways round are, radians.
fn apart(a: f64, b: f64) -> f64 {
    let two = 2.0 * core::f64::consts::PI;
    let d = (a - b).abs() % two;
    d.min(two - d)
}

impl Panorama {
    /// Before the gate alone, for it as it faces (`AHEAD`), or over more, to look for the way it might (`ROUND`). None: its land cannot be read.
    pub fn new(p: &Placed, land: &mut Land<'_>, sights: &[Sight], by: Rays) -> Option<Panorama> {
        let rounds: Vec<f64> = (0..by.many).map(|k| (by.over * ((k as f64 + 0.5) / by.many as f64 - 0.5)).to_radians()).collect();
        // (A basin is hundreds of km wide: one stands in it, and sees nothing of it.)
        let near: Vec<Near> = sights.iter().filter(|s| s.kind != Kind::Basin).filter_map(|s| near(p, &summit(p, land, s))).collect();
        let on_rays = rounds.iter().flat_map(|r| STEPS.iter().map(move |s| way(p, *r, *s)));
        land.make(p, on_rays.chain(near.iter().flat_map(|n| tops(p, n))).chain([UP]));
        let ground = land.each(1, |of, _| of.at(p, UP))?[0].top;
        let rays = land.each(rounds.len(), |of, k| ray(p, of, rounds[k], ground))?;
        let near = land.each(near.len(), |of, k| {
            let high = tops(p, &near[k]).map(|d| Some(of.at(p, d)?.top - ground)).collect::<Option<Vec<f64>>>()?;
            Some(Near { top: high.into_iter().reduce(f64::max), ..near[k] })
        })?;
        Some(Panorama { rays, near, radius: p.globe.radius })
    }
    /// Its ways out, one a ray, radians from the gate's own.
    pub fn ways(&self) -> impl Iterator<Item = f64> + '_ {
        self.rays.iter().map(|r| r.round)
    }
    /// Whether a wood stands before a way out where a glade so long would open it.
    pub(super) fn opens(&self, out: f64, glade: f64) -> bool {
        let before = |r: &&Lies| apart(r.round, out) <= (WIDE / 2.0).to_radians();
        self.rays.iter().filter(before).any(|r| (0..WOODS).any(|c| r.trees[c].is_some() && r.in_glade(COVERS_AT[c], out, glade)))
    }
    /// The view along a way out, radians from the gate's own, a glade so long before it (`crate::glade`; 0: none).
    pub fn view(&self, out: f64, glade: f64) -> View {
        let half = (WIDE / 2.0).to_radians();
        let rays: Vec<Ray> = self.rays.iter().map(|r| r.seen(|k| r.in_glade(k, out, glade))).collect();
        let mut before: Vec<&Ray> = rays.iter().filter(|r| apart(r.round, out) <= half + 1e-9).collect();
        before.sort_by(|a, b| a.round.total_cmp(&b.round));
        let many = before.len().max(1) as f64;
        let mean = |of: &dyn Fn(&Ray) -> f64| before.iter().fold(0.0, |s, r| s + of(r)) / many;
        let share = |of: &dyn Fn(&Ray) -> bool| mean(&|r| f64::from(u8::from(of(r))));
        let shows = |r: &Ray, from: f64, to: f64| STEPS.iter().zip(r.shows).any(|(s, v)| *s >= from && *s <= to && v > 0.02);
        let highest = before.iter().fold(-90.0f64, |m, r| m.max(r.top));
        // (A quarter of what is before one is all it can have; by the view's edges it is worth half.)
        let mut high: Vec<f64> = before.iter().map(|r| rises(r.top) * (1.0 - 0.5 * ((apart(r.round, out) / half - 0.6) / 0.4).clamp(0.0, 1.0))).collect();
        high.sort_by(|a, b| b.total_cmp(a));
        high.truncate((before.len() / 4).max(1));
        let high = high.iter().fold(0.0, |s, v| s + v) / high.len().max(1) as f64;
        let level = mean(&|r| r.top.max(-2.0));
        let strays = sums::sqrt(mean(&|r| (r.top.max(-2.0) - level) * (r.top.max(-2.0) - level)));
        // (The third deepest of its falls: one ditch is no drop.)
        let mut falls: Vec<f64> = before.iter().map(|r| fall(r)).collect();
        falls.sort_by(|a, b| b.total_cmp(a));
        let water = mean(&|r| ((0..STEPS.len()).filter(|k| r.wet[*k]).fold(0.0, |s, k| s + r.shows[k]) / WATER_SEEN).min(1.0)) / WATER_FULL;
        let mut covers: Vec<Cover> = Vec::new();
        for c in before.iter().flat_map(|r| r.covers.into_iter().flatten()) {
            if !covers.contains(&c) {
                covers.push(c);
            }
        }
        let depth = [(0.0, 200.0), (500.0, 5_000.0), (10_000.0, FAR)].iter().fold(0.0, |s, (a, b)| s + (share(&|r| shows(r, *a, *b)) / 0.4).min(1.0)) / 3.0;
        let (sight, shown) = self.sight(&rays, out);
        let parts = [
            shown,
            high,
            (strays / 3.0).min(1.0),
            depth,
            (falls.get(2).copied().unwrap_or(0.0) / 100.0).clamp(0.0, 1.0),
            water.min(1.0),
            (covers.len().saturating_sub(1) as f64 / 2.0).min(1.0),
            share(&|r| r.hidden[SHUT_AT] > SHUT),
        ];
        View { parts, sight, highest }
    }
    /// The sight that shows best along a way out, and how much of it does, 0 to 1.
    fn sight(&self, rays: &[Ray], out: f64) -> (Option<Kind>, f64) {
        let mut best = (None, 0.0);
        for n in &self.near {
            let within = n.off < n.wide / 2.0;
            if !within && apart(n.round, out) > BESIDE.to_radians() {
                continue;
            }
            let shown = match n.top {
                Some(top) => {
                    // (What stands before its foot: its own flank hides nothing of it.)
                    let (high, before) = (stands(self.radius, top, n.off), hides(rays, n.round, n.off - 0.5 * n.wide.min(n.off)));
                    ((high - before) / (0.25 * high).max(0.25)).clamp(0.0, 1.0) * (high / 6.0).clamp(0.0, 1.0)
                }
                None => lies(rays, n, out),
            };
            if shown > best.1 {
                best = (Some(n.kind), shown);
            }
        }
        best
    }
}
/// How high what stands before a place hides, degrees: by the ray nearest it.
fn hides(rays: &[Ray], round: f64, off: f64) -> f64 {
    let ray = rays.iter().min_by(|a, b| apart(a.round, round).total_cmp(&apart(b.round, round)));
    ray.map_or(90.0, |r| STEPS.iter().position(|s| *s > off).map_or(r.top, |k| r.hidden[k]))
}
/// How much shows of a sight that lies, along a way out: a quarter of what is before one is all of it, so much of it seen on each ray (`LIES_WELL`): from its own level
/// a lake or a salt flat is a line, from over it a sight.
fn lies(rays: &[Ray], n: &Near, out: f64) -> f64 {
    let (near, far) = ((n.off - n.wide / 2.0).max(0.0), n.off + n.wide / 2.0);
    let (half, reach) = ((WIDE / 2.0).to_radians(), n.wide / 2.0);
    let (mut seen, mut of) = (0.0f64, 0.0f64);
    for r in rays.iter().filter(|r| apart(r.round, out) <= half) {
        of += 1.0;
        let on = |s: f64| {
            let (a, b) = (s - n.off * sums::sin_cos(apart(r.round, n.round)).1, n.off * sums::sin_cos(apart(r.round, n.round)).0);
            s >= near && s <= far && a * a + b * b <= reach * reach
        };
        let shown = (0..STEPS.len()).filter(|k| STEPS[*k] >= LIES_PAST && on(STEPS[*k]) && is_it(n.kind, r, *k)).fold(0.0, |sum, k| sum + r.shows[k]);
        seen += (shown / LIES_WELL).min(1.0);
    }
    if of > 0.0 { (4.0 * seen / of).min(1.0) } else { 0.0 }
}
/// Water seen so many degrees high is seen well (one from 65 m off on, from its own level; half a degree, 7 pixels of a screen, is a line); over so much of what is before one, it is all a view can have of it.
const WATER_SEEN: f64 = 1.5;
const WATER_FULL: f64 = 0.3;
/// Up to where what stands over the eyes shuts one in, and how high, degrees: 200 m (`hidden` tells what stands before a step).
const SHUT_AT: usize = 7;
const SHUT: f64 = 2.0;
/// How well the land stands before one, by its degrees: a line under 1.5; best from 10 to 20; past that it closes the view.
pub(super) fn rises(high: f64) -> f64 {
    if high <= 20.0 { ((high - 1.5) / 8.5).clamp(0.0, 1.0) } else { (1.0 - 0.7 * (high - 20.0) / 15.0).max(0.3) }
}
/// How far the land one sees falls away within 2 km, m.
fn fall(r: &Ray) -> f64 {
    STEPS.iter().enumerate().filter(|(k, s)| **s <= 2_000.0 && r.shows[*k] > 0.0).fold(0.0, |m, (k, _)| f64::max(m, -r.high[k]))
}
fn ray(p: &Placed, land: &mut Reads<'_, '_>, round: f64, ground: f64) -> Option<Lies> {
    // (How high what hides what is farther stands, were the woods a glade may open not there: a cover is read where it may be seen.)
    let mut over = LOWEST;
    let mut r = Lies { round, up: [0.0; STEPS.len()], high: [0.0; STEPS.len()], wet: [false; STEPS.len()], covers: [None; COVERS_AT.len()], trees: [None; WOODS] };
    for (k, off) in STEPS.iter().enumerate() {
        let d = way(p, round, *off);
        let at = land.at(p, d)?;
        let (high, up) = (at.top - ground, stands(p.globe.radius, at.top - ground, *off));
        (r.up[k], r.high[k], r.wet[k]) = (up, high, at.wet);
        let shows = up - over;
        over = over.max(up);
        let Some(c) = COVERS_AT.iter().position(|c| *c == k).filter(|c| *c < WOODS || shows > 0.02) else { continue };
        r.covers[c] = land.cover(p, d);
        if c < WOODS && r.covers[c].is_some_and(|c| c.wooded() >= WOODED) {
            let trees = stands(p.globe.radius, high + TREES, *off);
            r.trees[c] = Some(trees);
            over = if *off > OPENED { over.max(trees) } else { over };
        }
    }
    Some(r)
}
/// No glade opens a wood farther off than this, m.
const OPENED: f64 = 340.0;
/// How far from its cell's middle a peak's summit may stand, m: half a cell of the map, on the Earth; how far apart it is looked for.
const CELL_HALF: f64 = 52_000.0;
const SUMMITS: i32 = 16;
/// A peak told by its map's cell, a hundred km wide, put where its land stands the highest in it; none so far that it matters not; any other as it is.
pub(super) fn summit(p: &Placed, land: &mut Land<'_>, s: &Sight) -> Sight {
    let at = p.globe.from_map(s.at);
    let found = (s.wide - PEAK_WIDE).abs() < 1e-9;
    if s.kind != Kind::Peak || found || dot(at, UP) < 0.5 || round_of(p, at).1 > SIGHT_FAR + 1.5 * CELL_HALF {
        return *s;
    }
    if let Some((_, found)) = land.summits.iter().find(|f| f.0 == s.at) {
        return *found;
    }
    let by = CELL_HALF / f64::from(SUMMITS) / p.globe.radius;
    let ways: Vec<V3> = (-SUMMITS..=SUMMITS).flat_map(|i| (-SUMMITS..=SUMMITS).map(move |j| unit([at[0] + f64::from(i) * by, at[1], at[2] + f64::from(j) * by]))).collect();
    land.make(p, ways.iter().copied());
    let Some(high) = land.each(ways.len(), |of, k| Some(of.at(p, ways[k])?.top)) else { return *s };
    // (The first of equals.)
    let top = (0..ways.len()).reduce(|best, k| if high[k] > high[best] { k } else { best }).unwrap_or(0);
    let found = Sight { at: p.globe.to_map(ways[top]), wide: PEAK_WIDE, ..*s };
    land.summits.push((s.at, found));
    found
}
/// How wide a peak's own mountain is, km.
const PEAK_WIDE: f64 = 12.0;
/// A sight as it is about the gate, its top not told yet; none: too far.
fn near(p: &Placed, s: &Sight) -> Option<Near> {
    let at = p.globe.from_map(s.at);
    if dot(at, UP) < 0.5 {
        return None;
    }
    let ((round, off), wide) = (round_of(p, at), (s.wide * 1000.0).max(1_000.0));
    (off - wide / 2.0 <= SIGHT_FAR).then_some(Near { kind: s.kind, at, round, off, wide, top: None })
}
/// Where the top of one that stands up is looked for: 25 places about its middle, its highest its top (its map's is not where the finer land has it). None of one that lies.
fn tops(p: &Placed, n: &Near) -> impl Iterator<Item = V3> + use<> {
    let (at, by) = (n.at, n.wide.min(TOP_WIDE) / 4.0 / p.globe.radius);
    (0..if stands_up(n.kind) { 25 } else { 0 }).map(move |k| unit([at[0] + f64::from(k % 5 - 2) * by, at[1], at[2] + f64::from(k / 5 - 2) * by]))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A mountain far off is hidden by its planet's bend as it is on the Earth; a wall is best from 10 to 20 degrees; a turn is told the short way round.
    #[test]
    fn what_stands_is_told_as_it_is_seen() {
        let earth = 6_371_000.0;
        assert!((stands(earth, 3_000.0, 20_000.0) - 8.43).abs() < 0.05, "{}", stands(earth, 3_000.0, 20_000.0));
        assert!(stands(earth, 100.0, 50_000.0) < 0.0 && stands(earth, 300.0, 50_000.0) > 0.0);
        assert_eq!([rises(1.0), rises(10.0), rises(20.0)], [0.0, 1.0, 1.0]);
        assert!(rises(35.0) < 0.31 && rises(6.0) > 0.5);
        assert!((apart(0.1, 6.2) - 0.183_185).abs() < 1e-5);
        assert_eq!(score(&[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0]), 12.5);
    }
}
