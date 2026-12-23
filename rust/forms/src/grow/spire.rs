// A straight stem in rings of boughs (a spruce, a fir, a larch): each bough so long as its crown's outline asks there, sagging, its end turned up, its twigs
// to both sides.
use base::stream::Stream;
use base::sums::{cos, power, round, sin};

use super::{At, Node, ROUND, Skeleton, V3, add, cross, finished, joint, mul, unit};
use crate::builds::Spire;
use crate::place::lerp;
use crate::species::Genes;

struct Growing<'a> {
    g: &'a Genes,
    s: &'a Spire,
    r: Stream,
    n: Vec<Node>,
    /// The top of its stem so far: which joint, how high.
    at: usize,
    y: f64,
    bent: f64,
}
impl Growing<'_> {
    fn on(&mut self, parent: usize, p: V3, way: V3, order: u32, main: bool) -> usize {
        let i = joint(&mut self.n, p, way, parent as At, order, 0);
        if main {
            self.n[parent].main = i as At;
        } else {
            self.n[parent].sides.push(i as At);
        }
        self.n[parent].tip = false;
        i
    }
    /// A bough from a joint of the stem, `t` up its crown, the way `a` round: so long; its twigs, longest along its middle (a thin one: at its end alone).
    fn bough(&mut self, from: usize, t: f64, a: f64, long: f64, thin: bool) {
        let s = *self.s;
        let up0 = lerp(s.low, s.high, power(t, 0.85)) + 0.16 * (self.r.share() - 0.5);
        let n = round(long / 0.42).clamp(2.0, 7.0);
        let step = long / n;
        let turn = 0.16 * (self.r.share() - 0.5);
        let (mut at, mut p) = (from, self.n[from].p);
        let mut k = 1.0;
        while k <= n {
            let u = k / n;
            let up = up0 - s.sag * long * sin(1f64.min(u * 1.15) * 1.9) * 0.5 + s.tips * power(0f64.max((u - 0.55) / 0.45), 1.5);
            let b = a + turn * k;
            let way = [cos(b) * cos(up), sin(up), sin(b) * cos(up)];
            p = add(p, mul(way, step));
            if p[1] < 0.12 {
                p[1] = 0.12;
            }
            at = self.on(at, p, way, 1, k > 1.0);
            // (The inner ones gone on an old bough, its stalk bare there.)
            let twigs = !(k == n || (thin && k < n - 1.0) || u < 0.16 + 0.25 * s.ragged * self.r.share());
            k += 1.0;
            if !twigs {
                continue;
            }
            let side = unit(cross(way, [0.0, 1.0, 0.0]));
            for way2 in [-1.0, 1.0] {
                if self.r.share() < 0.06 + 0.25 * s.ragged {
                    continue;
                }
                let l = long * lerp(0.46, 0.16, (u - 0.36).abs() / 0.64) * (0.75 + 0.5 * self.r.share());
                let fold = s.hang * (0.75 + 0.4 * self.r.share()) * 1.35;
                let open = 0.95 - 0.25 * u;
                let out = add(mul(way, cos(open)), mul(add(mul(side, way2 * cos(fold)), [0.0, -sin(fold), 0.0]), sin(open)));
                let end = add(p, mul(unit(out), 1.25f64.min(0.16f64.max(l))));
                self.on(at, [end[0], 0.08f64.max(end[1]), end[2]], unit(out), 2, false);
            }
        }
    }
    fn climb(&mut self, to: f64) {
        while self.y < to - 1e-6 {
            let next = to.min(self.y + 0.75);
            let b = self.g.crook * 0.5 * self.g.tall * sin(2.6 * (next / self.g.tall)) * 0.12;
            let p = [cos(self.bent) * b + (self.r.share() - 0.5) * 0.02, next, sin(self.bent) * b + (self.r.share() - 0.5) * 0.02];
            self.at = self.on(self.at, p, [0.0, 1.0, 0.0], 0, true);
            self.y = next;
        }
    }
}

pub(crate) fn grow_spire(seed: u32, g: &Genes, s: &Spire) -> Skeleton {
    let mut r = Stream::new(seed, 7);
    let (half, y0) = (g.wide / 2.0, 0.12f64.max(g.tall * g.base));
    let crown = g.tall - y0;
    // How long a bough is there, `t` up its crown: a little less at its foot, where the light is gone.
    let reach = |t: f64| half * power(1.0 - t, s.taper) * (0.78 + 0.22 * 1f64.min(t / 0.16)) + 0.05 * half;
    let bent = r.share() * ROUND;
    let mut n = Vec::new();
    let at = joint(&mut n, [0.0; 3], [0.0, 1.0, 0.0], -1, 0, 0);
    let mut w = Growing { g, s, r, n, at, y: 0.0, bent };
    w.climb(y0);
    let (mut ring, mut to) = (0.0, y0);
    loop {
        let t = (to - y0) / crown;
        if t > 0.965 || t.is_nan() {
            break;
        }
        w.climb(to);
        let turn = ring * 2.4 + w.r.share() * 0.5;
        let long = reach(t);
        let many = 3f64.max(round(s.many + (w.r.share() - 0.5) * 1.6));
        let mut k = 0.0;
        while k < many {
            if w.r.share() >= (0.04 + 0.3 * s.ragged) * (1.3 - t) {
                let a = turn + (ROUND * (k + 0.3 * (w.r.share() - 0.5))) / many;
                let own = long * (1.0 + (0.2 + 0.5 * s.ragged) * (w.r.share() - 0.5) * 1.4);
                w.bough(w.at, t, a, own, false);
            }
            k += 1.0;
        }
        let gap = s.gap * lerp(1.0, 0.62, t) * (0.85 + 0.3 * w.r.share());
        if t < 0.9 && s.between > 0.0 {
            w.climb(to + gap * 0.5);
            let mut k = 0.0;
            while k < many {
                if w.r.share() < s.between {
                    let a = turn + 0.6 + (ROUND * (k + w.r.share())) / many;
                    let own = long * (0.32 + 0.3 * w.r.share());
                    w.bough(w.at, t, a, own, true);
                }
                k += 1.0;
            }
        }
        to += gap;
        ring += 1.0;
    }
    w.climb(g.tall);
    Skeleton { twigs: Some(2), ..finished(&w.n, g, 1.0) }
}

/// Whether a grown spire may stand: boughs enough, its height, its width.
pub(crate) fn spire_stands(t: &Skeleton, g: &Genes) -> bool {
    !(t.ends < 40.0 || t.top < 0.9 * g.tall || t.top > 1.15 * g.tall || t.reach < 0.6)
}
