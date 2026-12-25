//! How much of the sky's light is left inside a plant (docs/rust-plan/22-how-plants-look, PL3): worked out once, as it is made, from its own leaves and wood,
//! in place of a ball round its middle. Its leaf area is laid in a small grid; from each cell the sky is looked at nine ways, each way's light less by the leaves
//! it goes through (Beer's law). Its level of fewer leaves takes its full one's, the same shade in both. A corner
//! carries what is left there as its own way out's length (`carried`), read by the plants' programs (`world/rules/falls/leaves.wgsl` `keptOf_`).
use base::sums::{length, power, sqrt};

use super::{Mesh, STRIDE, V3, add, cross, mix, mul, sub};

/// Cells along its longest side.
const SIDE: usize = 12;
/// The ways the sky is looked at: how high (its sine), how much of the sky's light comes from there.
const HIGH: [(f64, f64); 2] = [(0.84, 1.0), (0.4, 0.7)];
/// The least light told and the most: no corner's way out is shorter, nor as long as one that tells none (1).
pub const TOLD: [f64; 2] = [0.06, 0.99];

pub struct Shut {
    low: V3,
    /// How wide a cell is, m; how many each way.
    cell: f64,
    many: [usize; 3],
    left: Vec<f64>,
}

/// How much of a leaf's area stands in the light's way: half of it, leaves being turned every way; less, theirs being in bunches with gaps between.
const STANDS: f64 = 0.3;

/// How much of its triangle a material covers: a spray of leaves, a bare twig's card, a solid thing.
fn covers(mat: f64) -> f64 {
    let m = base::sums::round(mat - 0.2) as u32;
    if f64::from(m) == super::mat::TWIG {
        0.12
    } else if crate::mesh::mat::LEAVES.contains(&m) {
        0.45
    } else {
        1.0
    }
}

impl Shut {
    pub fn of(m: &Mesh) -> Option<Shut> {
        let at = |c: &[f64]| [c[0], c[1], c[2]];
        let (mut lo, mut hi) = ([f64::INFINITY; 3], [f64::NEG_INFINITY; 3]);
        for c in m.out.chunks_exact(STRIDE) {
            (lo, hi) = (core::array::from_fn(|k| lo[k].min(c[k])), core::array::from_fn(|k| hi[k].max(c[k])));
        }
        let cell = (0..3).map(|k| hi[k] - lo[k]).fold(0.0, f64::max) / SIDE as f64;
        if !cell.is_finite() || cell <= 0.0 {
            return None;
        }
        let many = core::array::from_fn(|k| (((hi[k] - lo[k]) / cell).ceil() as usize).clamp(1, SIDE));
        let mut s = Shut { low: lo, cell, many, left: vec![0.0; many[0] * many[1] * many[2]] };
        // (Its leaf area, a triangle's in as many parts as leave none wider than a cell.)
        for t in m.out.chunks_exact(3 * STRIDE) {
            let (a, b, c) = (at(t), at(&t[STRIDE..]), at(&t[2 * STRIDE..]));
            let (ab, ac) = (sub(b, a), sub(c, a));
            let area = 0.5 * length(cross(ab, ac)) * covers(t[9]);
            let parts = ((length(ab).max(length(ac)) / cell).ceil() as usize).clamp(1, 8);
            let each = area / (parts * parts) as f64;
            for i in 0..parts {
                for j in 0..parts {
                    // (The middle of each part's square, folded back over the triangle's long side where it is past it.)
                    let (mut u, mut v) = ((i as f64 + 0.5) / parts as f64, (j as f64 + 0.5) / parts as f64);
                    if u + v > 1.0 {
                        (u, v) = (1.0 - u, 1.0 - v);
                    }
                    let p = add(a, add(mul(ab, u), mul(ac, v)));
                    let k = s.cell_of(p);
                    s.left[k] += each;
                }
            }
        }
        // (Leaves packed close stand behind each other: a cell twice as full keeps less than twice as much.)
        let thick: Vec<f64> = s.left.iter().map(|area| STANDS * area / (cell * cell)).map(|t| t / (1.0 + 0.8 * t)).collect();
        for k in 0..s.left.len() {
            s.left[k] = s.seen(&thick, k);
        }
        Some(s)
    }
    fn cell_of(&self, p: V3) -> usize {
        let [i, j, k]: [usize; 3] = core::array::from_fn(|q| (((p[q] - self.low[q]) / self.cell).max(0.0) as usize).min(self.many[q] - 1));
        i + self.many[0] * (j + self.many[1] * k)
    }
    /// The sky's light left in the middle of a cell, `thick` how much of it each cell a way goes through keeps (its share's logarithm).
    fn seen(&self, thick: &[f64], of: usize) -> f64 {
        let [nx, ny, _] = self.many;
        let at = [of % nx, of / nx % ny, of / (nx * ny)].map(|v| v as f64 + 0.5);
        let gone = |way: V3| {
            // (A quarter of its own cell's, where its leaves lie on its outer side, then a cell a step.)
            let (mut kept, mut p) = (0.25 * thick[of], at);
            loop {
                p = add(p, way);
                let inside = (0..3).all(|q| p[q] >= 0.0 && p[q] < self.many[q] as f64);
                if !inside {
                    return power(std::f64::consts::E, -kept);
                }
                kept += thick[p[0] as usize + nx * (p[1] as usize + ny * p[2] as usize)];
            }
        };
        let (mut all, mut of_all) = (1.2 * gone([0.0, 1.0, 0.0]), 1.2);
        for (ring, (up, share)) in HIGH.iter().enumerate() {
            let flat = sqrt(1.0 - up * up);
            // (The lower four between the upper ones.)
            for (x, z) in if ring == 0 { [(1.0, 0.0), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)] } else { [(H, H), (-H, H), (-H, -H), (H, -H)] } {
                all += share * gone([x * flat, *up, z * flat]);
                of_all += share;
            }
        }
        all / of_all
    }
    /// The sky's light left at a place of it, from the eight cells round it.
    pub fn left(&self, p: V3) -> f64 {
        let at: V3 = core::array::from_fn(|q| ((p[q] - self.low[q]) / self.cell - 0.5).clamp(0.0, self.many[q] as f64 - 1.0));
        let from: [usize; 3] = at.map(|v| v as usize);
        let mut all = 0.0;
        for k in 0..8usize {
            let bit = [k & 1, k >> 1 & 1, k >> 2];
            let share: f64 = (0..3).map(|q| if bit[q] == 1 { at[q] - from[q] as f64 } else { 1.0 - (at[q] - from[q] as f64) }).product();
            let [i, j, l]: [usize; 3] = core::array::from_fn(|q| (from[q] + bit[q]).min(self.many[q] - 1));
            all += share * self.left[i + self.many[0] * (j + self.many[1] * l)];
        }
        all.clamp(TOLD[0], TOLD[1])
    }
    /// Each of these corners' way out made as long as the sky's light left there, or where `seen` says it is read for it; raised to `level` (`levelled`).
    pub fn carried(&self, corners: &mut [f64], level: f64, seen: impl Fn(V3) -> V3) {
        for c in corners.chunks_exact_mut(STRIDE) {
            let left = power(self.left(seen([c[0], c[1], c[2]])), level).clamp(TOLD[0], TOLD[1]);
            let n = [c[3], c[4], c[5]];
            let k = left / length(n).max(1e-6);
            for q in 0..3 {
                c[3 + q] = n[q] * k;
            }
        }
    }
}
/// The power that brings leaves with these lights left to `mean` on the whole, what is in full light staying so: a level of fewer, bigger leaves has more of them
/// outside, and was lighter as a whole than its full one.
pub fn levelled(lefts: &[f64], mean: f64) -> f64 {
    let of = |k: f64| lefts.iter().map(|v| power(*v, k)).sum::<f64>() / lefts.len().max(1) as f64;
    let (mut lo, mut hi) = (0.4, 2.5);
    for _ in 0..12 {
        let k = 0.5 * (lo + hi);
        (lo, hi) = if of(k) > mean { (k, hi) } else { (lo, k) };
    }
    0.5 * (lo + hi)
}
/// The half of a right angle's sine.
const H: f64 = std::f64::consts::FRAC_1_SQRT_2;

/// A leaf's colour by the light it grew in, `own` its own tone, 0 to 1: a sun leaf's `sunny`, a shade leaf's `deep`.
pub fn grown_in(left: f64, own: f64, [sunny, deep]: [V3; 2]) -> V3 {
    let k = ((left - 0.3) / 0.6).clamp(0.0, 1.0);
    mix(deep, sunny, 0.65 * k * k * (3.0 - 2.0 * k) + 0.35 * own)
}
