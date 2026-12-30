//! Stone that dripped, as a mesh: a cone from the roof, a blunt one under it from the floor, or a pillar where they have met.
use base::sums::{length, mix, sin_cos, sqrt};
use core::f64::consts::TAU;

use super::mesh::Corner;
use super::sheets::{Drip, Sheets, along};

/// Round it so many corners, by how wide it is, m; so many rings along it.
const ROUND: [usize; 3] = [5, 8, 12];
const THIN: [f64; 2] = [0.15, 0.4];
const RINGS: usize = 6;
/// It begins so far in the rock, of its width.
const IN: f64 = 0.4;
/// Those that met are so wide in their middle, of their ends.
const WAIST: f64 = 0.55;

/// One's corners and triangles added to those there are, its roof and its floor there: turned as a cave's walls are.
pub fn laid(d: &Drip, h: Sheets, own: u32, corners: &mut Vec<Corner>, faces: &mut Vec<[u32; 3]>) {
    let met = d.hangs + d.rises > h.room() - 0.02;
    // (How wide it is, 0 at its root to 1 at its end.)
    let hangs = |t: f64| if met { mix(1.0, WAIST, sqrt(t)) } else { (1.0 - t) * (1.0 - 0.45 * t) + 0.02 };
    let rises = |t: f64| if met { mix(1.0, WAIST * d.wide / d.foot, sqrt(t)) } else { sqrt(1.0 - t * t * t) * (1.0 - 0.35 * t) };
    if d.hangs > 0.0 {
        let from = h.roof + IN * d.wide;
        round(d.at, (from, h.roof - d.hangs), &|t| hangs(t) * d.wide / 2.0, own, (corners, faces));
    }
    if d.rises > 0.0 {
        let from = h.floor - IN * d.foot;
        round(d.at, (from, h.floor + d.rises), &|t| rises(t) * d.foot / 2.0, own ^ 1, (corners, faces));
    }
}
/// A stone round an upright line from one height to another, as wide each way as said along it.
fn round([x, z]: [f64; 2], (from, to): (f64, f64), wide: &dyn Fn(f64) -> f64, own: u32, (corners, faces): (&mut Vec<Corner>, &mut Vec<[u32; 3]>)) {
    let n = ROUND[THIN.iter().filter(|t| wide(0.0) > **t / 2.0).count()];
    let first = corners.len() as u32;
    let at = |k: usize| k as f64 / RINGS as f64;
    for k in 0..=RINGS {
        let t = at(k);
        // (Swollen here and there, as it grew; as said at its end, where it may meet another.)
        let r = wide(t) * (1.0 + 0.16 * (1.0 - t * t) * along(t * 7.0, own));
        // (How it narrows tells how far its sides look up or down.)
        let leans = (wide((t - 0.05).max(0.0)) - wide((t + 0.05).min(1.0))) / (0.1 * (to - from).abs()).max(1e-6) * (to - from).signum();
        for j in 0..n {
            let (sin, cos) = sin_cos(TAU * j as f64 / n as f64);
            let l = length([1.0, leans]);
            corners.push(Corner { at: [x + r * cos, from + (to - from) * t, z + r * sin].map(|c| c as f32), out: [cos / l, leans / l, sin / l].map(|c| c as f32) });
        }
    }
    let (n, up) = (n as u32, to > from);
    let mut face = |[a, b, c]: [u32; 3]| faces.push(if up { [a, b, c] } else { [a, c, b] }.map(|k| first + k));
    for k in 0..RINGS as u32 {
        for j in 0..n {
            let ([a, b], [c, d]) = ([j, (j + 1) % n].map(|j| k * n + j), [j, (j + 1) % n].map(|j| (k + 1) * n + j));
            face([a, d, b]);
            face([a, c, d]);
        }
    }
    let last = RINGS as u32 * n;
    (1..n - 1).for_each(|j| face([last, last + j + 1, last + j]));
}
