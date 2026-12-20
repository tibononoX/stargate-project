// Where a dead tree's thick wood is broken: what a break takes off its surface, torn along the grain, its inside showing.
use base::sums::{cos, length, sin};
use serde::Serialize;

use super::{ROUND, V3, cross, dot, sub, unit};

/// A break: where, which way is gone, how thick its wood is there, its own number; `rough`, how long its splinters are against that; `open`: split along in
/// place of across, a cleft so much wider each metre up, its two faces `across` one another.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Cut {
    pub p: V3,
    pub way: V3,
    pub r: f64,
    pub seed: f64,
    pub rough: f64,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub across: Option<V3>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub open: Option<f64>,
}

/// (A whole number as the browser makes it of any: its low 32 bits.)
fn whole(x: f64) -> u32 {
    x as i64 as u32
}
fn hash(a: f64, b: f64, c: f64) -> f64 {
    let mut h = whole(a).wrapping_mul(374_761_393) ^ whole(b).wrapping_mul(668_265_263) ^ whole(c).wrapping_mul(2_147_483_647 - 58);
    h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    f64::from(h ^ (h >> 16)) / 4_294_967_296.0
}
/// How high its splinters stand there, in its own radius: points each a cone, taller on the side it tore from.
fn splinters(x: f64, y: f64, seed: f64) -> f64 {
    let s = 0.5;
    let (i, j) = ((x / s).floor(), (y / s).floor());
    let mut top = -0.3f64;
    for a in [-1.0, 0.0, 1.0] {
        for b in [-1.0, 0.0, 1.0] {
            let (u, v, h) = (hash(i + a, j + b, seed), hash(i + a, j + b, seed + 17.0), hash(i + a, j + b, seed + 41.0));
            top = top.max(0.95 * h * h - 1.7 * length([x - (i + a + u) * s, y - (j + b + v) * s]));
        }
    }
    let a = ROUND * hash(seed, 3.0, 5.0);
    top + 0.4 * (x * cos(a) + y * sin(a))
}

impl Cut {
    /// At a place, more than 0 where the wood is gone, m (never, far from it: minus infinity).
    pub fn at(&self, p: V3) -> f64 {
        let c = self;
        let d = sub(p, c.p);
        let y = dot(d, c.way);
        if let (Some(across), Some(open)) = (c.across, c.open.filter(|open| *open != 0.0)) {
            let along = cross(c.way, across);
            let (x, z) = (dot(d, across), dot(d, along));
            if z.abs() > 3.0 * c.r {
                return f64::NEG_INFINITY;
            }
            // (Torn along its grain: its faces wave a little, the same on both.)
            return open * y - (x + 0.1 * c.r * sin(5.0 * y + c.seed) + 0.14 * c.r * (hash(((z / c.r) * 3.0).floor(), 0.0, c.seed) - 0.5)).abs();
        }
        let u = unit(cross(c.way, if c.way[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }));
        let v = cross(c.way, u);
        // (By the ground it takes its roots' flare with it; higher up, not the boughs that rise beside it.)
        let wide = if c.p[1] < 3.0 * c.r { 2.6 } else { 1.45 };
        let (x, z) = (dot(d, u) / c.r, dot(d, v) / c.r);
        let out = length([x, z]);
        let k = 1f64.min(1.0 / if out == 0.0 { 1.0 } else { out });
        if out > wide || y > 2.4 * c.r { f64::NEG_INFINITY } else { y - c.r * c.rough * splinters(x * k, z * k, c.seed) }
    }
    /// How far round it it counts, m.
    pub fn far(&self) -> f64 {
        if self.across.is_some() && self.open.is_some_and(|open| open != 0.0) {
            return 30.0;
        }
        (if self.p[1] < 3.0 * self.r { 2.6 } else { 1.45 } + 1.0) * self.r
    }
}
