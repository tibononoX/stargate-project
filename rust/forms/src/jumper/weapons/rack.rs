//! What a weapon bay's panel carries: three drones one over another along its curve, noses forward (`weapons/drone.rs`), in a rack of two frames
//! alike, one under their necks, one under their bulbs: a post on the arm's inner end, out of it a level bar to the panel under each drone, on that a
//! cradle that takes its round; a rail at the posts' feet and one at their heads. Made shut, its port side.
use super::bay::inner_of;
use super::drone::{LONG, WIDE, drone};
use crate::jumper::bodies::{Paint, athwart, level};
use crate::jumper::mesh::{Mesh, mat, mul};
use crate::jumper::relief::Surface;
use crate::jumper::shape::Round;
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use std::f64::consts::PI;

/// Where the drones lie, one over another: how far round the side; how far in from the panel's inner face, from where along the ship.
pub const ROWS: [f64; 3] = [2.04, 2.3, 2.54];
pub const LAID: P2 = [0.112, 0.743];
/// The posts' inner face, how far out from the hull's middle; a bar's height, its width along the ship.
pub const BACK: f64 = 1.14;
const BAR: P2 = [0.022, 0.034];
/// Each frame: how far along a drone from its arms' ends (of its length), how far out its cradle takes it there (m).
const FRAMES: [P2; 2] = [[0.375, 0.058], [0.82, 0.076]];
const BRONZE: V3 = [0.24, 0.185, 0.115];

/// Where the drone so far round is: across and up.
pub fn drone_at(surf: &Surface, r: f64) -> P2 {
    let p = surf.at(0.0, r, -super::THICK - LAID[0]);
    [p[0], p[1]]
}
/// Between two places across and two along the ship, so high.
fn beam(mesh: &Mesh, [x0, x1]: P2, [z0, z1]: P2, high: P2, col: V3) {
    mesh.body(&level(0.0), &[[x0, z0], [x1, z0], [x1, z1], [x0, z1]], &[], high, Paint::of(mat::BELLY, col));
}
/// A cradle: a stretch of a ring under a drone, its two ends up its sides, on a block on its bar.
fn cradle(mesh: &Mesh, [x, y]: P2, z: f64, r: f64) {
    const SIDES: usize = 8;
    let (thick, half) = (0.009, BAR[1] / 2.0 - 0.005);
    let on = |k: usize, r: f64| {
        let turn = PI * (1.06 + (0.88 * k as f64) / SIDES as f64);
        [x + r * cos(turn), y + r * sin(turn)]
    };
    let ring: Vec<P2> = (0..=SIDES).map(|k| on(k, r + thick)).chain((0..=SIDES).rev().map(|k| on(k, r))).collect();
    let paint = Paint::of(mat::BELLY, mul(BRONZE, 1.5));
    mesh.body(&athwart(z), &ring, &[], [-half, half], paint);
    beam(mesh, [x - 0.02, x + 0.02], [z - half, z + half], [y - WIDE - 0.008, y - r - thick * 0.4], mul(BRONZE, 1.5));
}
/// The rack and its drones, shut; its posts stand on the arm, so high (`foot`).
pub(super) fn rack(mesh: &Mesh, surf: &Surface, flank: &[Round], foot: f64) {
    // (Nothing from as far as the coarsest level of detail serves.)
    if mesh.level == 3 {
        return;
    }
    let (inner, [high, wide]) = (inner_of(surf, flank), BAR);
    let rows = ROWS.map(|r| drone_at(surf, r));
    // (A bar's top, just under a drone's widest.)
    let tops = rows.map(|at| at[1] - WIDE - 0.004);
    for at in rows {
        drone(mesh, at, LAID[1]);
    }
    let along = FRAMES.map(|[a, _]| LAID[1] + a * LONG);
    for ([_, r], z) in FRAMES.into_iter().zip(along) {
        let ends = [z - wide / 2.0, z + wide / 2.0];
        beam(mesh, [BACK, BACK + wide], ends, [foot - 0.002, tops[2]], BRONZE);
        for (at, top) in rows.into_iter().zip(tops) {
            beam(mesh, [BACK + wide - 0.002, inner(top - high / 2.0) + 0.006], ends, [top - high, top], mul(BRONZE, 1.15));
            cradle(mesh, at, z, r);
        }
    }
    for top in [tops[0], tops[2]] {
        beam(mesh, [BACK + 0.006, BACK + wide - 0.006], [along[0], along[1]], [top - high + 0.002, top - 0.002], BRONZE);
    }
}
