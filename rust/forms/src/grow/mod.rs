// A tree grown from its seed and its species' numbers: its skeleton alone, joint by joint, as today's game grows it (SEEDED_TREES_PLAN; Palubicki's way, 2009,
// for a crown). Every sum in today's order: a tree is a long chain of small choices, and one last place may tip one.
use std::f64::consts::PI;

use base::sums::{exp, length, power, sin};
use serde::Serialize;

use crate::species::Genes;

pub mod aged;
pub mod breaks;
mod crown;
pub mod one;
mod order;
mod plume;
pub mod sag;
mod spire;

pub use crown::shrub;

/// A turn as today's writes it: a little short of one, and kept so, or no tree would be today's.
#[allow(clippy::approx_constant)]
pub(crate) const ROUND: f64 = 6.28;

pub type V3 = [f64; 3];
pub fn add(a: V3, b: V3) -> V3 {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn mul(a: V3, k: f64) -> V3 {
    [a[0] * k, a[1] * k, a[2] * k]
}
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
/// (By one over its length, as today's: not the same last place as dividing.)
pub fn unit(a: V3) -> V3 {
    let long = length(a);
    mul(a, 1.0 / if long == 0.0 { 1.0 } else { long })
}
pub fn rot(v: V3, axis: V3, a: f64) -> V3 {
    let (c, s) = (base::sums::cos(a), sin(a));
    add(add(mul(v, c), mul(cross(axis, v), s)), mul(axis, dot(axis, v) * (1.0 - c)))
}
/// One of the two ways across a line: level where it can be.
pub(crate) fn aside(way: V3, upright: f64) -> V3 {
    unit(cross(way, if way[1].abs() < upright { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }))
}
/// What is 0 counts as 1.
pub(crate) fn or_one(x: f64) -> f64 {
    if x == 0.0 { 1.0 } else { x }
}

/// None: `-1`, as today's.
pub type At = i32;
/// A place where its wood bends, forks or ends: where, how thick, its parent, the next on its own line, the shoots that leave there; how many joints on to
/// its farthest end; dead wood, no leaf on it; broken off there; a tuft of leaves at its end, so big against the biggest.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Joint {
    pub p: V3,
    pub r: f64,
    pub parent: At,
    pub main: At,
    pub sides: Vec<At>,
    pub order: u32,
    pub far: u32,
    pub bare: bool,
    pub broke: bool,
    pub head: f64,
}
/// How high its props stand, how high its plank roots climb, m.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Props {
    pub stilts: f64,
    pub planks: f64,
}
/// A trunk that lies: where its foot is, and the way it goes from there.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Lies {
    pub at: V3,
    pub up: V3,
}
/// A tree's wood. `slim`: its trunk's radius as other trees' go, where it is swollen; `twigs`: from this order on its shoots are twigs, hung with needles;
/// `cuts`: where its thick wood is broken; `perch`: where a young tree may have taken root on a dead one; `end`: the far end of what lies of it; how high it
/// stands, its crown's foot, m. For its check: how much of its room it fills, its shoots' ends, how far its crown leans off its foot and how wide it is (shares
/// of what was asked), the emptiest of its crown's three middle fifths against its share, its boughs that turn back on themselves (a share).
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Skeleton {
    pub joints: Vec<Joint>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub slim: Option<f64>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub props: Option<Props>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub twigs: Option<u32>,
    #[serde(skip_serializing_if = "Vec::is_empty")]
    pub cuts: Vec<breaks::Cut>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub lies: Option<Lies>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub perch: Option<V3>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub end: Option<V3>,
    pub top: f64,
    pub base: f64,
    pub full: f64,
    pub ends: f64,
    pub off: f64,
    pub reach: f64,
    pub emptiest: f64,
    pub back: f64,
}

/// How far out its crown's outline reaches at `t` up it (0 to 1), a share of half its width.
pub fn outline_at(g: &Genes, t: f64) -> f64 {
    let low = t < g.widest;
    let u = if low { (g.widest - t) / 0.05f64.max(g.widest) } else { (t - g.widest) / 0.05f64.max(1.0 - g.widest) };
    let egg = power(0.02f64.max(1.0 - power(u, if low { g.under } else { g.over })), 0.6);
    if g.flat == 0.0 { egg } else { egg * (1.0 - g.flat) + (0.12 + 0.88 * power(t, 1.0 + 1.6 * g.flat)) * g.flat }
}

/// A joint as it grows.
pub(crate) struct Node {
    pub p: V3,
    pub way: V3,
    pub parent: At,
    pub order: u32,
    pub main: At,
    pub sides: Vec<At>,
    pub tip: bool,
    pub buds: Vec<Option<V3>>,
    pub born: i32,
    pub dead: bool,
    pub q: f64,
    pub lit: f64,
    pub ends: f64,
}
pub(crate) fn joint(n: &mut Vec<Node>, p: V3, way: V3, parent: At, order: u32, born: i32) -> usize {
    n.push(Node { p, way, parent, order, born, main: -1, sides: Vec::new(), tip: true, buds: Vec::new(), dead: false, q: 0.0, lit: 0.0, ends: 0.0 });
    n.len() - 1
}

/// Its lines eased (old wood fills its bends): each joint's way the mean of its neighbours' on its own line, then laid again from its foot.
fn eased(living: &[&Node], all: &[Node], joints: &mut [Joint]) {
    let ways: Vec<V3> = living.iter().enumerate().map(|(i, n)| if i == 0 { [0.0, 1.0, 0.0] } else { sub(n.p, all[n.parent as usize].p) }).collect();
    let line = |i: usize, back: bool| -> At {
        let j = &joints[i];
        if !back {
            return j.main;
        }
        if j.parent >= 0 && joints[j.parent as usize].main == i as At { j.parent } else { -1 }
    };
    let gentle: Vec<V3> = (0..ways.len())
        .map(|i| {
            let mut sum = ways[i];
            for back in [true, false] {
                let mut j = i;
                // (Far along its line: a limb is one curve, not a chain of straight lengths.)
                for k in [0.95, 0.8, 0.6, 0.4, 0.2] {
                    let next = line(j, back);
                    if next < 1 {
                        break;
                    }
                    j = next as usize;
                    sum = add(sum, mul(ways[j], k));
                }
            }
            mul(unit(sum), length(ways[i]))
        })
        .collect();
    for i in 1..joints.len() {
        joints[i].p = add(joints[joints[i].parent as usize].p, gentle[i]);
    }
}
/// Their thickness by what each bears (the pipe model), its foot as its species' is; a swollen trunk fullest half way up.
fn thick(joints: &mut [Joint], g: &Genes, top: f64, base: f64) {
    const PIPE: f64 = 2.35;
    for i in (0..joints.len()).rev() {
        let j = &mut joints[i];
        j.r = if j.main < 0 && j.sides.is_empty() { 1.0 } else { power(j.r, 1.0 / PIPE) };
        let (parent, r, far) = (j.parent, j.r, j.far);
        if parent >= 0 {
            let on = &mut joints[parent as usize];
            on.r += power(r, PIPE);
            on.far = on.far.max(far + 1);
        }
    }
    let k = (g.foot * power(1.1f64.min(top / g.tall), 1.5)) / joints[0].r;
    for j in joints.iter_mut() {
        let low = j.order == 0 && j.p[1] < base;
        j.r = 0.006f64.max(j.r * k * if low { 0.82 + 0.18 * power(1.0 - j.p[1] / base, 1.5) } else { 0.82 });
    }
    if g.bottle > 0.0 {
        for j in joints.iter_mut() {
            let u = j.p[1] / 0.5f64.max(base);
            if j.order == 0 && u <= 1.0 {
                let shape = if u < 0.62 { 0.9 + 0.12 * sin((PI * u) / 0.62) } else { 0.9 - 0.42 * power((u - 0.62) / 0.38, 1.6) };
                j.r = g.foot * (1.0 + 5.2 * g.bottle) * shape;
            } else {
                j.r *= 1.0 + 2.4 * g.bottle * exp(-0f64.max(j.p[1] - base) / (0.09 * g.tall)) * exp(-0f64.max(f64::from(j.order) - 1.0));
            }
        }
    }
}
/// Some joints as they grew, each as it is kept, `places` where each of all of them is among these.
fn laid(living: &[&Node], places: &[At]) -> Vec<Joint> {
    let place = |i: At| if i < 0 { -1 } else { places[i as usize] };
    let kept = |n: &&Node| Joint {
        p: n.p,
        r: 0.0,
        parent: place(n.parent),
        main: place(n.main),
        sides: n.sides.iter().map(|s| place(*s)).collect(),
        order: n.order,
        far: 0,
        bare: false,
        broke: false,
        head: 0.0,
    };
    living.iter().map(kept).collect()
}
/// Its living joints alone, eased, thick, with what its check reads.
pub(crate) fn finished(all: &[Node], g: &Genes, full: f64) -> Skeleton {
    let mut places = vec![-1 as At; all.len()];
    let living: Vec<&Node> = all.iter().filter(|n| !n.dead).collect();
    let mut next = 0;
    for (i, n) in all.iter().enumerate() {
        if !n.dead {
            (places[i], next) = (next, next + 1);
        }
    }
    let mut joints = laid(&living, &places);
    eased(&living, all, &mut joints);
    let top = joints.iter().fold(0f64, |s, j| s.max(j.p[1]));
    let base = g.tall * g.base;
    thick(&mut joints, g, top, base);

    let (mut ends, mut x, mut z, mut reach, mut back, mut boughs) = (0.0, 0.0, 0.0, 0f64, 0.0, 0.0);
    let mut fifths = [0.0; 5];
    for (at, j) in joints.iter().enumerate() {
        if j.main >= 0 {
            continue;
        }
        ends += 1.0;
        x += j.p[0];
        z += j.p[2];
        let d = length([j.p[0], j.p[2]]);
        reach = reach.max(d);
        let fifth = ((5.0 * (j.p[1] - base)) / (top - base)).floor();
        if !fifth.is_nan() {
            fifths[fifth.clamp(0.0, 4.0) as usize] += 1.0;
        }
        // (A bough's line that ends nearer its stem than half its length out: turned back.)
        let (mut i, mut long) = (at, 0);
        while joints[i].parent >= 0 && joints[joints[i].parent as usize].main == i as At {
            (i, long) = (joints[i].parent as usize, long + 1);
        }
        if j.order == 1 && long > 4 {
            boughs += 1.0;
            if d < length([joints[i].p[0], joints[i].p[2]]) {
                back += 1.0;
            }
        }
    }
    let asked: [f64; 5] = std::array::from_fn(|f| power(outline_at(g, (f as f64 + 0.5) / 5.0), 2.0) + 0.05);
    let sum = asked.iter().fold(0.0, |s, a| s + a);
    let emptiest = (1..4).map(|f| fifths[f] / or_one(ends) / (asked[f] / sum)).fold(f64::INFINITY, f64::min);
    let props = (g.stilts > 0.0 || g.planks > 0.0).then(|| Props { stilts: g.stilts * base.min(5.0), planks: g.planks * (0.22 * g.tall).min(0.8 * base).min(7.5) });
    Skeleton {
        joints,
        slim: (g.bottle > 0.0).then_some(g.foot),
        props,
        twigs: None,
        cuts: Vec::new(),
        lies: None,
        perch: None,
        end: None,
        top,
        base,
        full,
        ends,
        off: length([x, z]) / or_one(ends) / (g.wide / 2.0),
        reach: reach / (g.wide / 2.0),
        emptiest,
        back: back / or_one(boughs),
    }
}

/// Whether a grown crown may stand: enough shoots, its room filled, no hole in it, upright on its foot, its height and width, its boughs not turned back.
pub(crate) fn stands(t: &Skeleton, g: &Genes) -> bool {
    let crown = t.ends < 40.0 || if t.full < 0.45 { true } else { t.emptiest < 0.12 } || t.off > 0.45;
    let size = t.top < 0.8 * g.tall || t.top > 1.25 * g.tall || t.reach < 0.6;
    // (Read from the middle of its foot: of several trunks, each leaning out, the inner boughs always point to it.)
    let boughs = (t.back > 0.3 && g.stems < 2) || (g.stems > 1 && t.joints[0].sides.is_empty());
    !(crown || size || boughs)
}
