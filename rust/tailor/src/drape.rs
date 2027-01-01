//! Cloth falling on somebody: every side of its triangles keeps its length, every two triangles side by side would lie flat, none goes into him nor through itself. By small steps, each held once a step
//! (extended position-based dynamics: Macklin, Mueller and Chentanez, 2016; small steps, 2019; how a flat cloth bends: Bergou and others, 2006).
use std::collections::HashMap;

use crate::body::Far;
use crate::sewn::Sewn;
use crate::v::{P, add_k, cross, dot, length, scale, sub};

const STEP: f32 = 0.001;
struct Side {
    a: u32,
    b: u32,
    long: f32,
    /// How much it gives over a step's square.
    give: f32,
}
struct Bend {
    at: [u32; 4],
    by: [f32; 4],
    /// One over all that holds it.
    all: f32,
}
pub struct Drape<'a> {
    pub at: Vec<P>,
    was: Vec<P>,
    /// One over each place's weight; 0: held.
    light: Vec<f32>,
    sides: Vec<Side>,
    bends: Vec<Bend>,
    /// What it falls on, and how far off it stays.
    on: Vec<(&'a Far, f32)>,
    pub rub: f32,
    /// What it is worn under, and how far under it stays.
    pub under: Option<(&'a Far, f32)>,
    /// What of it is not under it.
    pub free: Vec<bool>,
    /// What of it hangs loose over it, and is drawn in from farther.
    pub loose: Vec<bool>,
    /// What is kept as high as it is while its seams are drawn together.
    pub level: Vec<bool>,
    /// How thick it is to itself.
    thick: f32,
    pairs: Vec<(u32, u32)>,
}
/// What a triangle says of one of its sides: the corner facing it; how much of each corner its bend is of; its area; the side's length; whether it is gathered there.
type Told = (u32, [f32; 3], f32, f32, bool, f32);

impl<'a> Drape<'a> {
    pub fn of(sewn: &Sewn, each: f32, on: Vec<(&'a Far, f32)>) -> Drape<'a> {
        let mut weight = vec![0.0f32; sewn.at.len()];
        let mut held = vec![false; sewn.at.len()];
        let mut sides: Vec<Side> = Vec::new();
        let mut bends: Vec<([u32; 4], [f32; 4], f32)> = Vec::new();
        let mut open: HashMap<(u32, u32), Told> = HashMap::new();
        let mut order: Vec<(u32, u32)> = Vec::new();
        for p in &sewn.panels {
            let gathered: std::collections::HashSet<(u32, u32)> = p.flat.sides.iter().zip(&p.gathered).filter(|(_, g)| **g).flat_map(|(s, _)| s.windows(2).map(|w| (p.of[w[0] as usize].min(p.of[w[1] as usize]), p.of[w[0] as usize].max(p.of[w[1] as usize])))).collect();
            for t in &p.flat.triangles {
                let q = t.map(|i| p.flat.at[i as usize]);
                let g = t.map(|i| p.of[i as usize]);
                let twice = (q[1][0] - q[0][0]) * (q[2][1] - q[0][1]) - (q[1][1] - q[0][1]) * (q[2][0] - q[0][0]);
                let area = 0.5 * twice.abs().max(1e-10);
                for i in g {
                    weight[i as usize] += area * p.cloth.weight / 3.0;
                    held[i as usize] |= p.pinned;
                }
                let cot = |i: usize| {
                    let (a, b, c) = (q[i], q[(i + 1) % 3], q[(i + 2) % 3]);
                    (((b[0] - a[0]) * (c[0] - a[0]) + (b[1] - a[1]) * (c[1] - a[1])) / (2.0 * area)).clamp(-6.0, 6.0)
                };
                for k in 0..3 {
                    let (i, j) = ((k + 1) % 3, (k + 2) % 3);
                    let long = (q[i][0] - q[j][0]).hypot(q[i][1] - q[j][1]);
                    let key = (g[i].min(g[j]), g[i].max(g[j]));
                    if key.0 == key.1 {
                        continue;
                    }
                    // (Of the side's two corners, the smaller number's first: how much each has of the bend is the other's angle.)
                    let (ci, cj) = (cot(i), cot(j));
                    let by = if g[i] < g[j] { [cj, ci, -ci - cj] } else { [ci, cj, -ci - cj] };
                    let slack = gathered.contains(&key);
                    match open.remove(&key) {
                        None => {
                            open.insert(key, (g[k], by, area, long, slack, p.cloth.bend));
                            order.push(key);
                        }
                        Some((o, was, there, l, s, stiff)) => {
                            let bend = 0.5 * (stiff + p.cloth.bend);
                            bends.push(([key.0, key.1, o, g[k]], [was[0] + by[0], was[1] + by[1], was[2], by[2]], (area + there) / (3.0 * bend * STEP * STEP)));
                            for (l, s) in [(l, s), (long, slack)] {
                                if !s && !(sides.last().is_some_and(|w: &Side| (w.a, w.b) == key && (w.long - l).abs() < 1e-7)) {
                                    sides.push(Side { a: key.0, b: key.1, long: l, give: p.cloth.give / (STEP * STEP) });
                                }
                            }
                        }
                    }
                }
            }
        }
        // (The free edges.)
        for key in order {
            if let Some((_, _, _, l, s, _)) = open.remove(&key) {
                if !s {
                    sides.push(Side { a: key.0, b: key.1, long: l, give: 1e-3 / (STEP * STEP) });
                }
            }
        }
        let light: Vec<f32> = weight.iter().zip(held).map(|(w, h)| if h || *w <= 0.0 { 0.0 } else { 1.0 / w }).collect();
        let bends: Vec<Bend> = bends.into_iter().map(|(at, by, give)| {
            let all: f32 = (0..4).map(|k| light[at[k] as usize] * by[k] * by[k]).sum::<f32>() + give;
            Bend { at, by, all: 1.0 / all }
        }).collect();
        Drape { at: sewn.at.clone(), was: sewn.at.clone(), light, sides, bends, on, under: None, free: vec![false; sewn.at.len()], loose: vec![false; sewn.at.len()], level: vec![false; sewn.at.len()], rub: 0.3, thick: 0.8 * each, pairs: Vec::new() }
    }
    /// So many seconds of it, pulled down so hard, slowed so much a second.
    pub fn run(&mut self, seconds: f32, pull: f32, slow: f32) {
        let steps = (seconds / STEP) as usize;
        let keep = (1.0 - slow * STEP).max(0.0);
        let high: Vec<f32> = self.at.iter().map(|p| p[1]).collect();
        for s in 0..steps {
            if s % 10 == 0 {
                self.pairs = self.close(self.thick * 1.7);
            }
            for i in 0..self.at.len() {
                if self.light[i] == 0.0 {
                    self.was[i] = self.at[i];
                    continue;
                }
                let mut by = scale(sub(self.at[i], self.was[i]), keep);
                // (No faster than 2 m a second.)
                let l = length(by);
                if l > 2.0 * STEP {
                    by = scale(by, 2.0 * STEP / l);
                }
                self.was[i] = self.at[i];
                self.at[i] = add_k(self.at[i], by, 1.0);
                self.at[i][1] -= pull * STEP * STEP;
            }
            self.hold();
            self.apart();
            self.drawn_in();
            self.off_him();
            for i in 0..self.at.len() {
                if self.level[i] {
                    self.at[i][1] = high[i];
                }
            }
        }
    }
    fn hold(&mut self) {
        for b in &self.bends {
            let mut s = [0.0; 3];
            for k in 0..4 {
                s = add_k(s, self.at[b.at[k] as usize], b.by[k]);
            }
            for k in 0..4 {
                let i = b.at[k] as usize;
                self.at[i] = add_k(self.at[i], s, -self.light[i] * b.by[k] * b.all);
            }
        }
        for e in &self.sides {
            let (a, b) = (e.a as usize, e.b as usize);
            let (wa, wb) = (self.light[a], self.light[b]);
            if wa + wb == 0.0 {
                continue;
            }
            let d = sub(self.at[b], self.at[a]);
            let l = length(d).max(1e-9);
            let k = (l - e.long) / (l * (wa + wb + e.give));
            self.at[a] = add_k(self.at[a], d, k * wa);
            self.at[b] = add_k(self.at[b], d, -k * wb);
        }
    }
    /// Places of it that are near each other and not side by side on the cloth.
    fn close(&self, near: f32) -> Vec<(u32, u32)> {
        let cell = |p: P| p.map(|v| (v / near).floor() as i32);
        let hash = |c: [i32; 3], m: usize| (c[0].wrapping_mul(73_856_093) ^ c[1].wrapping_mul(19_349_663) ^ c[2].wrapping_mul(83_492_791)) as u32 as usize % m;
        let m = self.at.len() * 2 + 1;
        let mut first = vec![0u32; m + 1];
        let of: Vec<usize> = self.at.iter().map(|p| hash(cell(*p), m)).collect();
        of.iter().for_each(|h| first[*h] += 1);
        let mut sum = 0;
        for f in &mut first {
            sum += *f;
            *f = sum;
        }
        let mut list = vec![0u32; self.at.len()];
        for (i, h) in of.iter().enumerate() {
            first[*h] -= 1;
            list[first[*h] as usize] = i as u32;
        }
        let mut pairs = Vec::new();
        for (i, p) in self.at.iter().enumerate() {
            let c = cell(*p);
            for d in 0..27 {
                let h = hash([c[0] + d % 3 - 1, c[1] + d / 3 % 3 - 1, c[2] + d / 9 - 1], m);
                for j in &list[first[h] as usize..first[h + 1] as usize] {
                    if (*j as usize) > i {
                        let q = sub(self.at[*j as usize], *p);
                        if dot(q, q) < near * near {
                            pairs.push((i as u32, *j));
                        }
                    }
                }
            }
        }
        pairs.sort_unstable();
        pairs.dedup();
        pairs
    }
    fn apart(&mut self) {
        for (a, b) in &self.pairs {
            let (a, b) = (*a as usize, *b as usize);
            let d = sub(self.at[b], self.at[a]);
            let l2 = dot(d, d);
            let w = self.light[a] + self.light[b];
            if l2 >= self.thick * self.thick || w == 0.0 {
                continue;
            }
            let l = l2.sqrt().max(1e-7);
            let k = 0.6 * (self.thick - l) / (l * w);
            self.at[a] = add_k(self.at[a], d, -k * self.light[a]);
            self.at[b] = add_k(self.at[b], d, k * self.light[b]);
        }
    }
    fn off_him(&mut self) {
        for (far, off) in &self.on {
            for i in 0..self.at.len() {
                if self.light[i] == 0.0 {
                    continue;
                }
                let (d, out) = far.at(self.at[i]);
                let deep = off - d;
                if deep > 0.0 {
                    self.at[i] = add_k(self.at[i], out, deep.min(0.004));
                    let by = sub(self.at[i], self.was[i]);
                    let along = add_k(by, out, -dot(by, out));
                    let l = length(along);
                    let less = if l < 1e-9 { 0.0 } else { (self.rub * deep.min(0.004) * 4.0 / l).min(1.0) };
                    self.at[i] = add_k(self.at[i], along, -less);
                }
            }
        }
    }
    fn drawn_in(&mut self) {
        let Some((far, off)) = &self.under else { return };
        for i in 0..self.at.len() {
            if self.light[i] == 0.0 || self.free[i] {
                continue;
            }
            let (d, out) = far.at(self.at[i]);
            let more = d + off;
            if more > 0.0 && d < if self.loose[i] { 0.07 } else { 0.012 } {
                self.at[i] = add_k(self.at[i], out, -more.min(0.0006));
            }
        }
    }
    /// How far its sides are from their length, on the mean: 0 none.
    pub fn strained(&self) -> f32 {
        self.sides.iter().map(|e| (length(sub(self.at[e.a as usize], self.at[e.b as usize])) / e.long - 1.0).abs()).sum::<f32>() / self.sides.len().max(1) as f32
    }
}
/// Which way out each place looks, by its triangles.
pub fn outs(at: &[P], triangles: &[[u32; 3]]) -> Vec<P> {
    let mut sums = vec![[0.0f32; 3]; at.len()];
    for t in triangles {
        let [a, b, c] = t.map(|i| at[i as usize]);
        let n = cross(sub(b, a), sub(c, a));
        for i in t {
            sums[*i as usize] = add_k(sums[*i as usize], n, 1.0);
        }
    }
    sums.into_iter().map(crate::v::unit).collect()
}
