//! What lies on cloth where it is sewn: seams sunk in, their stitches, the little folds a seam draws; and how it is worn.
use crate::flat::Side;
use crate::sheet::{PLAIN, Told};
use crate::v::{Q, soft};

/// How a side is sewn.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Sewing {
    /// Two pieces put together, nothing shown but the line between.
    Plain,
    /// Folded over itself and stitched twice.
    Felled,
    /// Drawn into something shorter.
    Drawn,
    /// A free edge turned in and stitched once.
    Hem,
}
struct Line {
    line: Vec<Q>,
    /// How long it is up to each of its places.
    gone: Vec<f32>,
    how: Sewing,
    seed: u32,
}
pub fn hash(i: i32, j: i32, seed: u32) -> f32 {
    let mut h = (i as u32).wrapping_mul(0x9e37_79b1) ^ (j as u32).wrapping_mul(0x85eb_ca77) ^ seed.wrapping_mul(0xc2b2_ae3d);
    h ^= h >> 15;
    h = h.wrapping_mul(0x2c1b_3c6d);
    h ^= h >> 12;
    h = h.wrapping_mul(0x297a_2d39);
    h ^= h >> 15;
    (h >> 8) as f32 / 16_777_216.0
}
/// Soft numbers along a line, 0 to 1.
pub fn along(x: f32, seed: u32) -> f32 {
    let (i, f) = (x.floor(), x - x.floor());
    let f = f * f * (3.0 - 2.0 * f);
    hash(i as i32, 0, seed) * (1.0 - f) + hash(i as i32 + 1, 0, seed) * f
}
/// Soft numbers over a sheet, 0 to 1.
pub fn over([x, y]: Q, seed: u32) -> f32 {
    let ((i, fx), (j, fy)) = ((x.floor(), x - x.floor()), (y.floor(), y - y.floor()));
    let (fx, fy) = (fx * fx * (3.0 - 2.0 * fx), fy * fy * (3.0 - 2.0 * fy));
    let h = |a: i32, b: i32| hash(i as i32 + a, j as i32 + b, seed);
    (h(0, 0) * (1.0 - fx) + h(1, 0) * fx) * (1.0 - fy) + (h(0, 1) * (1.0 - fx) + h(1, 1) * fx) * fy
}
/// A row of stitches so far from it (m), so far along it: how deep it draws the cloth, and how much of the thread is there.
pub fn stitch(off: f32, gone: f32) -> (f32, f32) {
    let near = (-(off / 0.0009).powi(2)).exp();
    let each = (gone / 0.0036).fract();
    (0.0005 * near, near * soft(0.0, 0.2, each) * soft(0.85, 0.65, each))
}
pub struct Stitched {
    lines: Vec<Line>,
    seed: u32,
    /// How worn it is all over, and how unevenly.
    pub worn: f32,
}
impl Stitched {
    pub fn of(sides: &[Side], how: impl Fn(&str) -> Option<Sewing>, seed: u32) -> Stitched {
        let line = |(k, s): (usize, &Side)| {
            let gone = s.line.iter().scan((0.0, s.line[0]), |(g, was), p| {
                *g += (p[0] - was[0]).hypot(p[1] - was[1]);
                *was = *p;
                Some(*g)
            });
            Some(Line { gone: gone.collect(), line: s.line.clone(), how: how(s.name)?, seed: seed * 31 + k as u32 })
        };
        Stitched { lines: sides.iter().enumerate().filter_map(line).collect(), seed, worn: 0.3 }
    }
    pub fn at(&self, q: Q) -> Told {
        let mut to = PLAIN;
        to.tone = self.worn + 0.22 * (over([q[0] / 0.07, q[1] / 0.07], self.seed) - 0.5) + 0.12 * (over([q[0] / 0.016, q[1] / 0.016], self.seed + 1) - 0.5);
        for l in &self.lines {
            let (mut d, mut s) = (f32::INFINITY, 0.0);
            for (k, w) in l.line.windows(2).enumerate() {
                let (e, t) = crate::v::off_line(q, w[0], w[1]);
                if e < d {
                    (d, s) = (e, l.gone[k] + t * (l.gone[k + 1] - l.gone[k]));
                }
            }
            if d > 0.06 {
                continue;
            }
            // (What it draws up beside it.)
            let folds = |each: f32, far: f32, high: f32| high * (-d / far).exp() * (along(s / each, l.seed) - 0.5) * soft(0.0, 0.0025, d);
            let sunk = if l.how == Sewing::Hem { 0.0 } else { 0.0011 * (-(d / 0.0012).powi(2)).exp() };
            to.high -= sunk;
            to.open *= 1.0 - 0.45 * (-(d / 0.0014).powi(2)).exp();
            let mut rows = |to: &mut Told, at: &[f32]| {
                for a in at {
                    let (deep, thread) = stitch(d - a, s);
                    to.high -= deep;
                    to.tone += 0.35 * thread;
                    to.open *= 1.0 - 0.2 * deep / 0.0005;
                }
            };
            match l.how {
                Sewing::Plain => to.high += folds(0.011, 0.01, 0.0009),
                Sewing::Felled => {
                    rows(&mut to, &[0.0022, 0.0085]);
                    to.high += 0.0007 * soft(0.0105, 0.009, d) + folds(0.0095, 0.011, 0.0015);
                    to.tone += 0.18 * soft(0.0105, 0.009, d) * along(s / 0.004, l.seed + 7);
                }
                Sewing::Drawn => to.high += folds(0.0075, 0.02, 0.0026) + folds(0.0135, 0.035, 0.0022),
                Sewing::Hem => {
                    rows(&mut to, &[0.013]);
                    to.high += 0.0008 * soft(0.0155, 0.014, d) + folds(0.011, 0.012, 0.0012);
                    to.tone += 0.25 * soft(0.0025, 0.0, d);
                }
            }
        }
        to
    }
}
