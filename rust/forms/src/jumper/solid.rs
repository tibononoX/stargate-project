//! The puddle jumper as one who walks meets it (today's `ships/solid.ts`), worked out from its own triangles, in its own frame (m; y 0 the hull's
//! floor line): every triangle sampled a few centimetres apart into columns 4 cm square; in each column the heights where something is, in runs;
//! those over the ground's step laid as boxes one bumps into, the like ones side by side merged. What one stands on: its floors at their own
//! height, its ramp down a slope along it, the top of whatever has room over it. The door's two leaves apart, slid as far as the door is open;
//! the ramp shut, a wall in its doorway; down, a slope and its plate as it rests; on its way, its plate where it is, in slices along it. The
//! cockpit's seats each one slim box. And how far a camera can go back from a place before it meets something (`clear_for`). Pure.
pub mod cells;
pub mod plate;

use super::V3;
use super::cabin::{bulkhead_at, floor};
use super::cockpit::seats;
use super::hull::{Jumper, Parts, leaf_at, parts_in_one};
use super::mesh::{STRIDE, mat};
use super::ramp::hinge;
use super::relief::most;
use super::room::WALL;
use base::sums::power;
pub use cells::{CELL, Cells, GAP, boxes_of, boxes_told, cells_of, tops_of, tops_told};
pub use plate::{WALKED, plate_at, plate_of, solid_now, swept_by};

/// A box in its own frame: across it (x), along it (z), from its underside to its top (y), m (today's `Box`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Solid {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
    pub low: f64,
    pub top: f64,
}
/// What is stood on, its top level, or sloping along it from `top0` at `z0` to `top1` at `z1`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Floor {
    pub x0: f64,
    pub x1: f64,
    pub z0: f64,
    pub z1: f64,
    pub top0: f64,
    pub top1: f64,
}
/// How much higher than the ground one steps without a jump, m.
const STEP: f64 = 0.22;
/// What stands in the way of one on the ground beside it (`stands` m under its frame), on its floor or on it: all over a step over the ground.
pub fn band_of(stands: f64) -> [f64; 2] {
    [-stands + STEP, f64::INFINITY]
}
/// The level its triangles are taken from: the finest, as it is made.
pub const SOLID_LEVEL: usize = 0;

/// One of the door's leaves, shut: on which side, its boxes.
#[derive(Clone, Debug, PartialEq)]
pub struct LeafSolid {
    pub side: f64,
    pub boxes: Vec<Solid>,
}
/// All of it as one meets it, `stands` m over the ground, ramp down so far as that leaves it: what never moves (its hull, its cabin, its
/// windshield, its pods and weapon bays in) in columns and boxes; the tops of that with room over them; each leaf of its door shut, apart; its
/// ramp shut; its floors; its ramp down, a slope; how far down its ramp is when it rests on the ground, radians.
#[derive(Clone, Debug, PartialEq)]
pub struct ShipSolid {
    pub cells: Cells,
    pub fixed: Vec<Solid>,
    pub tops: Vec<Floor>,
    pub leaves: Vec<LeafSolid>,
    pub shut: Vec<Solid>,
    pub floors: Vec<Floor>,
    pub deck: Floor,
    pub down: f64,
}
fn pairs(r: &[f32]) -> impl Iterator<Item = [f64; 2]> + '_ {
    r.chunks_exact(2).map(|p| [f64::from(p[0]), f64::from(p[1])])
}
/// Its floors: as high as the cabin's floor is laid in each room, its mats on it aft; fore to where the cockpit's floor ends under its desks.
fn floors(fixed: &Cells) -> Vec<Floor> {
    let floor_top = |z0: f64, z1: f64| {
        let (mut top, mut z) = (floor(), z0);
        while z < z1 {
            let mut x = -0.3;
            while x <= 0.3 {
                for [_, to] in pairs(fixed.runs_at(x, z)) {
                    if to >= floor() - 0.01 && to < floor() + 0.04 {
                        top = most([top, to]);
                    }
                }
                x += CELL;
            }
            z += CELL;
        }
        top
    };
    let mut end = bulkhead_at();
    while pairs(fixed.runs_at(0.01, end + CELL)).any(|[from, to]| from <= floor() + 0.01 && to >= floor() - 0.01) {
        end += CELL;
    }
    let wall = WALL[0][0];
    [(hinge()[1], bulkhead_at()), (bulkhead_at() - 0.6, end)]
        .map(|(z0, z1)| {
            let top = floor_top(z0 + 0.3, z1 - 0.3);
            Floor { x0: -wall, x1: wall, z0, z1, top0: top, top1: top }
        })
        .to_vec()
}
/// Its ramp down: the top of its middle, a line from its end to its hinge, fitted to it.
fn deck(ramp: &Cells) -> Floor {
    let (far, mut tops) = (hinge()[1], Vec::new());
    let mut z = ramp.z0 + CELL / 2.0;
    while z < far - 0.1 {
        let (mut top, mut x) = (f64::NEG_INFINITY, -0.3);
        while x <= 0.3 {
            for [_, to] in pairs(ramp.runs_at(x, z)) {
                top = most([top, to]);
            }
            x += CELL;
        }
        if top.is_finite() {
            tops.push([z, top]);
        }
        z += CELL;
    }
    let [a, b] = fit(&tops);
    Floor { x0: -0.78, x1: 0.78, z0: ramp.z0, z1: far, top0: a + b * ramp.z0, top1: a + b * far }
}
/// The straight line nearest some points (least squares): where it crosses 0, how much it rises a metre.
fn fit(p: &[[f64; 2]]) -> [f64; 2] {
    let n = if p.is_empty() { 1.0 } else { p.len() as f64 };
    let (mx, my) = (p.iter().fold(0.0, |s, q| s + q[0]) / n, p.iter().fold(0.0, |s, q| s + q[1]) / n);
    let sxy = p.iter().fold(0.0, |s, q| s + (q[0] - mx) * (q[1] - my));
    let sxx = p.iter().fold(0.0, |s, q| s + power(q[0] - mx, 2.0));
    let b = sxy / if sxx == 0.0 { 1.0 } else { sxx };
    [my - b * mx, b]
}
/// Today's `solidOf`: `stands` m over the ground, its ramp down so far when it rests (radians: `ramp::ramp_down`).
pub fn solid_of(j: &Jumper, stands: f64, down: f64) -> ShipSolid {
    let band = band_of(stands);
    let bare = Parts { solid: &[], ramp: &[], pods: &[], weapons: &[], leaves: &[] };
    // (All its height, for a camera's way; what is in the band, for the boxes.)
    let all = Parts { solid: &[&j.outside, &j.fore, &j.aft, &j.glass], pods: &j.pods, weapons: &j.weapons, ..bare };
    let fixed = cells_of(&without_seats(&parts_in_one(&all, 0.0, 0.0, 1.0, 0.0)), [-stands - 0.1, f64::INFINITY]);
    let leaves = j.leaves.iter().map(|leaf| {
        let alone = Parts { leaves: std::slice::from_ref(leaf), ..bare };
        LeafSolid { side: leaf.side, boxes: boxes_of(&cells_of(&parts_in_one(&alone, 0.0, 0.0, 0.0, 0.0), band), [f64::NEG_INFINITY, f64::INFINITY]) }
    });
    let leaves = leaves.collect();
    let ramp = Parts { ramp: &j.ramp, ..bare };
    let shut = boxes_of(&cells_of(&parts_in_one(&ramp, 0.0, 0.0, 1.0, 0.0), band), [f64::NEG_INFINITY, f64::INFINITY]);
    let lowered = cells_of(&parts_in_one(&ramp, down, 0.0, 1.0, 0.0), [-stands - 0.1, floor() + 0.1]);
    let mut boxes = boxes_of(&fixed, band);
    boxes.extend(seat_boxes());
    ShipSolid { fixed: boxes, tops: tops_of(&fixed), leaves, shut, floors: floors(&fixed), deck: deck(&lowered), down, cells: fixed }
}

/// A cockpit's seat as one walks by it: as wide as its cushion and its back, not its arms; from behind its back to its cushion's front edge, as
/// high as its head (today's `SLIM`: half, behind, ahead, high).
pub const SLIM: [f64; 4] = [0.2, 0.12, 0.5, 1.06];
pub fn seat_boxes() -> Vec<Solid> {
    let [half, behind, ahead, high] = SLIM;
    let seat =
        |q: &super::cockpit::Place| Solid { x0: q.x - half, x1: q.x + half, z0: bulkhead_at() + q.d - behind, z1: bulkhead_at() + q.d + ahead, low: floor(), top: floor() + high };
    seats().iter().map(seat).collect()
}
/// Some triangles but the cockpit's seats' own (their material, within so much of each).
fn without_seats(data: &[f32]) -> Vec<f32> {
    let all = seats();
    let near = |x: f64, z: f64| all.iter().any(|q| (x - q.x).abs() < 0.45 && z > bulkhead_at() + q.d - 0.3 && z < bulkhead_at() + q.d + 0.7);
    let mut kept = Vec::with_capacity(data.len());
    for t in data.chunks_exact(STRIDE * 3) {
        let mid = |k: usize| (f64::from(t[k]) + f64::from(t[k + STRIDE]) + f64::from(t[k + 2 * STRIDE])) / 3.0;
        if !(f64::from(t[13]) == mat::SEAT && near(mid(0), mid(2))) {
            kept.extend(t);
        }
    }
    kept
}

/// How far from a place (its own frame) a camera can go back along a way (a unit long) before it comes within `keep` of what is there (its
/// columns, and `boxes`: its door's leaves and its ramp as they are now, `solid_now`'s `moving`), at most `far`. (Today's `keep` unless said: 0.25.)
pub fn clear_for(s: &ShipSolid, boxes: &[Solid], from: V3, way: V3, far: f64, keep: f64) -> f64 {
    clear_in(&s.cells, boxes, from, way, far, keep)
}
/// The same through any columns.
pub fn clear_in(cells: &Cells, boxes: &[Solid], from: V3, way: V3, far: f64, keep: f64) -> f64 {
    let step = CELL * 0.75;
    let hit = |x: f64, y: f64, z: f64| {
        pairs(cells.runs_at(x, z)).any(|[lo, hi]| y >= lo - 0.06 && y <= hi + 0.06)
            || boxes.iter().any(|b| x >= b.x0 && x <= b.x1 && z >= b.z0 && z <= b.z1 && y >= b.low - 0.06 && y <= b.top + 0.06)
    };
    let mut d = step;
    while d < far + keep {
        if hit(from[0] + way[0] * d, from[1] + way[1] * d, from[2] + way[2] * d) {
            return most([0.0, d - keep]);
        }
        d += step;
    }
    far
}
/// How far one of the door's leaves has slid, across, the door so far open.
pub(crate) fn leaf_slid(side: f64, door: f64) -> f64 {
    leaf_at(side, door)[0]
}
