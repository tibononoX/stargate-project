// A bamboo laid out at an age: its culms, each from its place at the foot, leaning out from the clump and arching over at its top, its internodes by its own
// height; the young ones waxed, the old ones dull, some dead; its new shoots in their sheaths. Then a culm's rings, as many as a level bears, by length and bend.
use std::f64::consts::{PI, TAU};

use base::stream::Stream;
use base::sums::{cos, length, power, round, sin};

use super::profile::{Joints, thins};
use super::{Culms, SALTS};
use crate::age::Age;
use crate::flora::{V3, add, cross, dot, mul, sub, unit};
use crate::place::lerp;
use crate::species::seed_in;

/// A culm's way is walked in so many steps.
const STEPS: usize = 48;
/// The least and the most internodes a grown culm has (F160, F162).
pub const COUNT: [f64; 2] = [25.0, 75.0];

/// A ring round a culm: its middle, the way it runs there, the side its even nodes' branches leave on (uv.x 0); its radius, m; how far up the culm it is, a
/// share of its length; how many internodes lie below.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ring {
    pub at: V3,
    pub way: V3,
    pub side: V3,
    pub r: f64,
    pub up: f64,
    pub below: f64,
}
/// A culm: its internodes; its length whole, m; its radius at its foot, m; its wax (1 grown this year, -1 a shoot in its sheaths), how dry it is (1 dead
/// straw); how far up it stands still (under 1: broken there); how full of leaves, 1 the most; the way it runs, step by step; the way its first side faces.
#[derive(Clone, Debug, PartialEq)]
pub struct Culm {
    pub joints: Joints,
    pub long: f64,
    pub r: f64,
    pub wax: f64,
    pub dry: f64,
    pub stands: f64,
    pub leafy: f64,
    path: Vec<(V3, V3)>,
    turn: f64,
}
/// A bamboo at an age: its culms, its tallest first, its shoots last; its foot's radius, what stops a walker, m (a grove's: one culm's); a grove or a clump.
#[derive(Clone, Debug, PartialEq)]
pub struct Laid {
    pub culms: Vec<Culm>,
    pub foot: f64,
    pub grove: bool,
}
impl Laid {
    /// What stops a walker: each a post, its middle and its radius, m: a clump's one, a grove's one a culm.
    pub fn feet(&self) -> Vec<V3> {
        if !self.grove {
            return vec![[0.0, 0.0, self.foot]];
        }
        self.culms.iter().filter(|c| !c.shoot()).map(|c| [c.path[0].0[0], c.path[0].0[2], c.r]).collect()
    }
}

/// How a culm bends over, 0 at its foot to 1 at its tip: straight to where it begins to (`from`), more and more after.
fn bent(up: f64, from: f64) -> f64 {
    let u = ((up - from) / (1.0 - from)).max(0.0);
    u * u
}
/// Its middle line, a metre long, leaning so far its way at its foot (radians) and so much more at its tip: its points and the way it runs at each.
fn walked(lean: f64, over: f64, from: f64, around: f64) -> Vec<(V3, V3)> {
    let (x, z) = (cos(around), sin(around));
    let way = |up: f64| {
        let a = lean + over * bent(up, from);
        let out = sin(a);
        [out * x, cos(a), out * z]
    };
    let one = 1.0 / STEPS as f64;
    let mut at = [0.0; 3];
    let mut out = vec![(at, way(0.0))];
    for k in 0..STEPS {
        at = add(at, mul(way((k as f64 + 0.5) * one), one));
        out.push((at, way((k + 1) as f64 * one)));
    }
    out
}
fn highest(path: &[(V3, V3)]) -> f64 {
    path.iter().fold(0.0, |most, p| p.0[1].max(most))
}
/// How far more it must lean at its tip so that this lies its arch out of its foot's own line, a share of its height.
fn over_for(arch: f64, lean: f64, from: f64) -> f64 {
    const COARSE: u32 = 16;
    let (mut lo, mut hi) = (0.0, 2.6);
    for _ in 0..12 {
        let mid = 0.5 * (lo + hi);
        let (mut out, mut up, mut high) = (0.0, 0.0, 0f64);
        for k in 0..COARSE {
            let a = lean + mid * bent((f64::from(k) + 0.5) / f64::from(COARSE), from);
            (out, up) = (out + sin(a) / f64::from(COARSE), up + cos(a) / f64::from(COARSE));
            high = high.max(up);
        }
        if out - sin(lean) < arch * high { lo = mid } else { hi = mid }
    }
    0.5 * (lo + hi)
}

/// A culm as it is planned: where it comes up, so high its top, its radius, how it leans, how it arches (a share of its height), which way.
struct Plan {
    foot: [f64; 2],
    tall: f64,
    r: f64,
    lean: f64,
    arch: f64,
    around: f64,
}
impl Culm {
    /// `share`: its height against its kind's grown, by which it has as many internodes, never under 25.
    fn of(g: &Culms, p: &Plan, share: f64, turn: f64) -> Culm {
        let path = walked(p.lean, over_for(p.arch, p.lean, g.own.bends), g.own.bends, p.around);
        let long = p.tall / highest(&path);
        let path = path.iter().map(|(at, way)| ([p.foot[0] + at[0] * long, at[1] * long, p.foot[1] + at[2] * long], *way)).collect();
        let many = round(f64::from(g.joints) * lerp(0.45, 1.0, share.min(1.1))).clamp(COUNT[0], COUNT[1]);
        Culm { joints: Joints::of(many as u32, g.peak, g.short), long, r: p.r, wax: 0.0, dry: 0.0, stands: 1.0, leafy: 1.0, path, turn }
    }
    /// A new shoot, so high: a stout cone, upright, wrapped in its sheaths, one a internode.
    fn sprout(foot: [f64; 2], tall: f64, r: f64, (lean, around, turn): (f64, f64, f64)) -> Culm {
        let path = walked(lean, 0.1, 0.5, around).iter().map(|(at, way)| ([foot[0] + at[0] * tall, at[1] * tall, foot[1] + at[2] * tall], *way)).collect();
        Culm { joints: Joints::of(12, 0.42, 3), long: tall, r, wax: -1.0, dry: 0.0, stands: 1.0, leafy: 0.0, path, turn }
    }
    pub fn shoot(&self) -> bool {
        self.wax < 0.0
    }
    /// Its middle so far up (a share of its length), and the way it runs there.
    pub fn on(&self, up: f64) -> (V3, V3) {
        let x = up.clamp(0.0, 1.0) * STEPS as f64;
        let k = (x.floor() as usize).min(STEPS - 1);
        let (a, b, t) = (self.path[k], self.path[k + 1], x - k as f64);
        (add(a.0, mul(sub(b.0, a.0), t)), unit(add(a.1, mul(sub(b.1, a.1), t))))
    }
    /// Its radius so far up, m.
    pub fn radius(&self, up: f64) -> f64 {
        self.r * if self.shoot() { 1.0 - 0.95 * power(up, 1.6) } else { thins(up) }
    }
    /// Where its rings go, shares of its length: its foot, among its short internodes and where they end; then by length and by bend, one a `step` m or so
    /// and one each 23° it turns (`c`: coarser), to where it stands.
    fn places(&self, step: f64, c: f64) -> Vec<f64> {
        let nodes = &self.joints.nodes;
        let short = self.joints.short as usize;
        let mut at = vec![0.0];
        if c < 1.9 {
            at.push(nodes[short / 2]);
        }
        at.push(nodes[short]);
        let one = self.long / STEPS as f64 / step;
        // (How many rings each step of its way asks for, added up.)
        let mut sums = vec![0.0; STEPS + 1];
        for k in 0..STEPS {
            let turn = length(sub(self.path[k + 1].1, self.path[k].1));
            sums[k + 1] = sums[k] + one + turn / 0.4;
        }
        let asked = |up: f64| {
            let x = up * STEPS as f64;
            let k = (x.floor() as usize).min(STEPS - 1);
            lerp(sums[k], sums[k + 1], x - k as f64)
        };
        let (from, to) = (asked(nodes[short]), asked(self.stands));
        let n = ((to - from) / c).round().max(2.0) as u32;
        let mut k = 0;
        for i in 1..=n {
            let want = lerp(from, to, f64::from(i) / f64::from(n));
            while k < STEPS - 1 && sums[k + 1] < want {
                k += 1;
            }
            let up = (k as f64 + ((want - sums[k]) / (sums[k + 1] - sums[k])).clamp(0.0, 1.0)) / STEPS as f64;
            at.push(if i == n { self.stands } else { up });
        }
        at
    }
    /// Its rings, foot to tip, the first in the ground.
    pub fn rings(&self, step: f64, c: f64) -> Vec<Ring> {
        let (foot, way) = self.on(0.0);
        let first = unit(cross(way, if way[0].abs() < 0.7 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] }));
        let mut side = add(mul(first, cos(self.turn)), mul(cross(way, first), sin(self.turn)));
        let ring = |at: V3, way: V3, side: V3, up: f64| Ring { at, way, side, r: self.radius(up), up, below: self.joints.below(up) };
        // (The further from the clump's middle the deeper: a slope falls away under it.)
        let deep = 0.25 + 0.3 * length([foot[0], foot[2]]);
        let mut out = vec![ring(sub(foot, mul(way, deep)), way, side, 0.0)];
        for up in self.places(step, c) {
            let (at, way) = self.on(up);
            side = unit(sub(side, mul(way, dot(side, way))));
            out.push(ring(at, way, side, up));
        }
        out
    }
}

/// What an age makes of it: its culms' height and girth against the grown's; how many culms more or fewer; how much wider it stands; how many of them are
/// dead, how many new shoots.
struct Aging {
    tall: f64,
    girth: f64,
    more: i32,
    spread: f64,
    dead: u32,
    shoots: u32,
}
impl Aging {
    fn of(age: Age) -> Aging {
        let (tall, girth, more, spread, dead, shoots) = match age {
            // (A seedling's, or a cutting's: each year's culms stouter and taller than the last's, till they are as they will be.)
            Age::Young => (0.36, 0.5, -2, 0.55, 0, 2),
            Age::Half => (0.7, 0.76, -1, 0.8, 0, 1),
            Age::Grown => (1.0, 1.0, 0, 1.0, 0, 1),
            Age::Old => (1.04, 1.06, 1, 1.2, 1, 1),
            Age::Ancient => (1.06, 1.1, 2, 1.45, 2, 1),
            Age::Dead => (1.0, 1.0, 0, 1.0, 99, 0),
            Age::Relic => (1.06, 1.1, -1, 1.45, 99, 0),
        };
        Aging { tall, girth, more, spread, dead, shoots }
    }
}

/// Where its culms come up: a clump's first at its middle, the rest round its rim; a grove's each its spacing or a little more from another, none nearer.
fn places(g: &Culms, n: u32, spread: f64, r: &mut Stream) -> Vec<[f64; 2]> {
    let mut at: Vec<[f64; 2]> = Vec::with_capacity(n as usize);
    if g.apart > 0.0 {
        at.push([0.0; 2]);
        while at.len() < n as usize {
            let on = at[((r.share() * at.len() as f64) as usize).min(at.len() - 1)];
            let (a, far) = (TAU * r.share(), g.apart * (1.001 + 0.15 * r.share()));
            let p = [on[0] + far * cos(a), on[1] + far * sin(a)];
            if at.iter().all(|q| length([p[0] - q[0], p[1] - q[1]]) >= g.apart) {
                at.push(p);
            }
        }
        let many = f64::from(n);
        let mid = at.iter().fold([0.0; 2], |s, p| [s[0] + p[0] / many, s[1] + p[1] / many]);
        return at.iter().map(|p| [p[0] - mid[0], p[1] - mid[1]]).collect();
    }
    let inner = if n > 5 { 2 } else { 1 };
    let (a0, rim) = (TAU * r.share(), n - inner);
    for k in 0..n {
        let (a, far) = if k < inner {
            (a0 + PI * f64::from(k), if inner == 1 { 0.0 } else { 0.28 })
        } else {
            (a0 + 0.7 + TAU * (f64::from(k - inner) + 0.45 * (r.share() - 0.5)) / f64::from(rim), lerp(0.75, 1.0, r.share()))
        };
        let far = far * g.foot * spread;
        at.push([far * cos(a), far * sin(a)]);
    }
    at
}

/// A bamboo laid out at an age (`tree`: one of its kind, 0 the species as described).
pub fn laid(g: &Culms, seed: u32, tree: u32, age: Age) -> Laid {
    let own = if tree == 0 { seed } else { seed_in(seed, tree) };
    let mut r = Stream::new(own, SALTS[2]);
    let a = Aging::of(age);
    let grove = g.apart > 0.0;
    let one = if tree == 0 { 1.0 } else { lerp(0.88, 1.12, r.share()) };
    let n = (g.culms as i32 + a.more).max(3) as u32;
    let at = places(g, n, a.spread, &mut r);
    let rim = (g.foot * a.spread).max(1e-3);
    let mut culms: Vec<Culm> = Vec::with_capacity(n as usize + 2);
    for (k, foot) in at.iter().enumerate() {
        let [high, stout, turn, aside, arches, leans, old, keeps]: [f64; 8] = std::array::from_fn(|_| r.share());
        // (Its tallest as tall as its kind is told; the others to 30 % less, 15 % round their middle, a clump's rim the lower.)
        let of_tallest = match (k, grove) {
            (0, _) => 1.0,
            (1, false) => lerp(0.88, 0.98, high),
            _ => lerp(0.72, 0.96, high),
        };
        let far = length(*foot) / rim;
        let around = if grove || far < 0.1 { TAU * aside } else { base::sums::atan2(foot[1], foot[0]) + 0.9 * (aside - 0.5) };
        let out = if grove { 0.6 * leans } else { (0.25 + 0.75 * far) * lerp(0.7, 1.2, leans) };
        let arch = g.arch * if grove { lerp(0.6, 1.4, arches) } else { lerp(0.55, 0.8, far) + 0.45 * arches };
        let tall = g.tall * a.tall * one * of_tallest;
        let plan = Plan { foot: *foot, tall, r: g.r * a.girth * lerp(0.92, 1.06, stout) * lerp(0.8, 1.0, of_tallest), lean: g.own.lean * out, arch: arch.min(0.55), around };
        let mut culm = Culm::of(g, &plan, a.tall * of_tallest, TAU * turn);
        // (This year's, one or two, white with wax; the others less and less, dull and a little yellow as they age. The last of an old one's, dead.)
        let fresh = k == 2 || (k == 4 && old > 0.5);
        (culm.wax, culm.dry) = if fresh { (lerp(0.85, 1.0, old), 0.0) } else { (0.35 * old * old, if matches!(age, Age::Old | Age::Ancient) { 0.22 } else { 0.12 } * (1.0 - old)) };
        if n - k as u32 <= a.dead {
            let broken = keeps < if age == Age::Relic { 0.8 } else { 0.4 };
            let to = if age == Age::Relic { (0.12, 0.6) } else { (0.4, 0.85) };
            (culm.wax, culm.dry, culm.leafy) = (0.0, lerp(0.88, 1.0, old), 0.0);
            culm.stands = if broken { lerp(to.0, to.1, keeps / 0.8) } else { 1.0 };
        }
        culms.push(culm);
    }
    for k in 0..a.shoots {
        // (Come up among its culms, or a little out of them: where the clump grows.)
        let (by, [aside, high, stout, lean, turn]): (_, [f64; 5]) = (at[(at.len() - 1 - k as usize).min(at.len() - 1)], std::array::from_fn(|_| r.share()));
        let base = base::sums::atan2(by[1], by[0]) + if grove { 2.0 } else { 0.35 } * lerp(0.6, 1.4, aside);
        let far = if grove { length(by) + 0.45 * g.apart } else { length(by).max(0.5 * rim) * 1.05 };
        let thick = g.r * a.girth * lerp(0.95, 1.15, stout);
        let tall = (thick * lerp(14.0, 34.0, high)).min(0.4 * g.tall * a.tall);
        culms.push(Culm::sprout([far * cos(base), far * sin(base)], tall, thick, (0.08 * lean, base, TAU * turn)));
    }
    let post = culms.iter().fold(0f64, |most, c| most.max(length([c.path[0].0[0], c.path[0].0[2]]) + c.r));
    Laid { foot: if grove { culms[0].r } else { post }, culms, grove }
}
