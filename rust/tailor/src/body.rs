//! Whom the clothes are made on: his skin (with the plain layer on it) as triangles, how far any place is from it, and his measures.
use forms::person::made::Looks;
use forms::person::worn::stood::{Legs, Stood, place, way};

use crate::v::{P, add, add_k, cross, dot, from64, length, nearest, scale, sub, unit};

pub struct Body {
    pub stood: Stood,
    pub at: Vec<P>,
    pub out: Vec<P>,
    pub triangles: Vec<[u32; 3]>,
    pub far: Far,
}
impl Body {
    pub fn of(looks: &Looks, legs: &Legs) -> Result<Body, String> {
        let stood = Stood::new(looks, false, legs)?;
        let at: Vec<P> = stood.corners.iter().map(|c| from64(place(c))).collect();
        let out: Vec<P> = stood.corners.iter().map(|c| from64(way(c))).collect();
        // (His eyes and lashes are of no use to a coat.)
        let of = |p: &&forms::person::model::Part| !["eyes", "lashes"].contains(&p.name.as_str());
        let triangles: Vec<[u32; 3]> = stood.parts.iter().filter(of).flat_map(|p| stood.triangles[p.from..p.from + p.count].as_chunks::<3>().0.iter().map(|t| t.map(u32::from))).collect();
        let far = Far::of(&at, &out, &triangles);
        Ok(Body { stood, at, out, triangles, far })
    }
    pub fn joint(&self, name: &str) -> P {
        self.stood.node(name).map_or([0.0; 3], |i| from64(self.stood.nodes[i].at))
    }
    /// How far round him it is where a plane cuts him, by the hull of what it cuts within `near` of `at`, m; and how far he goes along two ways of that plane.
    pub fn round(&self, at: P, n: P, near: f32) -> Girth {
        let a = unit(if n[1].abs() > 0.9 { cross([0.0, 0.0, 1.0], n) } else { cross([0.0, 1.0, 0.0], n) });
        let b = cross(n, a);
        let mut cut = Vec::new();
        for t in &self.triangles {
            let p = t.map(|i| self.at[i as usize]);
            let d = p.map(|p| dot(sub(p, at), n));
            for k in 0..3 {
                let (i, j) = (k, (k + 1) % 3);
                if (d[i] < 0.0) != (d[j] < 0.0) {
                    let q = add_k(p[i], sub(p[j], p[i]), d[i] / (d[i] - d[j]));
                    if length(sub(q, at)) < near {
                        cut.push([dot(sub(q, at), a), dot(sub(q, at), b)]);
                    }
                }
            }
        }
        let hull = hull(cut);
        let round = (0..hull.len()).map(|i| (hull[i], hull[(i + 1) % hull.len()])).map(|(p, q)| (p[0] - q[0]).hypot(p[1] - q[1])).sum();
        let ends = |k: usize| hull.iter().fold([f32::INFINITY, f32::NEG_INFINITY], |[l, h], p| [l.min(p[k]), h.max(p[k])]);
        Girth { round, ends: if hull.is_empty() { [[0.0; 2]; 2] } else { [ends(0), ends(1)] } }
    }
}
pub struct Girth {
    pub round: f32,
    /// How far from the place it goes, each way, along the plane's two ways (across him and ahead, for a level one).
    pub ends: [[f32; 2]; 2],
}
fn hull(mut p: Vec<[f32; 2]>) -> Vec<[f32; 2]> {
    p.sort_by(|a, b| a[0].total_cmp(&b[0]).then(a[1].total_cmp(&b[1])));
    let half = |list: &mut dyn Iterator<Item = [f32; 2]>| {
        let mut h: Vec<[f32; 2]> = Vec::new();
        for q in list {
            while h.len() > 1 {
                let (a, b) = (h[h.len() - 2], h[h.len() - 1]);
                if (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0]) > 0.0 {
                    break;
                }
                h.pop();
            }
            h.push(q);
        }
        h.pop();
        h
    };
    let mut all = half(&mut p.iter().copied());
    all.extend(half(&mut p.iter().rev().copied()));
    all
}

/// How far places are from a surface, on a lattice: under 0 within it.
pub struct Far {
    from: P,
    many: [usize; 3],
    at: Vec<f32>,
}
const EACH: f32 = 0.006;
/// So far from the surface it is told; farther, this.
const REACH: f32 = 0.08;
impl Far {
    /// Of something with an inside.
    pub fn of(at: &[P], out: &[P], triangles: &[[u32; 3]]) -> Far {
        let mut far = Far::shell(at, out, triangles);
        // (What is far from all of it and closed in is within: as its neighbours down a line are.)
        for row in far.at.chunks_mut(far.many[0]) {
            let mut within = false;
            for v in row {
                if v.abs() < REACH * 0.98 {
                    within = *v < 0.0;
                } else if within {
                    *v = -REACH;
                }
            }
        }
        far.closed();
        far
    }
    /// What a ball so large cannot get into from outside is within: his body is of parts that lie over one another, and cloth would slip in between them.
    fn closed(&mut self) {
        const BALL: f32 = 0.013;
        let [w, h, d] = self.many;
        let mut left = vec![f32::INFINITY; self.at.len()];
        let mut next = vec![0usize];
        left[0] = 0.0;
        while let Some(i) = next.pop() {
            let (x, z, y) = (i % w, i / w % d, i / w / d);
            let mut to = |inside: bool, j: usize| {
                if inside && left[j] > 0.0 && self.at[j] > BALL {
                    left[j] = 0.0;
                    next.push(j);
                }
            };
            to(x > 0, i.wrapping_sub(1));
            to(x + 1 < w, i + 1);
            to(z > 0, i.wrapping_sub(w));
            to(z + 1 < d, i + w);
            to(y > 0, i.wrapping_sub(w * d));
            to(y + 1 < h, i + w * d);
        }
        // (How far each place is from where the ball's middle has been: forth over the lattice, then back.)
        let mut near = Vec::new();
        for (dy, dz, dx) in (-1i32..=1).flat_map(|y| (-1i32..=1).flat_map(move |z| (-1i32..=1).map(move |x| (y, z, x)))) {
            if (dy, dz, dx) < (0, 0, 0) {
                near.push((dx, dz, dy, EACH * ((dx * dx + dy * dy + dz * dz) as f32).sqrt()));
            }
        }
        for back in [false, true] {
            for k in 0..left.len() {
                let i = if back { left.len() - 1 - k } else { k };
                let at = [(i % w) as i32, (i / w % d) as i32, (i / w / d) as i32];
                for (dx, dz, dy, far) in &near {
                    let s = if back { -1 } else { 1 };
                    let q = [at[0] + s * dx, at[1] + s * dz, at[2] + s * dy];
                    if (0..w as i32).contains(&q[0]) && (0..d as i32).contains(&q[1]) && (0..h as i32).contains(&q[2]) {
                        left[i] = left[i].min(left[(q[2] as usize * d + q[1] as usize) * w + q[0] as usize] + far);
                    }
                }
            }
        }
        for (v, l) in self.at.iter_mut().zip(left) {
            // (Where it says much the same as the surface itself, the surface is truer.)
            if BALL - l < *v - 0.008 {
                *v = (BALL - l).max(-REACH);
            }
        }
    }
    /// Of a sheet: which side of it a place is on, near it.
    pub fn shell(at: &[P], out: &[P], triangles: &[[u32; 3]]) -> Far {
        let (mut lo, mut hi) = ([f32::INFINITY; 3], [f32::NEG_INFINITY; 3]);
        for i in triangles.iter().flatten() {
            for k in 0..3 {
                (lo[k], hi[k]) = (lo[k].min(at[*i as usize][k]), hi[k].max(at[*i as usize][k]));
            }
        }
        let from = lo.map(|v| v - REACH - EACH);
        let many: [usize; 3] = std::array::from_fn(|k| ((hi[k] - from[k] + REACH) / EACH) as usize + 2);
        let mut near = vec![(REACH, 1.0f32); many[0] * many[1] * many[2]];
        for t in triangles {
            let [p, n] = [at, out].map(|l| t.map(|i| l[i as usize]));
            let flat = cross(sub(p[1], p[0]), sub(p[2], p[0]));
            if length(flat) < 1e-12 {
                continue;
            }
            let low: [usize; 3] = std::array::from_fn(|k| ((p[0][k].min(p[1][k]).min(p[2][k]) - REACH - from[k]) / EACH).max(0.0) as usize);
            let high: [usize; 3] = std::array::from_fn(|k| (((p[0][k].max(p[1][k]).max(p[2][k]) + REACH - from[k]) / EACH) as usize + 1).min(many[k] - 1));
            for y in low[1]..=high[1] {
                for z in low[2]..=high[2] {
                    for x in low[0]..=high[0] {
                        let q = [from[0] + x as f32 * EACH, from[1] + y as f32 * EACH, from[2] + z as f32 * EACH];
                        let by = nearest(p, q);
                        let on = add(add(scale(p[0], by[0]), scale(p[1], by[1])), scale(p[2], by[2]));
                        let way = add(add(scale(n[0], by[0]), scale(n[1], by[1])), scale(n[2], by[2]));
                        let d = length(sub(q, on));
                        let to = &mut near[(y * many[2] + z) * many[0] + x];
                        // (Two as near: the side the one it faces tells.)
                        let faces = dot(sub(q, on), way);
                        if d < to.0 - 1e-6 || (d < to.0 + 1e-6 && faces.abs() > to.1.abs()) {
                            *to = (d, faces);
                        }
                    }
                }
            }
        }
        let told = near.iter().map(|(d, s)| if *s < 0.0 { -d } else { *d }).collect();
        Far { from, many, at: told }
    }
    /// How far a place is, and the way out.
    pub fn at(&self, p: P) -> (f32, P) {
        let q: [f32; 3] = std::array::from_fn(|k| (p[k] - self.from[k]) / EACH);
        if (0..3).any(|k| q[k] < 0.0 || q[k] >= (self.many[k] - 1) as f32) {
            return (REACH, [0.0, 1.0, 0.0]);
        }
        let i = q.map(|v| v as usize);
        let f: [f32; 3] = std::array::from_fn(|k| q[k] - i[k] as f32);
        let v = |x: usize, y: usize, z: usize| self.at[((i[1] + y) * self.many[2] + i[2] + z) * self.many[0] + i[0] + x];
        let l = |a: f32, b: f32, t: f32| a + (b - a) * t;
        let [x00, x10, x01, x11] = [(0, 0), (1, 0), (0, 1), (1, 1)].map(|(y, z)| (v(0, y, z), v(1, y, z)));
        let along = |f: fn((f32, f32), f32) -> f32, t: f32| [f(x00, t), f(x10, t), f(x01, t), f(x11, t)];
        let m = along(|(a, b), t| a + (b - a) * t, f[0]);
        let s = along(|(a, b), _| b - a, 0.0);
        let d = l(l(m[0], m[1], f[1]), l(m[2], m[3], f[1]), f[2]);
        let way = [l(l(s[0], s[1], f[1]), l(s[2], s[3], f[1]), f[2]), l(m[1] - m[0], m[3] - m[2], f[2]), l(m[2], m[3], f[1]) - l(m[0], m[1], f[1])];
        (d, unit(way))
    }
}
