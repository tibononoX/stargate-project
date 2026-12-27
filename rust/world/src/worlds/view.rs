//! What one sees as one comes out of a gate, and how fine a sight it is (docs/rust-plan/29-where-gates-stand.md): the land read along rays round it, what of it shows over
//! what stands before it, and eight things that please in a view, each 0 to 1. The same sums on every machine, its score told to a thousandth.
use std::collections::HashMap;
use std::sync::Arc;

use base::sums;

use super::{Ground, Placed};
use crate::map::ways::{V3, dot};
use crate::numbers::covers::Cover;
use crate::patch::trees::tile_at;
use crate::tiles::sights::{Kind, Sight};
use crate::tiles::{Lists, TileKey, TileNumbers};

/// How high one's eyes are, m.
const EYES: f64 = 1.7;
/// How wide what is before one is, degrees, and how far aside the sight itself may stand to be before one.
pub const WIDE: f64 = 100.0;
const BESIDE: f64 = 25.0;
/// Rays over what is before one, and over the rest; all round where no way out is chosen yet.
const AHEAD: usize = 48;
const REST: usize = 16;
const ROUND: usize = 72;
/// Where along a ray the land is read, m from the gate.
const STEPS: [f64; 36] = [
    15.0, 30.0, 50.0, 80.0, 120.0, 170.0, 200.0, 300.0, 450.0, 650.0, 900.0, 1200.0, 1600.0, 2000.0, 2600.0, 3300.0, 4100.0, 5000.0, 6200.0, 7600.0, 9000.0, 10_500.0,
    12_000.0, 14_000.0, 16_000.0, 18_500.0, 21_000.0, 24_000.0, 27_000.0, 30_500.0, 34_000.0, 38_000.0, 42_000.0, 47_000.0, 52_000.0, 60_000.0,
];
const FAR: f64 = STEPS[STEPS.len() - 1];
/// Every so many of them its cover is read too, from this one.
const COVERS_AT: [usize; 7] = [3, 8, 13, 17, 21, 26, 31];
/// The ground nearer than the first is not looked at: nothing lower than so many degrees counts.
const LOWEST: f64 = -15.0;

/// The parts of a view, in `Parts`' order, and what each weighs. A first guess, to be set on pictures (the plan's GP7).
pub const PARTS: [(&str, f64); 8] =
    [("sight", 3.0), ("high", 2.0), ("skyline", 1.0), ("depth", 1.5), ("falls", 1.5), ("water", 1.0), ("covers", 0.5), ("shut", -3.0)];
/// The sight among its planet's shown; how high the land stands; how uneven its skyline is; how much is near, to 5 km and past 10; how it falls away; its water; its unlike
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

/// The land as a view reads it: by its map's finest squares; or by them near the gate alone, by a level coarser past that, far fewer to make. Each made once.
pub struct Land {
    near: Ground,
    far: Option<(Ground, u32)>,
    /// Up to where from the gate its finest are read, where others are past it, m.
    by_it: f64,
    kept: HashMap<TileKey, Arc<TileNumbers>>,
    keys: Vec<TileKey>,
    lists: Lists,
}
/// The level read where it is read coarsely (`tiles`: 1 to 4).
const COARSE: u32 = 3;
/// How far from the gate its finest squares are read, where others are past it, m.
const BY_IT: f64 = 4_500.0;
/// What is seen at a place: its height, its water's top where it has some, m over the gate's; whether it is wet.
#[derive(Clone, Copy, Debug)]
struct Seen {
    top: f64,
    wet: bool,
}
impl Land {
    /// `far_by`: the level it is read by past `BY_IT` (none: by its finest).
    pub fn new(size: usize, far_by: Option<u32>) -> Land {
        Land { near: Ground::new(size), far: far_by.map(|l| (Ground::coarse(size, l), l)), by_it: BY_IT, kept: HashMap::new(), keys: Vec::new(), lists: Lists::default() }
    }
    /// By a level coarser all over: what is told quickly of many places round one.
    pub(super) fn coarse(size: usize) -> Land {
        Land { by_it: 0.0, ..Land::new(size, Some(COARSE)) }
    }
    /// A square made already.
    pub(super) fn keep(&mut self, key: TileKey, tile: &TileNumbers) {
        self.kept.insert(key, Arc::new(tile.clone()));
    }
    /// How many squares it has had made.
    pub fn made(&self) -> usize {
        self.kept.len()
    }
    /// The gate stands elsewhere, or faces another way: the squares are kept, the land is read again.
    pub(super) fn moved(&mut self) {
        self.near.moved();
        if let Some((far, _)) = &mut self.far {
            far.moved();
        }
    }
    /// The ground there held by whoever reads it, near the gate or far; none: it cannot be.
    fn hold(&mut self, p: &Placed, d: V3) -> Option<&Ground> {
        let q = p.globe.to_map(d);
        let far = self.far.as_mut().filter(|_| (d[0] * d[0] + d[2] * d[2]) * p.globe.radius * p.globe.radius > self.by_it * self.by_it);
        let (ground, lattice) = match far {
            Some((far, level)) => (far, p.lattice.no_finer(*level)),
            None => (&mut self.near, p.lattice),
        };
        lattice.reads(tile_at(lattice, q).0, &mut self.keys);
        for key in &self.keys {
            if !self.kept.contains_key(key) {
                self.kept.insert(*key, p.mapped.square(*key, &mut self.lists));
            }
        }
        ground.hold(p, d, |k| self.kept.get(&k).map(|t| &**t)).then_some(&*ground)
    }
    fn at(&mut self, p: &Placed, d: V3) -> Option<Seen> {
        let (bed, deep) = self.hold(p, d)?.wet(p, d);
        Some(Seen { top: bed + deep.max(0.0), wet: deep > 0.0 })
    }
    fn cover(&mut self, p: &Placed, d: V3) -> Option<Cover> {
        Some(self.hold(p, d)?.here(p, d)).filter(|h| h.water <= 0.0).map(|h| h.cover)
    }
}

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

/// A ray: the way it goes, radians from the way out; at each step how high what stands before it hides, degrees; what shows of each step, degrees; what lies there.
struct Ray {
    round: f64,
    hidden: [f64; STEPS.len()],
    shows: [f64; STEPS.len()],
    high: [f64; STEPS.len()],
    wet: [bool; STEPS.len()],
    covers: [Option<Cover>; COVERS_AT.len()],
    /// How high the skyline stands there.
    top: f64,
}
/// One of a world's sights near enough to be seen, about the gate: which way, how far, its middle; for what stands up its top there, m; else places in it.
struct Near {
    kind: Kind,
    round: f64,
    off: f64,
    wide: f64,
    top: Option<f64>,
}
/// All that is seen round a gate, facing as it does; every way out of it may then be asked.
pub struct Panorama {
    rays: Vec<Ray>,
    near: Vec<Near>,
    radius: f64,
}
/// So far off at the most a sight is looked for, m; how wide its top is, at the most.
const SIGHT_FAR: f64 = 60_000.0;
const TOP_WIDE: f64 = 5_000.0;
/// The kinds that stand up: seen by their tops; the rest by how much of them shows.
fn stands_up(kind: Kind) -> bool {
    matches!(kind, Kind::Burning | Kind::Volcano | Kind::Peak | Kind::Caldera)
}
/// Which way a place of the gate's chart is, radians from the way out of it, and how far, m.
fn round_of(p: &Placed, d: V3) -> (f64, f64) {
    let flat = sums::sqrt(d[0] * d[0] + d[2] * d[2]);
    let half = |y: f64, x: f64| 2.0 * sums::atan(y / (sums::sqrt(x * x + y * y) + x).max(1e-12));
    (half(d[0], d[2]), half(flat, d[1]) * p.globe.radius)
}
/// How far apart two ways round are, radians.
fn apart(a: f64, b: f64) -> f64 {
    let two = 2.0 * core::f64::consts::PI;
    let d = (a - b).abs() % two;
    d.min(two - d)
}

impl Panorama {
    /// Rays closer together before the gate, for it as it faces (`ahead`); or as close all round, to look for the way it might. None: its land cannot be read.
    pub fn new(p: &Placed, land: &mut Land, sights: &[Sight], ahead: bool) -> Option<Panorama> {
        let one = |from: f64, wide: f64, many: usize| (0..many).map(move |k| (from + wide * (k as f64 + 0.5) / many as f64).to_radians());
        let rounds: Vec<f64> =
            if ahead { one(-WIDE / 2.0, WIDE, AHEAD).chain(one(WIDE / 2.0, 360.0 - WIDE, REST)).collect() } else { one(0.0, 360.0, ROUND).collect() };
        let ground = land.at(p, [0.0, 1.0, 0.0])?.top;
        let rays = rounds.into_iter().map(|round| ray(p, land, round, ground)).collect::<Option<Vec<Ray>>>()?;
        let near = sights.iter().filter_map(|s| near(p, land, s, ground)).collect();
        Some(Panorama { rays, near, radius: p.globe.radius })
    }
    /// Its ways out, one a ray, radians from the gate's own.
    pub fn ways(&self) -> impl Iterator<Item = f64> + '_ {
        self.rays.iter().map(|r| r.round)
    }
    /// The view along a way out, radians from the gate's own.
    pub fn view(&self, out: f64) -> View {
        let half = (WIDE / 2.0).to_radians();
        let mut before: Vec<&Ray> = self.rays.iter().filter(|r| apart(r.round, out) <= half + 1e-9).collect();
        before.sort_by(|a, b| a.round.total_cmp(&b.round));
        let many = before.len().max(1) as f64;
        let mean = |of: &dyn Fn(&Ray) -> f64| before.iter().fold(0.0, |s, r| s + of(r)) / many;
        let share = |of: &dyn Fn(&Ray) -> bool| mean(&|r| f64::from(u8::from(of(r))));
        let shows = |r: &Ray, from: f64, to: f64| STEPS.iter().zip(r.shows).any(|(s, v)| *s >= from && *s <= to && v > 0.02);
        let highest = before.iter().fold(-90.0f64, |m, r| m.max(r.top));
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
        let (sight, shown) = self.sight(out);
        let parts = [
            shown,
            rises(highest),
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
    fn sight(&self, out: f64) -> (Option<Kind>, f64) {
        let mut best = (None, 0.0);
        for n in &self.near {
            let within = n.off < n.wide / 2.0;
            if !within && apart(n.round, out) > BESIDE.to_radians() {
                continue;
            }
            let shown = match n.top {
                Some(top) => {
                    let (high, before) = (stands(self.radius, top, n.off), self.hides(n.round, n.off * 0.98));
                    ((high - before) / (0.25 * high).max(0.25)).clamp(0.0, 1.0) * (high / 3.0).clamp(0.0, 1.0)
                }
                None => self.lies(n, out),
            };
            if shown > best.1 {
                best = (Some(n.kind), shown);
            }
        }
        best
    }
    /// How high what stands before a place hides, degrees: by the ray nearest it.
    fn hides(&self, round: f64, off: f64) -> f64 {
        let ray = self.rays.iter().min_by(|a, b| apart(a.round, round).total_cmp(&apart(b.round, round)));
        ray.map_or(90.0, |r| STEPS.iter().position(|s| *s > off).map_or(r.top, |k| r.hidden[k]))
    }
    /// How much shows of a sight that lies, along a way out: a quarter of what is before one is all of it.
    fn lies(&self, n: &Near, out: f64) -> f64 {
        let (near, far) = ((n.off - n.wide / 2.0).max(0.0), n.off + n.wide / 2.0);
        let (half, reach) = ((WIDE / 2.0).to_radians(), n.wide / 2.0);
        let (mut seen, mut of) = (0.0f64, 0.0f64);
        for r in self.rays.iter().filter(|r| apart(r.round, out) <= half) {
            of += 1.0;
            let on = |s: f64| {
                let (a, b) = (s - n.off * sums::sin_cos(apart(r.round, n.round)).1, n.off * sums::sin_cos(apart(r.round, n.round)).0);
                s >= near && s <= far && a * a + b * b <= reach * reach
            };
            if STEPS.iter().zip(r.shows).any(|(s, v)| on(*s) && v > 0.05) {
                seen += 1.0;
            }
        }
        if of > 0.0 { (4.0 * seen / of).min(1.0) } else { 0.0 }
    }
}
/// Water seen so many degrees high from near its level is seen well (a lake 300 m off, from 3 m over it); over so much of what is before one, it is all a view can have of it.
const WATER_SEEN: f64 = 0.5;
const WATER_FULL: f64 = 0.3;
/// Up to where what stands over the eyes shuts one in, and how high, degrees: 200 m (`hidden` tells what stands before a step).
const SHUT_AT: usize = 7;
const SHUT: f64 = 2.0;
/// How well a skyline's highest stands, by its degrees: a line under 1; best from 6 to 15; past that it closes the view.
fn rises(high: f64) -> f64 {
    if high <= 15.0 { ((high - 1.0) / 5.0).clamp(0.0, 1.0) } else { (1.0 - 0.7 * (high - 15.0) / 15.0).max(0.3) }
}
/// How far the land one sees falls away within 2 km, m.
fn fall(r: &Ray) -> f64 {
    STEPS.iter().enumerate().filter(|(k, s)| **s <= 2_000.0 && r.shows[*k] > 0.0).fold(0.0, |m, (k, _)| f64::max(m, -r.high[k]))
}
fn ray(p: &Placed, land: &mut Land, round: f64, ground: f64) -> Option<Ray> {
    let none = [0.0; STEPS.len()];
    let mut r = Ray { round, hidden: none, shows: none, high: none, wet: [false; STEPS.len()], covers: [None; COVERS_AT.len()], top: LOWEST };
    for (k, off) in STEPS.iter().enumerate() {
        let d = way(p, round, *off);
        let at = land.at(p, d)?;
        let (high, up) = (at.top - ground, stands(p.globe.radius, at.top - ground, *off));
        (r.hidden[k], r.high[k], r.wet[k]) = (r.top, high, at.wet);
        r.shows[k] = (up - r.top).max(0.0);
        r.top = r.top.max(up);
        if let Some(c) = COVERS_AT.iter().position(|c| *c == k).filter(|_| r.shows[k] > 0.02) {
            r.covers[c] = land.cover(p, d);
        }
    }
    Some(r)
}
fn near(p: &Placed, land: &mut Land, s: &Sight, ground: f64) -> Option<Near> {
    let at = p.globe.from_map(s.at);
    if dot(at, [0.0, 1.0, 0.0]) < 0.5 {
        return None;
    }
    let ((round, off), wide) = (round_of(p, at), (s.wide * 1000.0).max(1_000.0));
    if off - wide / 2.0 > SIGHT_FAR {
        return None;
    }
    let mut top = None;
    if stands_up(s.kind) {
        // (Its highest of 25 places about its middle: its map's top is not where the finer land has it.)
        let by = wide.min(TOP_WIDE) / 4.0 / p.globe.radius;
        let mut most = f64::MIN;
        for k in 0..25 {
            let (a, b) = (f64::from(k % 5 - 2) * by, f64::from(k / 5 - 2) * by);
            let to = crate::map::ways::unit([at[0] + a, at[1], at[2] + b]);
            most = most.max(land.at(p, to)?.top - ground);
        }
        top = Some(most);
    }
    Some(Near { kind: s.kind, round, off, wide, top })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A mountain far off is hidden by its planet's bend as it is on the Earth; a wall is best from 6 to 15 degrees; a turn is told the short way round.
    #[test]
    fn what_stands_is_told_as_it_is_seen() {
        let earth = 6_371_000.0;
        assert!((stands(earth, 3_000.0, 20_000.0) - 8.43).abs() < 0.05, "{}", stands(earth, 3_000.0, 20_000.0));
        assert!(stands(earth, 100.0, 50_000.0) < 0.0 && stands(earth, 300.0, 50_000.0) > 0.0);
        assert_eq!([rises(0.5), rises(6.0), rises(15.0)], [0.0, 1.0, 1.0]);
        assert!(rises(30.0) < 0.31 && rises(3.0) > 0.3);
        assert!((apart(0.1, 6.2) - 0.183_185).abs() < 1e-5);
        assert_eq!(score(&[1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 0.0]), 10.5);
    }
}
