//! A world's creeping plant round its gate (docs/rust-plan/22-how-plants-look/08): one mesh, grown from the world's seed a step at a time over the
//! ground, up the gate's outer ring and the DHD's legs, with the leaves and the stems of what climbs its trees; and the same as the gate's first
//! opening leaves it, cut at its horizon and where its splash went.
mod habit;
pub mod patch;
mod season;
pub mod stands;
mod traces;

use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{atan2, cos, length, sin, sqrt};

pub use habit::{much_of, spread_of};
pub use season::Season;
use habit::{Habit, Spot, lush};
pub use stands::Land;
pub use traces::Traces;
use stands::Stood;

use super::lay::{HALF, Rope, rope};
use super::{Climber, Leaf};
use crate::grow::{V3, add, cross, mul, sub, unit};
use crate::mesh::tree::{Made, Tree};
use crate::mesh::{Mesh, STRIDE, card, mat};
use crate::place::{clamp, lerp};

/// The numbers a gate's plant is grown by: a stream of its own.
const GROWN: u32 = 6145;
/// Its colours'.
const COLOURS: u32 = 6148;
/// How far a stem goes a step, m.
const STEP: f64 = 0.07;
/// How thick a stem is drawn at the least at each level, its radius, m: a pixel or two from where that level is seen, or its leaves hang from nothing.
const SEEN: [f64; 3] = [0.012, 0.022, 0.04];
/// One loose card of leaves at a place so wide, m, at the most.
const PLACE: f64 = 0.24;
/// How far apart its mats lie, of their half-width; the least of these, and the most, m.
const APART: f64 = 0.85;
const HALVES: [f64; 2] = [0.21, 0.5];
/// How many leaves' lengths a mat's half-width is, by how many are painted on it (climbers.wgsl `climbMat_`).
const LOTS: [f64; 3] = [4.0 / 1.9, 7.0 / 1.9, 12.0 / 1.9];

/// What grows at a world's gate: the climber of its woods it is, its colours and its year; how much of it, 0 to 1.
#[derive(Clone, Debug, PartialEq)]
pub struct Creep {
    pub its: Climber,
    pub season: Season,
    pub much: f64,
}
/// Where: the ground, how high the gate's middle is, its DHD's ground; how far out its splash goes and how wide its head is, m.
pub struct Where<'a> {
    pub land: &'a Land,
    pub gate: f64,
    pub dhd: f64,
    pub splash: [f64; 2],
}

/// A stem as it grew, and a card of its leaves.
struct Stem {
    pts: Vec<V3>,
    /// Which of what hangs from high up it is, if it hangs: its leaves tell it too.
    hung: Option<usize>,
    girth: f64,
}
struct Card {
    hung: Option<usize>,
    /// How young it is, 0 to 1: at a stem's end, in its shoots' colour.
    young: f64,
    a: V3,
    to: V3,
    face: V3,
    long: f64,
    tone: f64,
    light: f64,
}
/// A mat of its leaves, one low flat piece laid over what it is on: three places by three, each its place and its way out; its leaves all painted
/// (draw/shaders/climbers.wgsl `climbMat_`). Which of the painted lots, how light.
struct Flat {
    at: [(V3, V3); 9],
    young: f64,
    lot: f64,
    tone: f64,
    light: f64,
}
/// A stem to grow: from where, which way, how far; where it makes for, if anywhere; how many it has branched from.
struct Shoot {
    at: V3,
    way: V3,
    long: f64,
    goal: Option<V3>,
    from: u32,
}
struct Growing<'a> {
    s: Stood<'a>,
    h: Habit,
    /// How far it buries what it is on (`lush`).
    lush: f64,
    much: f64,
    /// How young what is grown now is.
    young: f64,
    /// How long its leaves are, m.
    big: f64,
    r: Stream,
    /// How long a card of its leaves is, m; how thick a stem at its foot.
    leaf: f64,
    girth: f64,
    stems: Vec<Stem>,
    cards: Vec<Card>,
    flats: Vec<Flat>,
    /// Where its mats lie and how wide each is, by the metre they are in.
    lie: std::collections::BTreeMap<[i32; 3], Vec<(V3, f64)>>,
    held: std::collections::BTreeSet<[i32; 3]>,
    /// Where a shoot may hang from, high on the gate.
    perches: Vec<V3>,
}
/// So many, to the nearest; one at the least where some is always there.
fn many(n: f64, some: bool) -> usize {
    (base::sums::round(n) as usize).max(usize::from(some))
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// A way laid along a skin whose way out is `n`.
fn flat(way: V3, n: V3) -> V3 {
    unit(sub(way, mul(n, dot(way, n))))
}

impl Growing<'_> {
    /// Its leaves at a place of a stem: a mat where none lies yet; a loose card of them now and then, over it and out of its rim.
    fn leafed(&mut self, p: V3, (way, n): (V3, V3), side: f64, bigger: f64) {
        self.young = clamp((1.0 - bigger) / 0.45) * self.r.share();
        let grown = self.h.grown_at(p);
        if grown < 0.3 {
            return;
        }
        let much = lerp(HALVES[0], HALVES[1], sqrt(self.lush.max(0.1 * self.much)));
        let half = self.half(much * lerp(0.7, 1.0, grown) * (0.35 + 0.65 * bigger));
        if !self.near(p, APART * half) {
            // (Smaller where the whole would lie on what is bare.)
            for less in [1.0, 0.72, 0.5] {
                if self.flat(p, (way, n), less * half) {
                    break;
                }
            }
        }
        if self.r.share() < 0.4 - 0.2 * self.lush {
            let up = 0.3 * self.lush * self.h.heaped(p);
            self.card(add(p, mul(n, up)), (way, n), side, bigger);
        }
    }
    /// The half-width a mat may have nearest to one wanted, its leaves as big as they are.
    fn half(&self, want: f64) -> f64 {
        half_of(self.big, want)
    }
    /// Whether a mat lies within so far of a place.
    fn near(&self, p: V3, far: f64) -> bool {
        let cell = p.map(|v| v.floor() as i32);
        (0..27).any(|k| {
            let c = [cell[0] + k % 3 - 1, cell[1] + k / 3 % 3 - 1, cell[2] + k / 9 - 1];
            self.lie.get(&c).is_some_and(|all| all.iter().any(|(q, half)| length(sub(*q, p)) < far.max(APART * half * 0.8)))
        })
    }
    /// A mat laid over a place, `half` its half-width: its rim on what it is on, its middle heaped over it.
    fn flat(&mut self, p: V3, (way, n): (V3, V3), half: f64) -> bool {
        let across = cross(n, way);
        // (On the ground its rim lies on it; on what is upright it stands off with the rest.)
        let steep = clamp((0.75 - n[1]) / 0.4);
        let heap = 0.05 + 0.1 * half + lerp(0.2, 0.34, steep) * self.lush * self.h.heaped(p);
        let at: [(V3, V3); 9] = std::array::from_fn(|k| {
            let (u, v) = ((k % 3) as f64 - 1.0, (k / 3) as f64 - 1.0);
            let q = self.s.onto(add(p, add(mul(way, u * half), mul(across, v * half))), 0.0);
            let out = self.s.out(q);
            let up = if u == 0.0 && v == 0.0 { 1.0 } else { 0.55 * self.lush * steep + if u * v == 0.0 { lerp(0.12, 0.3, steep) } else { 0.0 } };
            (add(q, mul(out, 0.015 + heap * up)), unit(add(out, mul(add(mul(way, u), mul(across, v)), 0.45))))
        });
        !at.iter().any(|(q, _)| self.s.bare(*q)) && self.lay(p, half, at)
    }
    /// A mat standing off by itself, bowed, its rim `droop` m nearer to what it covers; never into the ground, nor into what of the gate turns.
    fn sheet(&mut self, p: V3, (way, n): (V3, V3), half: f64, droop: f64) -> bool {
        let across = cross(n, way);
        let at = std::array::from_fn(|k| {
            let (u, v) = ((k % 3) as f64 - 1.0, (k / 3) as f64 - 1.0);
            let out = add(mul(way, u * half), mul(across, v * half));
            let q = add(add(p, out), mul(n, -0.5 * droop * (u * u + v * v)));
            ([q[0], q[1].max(self.s.land.at(q[0], q[2]) + 0.03), q[2]], unit(add(n, mul(out, 0.9))))
        });
        // (The chevrons are left to be seen, between its leaves.)
        let hid = [0, 1, 3, 4, 5, 7].into_iter().any(|k: usize| self.s.hides_chevron(mul(add(at[k].0, at[4].0), 0.5)));
        !hid && !at.iter().any(|(q, _)| self.s.touches(*q)) && self.lay(p, half, at)
    }
    /// A mat of these places, about `p`. None where the ground was not read.
    fn lay(&mut self, p: V3, half: f64, at: [(V3, V3); 9]) -> bool {
        if at.iter().any(|(q, _)| !self.s.land.holds(*q)) {
            return false;
        }
        let [tone, light]: [f64; 2] = std::array::from_fn(|_| self.r.share());
        let lot = lot_of(half, self.big);
        self.flats.push(Flat { at, young: 0.6 * self.young, lot, tone, light: 0.82 + 0.26 * light });
        self.lie.entry(p.map(|v| v.floor() as i32)).or_default().push((p, half));
        true
    }
    /// One card: off to one side, hanging a little off what is upright, half risen from the ground.
    fn card(&mut self, p: V3, (way, n): (V3, V3), side: f64, bigger: f64) {
        let [sway, tilt, off, tone, light, size]: [f64; 6] = std::array::from_fn(|_| self.r.share());
        let cell = p.map(|v| (v / PLACE).floor() as i32);
        if self.held.contains(&cell) {
            return;
        }
        let long = self.leaf * bigger * (0.75 + 0.5 * size);
        let across = cross(n, way);
        let level = clamp((n[1] - 0.45) / 0.35);
        // (On what is upright, down it; on the ground, away from its stem.)
        let down = unit(add(add([0.0, -1.0, 0.0], mul(n, 0.3 + 0.25 * tilt)), mul(across, 1.3 * (sway - 0.5) + 0.35 * side)));
        let aside = unit(add(add(mul(way, 0.7 - 1.2 * sway), mul(across, side)), mul(n, 0.12 + 0.55 * tilt * tilt)));
        let to = unit(add(mul(down, 1.0 - level), mul(aside, level)));
        let a = add(p, add(mul(n, 0.012 + 0.07 * off * off), mul(to, -0.25 * long * (1.0 - level))));
        // (No leaf's tip before a chevron or the ring that turns, nor under the ground.)
        let (half, tip) = (add(a, mul(to, 0.5 * long)), add(a, mul(to, 0.9 * long)));
        if [a, half, tip].into_iter().any(|q| self.s.bare(q)) || self.s.off(tip) < -0.02 {
            return;
        }
        self.held.insert(cell);
        let face = unit(add(sub(n, mul(to, dot(n, to))), [0.0, 0.25, 0.0]));
        self.cards.push(Card { hung: None, young: self.young, a, to, face, long, tone, light: 0.8 + 0.3 * light });
    }
    /// A stem grown along the skin, and those that branch from it.
    fn grow(&mut self, first: Shoot) {
        let mut left = vec![first];
        while let Some(mut shoot) = left.pop() {
            let (mut p, mut bend, mut gone, mut side) = (self.s.onto(shoot.at, 0.01), 0.0, 0.0, 1.0);
            let mut pts = vec![p];
            while gone < shoot.long {
                let n = self.s.out(p);
                bend = 0.86 * bend + 0.32 * self.h.wanders * (self.r.share() - 0.5);
                let mut way = flat(shoot.way, n);
                let across = cross(n, way);
                way = unit(add(way, mul(across, bend)));
                // (To what it makes for, over the ground; up, on what stands.)
                if let Some(goal) = shoot.goal {
                    let to = sub(goal, p);
                    if length(to) < 0.3 {
                        shoot.goal = None;
                    }
                    way = unit(add(way, mul(flat(to, n), 0.35)));
                }
                let steep = clamp((0.75 - n[1]) / 0.4);
                way = flat(add(way, add([0.0, 0.42 * steep, 0.0], mul(self.s.past_chevron(p), 0.5))), n);
                let on = |w: V3| self.s.onto(add(p, mul(w, STEP)), 0.008);
                // (Turned aside where it may not go, ended where no way is left.)
                let turned = [0.0, 0.5, -0.5, 1.0, -1.0, 1.6, -1.6].into_iter().map(|a| add(mul(way, cos(a)), mul(cross(n, way), sin(a)))).find(|w| {
                    let q = on(*w);
                    !self.s.bare(q) && self.s.land.holds(q) && length(sub(q, p)) > 0.3 * STEP
                });
                let Some(w) = turned else { break };
                let q = on(w);
                (shoot.way, p) = (unit(sub(q, p)), q);
                gone += STEP;
                pts.push(p);
                side = -side;
                let young = gone / shoot.long;
                self.leafed(p, (shoot.way, n), side, lerp(1.0, 0.55, young * young));
                let high = p[1] - self.s.gate;
                if steep > 0.5 && high > 0.9 && self.s.off_gate(p) < 0.1 {
                    self.perches.push(p);
                }
                let room = shoot.long - gone;
                if shoot.from < 2 && room > 0.35 && self.r.share() < STEP / if steep > 0.5 { 0.32 } else { 0.42 } {
                    let a = side * (0.5 + 0.7 * self.r.share());
                    let aside = add(mul(shoot.way, cos(a)), mul(cross(n, shoot.way), sin(a)));
                    let long = (0.25 + 0.5 * self.r.share()) * room.min(1.8);
                    left.push(Shoot { at: p, way: aside, long, goal: None, from: shoot.from + 1 });
                }
            }
            if pts.len() > 2 {
                self.stems.push(Stem { pts, hung: None, girth: self.girth * [1.0, 0.6, 0.4][shoot.from.min(2) as usize] });
            }
        }
    }
    /// A shoot let down from high on the gate, before its face or behind it: over its edge, then straight down, swaying.
    fn hang(&mut self, from: V3, long: f64) {
        let before = if from[2].abs() > 0.05 { from[2].signum() } else if self.r.share() < 0.6 { 1.0 } else { -1.0 };
        let (x, y) = (from[0], from[1] - self.s.gate);
        let r = length([x, y]);
        let (a, z) = (atan2(x, y), before * (0.262 + 0.05 * self.r.share()));
        let lip = [3.24 * sin(a), self.s.gate + 3.24 * cos(a), z];
        let mut pts = vec![from, mul(add(from, add(lip, [0.0, 0.03, 0.05 * before])), 0.5), lip];
        if r < 3.0 || self.s.on_chevron(lip) {
            return;
        }
        let hung = Some(self.stems.len());
        let (mut p, mut lean, mut side) = (lip, [0.0; 2], 1.0);
        for i in 0..(long / STEP) as usize {
            lean = lean.map(|l| 0.9 * l + 0.1 * (self.r.share() - 0.5));
            p = add(p, [lean[0] * STEP * 3.0, -STEP, lean[1] * STEP * before.abs()]);
            if self.s.on_chevron(p) || p[1] < self.s.land.at(p[0], p[2]) + 0.3 {
                break;
            }
            pts.push(p);
            if i % 3 != 0 {
                continue;
            }
            side = -side;
            let [sway, tone, light, size]: [f64; 4] = std::array::from_fn(|_| self.r.share());
            let to = unit([0.75 * side + 0.4 * (sway - 0.5), -0.8, 0.25 * before]);
            let face = unit([0.3 * (sway - 0.5), 0.3, before]);
            let card = Card { hung, young: 0.7 * clamp(i as f64 * STEP / long.max(0.3)) * tone, a: p, to, face, long: self.leaf * (0.75 + 0.35 * size), tone, light: 0.85 + 0.25 * light };
            if !self.s.on_chevron(add(p, mul(to, card.long))) {
                self.cards.push(card);
            }
        }
        self.stems.push(Stem { pts, hung, girth: 0.5 * self.girth });
    }
    /// All of it, as its world's habit has it: what climbs and what creeps at each foot of the gate, under its opening, at the DHD, from the spots
    /// it spread from; then what hangs from high up.
    fn all(&mut self, much: f64) {
        let (h, more) = (self.h.clone(), 1.0 + 0.8 * self.lush);
        for (side, share) in [(-1.0, h.feet[0]), (1.0, h.feet[1])] {
            let foot = [2.5 * side, 0.0];
            for _ in 0..many(12.0 * much * more * share * h.climbs, h.climbs > 0.0 && share == 1.0) {
                // (Up its edge, from just beside it.)
                let [a, off]: [f64; 2] = std::array::from_fn(|_| self.r.share());
                let (a, off) = (2.0 * PI * a, 0.15 + 1.1 * off);
                self.climb([foot[0] + off * cos(a), foot[1] + off * sin(a) + 0.5 * h.from * off], side, much * lerp(0.6, 1.0, share));
            }
            for _ in 0..many(22.0 * much * more * share * h.creeps, share == 1.0) {
                self.runner(foot, lerp(0.7, 1.9, much) * h.spreads, 0.5 * h.from);
            }
        }
        // (Under the opening, from one foot to the other: what the horizon cuts.)
        for _ in 0..many(9.0 * much * more * h.under, false) {
            let [side, z, turn]: [f64; 3] = std::array::from_fn(|_| self.r.share());
            let left = side * (h.feet[0] + h.feet[1]) < h.feet[0];
            let (from, a) = (if left { -1.6 } else { 1.6 }, 1.2 * (turn - 0.5));
            let at = self.ground([from, 0.0, 1.1 * (z - 0.5) + 0.35 * h.from]);
            self.grow(Shoot { at, way: [-from.signum() * cos(a), 0.0, sin(a)], long: lerp(0.6, 2.6, much), goal: None, from: 0 });
        }
        for s in &h.spots {
            self.spot(*s, much);
        }
        for (side, share) in [(-1.0, h.feet[0]), (1.0, h.feet[1])] {
            self.mound(side, share);
            self.wrap(side, share);
        }
        self.dial(much, h.dhd);
        self.borne();
        self.hung(many(60.0 * much * (1.0 + 0.8 * self.lush) * h.hangs[0], false), much * h.hangs[1] * (1.0 + 0.7 * self.lush));
    }
    /// Where it buries the gate, a mound of it over the gate's foot: as high as a man at its most, before the ring and behind it.
    fn mound(&mut self, side: f64, share: f64) {
        self.young = 0.0;
        let big = self.lush * share;
        if big < 0.5 {
            return;
        }
        let foot = self.ground([2.35 * side, 0.0, 0.0]);
        let round = [lerp(0.7, 1.35, big), lerp(0.5, 1.45, big), lerp(0.7, 1.0, big)];
        let (all, turn) = (many(40.0 * big, true).max(14), self.r.share());
        for i in 0..all {
            let y = (i as f64 + 0.3) / all as f64;
            let (r, a) = (sqrt(1.0 - y * y), 2.0 * PI * (0.618034 * i as f64 + turn));
            let to = [r * cos(a), y, r * sin(a)];
            let swell = 0.82 + 0.3 * self.h.heaped(to);
            let p: V3 = std::array::from_fn(|k| foot[k] + swell * round[k] * to[k]);
            let n = unit(std::array::from_fn(|k| to[k] / round[k]));
            let half = self.half(0.46 * lerp(0.8, 1.0, big));
            let way = flat([0.0, -1.0, 0.0], n);
            self.sheet(p, (way, n), half, 0.3);
        }
    }
    /// Where it buries the gate, all of the gate's edge and its frame before and behind, from the ground up: whole below, thinner where it ends.
    fn wrap(&mut self, side: f64, share: f64) {
        let top = lerp(0.1, 1.35, self.lush) * lerp(0.5, 1.0, share);
        if self.lush <= 0.0 {
            return;
        }
        for i in 0..32 {
            let a = PI * (1.0 - (f64::from(i) + 0.5) / 32.0);
            for z in [0.0, 0.27, -0.27] {
                let r = if z == 0.0 { 3.38 } else { 3.2 };
                let p = [side * r * sin(a), self.s.gate + r * cos(a), z];
                let high = p[1] - self.s.land.at(p[0], p[2]);
                let there = clamp((top - high / 5.6) / 0.3) > self.r.share();
                if high < 0.05 || !there || self.near(p, 0.3) {
                    continue;
                }
                let p = self.s.onto(p, 0.01);
                let n = self.s.out(p);
                let way = flat([side * -cos(a) * 0.3, 1.0, 0.0], n);
                let half = self.half(HALVES[1] * 0.8);
                if [1.0, 0.75, 0.5].into_iter().any(|less| self.flat(p, (way, n), less * half)) && high > 1.2 {
                    self.perches.push(p);
                }
            }
            // (Before the ring that turns and behind it, standing off it, as high as half-way up at the most: one mass, no tuft by itself.)
            if self.lush * share < 0.6 {
                continue;
            }
            for (z, lane) in [(1.0, 2.95), (-1.0, 2.95), (1.0, 2.55), (-1.0, 2.55)] {
                let [off, by, turn]: [f64; 3] = std::array::from_fn(|_| self.r.share());
                let p = [side * lane * sin(a), self.s.gate + lane * cos(a), z * (0.42 + 0.12 * off)];
                let high = p[1] - self.s.land.at(p[0], p[2]);
                if high > 0.1 && i % 2 == 0 && clamp((0.5 * top - high / 5.6 - if lane < 2.8 { 0.2 } else { 0.0 }) / 0.2) > 0.4 + 0.3 * by {
                    self.sheet(p, (unit([1.6 * (turn - 0.5), -1.0, 0.0]), [0.0, 0.0, z]), self.half(HALVES[1] * 0.85), 0.12);
                }
            }
        }
    }
    /// One that makes for a foot of the gate (`side`: its left, its right) from a place, and goes up it.
    fn climb(&mut self, [x, z]: [f64; 2], side: f64, much: f64) {
        let [on, long]: [f64; 2] = std::array::from_fn(|_| self.r.share());
        let (at, goal) = (self.ground([x, 0.0, z]), [2.6 * side, 0.1, 0.36 * (on - 0.5)]);
        let long = lerp(1.2, 12.0, base::sums::power(much, 1.6)) * self.h.high * (0.45 + 0.55 * long);
        self.grow(Shoot { at, way: sub(goal, at), long: long + length([x - goal[0], z - goal[2]]), goal: Some(goal), from: 0 });
    }
    /// What spread from a spot: a patch of it there, and the few that went on to the gate.
    fn spot(&mut self, s: Spot, much: f64) {
        for _ in 0..many(16.0 * much * s.much, true) {
            self.runner(s.at, lerp(0.6, 1.5, much) * (0.6 + 0.4 * s.much), 0.0);
        }
        for _ in 0..many(3.0 * much * s.much, true) {
            let off = 0.6 * (self.r.share() - 0.5);
            self.climb([s.at[0] + off, s.at[1] - off], s.at[0].signum(), if self.h.climbs > 0.0 { 0.7 * much } else { 0.0 });
        }
    }
    /// At the DHD: up its legs from behind it and its sides, where one stands to dial kept clear; round it on the ground.
    fn dial(&mut self, much: f64, [climbs, lies]: [f64; 2]) {
        let d = self.s.dhd;
        for _ in 0..many(7.0 * much * (1.0 + 1.6 * self.lush) * climbs, climbs > 0.0) {
            let [a, off, long]: [f64; 3] = std::array::from_fn(|_| self.r.share());
            let a = PI + 2.1 * (2.0 * a - 1.0) + d.turn;
            let at = self.ground([d.x + (0.55 + 0.5 * off) * sin(a), 0.0, d.z + (0.45 + 0.5 * off) * cos(a)]);
            let goal = [d.x + 0.3 * sin(a), d.y + 0.25, d.z + 0.25 * cos(a)];
            self.grow(Shoot { at, way: sub(goal, at), long: 0.5 + off + lerp(0.15, 0.9, much) * (0.5 + 0.5 * long), goal: Some(goal), from: 0 });
        }
        for _ in 0..many(9.0 * much * (1.0 + 1.6 * self.lush) * lies, lies > 0.0) {
            self.runner([d.x - 0.3 * sin(d.turn), d.z - 0.35 * cos(d.turn)], 0.9, -0.8);
        }
    }
    /// So many shoots let down from where it got to, high on the gate, not one on another.
    fn hung(&mut self, shoots: usize, long: f64) {
        let perches = std::mem::take(&mut self.perches);
        let mut hung: Vec<V3> = Vec::new();
        for _ in 0..if perches.is_empty() { 0 } else { shoots } {
            let at = perches[(self.r.share() * perches.len() as f64) as usize % perches.len()];
            if hung.iter().any(|h| (h[0] - at[0]).abs() < 0.11 - 0.05 * self.lush && (h[2] - at[2]).abs() < 0.2) {
                continue;
            }
            hung.push(at);
            let long = 0.35 + 1.5 * long * self.r.share();
            self.hang(at, long);
        }
    }
    fn ground(&self, [x, _, z]: V3) -> V3 {
        [x, self.s.land.at(x, z) + 0.01, z]
    }
    /// One that stays on the ground: from about a place outwards (`before`: how far towards the viewer they are pushed, m; under 0, back).
    fn runner(&mut self, foot: [f64; 2], long: f64, before: f64) {
        let [a, off, l]: [f64; 3] = std::array::from_fn(|_| self.r.share());
        let (a, wide) = (2.0 * PI * a, 0.7 + 0.8 * self.lush);
        let at = self.ground([foot[0] + wide * off * cos(a), 0.0, foot[1] + wide * off * sin(a) + before * off]);
        self.grow(Shoot { at, way: [cos(a), 0.0, sin(a) + 0.8 * before], long: long * (0.5 + l), goal: None, from: 1 });
    }
    /// As the gate's first opening leaves it: what hangs ends where it is first cut, all below gone with it; a mat that lost its middle and a card that
    /// lost its foot are gone whole. So nothing is left hanging from nothing; what is cut at its rim alone, `cut` trims.
    fn cleared(&mut self, at: &Where<'_>) {
        let mut ends = std::collections::BTreeMap::new();
        for s in &mut self.stems {
            if let (Some(hung), Some(k)) = (s.hung, s.pts.iter().position(|p| spared(*p, at) < 0.0)) {
                ends.insert(hung, s.pts[k][1]);
                s.pts.truncate(k);
            }
        }
        self.stems.retain(|s| s.pts.len() > 1);
        self.cards.retain(|c| spared(c.a, at) >= 0.0 && c.hung.and_then(|h| ends.get(&h)).is_none_or(|end| c.a[1] > *end));
        self.flats.retain(|f| spared(f.at[4].0, at) >= 0.0);
        self.borne();
    }
    /// Leaves out the mats that stand off what they grow on with no other between: each is on it, or laps over one that is borne.
    fn borne(&mut self) {
        let wide = |f: &Flat| 0.5 * length(sub(f.at[3].0, f.at[5].0));
        let mut is: Vec<bool> = self.flats.iter().map(|f| self.s.off(f.at[4].0) < 0.12).collect();
        let mut from: Vec<usize> = (0..is.len()).filter(|k| is[*k]).collect();
        while let Some(k) = from.pop() {
            let f = &self.flats[k];
            for (i, g) in self.flats.iter().enumerate() {
                if !is[i] && length(sub(f.at[4].0, g.at[4].0)) < 0.8 * (wide(f) + wide(g)) {
                    is[i] = true;
                    from.push(i);
                }
            }
        }
        let mut is = is.into_iter();
        self.flats.retain(|_| is.next().unwrap_or(false));
    }
    /// Laid as corners at a level: its mats, each a square alone from afar; its loose cards fewer and bigger the farther it is seen from; its stems the
    /// thickest alone, near; what hangs with its stem at every level (without it its leaves hung in the air before the ring).
    fn laid(&self, c: &Climber, cols: &([V3; 2], V3), level: usize) -> Mesh {
        let mut m = Mesh { out: Vec::new() };
        let seen = [lerp(0.5, 0.9, self.lush), 0.9, 9.0][level];
        // (Under a heap of leaves few of them show.)
        let every = 1 + (3.0 * self.lush) as usize;
        for s in self.stems.iter().filter(|s| s.hung.is_none() && s.girth > seen * self.girth).step_by(every).chain(self.stems.iter().filter(|s| s.hung.is_some())) {
            // (What hangs is young, greener and paler than what climbs: dark as old wood, no one saw it before a wood.)
            let (thins, col) = if s.hung.is_some() { (0.7, stem_of(c, cols, 0.7)) } else { (0.35, stem_of(c, cols, 0.35)) };
            let step = 5 + 3 * level;
            let mut pts: Vec<V3> = s.pts.iter().step_by(step).copied().collect();
            if let (false, Some(end)) = ((s.pts.len() - 1).is_multiple_of(step), s.pts.last()) {
                pts.push(*end);
            }
            let n = (pts.len() - 1).max(1) as f64;
            let radii: Vec<f64> = (0..pts.len()).map(|i| (s.girth * lerp(1.0, thins, i as f64 / n)).max(SEEN[level])).collect();
            rope(&mut m, &Rope { pts: &pts, radii: &radii, sides: 3, flat: 1.0, twist: 0.0, aside: None }, col, mat::ROPE + 0.449);
        }
        leaves(&mut m, (&self.flats, &self.cards), c, cols, level);
        m
    }
}

/// Mats and loose cards laid as corners at a level: its mats each a square alone from afar; its loose cards fewer and bigger the farther it is seen from.
fn leaves(m: &mut Mesh, (flats, cards): (&[Flat], &[Card]), c: &Climber, (cols, shoot): &([V3; 2], V3), level: usize) {
    let of = |tone: f64, light: f64, young: f64| {
        let own = add(mul(cols[0], tone), mul(cols[1], 1.0 - tone));
        mul(add(mul(own, 1.0 - young), mul(*shoot, young)), light)
    };
    let (each, bigger) = [(1, 1.0), (4, 1.5), (9, 2.0)][level];
    // (Its kinds of leaves as they are painted on a mat: a big one's as a heart's, a rosette's as an oval.)
    let stuff = if c.falls { mat::CREEPER_FALLS } else { mat::CREEPER } + 0.449;
    let row = 2.5 * ([0.0, 1.0, 2.0, 1.0, 2.0][c.leaf as usize] - 2.0);
    let squares: &[[usize; 4]] = if level == 0 { &[[0, 1, 4, 3], [1, 2, 5, 4], [3, 4, 7, 6], [4, 5, 8, 7]] } else { &[[0, 2, 8, 6]] };
    for f in flats {
        let col = of(f.tone, f.light, f.young);
        let uv = |k: usize| [-1.5 - 2.5 * f.lot + (k % 3) as f64 - 1.0, row + (k / 3) as f64 - 1.0];
        if level == 1 {
            // (Its four corners about its middle.)
            for k in [[0, 2, 4], [2, 8, 4], [8, 6, 4], [6, 0, 4]] {
                m.tri(k.map(|k| f.at[k].0), k.map(uv), col, stuff, k.map(|k| f.at[k].1));
            }
            continue;
        }
        for k in squares {
            m.quad(k.map(|k| f.at[k].0), k.map(uv), col, stuff, k.map(|k| f.at[k].1));
        }
    }
    // (What hangs keeps more of its own: a few alone were no shoot.)
    let hangs = [(1, 1.0), (2, 1.2), (3, 1.5)][level];
    let loose = cards.iter().filter(|q| q.hung.is_none()).step_by(each).map(|q| (q, bigger));
    for (q, bigger) in loose.chain(cards.iter().filter(|q| q.hung.is_some()).step_by(hangs.0).map(|q| (q, hangs.1))) {
        let col = of(q.tone, q.light, q.young);
        let (long, from) = (q.long * bigger, m.out.len());
        card(m, [q.a, add(q.a, mul(q.to, long))], HALF * long, q.face, col, stuff, |_| unit(add(q.face, [0.0, 0.3, 0.0])));
        for corner in m.out[from..].chunks_exact_mut(STRIDE) {
            corner[10] += 2.0 * f64::from(c.leaf as u8);
        }
    }
}
/// The half-width a mat may have nearest to one wanted, its leaves so long.
fn half_of(long: f64, want: f64) -> f64 {
    LOTS.map(|n| n * long).into_iter().min_by(|a, b| (a / want).max(want / a).total_cmp(&(b / want).max(want / b))).unwrap_or(want).clamp(0.15, 0.6)
}
/// Its stems' colour: its wood's, so much of its leaves' own in it.
fn stem_of(its: &Climber, (cols, _): &([V3; 2], V3), green: f64) -> V3 {
    std::array::from_fn(|k| (1.0 - green) * its.wood[k] + green * cols[0][k])
}
/// How many leaves are painted on a mat so wide, as its place tells it.
fn lot_of(half: f64, long: f64) -> f64 {
    let n = half / long;
    if n < sqrt(LOTS[0] * LOTS[1]) { 0.0 } else if n < sqrt(LOTS[1] * LOTS[2]) { 1.0 } else { 2.0 }
}
/// How long its leaves are, by its kind's and its world's own draw; how long a loose card of them is: it holds nine of a small one's, or one big.
fn long_of(its: &Climber, draw: f64) -> [f64; 2] {
    if its.leaf == Leaf::Sail {
        let long = (0.4 * its.long * draw).clamp(0.12, 0.28);
        return [long, 1.15 * long];
    }
    let long = (0.33 * its.long * draw).clamp(0.065, 0.2);
    [long, (2.8 * long).clamp(0.2, 0.42)]
}

/// What is left of a mesh where `keeps` is over nothing: each triangle that crosses it cut there.
fn cut(m: &Mesh, keeps: impl Fn(V3) -> f64) -> Mesh {
    let mut out = Mesh { out: Vec::with_capacity(m.out.len()) };
    for t in m.out.chunks_exact(3 * STRIDE) {
        let corner: [&[f64]; 3] = std::array::from_fn(|k| &t[k * STRIDE..(k + 1) * STRIDE]);
        let on = corner.map(|c| keeps([c[0], c[1], c[2]]));
        if on.iter().all(|k| *k >= 0.0) {
            out.out.extend_from_slice(t);
            continue;
        }
        let mut left: Vec<Vec<f64>> = Vec::with_capacity(4);
        for k in 0..3 {
            let (a, b) = (k, (k + 1) % 3);
            if on[a] >= 0.0 {
                left.push(corner[a].to_vec());
            }
            if (on[a] >= 0.0) != (on[b] >= 0.0) {
                // (Where its side leaves what is kept: found by halving, its edge being no one plane.)
                let (kept, gone) = if on[a] >= 0.0 { (corner[a], corner[b]) } else { (corner[b], corner[a]) };
                let at = |u: f64| -> Vec<f64> { kept.iter().zip(gone).map(|(k, g)| lerp(*k, *g, u)).collect() };
                let (mut lo, mut hi) = (0.0, 1.0);
                for _ in 0..12 {
                    let u = 0.5 * (lo + hi);
                    let p = at(u);
                    if keeps([p[0], p[1], p[2]]) >= 0.0 { lo = u } else { hi = u }
                }
                left.push(at(lo));
            }
        }
        for k in 2..left.len() {
            for c in [&left[0], &left[k - 1], &left[k]] {
                out.out.extend_from_slice(c);
            }
        }
    }
    out
}

/// How far a place is from what the gate's opening clears: over nothing, it stays. Behind the horizon all of it; before it, what is out of the splash.
fn spared(p: V3, at: &Where<'_>) -> f64 {
    let r = length([p[0], p[1] - at.gate]);
    let [long, head] = at.splash;
    let wide = lerp(crate::gate::layout::BAND.opening * crate::gate::layout::RADIUS, head, clamp(p[2] / 1.6));
    (-0.012 - p[2]).max(r - wide).max(p[2] - long)
}

/// A world's plant at its gate, as its numbers grow it: whole; and as the gate's first opening leaves it; where it is
/// on the metal, whole.
pub fn crept(seed: u32, c: &Creep, at: &Where<'_>) -> ([Made; 2], Traces) {
    let dhd = crate::dhd::told::place_at(at.dhd);
    let s = Stood { land: at.land, gate: at.gate, dhd };
    let h = Habit::of(seed, clamp(c.much), &dhd);
    let [long, leaf] = long_of(&c.its, h.leaf);
    let mut g = Growing { s, h, lush: lush(clamp(c.much)), much: clamp(c.much), young: 0.0, big: long, r: Stream::new(seed, GROWN), leaf, girth: c.its.girth.clamp(0.009, 0.02), stems: Vec::new(), cards: Vec::new(), flats: Vec::new(), lie: Default::default(), held: Default::default(), perches: Vec::new() };
    g.all(clamp(c.much));
    let cols = (c.season.cols, c.season.shoot);
    let whole: [Mesh; 3] = std::array::from_fn(|level| g.laid(&c.its, &cols, level));
    let leaves = g.cards.iter().map(|k| (k.a, 0.3 * k.long * k.long)).chain(g.flats.iter().map(|f| (f.at[4].0, 0.4 * dot(sub(f.at[8].0, f.at[0].0), sub(f.at[8].0, f.at[0].0)))));
    let on = traces::traces(leaves, at.gate, [dhd.x, at.dhd, dhd.z]);
    g.cleared(at);
    let left: [Mesh; 3] = std::array::from_fn(|level| cut(&g.laid(&c.its, &cols, level), |p| spared(p, at)));
    ([whole, left].map(|levels| made(levels, c.its.wood)), on)
}
fn made([full, mid, far]: [Mesh; 3], bark: V3) -> Made {
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    for c in full.out.chunks_exact(STRIDE) {
        for k in 0..3 {
            (lo[k], hi[k]) = (lo[k].min(c[k]), hi[k].max(c[k]));
        }
    }
    let centre = mul(add(lo, hi), 0.5);
    let radius = full.out.chunks_exact(STRIDE).fold(0f64, |r, c| r.max(length([c[0] - centre[0], c[1] - centre[1], c[2] - centre[2]]))) + 0.2;
    let narrow = |m: Mesh| m.out.iter().map(|v| *v as f32).collect();
    // (No crown: none of its leaves is dark for being inside one.)
    let tree = Tree { full: narrow(full), mid: narrow(mid), far: narrow(far), ends: [0; 3], bark, crown: [0.0, -90.0, 0.0], crown_size: [0.3; 3], centre, radius, leaf: [0.0; 12], barks: [0.0; 12] };
    Made { tree, tries: 1, tall: hi[1], foot: 0.0, feet: Vec::new(), perch: None, end: None }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::climbers::{Form, Section};

    fn grown(seed: u32, much: f64) -> [Made; 2] {
        let its = Climber {
            form: Form::Ivy, seed: 7, girth: 0.02, many: 4.0, high: 0.8, long: 0.42, cover: 0.8, load: 1.0, leaf: Leaf::Lobed, section: Section::Round, hand: 1.0, falls: false,
            cols: [[0.2, 0.35, 0.12], [0.12, 0.25, 0.08]], wood: [0.4, 0.33, 0.27],
        };
        let land = Land { high: vec![0.0; Land::SIZE[0] * Land::SIZE[1]] };
        crept(seed, &Creep { its, season: Season::of(seed, &its, None), much }, &Where { land: &land, gate: 2.135, dhd: 0.0, splash: [6.0, 2.3] }).0
    }
    fn corners(m: &Made) -> impl Iterator<Item = V3> {
        m.tree.full.chunks_exact(STRIDE).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])])
    }
    /// The more of it the higher it goes, all of it over the gate on some worlds; the same each time; within its triangles, on every world.
    #[test]
    fn it_climbs_as_far_as_there_is_much_of_it() {
        let tops = [0.15, 0.5, 1.0].map(|much| {
            let all: Vec<(f64, [usize; 3])> = (0..16).map(|seed| grown(seed, much)).map(|[m, _]| (m.tall, [&m.tree.full, &m.tree.mid, &m.tree.far].map(|l| l.len() / STRIDE / 3))).collect();
            let most = |k: usize| all.iter().map(|a| a.1[k]).max().unwrap_or(0);
            let mean = |f: &dyn Fn(&(f64, [usize; 3])) -> f64| all.iter().map(f).sum::<f64>() / 16.0;
            println!("much {much}: {:.2} m high ({:.2} at the most), {:.0} triangles, at the most {:?}", mean(&|a| a.0), all.iter().fold(0.0, |m, a| a.0.max(m)), mean(&|a| a.1[0] as f64), [0, 1, 2].map(most));
            assert!(all.iter().all(|(_, n)| n[0] > 200 && n[1] < n[0] && n[2] < n[1]) && most(0) < 20_000);
            mean(&|a| a.0)
        });
        assert!(tops[0] > 0.3 && tops[0] < tops[1] && tops[1] < tops[2] && tops[2] > 4.0, "{tops:?}");
        assert!(grown(3, 0.6)[0].tree.full == grown(3, 0.6)[0].tree.full && grown(3, 0.6)[0].tree.full != grown(4, 0.6)[0].tree.full);
    }
    /// Whatever hangs before the ring hangs by a stem one sees, from near, from some way off and from afar.
    #[test]
    fn what_hangs_has_its_stem_from_afar_too() {
        let mut seen = [0; 3];
        for [whole, _] in (0..16).flat_map(|seed| [0.4, 0.8].map(|much| grown(seed, much))) {
            let m = &whole.tree;
            for (level, all) in [&m.full, &m.mid, &m.far].into_iter().enumerate() {
                let of = |rope: bool| all.chunks_exact(STRIDE).filter(move |c| ((c[9] - mat::ROPE as f32).abs() < 0.5) == rope).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]);
                let ropes: Vec<V3> = of(true).filter(|p| p[2].abs() > 0.2).collect();
                for p in of(false).filter(|p| p[2] > 0.2 && p[1] > 2.2 && length([p[0], p[1] - 2.135]) < 2.2) {
                    seen[level] += 1;
                    assert!(ropes.iter().any(|r| length([r[0] - p[0], r[2] - p[2]]) < 0.7 && r[1] > p[1] - 0.7), "level {level}: {p:?} hangs from nothing");
                }
            }
        }
        println!("corners of what hangs in the ring, by level: {seen:?}");
        assert!(seen.iter().all(|n| *n > 30), "{seen:?}");
    }
    /// Once the gate has opened nothing of it is left at the horizon nor in the splash's way, on any world; whole, some was.
    #[test]
    fn the_gate_s_first_opening_cuts_it() {
        let within = |p: &V3| length([p[0], p[1] - 2.135]) < 2.2 && p[2] > -0.008 && p[2] < 5.9;
        let all: Vec<[Made; 2]> = (0..12).map(|seed| grown(seed, 1.0)).collect();
        assert!(all.iter().filter(|m| corners(&m[0]).filter(within).count() > 100).count() > 5);
        assert!(all.iter().all(|m| corners(&m[1]).filter(within).count() == 0 && m[1].tree.full.len() * 2 > m[0].tree.full.len()));
        // (Before the gate, over the mounds at its feet, nothing stands off its stone with nothing to hang from.)
        let land = Land { high: vec![0.0; Land::SIZE[0] * Land::SIZE[1]] };
        let s = Stood { land: &land, gate: 2.135, dhd: crate::dhd::told::place_at(0.0) };
        let floats = |p: &V3| p[2] > 0.0 && p[1] > 1.0 && s.off(*p) > 0.75;
        let left: Vec<V3> = all.iter().flat_map(|m| corners(&m[1]).filter(floats)).collect();
        assert!(left.is_empty(), "{left:?} {:?}", left.iter().map(|p| s.off(*p)).collect::<Vec<_>>());
    }
}
