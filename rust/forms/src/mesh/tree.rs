// The tree of a skeleton, in full, at its middle level and at its far one: its wood, then its leaves within the triangles its age may have, its bounds and its crown.
use std::collections::HashMap;
use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{cos, length, power, round, sin};

use super::fronds::fronds;
use super::lay::{Laid, Seg, lay_wood};
use super::leaves::{Leafing, card_for, spray_of};
use super::wood::Wood;
use super::{Level, Mesh, STRIDE, limb, mat};
use crate::age::Age;
use crate::climbers::lay::{SHARE, lay as climb};
use crate::grow::aged::whole;
use crate::grow::one::grown_in;
use crate::grow::{Lies, ROUND, Skeleton, V3, add, cross, mul, sub, unit};
use crate::species::{Build, Matter, Whole};

/// The most triangles a tree may have, whatever grew: young, half-grown, grown, old, ancient, dead, ancient dead, in full, at its middle level and at its
/// far one, the last before its pictures (docs/plant-maker-plan/26). Held to by
/// its making: its wood, coarser until it fits its share, then as many leaves as are left, each bigger for those missing. Its roots' ends (`root_ends`), 70
/// and 40 at the most, are over them.
pub const LIMITS: [[f64; 3]; 7] = [
    [3600.0, 1300.0, 500.0],
    [7200.0, 2500.0, 950.0],
    [12000.0, 4000.0, 1500.0],
    [15000.0, 5000.0, 1900.0],
    [15000.0, 5000.0, 1900.0],
    [5000.0, 1800.0, 700.0],
    [7000.0, 2400.0, 900.0],
];
const WOOD_SHARE: f64 = 0.34;

/// A tree: its corners in full, at its middle level and at its far one (`STRIDE` numbers each), its crown's middle and half-size (for the shade inside it), the sphere round
/// all of it; its leaf's and its bark's numbers, as the trees' shader reads them (its bark's colour apart); `ends`: how many corners of each level, its first,
/// are its roots' ends, which none of its bounds counts.
pub struct Tree {
    pub full: Vec<f32>,
    pub mid: Vec<f32>,
    pub far: Vec<f32>,
    pub ends: [usize; 3],
    pub bark: V3,
    pub crown: V3,
    pub crown_size: V3,
    pub centre: V3,
    pub radius: f64,
    pub leaf: [f64; 12],
    pub barks: [f64; 12],
}
/// A tree and what became of it: how many tries it took; how high it stands, m; how thick its trunk is at its foot (its radius, m: its first joint's,
/// roots aside); `feet`: each post that stops a walker, x, z and its radius, m, where that is not its one trunk at its middle (a bamboo's clump, each culm of
/// a grove; empty for every other); where a young tree may grow on it, a dead one broken or fallen; the far end of what lies of it.
pub struct Made {
    pub tree: Tree,
    pub tries: u32,
    pub tall: f64,
    pub foot: f64,
    pub feet: Vec<[f64; 3]>,
    pub perch: Option<V3>,
    pub end: Option<V3>,
}
/// One tree of a species, by its own number, at an age: grown, then meshed.
pub fn made(species: &Whole, tree: u32, age: Age) -> Made {
    made_in(species, tree, age, 0.0)
}
/// The same on a world of so much gravity (g), as the game makes it: its boughs sag (`grow::sag`); none at 0, as today's. A column cactus, a bamboo
/// is its own maker's, nothing grown (`flora::ribbed`, `flora::culms`).
pub fn made_in(species: &Whole, tree: u32, age: Age, gravity: f64) -> Made {
    match species.build {
        Build::Ribbed { ribbed } => return crate::flora::ribbed::made(species, &ribbed, tree, age),
        Build::Culms { culms } => return crate::flora::culms::made(species, &culms, tree, age),
        _ => {}
    }
    let g = grown_in(species, tree, age, gravity);
    let salt = f64::from(species.seed) * 31.0 + f64::from(tree);
    let t = &g.tree;
    Made { tree: tree_from(t, &species.at(age).matter, salt, age), tries: g.tries, tall: t.top, foot: t.joints[0].r, feet: Vec::new(), perch: t.perch, end: t.end }
}

/// Its roots, flaring into the ground; a fallen one's torn out with it, more of them, broken short, round its upturned foot, never thinner than `least`.
/// Which way each runs and how far, for a standing one's ends.
fn roots(segs: &mut Vec<Seg>, r0: f64, r: &mut Stream, lies: Option<(Lies, f64)>) -> Vec<[f64; 2]> {
    let mut run = Vec::new();
    let (many, up) = (if lies.is_some() { 10 } else { 5 }, lies.map_or([0.0, 1.0, 0.0], |l| l.0.up));
    let e1 = unit(cross(up, if up[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }));
    let e2 = cross(up, e1);
    let thick = |k: f64| lies.map_or(0.0, |l| l.1).max(r0 * (0.46 - if lies.is_some() { 0.06 } else { 0.075 } * k));
    let put = |p: V3| lies.map_or(p, |l| add(l.0.at, add(add(mul(e1, p[0]), mul(up, p[1])), mul(e2, p[2]))));
    for i in 0..many {
        let a = (f64::from(i) / f64::from(many)) * ROUND + r.share() * 0.8;
        let out = [cos(a), 0.0, sin(a)];
        let far = r0 * (1.7 + if lies.is_some() { 1.5 } else { 0.5 } * r.share());
        let at = |k: f64| {
            let u = k / 4.0;
            let high = if lies.is_some() { 0.4 * (1.0 - u) + 0.25 * u * cos(5.0 * a) } else { 1.4 * power(1.0 - u, 1.5) };
            add(mul(out, r0 * 0.3 + (far - r0 * 0.3) * u), [0.0, r0 * high - if lies.is_some() { 0.0 } else { 0.12 * u }, 0.0])
        };
        for k in 0..4 {
            let k = f64::from(k);
            segs.push(Seg { chain: 9000 + i, a: put(at(k)), b: put(at(k + 1.0)), ra: thick(k), rb: thick(k + 1.0) });
        }
        if lies.is_none() {
            run.push([a, far]);
        }
    }
    run
}
/// How a standing tree's roots go on into the ground: from each one's very end, as thick, nearly straight down, drawn to a point as deep as it lies far out, so
/// that it meets the ground on a steep slope too, where a root's end was seen in the air (ticket 108). All under level ground, where nothing of it is seen.
/// (One straight taper: with a knee in it, the knee came out of a steep slope beside the root. Its first ring is within the root's round end.)
/// Laid apart from its wood, whose triangles, and the leaves that have the rest, stay as they are.
fn root_ends(run: &[[f64; 2]], r0: f64, mid: bool) -> Mesh {
    let mut m = Mesh { out: Vec::new() };
    for [a, far] in run {
        let at = |out: f64, y: f64| [cos(*a) * out, y, sin(*a) * out];
        let (from, tip) = (at(*far, -(0.12f64.max(0.01 + 0.03 * r0))), at(1.15 * far, -0.12 - far));
        limb(&mut m, &[from, tip], &[0.158 * r0, 0.04 * r0], if mid { 4 } else { 7 }, mat::BARK);
    }
    m
}
/// What holds it up where the ground is soft: props arching down from its trunk into the mud (a mangrove's), or planks, walls of wood from high up its trunk
/// far out over the ground (a jungle giant's), more of them on one side, each winding a little.
fn props(m: &mut Mesh, t: &Skeleton, r: &mut Stream, mid: bool) {
    let Some(p) = t.props else { return };
    let (foot, a0) = (t.slim.unwrap_or(t.joints[0].r), r.share() * ROUND);
    // Its trunk's middle so high.
    let at = |y: f64| {
        let mut i = 0;
        while t.joints[i].main >= 0 && t.joints[t.joints[i].main as usize].p[1] < y {
            i = t.joints[i].main as usize;
        }
        [t.joints[i].p[0], y, t.joints[i].p[2]]
    };
    if p.stilts > 0.0 {
        let n = if mid { 6.0 } else { 10.0 };
        let mut k = 0.0;
        while k < n {
            let high = p.stilts * (0.28 + 0.72 * ((k * 0.618) % 1.0));
            let far = 0.35 + high * (0.5 + 0.3 * r.share());
            let a = a0 + (ROUND * k) / n + 0.5 * (r.share() - 0.5);
            let from = at(high);
            let thick = foot * (0.2 + 0.12 * r.share());
            let steps = if mid { 3 } else { 6 };
            let pts: Vec<V3> = (0..=steps)
                .map(|i| {
                    let u = f64::from(i) / f64::from(steps);
                    let x = far * power(u, 0.75) * if from[1] > 0.0 { 1.0 } else { 0.0 };
                    [from[0] + cos(a) * x, high * (1.0 + 0.1 * sin(PI * u) - power(u, 1.9)) - (0.25 + 0.45 * far) * power(u, 6.0), from[2] + sin(a) * x]
                })
                .collect();
            let radii: Vec<f64> = (0..=steps).map(|i| thick + (0.8 * thick - thick) * (f64::from(i) / f64::from(steps))).collect();
            limb(m, &pts, &radii, if mid { 3 } else { 5 }, mat::BARK);
            k += 1.0;
        }
    }
    if p.planks > 0.4 {
        planks(m, (p.planks, foot, &at), a0, r, mid);
    }
}
/// Its plank roots round its trunk, whose middle at a height `at` tells (a trunk stands off its model's middle, or leans: the walls stood round
/// that middle met beside it, two of them a pointed cone, the owner, 2026-12-22).
fn planks(m: &mut Mesh, (planks, foot, at): (f64, f64, &dyn Fn(f64) -> V3), a0: f64, r: &mut Stream, mid: bool) {
    let n = 4.0 + (2.0 * r.share()).floor();
    let mut k = 0.0;
    while k < n {
        // (Deep enough to stand on a slope. A wall: its top edge falls from the trunk in a full hollow curve, a wedge, thick where it meets its
        // trunk, thin at its far end. Not today's, a thin board as high as 7.5 m whose top fell steeply: seen face-on, two of them read as a second
        // spiky trunk (the owner, 2026-12-22: "their trunk's base is doubled and spiky"; "reshape the plank roots in Rust"). Some 4.5 m high at
        // the most, as most jungle giants' are.)
        let big = 0.55 + 0.45 * 0f64.max(cos((ROUND * k) / n)) + 0.2 * (r.share() - 0.5);
        let high = 0.6 * planks * big;
        let far = (0.8 * high + 2.0 * foot) * (0.65 + 0.7 * r.share());
        let (root, tip) = (0.16 * foot, 0.025 + 0.01 * 2f64.min(foot));
        let steps = if mid { 4.0 } else { 8.0 };
        let a = a0 + (ROUND * k) / n + 0.4 * (r.share() - 0.5);
        let wind = 0.9 * (r.share() - 0.5);
        // (top, low, side)
        let edge = |i: f64| -> [V3; 3] {
            let u = i / steps;
            let b = a + wind * u * u;
            let x = 0.6 * foot + (far - 0.6 * foot) * u;
            let (top, low) = (high * power(1.0 - u, 1.7) + 0.12 * (1.0 - u) + 0.02, -0.3 - 0.45 * x);
            let (o, f) = (at(top), at(0.0));
            [[o[0] + cos(b) * x, top, o[2] + sin(b) * x], [f[0] + cos(b) * x, low, f[2] + sin(b) * x], [-sin(b), 0.0, cos(b)]]
        };
        let mut i = 0.0;
        while i < steps {
            let ([p_top, p_low, p_side], [q_top, q_low, q_side]) = (edge(i), edge(i + 1.0));
            let w = |i1: f64| tip + (root - tip) * power(1.0 - i1 / steps, 1.6);
            let put = |v: V3, s: V3, k1: f64| add(v, mul(s, k1));
            let run = unit(sub(q_top, p_top));
            let (run, up, none) = (if run[1] < 0.0 { mul(run, -1.0) } else { run }, [0.0, 1.0, 0.0], [[0.0, 0.0]; 4]);
            for s in [-1.0, 1.0] {
                let (n1, n2) = (mul(p_side, s), mul(q_side, s));
                let face = [put(p_top, p_side, s * w(i)), put(p_low, p_side, 1.5 * s * w(i)), put(q_low, q_side, 1.5 * s * w(i + 1.0)), put(q_top, q_side, s * w(i + 1.0))];
                m.quad(face, none, run, mat::BARK, [n1, n1, n2, n2]);
            }
            let top = [put(p_top, p_side, -w(i)), put(p_top, p_side, w(i)), put(q_top, q_side, w(i + 1.0)), put(q_top, q_side, -w(i + 1.0))];
            m.quad(top, none, run, mat::BARK, [up; 4]);
            i += 1.0;
        }
        k += 1.0;
    }
}

/// A dead tree's loose ends taken away: a break can cut a thin limb off what bore it, and it then hung in the air. Its pieces, each of triangles that share
/// corners, reached from the ground on, each from one its box touches; what is never reached goes.
fn settle(m: &mut Mesh) {
    let (f, t3) = (STRIDE, 3 * STRIDE);
    let n = m.out.len() / t3;
    let mut ids: HashMap<[i64; 3], usize> = HashMap::new();
    let mut up: Vec<usize> = Vec::new();
    fn root(up: &mut [usize], mut i: usize) -> usize {
        while up[i] != i {
            up[i] = up[up[i]];
            i = up[i];
        }
        i
    }
    let mut corner = |up: &mut Vec<usize>, o: usize| {
        let key = [0, 1, 2].map(|k| round(m.out[o + k] * 1e3) as i64);
        *ids.entry(key).or_insert_with(|| {
            up.push(up.len());
            up.len() - 1
        })
    };
    let of: Vec<usize> = (0..n)
        .map(|t| {
            let [a, b, c] = [corner(&mut up, t * t3), corner(&mut up, t * t3 + f), corner(&mut up, t * t3 + 2 * f)];
            let to = root(&mut up, a);
            let from = root(&mut up, b);
            up[from] = to;
            let to = root(&mut up, a);
            let from = root(&mut up, c);
            up[from] = to;
            a
        })
        .collect();
    // (Each piece's box, in the order the pieces first come.)
    let (mut at, mut boxes): (HashMap<usize, usize>, Vec<[f64; 6]>) = (HashMap::new(), Vec::new());
    let mut piece = vec![0; n];
    for (t, a) in of.iter().enumerate() {
        let r = root(&mut up, *a);
        let k = *at.entry(r).or_insert(boxes.len());
        if k == boxes.len() {
            boxes.push([f64::INFINITY, f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY]);
        }
        piece[t] = k;
        for c in 0..3 {
            for q in 0..3 {
                let v = m.out[t * t3 + c * f + q];
                (boxes[k][q], boxes[k][q + 3]) = (boxes[k][q].min(v), boxes[k][q + 3].max(v));
            }
        }
    }
    let mut left: Vec<bool> = boxes.iter().map(|b| !(b[1] < 0.1)).collect();
    let mut reached: Vec<usize> = (0..boxes.len()).filter(|k| !left[*k]).collect();
    while let Some(r) = reached.pop() {
        let a = boxes[r];
        for q in 0..boxes.len() {
            let b = &boxes[q];
            if !left[q] || (0..3).any(|k| b[k] > a[k + 3] + 0.015 || b[k + 3] < a[k] - 0.015) {
                continue;
            }
            left[q] = false;
            reached.push(q);
        }
    }
    if left.contains(&true) {
        m.out = (0..n).filter(|t| !left[piece[*t]]).flat_map(|t| m.out[t * t3..(t + 1) * t3].iter().copied()).collect();
    }
}

/// A tree being meshed: what its levels share.
struct Meshing<'a> {
    t: &'a Skeleton,
    o: &'a Matter,
    seed: f64,
    age: Age,
    /// Its thick wood, worked out once, for all its levels: full first; and how its roots run.
    wood: Option<Option<Wood>>,
    run: Vec<[f64; 2]>,
}
impl Meshing<'_> {
    fn mesh(&mut self, at: usize) -> Mesh {
        let (t, o, mid) = (self.t, self.o, at > 0);
        let limit = LIMITS[self.age as usize][at];
        // Its thin wood, coarser and coarser until it is within its part of the wood's share: at the first try for nearly all. Its thick wood has the rest.
        let share = limit * WOOD_SHARE;
        let long = if t.twigs.is_some() || o.frond.is_some() { 0.0 } else { card_for(t, o) };
        let mut m = Mesh { out: Vec::new() };
        let mut level = Level::new(at);
        let (mut coarse, mut laid, mut thin);
        coarse = if level.far { 2.0 } else { 1.0 };
        loop {
            laid = lay_wood(t, mid, coarse, long);
            thin = laid.tubes.iter().fold(0.0, |s, u| s + 2.0 * (u.pts.len() as f64 - 1.0) * f64::from(u.sides)) + 2.0 * laid.cards.iter().filter(|c| c.bears).count() as f64;
            coarse *= if coarse < 4.0 { 1.25 } else { 1.6 };
            if thin <= if laid.segs.is_empty() { 1.0 } else { 0.62 } * share || !(coarse < 80.0) {
                break;
            }
        }
        self.woody(&mut m, &laid, at, (share - thin).max([180.0, 60.0, 40.0][at]));
        if let Some(c) = &o.climbers {
            climb(&mut m, t, c, (whole(self.seed), self.age), at, limit * SHARE);
        }
        match &o.frond {
            Some(frond) => fronds(&mut m, t, frond, &o.cols, self.seed, &mut level, limit),
            None => {
                let mut leafing = Leafing { t, o, level: &mut level, limit };
                if t.twigs.is_some() { leafing.boughs(&mut m, &laid.cards, self.seed) } else { leafing.leaves(&mut m, &laid.cards, self.seed) }
            }
        }
        if t.joints[0].bare {
            settle(&mut m);
        }
        m
    }
    /// Its trunk, its roots and its boughs, in so many triangles or so for its thick ones.
    fn woody(&mut self, m: &mut Mesh, laid: &Laid, at: usize, most: f64) {
        let t = self.t;
        for tube in &laid.tubes {
            limb(m, &tube.pts, &tube.radii, tube.sides, mat::BARK);
        }
        let seed = whole(self.seed);
        let wood = self.wood.get_or_insert_with(|| {
            let mut segs = laid.segs.clone();
            if !segs.is_empty() {
                self.run = roots(&mut segs, t.joints[0].r, &mut Stream::new(seed, 41), t.lies.map(|l| (l, 1.15 * laid.cell)));
            }
            Wood::of(segs, laid.cell, &t.cuts)
        });
        if let Some(wood) = wood {
            wood.lay(m, at, most);
        }
        if t.lies.is_none() {
            props(m, t, &mut Stream::new(seed, 46), at > 0);
        }
    }
}

/// The tree of a skeleton, at each of its levels. `seed`: the tree's own number, as today's makes it (any size).
pub fn tree_from(t: &Skeleton, o: &Matter, seed: f64, age: Age) -> Tree {
    let mut meshing = Meshing { t, o, seed, age, wood: None, run: Vec::new() };
    let [full, mid, far] = [0, 1, 2].map(|at| meshing.mesh(at));
    let [ends, mid_ends] = [false, true].map(|mid| root_ends(&meshing.run, t.joints[0].r, mid));
    let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
    let (mut all_lo, mut all_hi) = (lo, hi);
    for c in full.out.chunks_exact(STRIDE) {
        let leaf = mat::LEAVES.contains(&(round(c[9]) as u32));
        for k in 0..3 {
            (all_lo[k], all_hi[k]) = (all_lo[k].min(c[k]), all_hi[k].max(c[k]));
            if leaf {
                (lo[k], hi[k]) = (lo[k].min(c[k]), hi[k].max(c[k]));
            }
        }
    }
    // (Its foot at the ground: nothing under it is seen.)
    all_lo[1] = all_lo[1].max(0.0);
    let centre = mul(add(all_lo, all_hi), 0.5);
    // (With what climbs it at its other levels, laid by itself there: a dead tree's ivy passed the full one's ball by a twentieth.)
    let climbs = mid.out.chunks_exact(STRIDE).chain(far.out.chunks_exact(STRIDE)).filter(|c| round(c[9]) >= mat::ROPE);
    let radius = full.out.chunks_exact(STRIDE).chain(climbs).filter(|c| c[1] >= 0.0).fold(0f64, |r, c| r.max(length([c[0] - centre[0], c[1] - centre[1], c[2] - centre[2]])));
    let narrow = |ends: &Mesh, m: &Mesh| ends.out.iter().chain(&m.out).map(|v| *v as f32).collect();
    let leaf = o.frond.as_ref().map_or_else(|| o.leaf.numbers(&spray_of(t, o), card_for(t, o)), |f| f.numbers());
    let (full, mid, far) = (narrow(&ends, &full), narrow(&mid_ends, &mid), narrow(&mid_ends, &far));
    let ends = [&ends, &mid_ends, &mid_ends].map(|m| m.out.len() / STRIDE);
    Tree { full, mid, far, ends, bark: o.bark.col, crown: mul(add(lo, hi), 0.5), crown_size: mul(sub(hi, lo), 0.5), centre, radius, leaf, barks: o.bark.numbers() }
}
