//! Where a patch's points lie on the planet's map: at its finest level, worked out here for nine of them where they are near enough one another, in small steps
//! from the middle elsewhere.
use core::f64::consts::PI;

use super::{off_map, on_map};
use crate::map::FACE;
use crate::map::ways::{V3, WARP, aside, long, noise3, way_face};

/// How many levels finer than the first the map has, each cell a quarter of the last's side.
pub const LEVELS: u32 = 4;
/// Cells along a face's side at a level.
pub const fn level_size(level: u32) -> usize {
    FACE << (2 * level)
}
const FINEST: f64 = level_size(LEVELS) as f64;

/// How far round a place its map is read to know whether it lies in a valley or on a ridge, m.
pub const RING: f64 = 900.0;
/// The axis the six ways round d are counted from, laid on the ground there: x, or z where x is too near straight up.
fn ring_axis(d: V3) -> usize {
    if d[0].abs() < 0.7 { 0 } else { 2 }
}
/// The six ways round d on a planet so big, m.
pub fn ring_of(d: V3, radius: f64) -> [V3; 6] {
    let k = RING / radius;
    let v: V3 = if ring_axis(d) == 0 { [1.0, 0.0, 0.0] } else { [0.0, 0.0, 1.0] };
    let along = v[0] * d[0] + v[1] * d[1] + v[2] * d[2];
    let e: V3 = core::array::from_fn(|i| v[i] - along * d[i]);
    let n = long(e);
    let a = e.map(|v| v / n);
    let b = [d[1] * a[2] - d[2] * a[1], d[2] * a[0] - d[0] * a[2], d[0] * a[1] - d[1] * a[0]];
    core::array::from_fn(|i| {
        let (s, c) = base::sums::sin_cos(i as f64 * PI / 3.0);
        let w: V3 = core::array::from_fn(|j| d[j] + k * (c * a[j] + s * b[j]));
        let n = long(w);
        w.map(|v| v / n)
    })
}

/// A way's place on the map's finest level: its face, its cells along and across it.
pub fn map_cell(q: V3, radius: f64) -> (usize, f64, f64) {
    let (face, s, t) = way_face(aside(q, radius / 1000.0));
    (face, s * FINEST - 0.5, t * FINEST - 0.5)
}

/// Nine points' places on the map's finest level, from a whole cell; and from its four corners' to each of the six round them.
#[derive(Clone, Debug, PartialEq)]
pub struct Exact {
    pub face: usize,
    pub base: [i32; 2],
    pub local: [[f32; 2]; 9],
    pub ring: [[f32; 4]; 12],
}
/// Of nine ways (the map's frame), three rows of three; none where they are on several faces, or their six ways round turn at once across them.
pub fn exact_of(ways: &[V3; 9], radius: f64, turn: &[f64; 9]) -> Option<Exact> {
    let at = ways.map(|q| map_cell(q, radius));
    let (face, base) = (at[4].0, [at[4].1.floor(), at[4].2.floor()]);
    let within = |(f, x, y): (usize, f64, f64)| f == face && x >= 1.0 && y >= 1.0 && x <= FINEST - 2.0 && y <= FINEST - 2.0;
    let corners = [0, 2, 6, 8].map(|c| (at[c], off_map(turn, ways[c])));
    if !at.iter().all(|a| within(*a)) || corners.iter().any(|c| ring_axis(c.1) != ring_axis(corners[0].1)) {
        return None;
    }
    let mut ring = [[0.0; 4]; 12];
    for (c, (here, d)) in corners.iter().enumerate() {
        for (k, w) in ring_of(*d, radius).into_iter().enumerate() {
            let there = map_cell(on_map(turn, w), radius);
            if !within(there) {
                return None;
            }
            let to = &mut ring[2 * k + c / 2];
            (to[2 * (c % 2)], to[2 * (c % 2) + 1]) = ((there.1 - here.1) as f32, (there.2 - here.2) as f32);
        }
    }
    Some(Exact { face, base: base.map(|v| v as i32), local: at.map(|(_, x, y)| [(x - base[0]) as f32, (y - base[1]) as f32]), ring })
}

/// What the map is read by from a middle in small steps alone: the way there read aside; the three noises of that, the cell of each the middle is in, its place
/// in it, its value there; by each of the cube's axes, the face there, the finest cell the middle is in and its place in it (an axis it is far from: nothing).
#[derive(Default)]
pub struct Steps {
    pub aside: V3,
    pub warp_cell: [[i32; 3]; 3],
    pub warp_in: [[f32; 3]; 3],
    pub warp_at: V3,
    pub base: [[i32; 3]; 3],
    pub in_base: [[f32; 2]; 3],
}
pub fn steps_from(q: V3, radius: f64) -> Steps {
    let (k, mut out) = (radius / WARP.size, Steps::default());
    for (j, (by, salt)) in [(0.0, 72), (7.0, 73), (15.0, 74)].into_iter().enumerate() {
        let p = q.map(|c| c * k + by);
        (out.warp_cell[j], out.warp_in[j]) = super::split(p);
        out.warp_at[j] = noise3(p[0], p[1], p[2], salt);
        out.aside[j] = q[j] + WARP.by * (out.warp_at[j] - 0.5);
    }
    let [x, y, z] = out.aside;
    for axis in 0..3 {
        let away = out.aside[axis] < 0.0;
        let (sc, tc) = match (axis, away) {
            (0, false) => (-z, -y),
            (0, true) => (z, -y),
            (1, false) => (x, z),
            (1, true) => (x, -z),
            (_, false) => (x, -y),
            (_, true) => (-x, -y),
        };
        let ma = out.aside[axis].abs();
        if ma < 0.3 {
            continue;
        }
        let at = [sc, tc].map(|c| (c / ma + 1.0) / 2.0 * FINEST - 0.5);
        out.base[axis] = [2 * axis as i32 + i32::from(away), at[0].floor() as i32, at[1].floor() as i32];
        out.in_base[axis] = at.map(|v| (v - v.floor()) as f32);
    }
    out
}
