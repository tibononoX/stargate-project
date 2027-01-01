//! A flat piece of cloth: its outline, side by side, filled with triangles.
use crate::v::{Q, off_line};

/// A side of a piece, from one corner to the next, going round with the cloth on the left.
#[derive(Clone)]
pub struct Side {
    pub name: &'static str,
    pub line: Vec<Q>,
}
pub fn long(line: &[Q]) -> f32 {
    line.windows(2).map(|w| (w[0][0] - w[1][0]).hypot(w[0][1] - w[1][1])).sum()
}
/// A smooth line through four places held (Bezier's), or a straight one.
pub fn curve(a: Q, b: Q, c: Q, d: Q) -> Vec<Q> {
    (0..=48)
        .map(|i| {
            let t = i as f32 / 48.0;
            let s = 1.0 - t;
            let w = [s * s * s, 3.0 * s * s * t, 3.0 * s * t * t, t * t * t];
            std::array::from_fn(|k| w[0] * a[k] + w[1] * b[k] + w[2] * c[k] + w[3] * d[k])
        })
        .collect()
}
/// So many places, evenly along a line, its ends with them.
pub fn evenly(line: &[Q], many: usize) -> Vec<Q> {
    let all = long(line);
    let mut out = vec![line[0]];
    let (mut k, mut gone) = (0, 0.0);
    for i in 1..many - 1 {
        let want = all * i as f32 / (many - 1) as f32;
        loop {
            let d = (line[k][0] - line[k + 1][0]).hypot(line[k][1] - line[k + 1][1]);
            if gone + d >= want || k + 2 >= line.len() {
                let t = if d > 0.0 { ((want - gone) / d).min(1.0) } else { 0.0 };
                out.push(std::array::from_fn(|j| line[k][j] + (line[k + 1][j] - line[k][j]) * t));
                break;
            }
            gone += d;
            k += 1;
        }
    }
    out.push(line[line.len() - 1]);
    out
}

/// A piece filled: its places (those of its sides first), which of them each side has, its triangles.
pub struct Flat {
    pub at: Vec<Q>,
    pub sides: Vec<Vec<u32>>,
    pub triangles: Vec<[u32; 3]>,
}
/// Whether a place is within a closed line.
pub fn within(line: &[Q], p: Q) -> bool {
    let mut is = false;
    for i in 0..line.len() {
        let (a, b) = (line[i], line[(i + 1) % line.len()]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < a[0] + (p[1] - a[1]) / (b[1] - a[1]) * (b[0] - a[0]) {
            is = !is;
        }
    }
    is
}
impl Flat {
    /// `sides`: each side's places, its ends with them; `each`: how far apart the places within are; `held`: places it must have (a pocket's edge).
    pub fn of(sides: &[Vec<Q>], each: f32, held: &[Q]) -> Flat {
        let mut at: Vec<Q> = Vec::new();
        let mut numbers = Vec::new();
        for s in sides {
            let first = at.len() as u32;
            at.extend(&s[..s.len() - 1]);
            numbers.push((first..first + s.len() as u32).collect::<Vec<u32>>());
        }
        if let Some(l) = numbers.last_mut().and_then(|l| l.last_mut()) {
            *l = 0;
        }
        let line = at.clone();
        let (mut lo, mut hi) = ([f32::INFINITY; 2], [f32::NEG_INFINITY; 2]);
        for p in &line {
            for k in 0..2 {
                (lo[k], hi[k]) = (lo[k].min(p[k]), hi[k].max(p[k]));
            }
        }
        let clear = |p: Q, by: f32| (0..line.len()).all(|i| off_line(p, line[i], line[(i + 1) % line.len()]).0 > by);
        let mut has = Near::new(lo, hi, each);
        line.iter().for_each(|p| has.put(*p));
        for p in held {
            if within(&line, *p) && clear(*p, each * 0.3) && !has.any(*p, each * 0.35) {
                has.put(*p);
                at.push(*p);
            }
        }
        let rows = ((hi[1] - lo[1]) / (each * 0.866)) as usize + 1;
        for r in 0..=rows {
            let y = lo[1] + r as f32 * each * 0.866;
            let many = ((hi[0] - lo[0]) / each) as usize + 2;
            for c in 0..many {
                // (Never four on one circle: a hair aside.)
                let h = |a: u32| f32::from((((r as u32 * 7919 + c as u32 * 104_729 + a).wrapping_mul(2_654_435_761)) >> 22) as u16) / 1024.0 - 0.5;
                let p = [lo[0] + (c as f32 + 0.5 * (r % 2) as f32) * each + h(1) * each * 0.06, y + h(2) * each * 0.06];
                if within(&line, p) && !has.any(p, each * 0.62) && clear(p, each * 0.5) {
                    at.push(p);
                }
            }
        }
        let triangles = delaunay(&at).into_iter().filter(|t| {
            let m: Q = std::array::from_fn(|k| t.iter().map(|i| at[*i as usize][k]).sum::<f32>() / 3.0);
            within(&line, m)
        });
        let triangles = triangles.collect();
        Flat { at, sides: numbers, triangles }
    }
}
/// Places by the square they are in.
struct Near {
    lo: Q,
    each: f32,
    wide: usize,
    of: Vec<Vec<Q>>,
}
impl Near {
    fn new(lo: Q, hi: Q, each: f32) -> Near {
        let wide = ((hi[0] - lo[0]) / each) as usize + 3;
        Near { lo, each, wide, of: vec![Vec::new(); wide * (((hi[1] - lo[1]) / each) as usize + 3)] }
    }
    fn cell(&self, p: Q) -> (usize, usize) {
        let c = |k: usize| ((p[k] - self.lo[k]) / self.each).max(0.0) as usize;
        (c(0).min(self.wide - 1), c(1).min(self.of.len() / self.wide - 1))
    }
    fn put(&mut self, p: Q) {
        let (x, y) = self.cell(p);
        self.of[y * self.wide + x].push(p);
    }
    fn any(&self, p: Q, within: f32) -> bool {
        let (x, y) = self.cell(p);
        let rows = self.of.len() / self.wide;
        (y.saturating_sub(1)..(y + 2).min(rows)).any(|y| (x.saturating_sub(1)..(x + 2).min(self.wide)).any(|x| self.of[y * self.wide + x].iter().any(|q| (q[0] - p[0]).hypot(q[1] - p[1]) < within)))
    }
}

/// Which way c is from the line from a to b: over 0, on its left.
fn left(a: [f64; 2], b: [f64; 2], c: [f64; 2]) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}
fn in_circle(a: [f64; 2], b: [f64; 2], c: [f64; 2], p: [f64; 2]) -> bool {
    let [a, b, c] = [a, b, c].map(|q| [q[0] - p[0], q[1] - p[1]]);
    let s = |q: [f64; 2]| q[0] * q[0] + q[1] * q[1];
    (a[0] * b[1] - b[0] * a[1]) * s(c) - (a[0] * c[1] - c[0] * a[1]) * s(b) + (b[0] * c[1] - c[0] * b[1]) * s(a) > 0.0
}
const NONE: u32 = u32::MAX;
/// The triangles of so many places, none with another place in its circle (Delaunay's, put in one by one: Bowyer and Watson's way).
pub fn delaunay(places: &[Q]) -> Vec<[u32; 3]> {
    let n = places.len();
    let mut at: Vec<[f64; 2]> = places.iter().map(|p| p.map(f64::from)).collect();
    at.extend([[-50.0, -50.0], [50.0, -50.0], [0.0, 80.0]]);
    // Each triangle, its corners and what is over the side facing each.
    let mut all: Vec<([u32; 3], [u32; 3])> = vec![([n as u32, n as u32 + 1, n as u32 + 2], [NONE; 3])];
    let mut dead = vec![false];
    let mut last = 0u32;
    let (mut hole, mut rim): (Vec<u32>, Vec<(u32, u32, u32)>) = (Vec::new(), Vec::new());
    for i in 0..n {
        let p = at[i];
        // (Walked to, from the last one.)
        let mut t = last;
        'walk: loop {
            let (c, next) = all[t as usize];
            for k in 0..3 {
                if left(at[c[(k + 1) % 3] as usize], at[c[(k + 2) % 3] as usize], p) < 0.0 && next[k] != NONE {
                    t = next[k];
                    continue 'walk;
                }
            }
            break;
        }
        hole.clear();
        rim.clear();
        hole.push(t);
        dead[t as usize] = true;
        let mut k = 0;
        while k < hole.len() {
            let (c, next) = all[hole[k] as usize];
            for s in 0..3 {
                let o = next[s];
                let (a, b) = (c[(s + 1) % 3], c[(s + 2) % 3]);
                if o != NONE && dead[o as usize] {
                    continue;
                }
                if o != NONE && in_circle(at[all[o as usize].0[0] as usize], at[all[o as usize].0[1] as usize], at[all[o as usize].0[2] as usize], p) {
                    dead[o as usize] = true;
                    hole.push(o);
                } else {
                    rim.push((a, b, o));
                }
            }
            k += 1;
        }
        let first = all.len() as u32;
        for (j, (a, b, o)) in rim.iter().enumerate() {
            let me = first + j as u32;
            let find = |f: &dyn Fn(&(u32, u32, u32)) -> bool| rim.iter().position(f).map_or(NONE, |q| first + q as u32);
            all.push(([*a, *b, i as u32], [find(&|r| r.0 == *b), find(&|r| r.1 == *a), *o]));
            dead.push(false);
            if *o != NONE {
                let (c, next) = &mut all[*o as usize];
                for s in 0..3 {
                    if c[(s + 1) % 3] == *b && c[(s + 2) % 3] == *a {
                        next[s] = me;
                    }
                }
            }
        }
        last = first;
    }
    all.into_iter().zip(dead).filter(|((c, _), d)| !d && c.iter().all(|i| (*i as usize) < n)).map(|((c, _), _)| c).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A piece is filled whole, its sides kept, its triangles all one way round.
    #[test]
    fn a_piece_is_filled() {
        let square = [[0.0, 0.0], [0.4, 0.0], [0.4, 0.3], [0.0, 0.3]];
        let sides: Vec<Vec<Q>> = (0..4).map(|i| evenly(&[square[i], square[(i + 1) % 4]], if i % 2 == 0 { 41 } else { 31 })).collect();
        let f = Flat::of(&sides, 0.01, &[[0.2051, 0.1502]]);
        let area: f32 = f.triangles.iter().map(|t| t.map(|i| f.at[i as usize].map(f64::from))).map(|[a, b, c]| 0.5 * left(a, b, c) as f32).sum();
        assert!((area - 0.12).abs() < 1e-4, "{area}");
        assert!(f.triangles.iter().all(|t| { let [a, b, c] = t.map(|i| f.at[i as usize].map(f64::from)); left(a, b, c) > 0.0 }));
        assert!(f.at.contains(&[0.2051, 0.1502]) && f.sides[3][30] == 0);
    }
}
