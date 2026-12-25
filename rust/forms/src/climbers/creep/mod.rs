//! A world's creeping plant round its gate (docs/rust-plan/22-how-plants-look/08): one mesh, grown from the world's seed a step at a time over the
//! ground, up the gate's outer ring and the DHD's legs, with the leaves and the stems of what climbs its trees; and the same as the gate's first
//! opening leaves it, cut at its horizon and where its splash went.
pub mod stands;

use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{atan2, cos, length, sin};

pub use stands::Land;
use stands::Stood;

use super::lay::{HALF, Rope, rope};
use super::{Climber, Leaf};
use crate::dhd::place::DhdPlace;
use crate::grow::{V3, add, cross, mul, sub, unit};
use crate::mesh::tree::{Made, Tree};
use crate::mesh::{Mesh, STRIDE, card, mat};
use crate::place::{clamp, lerp};

/// The numbers a gate's plant is grown by: a stream of its own.
const GROWN: u32 = 6145;
/// How much of it a gate wears, by its world's draw: a stream of its own.
const MUCH: u32 = 6146;
/// Of the worlds where it may grow: up to where in their draw their gates are bare, wear a little, much; and how much each of them is.
const BARE: f64 = 0.5;
const LITTLE: (f64, [f64; 2]) = (0.8, [0.2, 0.35]);
const LOTS: (f64, [f64; 2]) = (0.95, [0.5, 0.7]);
const OVERGROWN: [f64; 2] = [0.9, 1.0];
/// How far a stem goes a step, m.
const STEP: f64 = 0.07;
/// So many leaves' cards lie at one place, of so wide a place (m), at the most.
const DEEP: usize = 3;
const PLACE: f64 = 0.13;

/// What grows at a world's gate: the climber of its woods it is; how much of it, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Creep {
    pub its: Climber,
    pub much: f64,
}
/// How much of it a world's gate wears by its own draw, 0 to 1.
pub fn much_of(seed: u32) -> f64 {
    let mut own = Stream::new(seed, MUCH);
    let (at, share) = (own.share(), own.share());
    match at {
        a if a < BARE => 0.0,
        a if a < LITTLE.0 => lerp(LITTLE.1[0], LITTLE.1[1], share),
        a if a < LOTS.0 => lerp(LOTS.1[0], LOTS.1[1], share),
        _ => lerp(OVERGROWN[0], OVERGROWN[1], share),
    }
}
/// Where: the ground, how high the gate's middle is, its DHD; how far out its splash goes and how wide its head is, m.
pub struct Where<'a> {
    pub land: &'a Land,
    pub gate: f64,
    pub dhd: DhdPlace,
    pub splash: [f64; 2],
}

/// A stem as it grew, and a card of its leaves.
struct Stem {
    pts: Vec<V3>,
    girth: f64,
}
struct Card {
    a: V3,
    to: V3,
    face: V3,
    long: f64,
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
    r: Stream,
    /// How long a card of its leaves is, m; how thick a stem at its foot.
    leaf: f64,
    girth: f64,
    stems: Vec<Stem>,
    cards: Vec<Card>,
    held: std::collections::BTreeMap<[i32; 3], usize>,
    /// Where a shoot may hang from, high on the gate.
    perches: Vec<V3>,
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
/// A way laid along a skin whose way out is `n`.
fn flat(way: V3, n: V3) -> V3 {
    unit(sub(way, mul(n, dot(way, n))))
}

impl Growing<'_> {
    /// Its leaves at a place of a stem: a card off to one side, hanging a little off what is upright, half risen from the ground.
    fn leafed(&mut self, p: V3, (way, n): (V3, V3), side: f64, bigger: f64) {
        let [sway, tilt, off, tone, light, size]: [f64; 6] = std::array::from_fn(|_| self.r.share());
        let cell = p.map(|v| (v / PLACE).floor() as i32);
        let held = self.held.entry(cell).or_default();
        if *held >= DEEP {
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
        *self.held.entry(cell).or_default() += 1;
        let face = unit(add(sub(n, mul(to, dot(n, to))), [0.0, 0.25, 0.0]));
        self.cards.push(Card { a, to, face, long, tone, light: 0.8 + 0.3 * light });
    }
    /// A stem grown along the skin, and those that branch from it.
    fn grow(&mut self, first: Shoot) {
        let mut left = vec![first];
        while let Some(mut shoot) = left.pop() {
            let (mut p, mut bend, mut gone, mut side) = (self.s.onto(shoot.at, 0.01), 0.0, 0.0, 1.0);
            let mut pts = vec![p];
            while gone < shoot.long {
                let n = self.s.out(p);
                bend = 0.86 * bend + 0.32 * (self.r.share() - 0.5);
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
                self.stems.push(Stem { pts, girth: self.girth * [1.0, 0.6, 0.4][shoot.from.min(2) as usize] });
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
        let (mut p, mut lean, mut side) = (lip, [0.0; 2], 1.0);
        for _ in 0..(long / STEP) as usize {
            lean = lean.map(|l| 0.9 * l + 0.1 * (self.r.share() - 0.5));
            p = add(p, [lean[0] * STEP * 3.0, -STEP, lean[1] * STEP * before.abs()]);
            if self.s.on_chevron(p) || p[1] < self.s.land.at(p[0], p[2]) + 0.3 {
                break;
            }
            pts.push(p);
            side = -side;
            let [sway, tone, light, size]: [f64; 4] = std::array::from_fn(|_| self.r.share());
            let to = unit([0.75 * side + 0.4 * (sway - 0.5), -0.8, 0.25 * before]);
            let face = unit([0.3 * (sway - 0.5), 0.3, before]);
            let card = Card { a: p, to, face, long: self.leaf * (0.45 + 0.3 * size), tone, light: 0.85 + 0.25 * light };
            if !self.s.on_chevron(add(p, mul(to, card.long))) {
                self.cards.push(card);
            }
        }
        if pts.len() > 6 {
            self.stems.push(Stem { pts, girth: 0.35 * self.girth });
        }
    }
    /// All of it: runners and what climbs, at each foot of the gate and at the DHD, more on one side of the world's gate than on the other.
    fn all(&mut self, much: f64) {
        let first = if self.r.share() < 0.5 { 1.0 } else { -1.0 };
        let many = |n: f64| base::sums::round(n * much) as usize;
        for (foot, share) in [([2.5 * first, 0.0], 1.0), ([-2.5 * first, 0.0], if much > 0.8 { 0.85 } else { 0.4 })] {
            for k in 0..many(12.0 * share).max(1) {
                // (Up its edge, from just beside it.)
                let [a, off, long, z]: [f64; 4] = std::array::from_fn(|_| self.r.share());
                let a = 2.0 * PI * a;
                let at = [foot[0] + (0.15 + 1.1 * off) * cos(a), 0.0, foot[1] + (0.15 + 1.1 * off) * sin(a)];
                let goal = [foot[0] + 0.1 * foot[0].signum(), 0.1, 0.36 * (z - 0.5)];
                let long = lerp(1.3, 11.5, much * much) * share * (0.45 + 0.55 * long) * if k == 0 { 1.15 } else { 1.0 };
                self.grow(Shoot { at: self.ground(at), way: sub(goal, at), long: long + off, goal: Some(goal), from: 0 });
            }
            for _ in 0..many(22.0 * share) {
                self.runner(foot, lerp(0.7, 1.9, much), 0.25);
            }
        }
        // (Under the opening, from one foot to the other: what the horizon cuts.)
        for _ in 0..many(9.0) {
            let [side, z, turn]: [f64; 3] = std::array::from_fn(|_| self.r.share());
            let (from, a) = (if side < 0.5 { -1.6 } else { 1.6 }, 1.2 * (turn - 0.5));
            let at = self.ground([from, 0.0, 1.1 * (z - 0.6)]);
            self.grow(Shoot { at, way: [-from.signum() * cos(a), 0.0, sin(a)], long: lerp(0.6, 2.6, much), goal: None, from: 0 });
        }
        let d = self.s.dhd;
        for _ in 0..many(7.0) {
            let [a, off, long]: [f64; 3] = std::array::from_fn(|_| self.r.share());
            // (From behind it and its sides: where one stands to dial is kept clear.)
            let a = PI + 2.1 * (2.0 * a - 1.0) + d.turn;
            let at = self.ground([d.x + (0.55 + 0.5 * off) * sin(a), 0.0, d.z + (0.45 + 0.5 * off) * cos(a)]);
            let goal = [d.x + 0.3 * sin(a), d.y + 0.25, d.z + 0.25 * cos(a)];
            self.grow(Shoot { at, way: sub(goal, at), long: 0.5 + off + lerp(0.15, 0.9, much) * (0.5 + 0.5 * long), goal: Some(goal), from: 0 });
        }
        for _ in 0..many(9.0) {
            self.runner([d.x - 0.3 * sin(d.turn), d.z - 0.35 * cos(d.turn)], 0.9, 0.8);
        }
        let perches = std::mem::take(&mut self.perches);
        let mut hung: Vec<V3> = Vec::new();
        for _ in 0..if perches.is_empty() { 0 } else { many(60.0) } {
            let at = perches[(self.r.share() * perches.len() as f64) as usize % perches.len()];
            // (Not one on another.)
            if hung.iter().any(|h| (h[0] - at[0]).abs() < 0.11 && (h[2] - at[2]).abs() < 0.2) {
                continue;
            }
            hung.push(at);
            let long = 0.35 + 1.5 * much * self.r.share();
            self.hang(at, long);
        }
    }
    fn ground(&self, [x, _, z]: V3) -> V3 {
        [x, self.s.land.at(x, z) + 0.01, z]
    }
    /// One that stays on the ground: from about a foot outwards, behind the most (`behind`: how far back they are pushed, m).
    fn runner(&mut self, foot: [f64; 2], long: f64, behind: f64) {
        let [a, off, l]: [f64; 3] = std::array::from_fn(|_| self.r.share());
        let a = 2.0 * PI * a;
        let at = self.ground([foot[0] + 0.7 * off * cos(a), 0.0, foot[1] + 0.7 * off * sin(a) - behind * off]);
        self.grow(Shoot { at, way: [cos(a), 0.0, sin(a) - 0.4], long: long * (0.5 + l), goal: None, from: 1 });
    }
    /// Laid as corners at a level: fewer and bigger cards the farther it is seen from, its stems the thickest alone, then none.
    fn laid(&self, c: &Climber, level: usize) -> Mesh {
        let mut m = Mesh { out: Vec::new() };
        let (each, bigger) = [(1, 1.0), (2, 1.32), (4, 1.8)][level];
        for s in self.stems.iter().filter(|s| level == 0 || (level == 1 && s.girth > 0.5 * self.girth)) {
            let step = 3 + 2 * level;
            let mut pts: Vec<V3> = s.pts.iter().step_by(step).copied().collect();
            if let (false, Some(end)) = ((s.pts.len() - 1).is_multiple_of(step), s.pts.last()) {
                pts.push(*end);
            }
            let n = (pts.len() - 1).max(1) as f64;
            let radii: Vec<f64> = (0..pts.len()).map(|i| s.girth * lerp(1.0, 0.35, i as f64 / n)).collect();
            rope(&mut m, &Rope { pts: &pts, radii: &radii, sides: 3 - u32::from(level > 1), flat: 1.0, twist: 0.0, aside: None }, c.wood, mat::ROPE + 0.449);
        }
        for q in self.cards.iter().step_by(each) {
            let col = mul(add(mul(c.cols[0], q.tone), mul(c.cols[1], 1.0 - q.tone)), q.light);
            let (long, from) = (q.long * bigger, m.out.len());
            card(&mut m, [q.a, add(q.a, mul(q.to, long))], HALF * long, q.face, col, mat::CREEPER + 0.449, |_| unit(add(q.face, [0.0, 0.3, 0.0])));
            for corner in m.out[from..].chunks_exact_mut(STRIDE) {
                corner[10] += 2.0 * f64::from(c.leaf as u8);
            }
        }
        m
    }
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
                let u = on[a] / (on[a] - on[b]);
                left.push(corner[a].iter().zip(corner[b]).map(|(a, b)| lerp(*a, *b, u)).collect());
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

/// A world's plant at its gate, as its numbers grow it: whole; and as the gate's first opening leaves it.
pub fn crept(seed: u32, c: &Creep, at: &Where<'_>) -> [Made; 2] {
    let big = c.its.leaf == Leaf::Sail;
    let s = Stood { land: at.land, gate: at.gate, dhd: at.dhd };
    // (A big leaf's young ones, as they are on what they have not long climbed.)
    let leaf = if big { (0.42 * c.its.long).clamp(0.16, 0.3) } else { (0.72 * c.its.long).clamp(0.24, 0.34) };
    let mut g = Growing { s, r: Stream::new(seed, GROWN), leaf, girth: c.its.girth.clamp(0.009, 0.02), stems: Vec::new(), cards: Vec::new(), held: Default::default(), perches: Vec::new() };
    g.all(clamp(c.much));
    let whole: [Mesh; 3] = std::array::from_fn(|level| g.laid(&c.its, level));
    let left: [Mesh; 3] = std::array::from_fn(|level| cut(&whole[level], |p| spared(p, at)));
    [whole, left].map(|levels| made(levels, c.its.wood))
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

    fn grown(much: f64) -> [Made; 2] {
        let its = Climber {
            form: Form::Ivy, seed: 7, girth: 0.02, many: 4.0, high: 0.8, long: 0.42, cover: 0.8, load: 1.0, leaf: Leaf::Lobed, section: Section::Round, hand: 1.0, falls: false,
            cols: [[0.2, 0.35, 0.12], [0.12, 0.25, 0.08]], wood: [0.4, 0.33, 0.27],
        };
        let land = Land { high: vec![0.0; Land::SIZE[0] * Land::SIZE[1]] };
        crept(3000, &Creep { its, much }, &Where { land: &land, gate: 2.135, dhd: crate::dhd::told::place_at(0.0), splash: [6.0, 2.3] })
    }
    fn corners(m: &Made) -> impl Iterator<Item = V3> {
        m.tree.full.chunks_exact(STRIDE).map(|c| [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])])
    }
    /// Half the worlds that could have it have none, one in twenty is overgrown.
    #[test]
    fn so_many_gates_wear_so_much() {
        let of = |f: &dyn Fn(f64) -> bool| (0..4000).filter(|s| f(much_of(*s))).count();
        let (bare, little, over) = (of(&|m| m == 0.0), of(&|m| m > 0.0 && m < 0.4), of(&|m| m > 0.85));
        assert!((1850..2150).contains(&bare) && (1080..1320).contains(&little) && (140..260).contains(&over), "{bare} {little} {over}");
    }
    /// The more of it the higher it goes, a little of it a metre or two, all of it over the gate; the same each time; within its triangles.
    #[test]
    fn it_climbs_as_far_as_there_is_much_of_it() {
        let tops = [0.25, 0.6, 1.0].map(|much| {
            let [m, _] = grown(much);
            let count = [&m.tree.full, &m.tree.mid, &m.tree.far].map(|l| l.len() / STRIDE / 3);
            println!("much {much}: {:.2} m high, {count:?} triangles", m.tall);
            assert!(count[0] < 60_000 && count[1] < count[0] && count[2] < count[1], "{count:?}");
            m.tall
        });
        assert!(tops[0] > 0.5 && tops[0] < 3.0 && tops[2] > 4.8 && tops[0] < tops[1], "{tops:?}");
        assert!(grown(0.6)[0].tree.full == grown(0.6)[0].tree.full);
    }
    /// Once the gate has opened nothing of it is left at the horizon nor in the splash's way; whole, some was.
    #[test]
    fn the_gate_s_first_opening_cuts_it() {
        let [whole, left] = grown(1.0);
        let within = |p: &V3| length([p[0], p[1] - 2.135]) < 2.2 && p[2] > -0.008 && p[2] < 5.9;
        assert!(corners(&whole).filter(within).count() > 100);
        assert_eq!(corners(&left).filter(within).count(), 0);
        assert!(left.tree.full.len() * 2 > whole.tree.full.len());
    }
}
