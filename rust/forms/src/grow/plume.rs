// Trees whose leaves stand in one tuft at the end of a stem: a palm, a tree fern (one stem, or several from a foot, never a bough), and the forked ones, a
// tuft at the end of each fork (a dragon tree, a screw pine). Their skeletons: their leaves are fronds.
use base::stream::Stream;
use base::sums::{cos, exp, power, round, sin};

use super::{At, Joint, Node, ROUND, Skeleton, V3, add, aside, cross, finished, joint, mul, unit};
use crate::builds::{Forked, Plume};
use crate::species::Genes;

/// A palm: its stem as thick all along, its tuft on top; its other stems, if it has some, shorter, each leaning its own way.
pub(crate) fn grow_plume(seed: u32, g: &Genes, s: &Plume) -> Skeleton {
    let mut r = Stream::new(seed, 7);
    let mut joints: Vec<Joint> = Vec::new();
    let a0 = r.share() * ROUND;
    let stems = g.stems.max(1);
    let push = |joints: &mut Vec<Joint>, p: V3, thick: f64, parent: At, main: bool| {
        joints.push(Joint { p, r: thick, parent, main: -1, sides: Vec::new(), order: 0, far: 0, bare: false, broke: false, head: 0.0 });
        let i = (joints.len() - 1) as At;
        if parent >= 0 {
            if main {
                joints[parent as usize].main = i;
            } else {
                joints[parent as usize].sides.push(i);
            }
        }
        i
    };
    let root = push(&mut joints, [0.0; 3], g.foot * (1.0 + s.swell), -1, true);
    let many = f64::from(stems);
    for k in 0..stems {
        let other = k > 0;
        let high = g.tall * if other { 0.45 + 0.45 * r.share() } else { 1.0 };
        let lean = if other { 0.1 + 0.14 * r.share() } else { s.lean } * high;
        let a = a0 + if other { (ROUND * (f64::from(k) + 0.5 * r.share())) / many } else { 0.0 };
        let n = 2f64.max(round(high / 0.55));
        let wave = 0.03 * high * (r.share() - 0.5);
        let mut at = root;
        let mut j = 1.0;
        while j <= n {
            // (Out from its foot, then up to the light: the more upright the higher.)
            let u = j / n;
            let x = lean * sin(u * 1.5) + if stems > 1 { 0.25 * g.foot + 0.12 * 1f64.min(3.0 * u) } else { 0.0 };
            let side = wave * sin(3.1 * u);
            let thick = g.foot * (1.0 + s.swell * exp(-u * 7.0)) * (1.0 - 0.18 * u) * if other { 0.85 } else { 1.0 };
            at = push(&mut joints, [cos(a) * x - sin(a) * side, high * u, sin(a) * x + cos(a) * side], thick, at, j > 1.0 || !other);
            j += 1.0;
        }
        joints[at as usize].head = if other { 0.85 } else { 1.0 };
    }
    for i in (1..joints.len()).rev() {
        let (parent, far) = (joints[i].parent as usize, joints[i].far);
        joints[parent].far = joints[parent].far.max(far + 1);
    }
    let top = joints.iter().fold(0f64, |m, j| m.max(j.p[1]));
    Skeleton {
        joints,
        slim: None,
        props: None,
        twigs: None,
        cuts: Vec::new(),
        lies: None,
        perch: None,
        end: None,
        top,
        base: g.tall,
        full: 1.0,
        ends: many,
        off: 0.0,
        reach: 1.0,
        emptiest: 1.0,
        back: 0.0,
    }
}

struct Forking<'a> {
    g: &'a Genes,
    s: &'a Forked,
    r: Stream,
    n: Vec<Node>,
    heads: Vec<usize>,
    lengths: Vec<f64>,
    /// What its forks add up to, so that its top comes where it is asked.
    left: f64,
}
impl Forking<'_> {
    fn line(&mut self, from: usize, way: V3, long: f64, order: u32, main: bool, bend: f64) -> (usize, V3) {
        let n = 1f64.max(round(long / 0.5));
        let (mut at, mut w) = (from, way);
        let mut k = 0.0;
        while k < n {
            let crook = self.g.crook;
            w = unit(add(w, [(self.r.share() - 0.5) * 0.18 + crook * cos(bend), 0.1, (self.r.share() - 0.5) * 0.18 + crook * sin(bend)]));
            let p = add(self.n[at].p, mul(w, long / n));
            let i = joint(&mut self.n, p, w, at as At, order, 0);
            if k > 0.0 || main {
                self.n[at].main = i as At;
            } else {
                self.n[at].sides.push(i as At);
            }
            at = i;
            k += 1.0;
        }
        (at, w)
    }
    fn fork(&mut self, from: usize, way: V3, level: usize, order: u32) {
        let s = *self.s;
        // (Not every end divides each time: the older the more uneven.)
        if level as f64 >= s.forks || (level > 1 && self.r.share() < 0.14) {
            self.heads.push(from);
            return;
        }
        let many = s.split + if self.r.share() < 0.3 { 1.0 } else { 0.0 };
        let a = self.r.share() * ROUND;
        let u = aside(way, 0.95);
        let v = cross(way, u);
        let open = s.spread * (0.8 + 0.4 * self.r.share()) * if level > 0 { 0.85 } else { 1.0 };
        let mut k = 0.0;
        while k < many {
            let b = a + (ROUND * k) / many;
            let out = unit(add(mul(way, cos(open)), mul(add(mul(u, cos(b)), mul(v, sin(b))), sin(open))));
            let own = if k > 0.0 { order + 1 } else { order };
            let long = self.left * self.lengths[level] * (0.85 + 0.3 * self.r.share());
            let (end, w) = self.line(from, out, long, own, k == 0.0, b);
            self.fork(end, w, level + 1, own);
            k += 1.0;
        }
    }
}
pub(crate) fn grow_forked(seed: u32, g: &Genes, s: &Forked) -> Skeleton {
    let lengths: Vec<f64> = (0..s.forks as usize).map(|k| power(s.shorter, k as f64)).collect();
    let all = lengths.iter().fold(0.0, |a, b| a + b);
    let bare = if s.forks > 0.0 { g.tall * s.first } else { g.tall };
    let left = (g.tall - bare) / (if all == 0.0 { 1.0 } else { all } * 0.86);
    let mut n = Vec::new();
    let root = joint(&mut n, [0.0; 3], [0.0, 1.0, 0.0], -1, 0, 0);
    let mut f = Forking { g, s, r: Stream::new(seed, 7), n, heads: Vec::new(), lengths, left };
    let bend = f.r.share() * ROUND;
    let (top, way) = f.line(root, [0.0, 1.0, 0.0], 0.3f64.max(bare), 0, true, bend);
    f.fork(top, way, 0, 0);
    // (`finished` keeps the joints' order: none is dead.)
    let mut t = finished(&f.n, g, 1.0);
    for i in f.heads {
        t.joints[i].head = 1.0;
    }
    t
}
/// Whether one may stand: it has leaves, and its height.
pub(crate) fn plume_stands(t: &Skeleton, g: &Genes) -> bool {
    !(!t.joints.iter().any(|j| j.head != 0.0) || t.top < 0.7 * g.tall || t.top > 1.35 * g.tall)
}
