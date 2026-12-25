//! What closes a pod's bay at the hull's rear, the pod in (the owner, 2026-12-25: "needs to fully enclose on the back", then "make the shapes match and
//! fit into themselves properly"): a block on the panel's inner side which is the very piece of the rear cut out for the bay's mouth. The rear's rim
//! runs on over it, level with the rear's, its step down and the dark line at that's foot with it, then what is set back; the same light on both; all
//! round it one even seam.
use super::THICK;
use super::bay::mouth;
use crate::jumper::hull::measures::Hull;
use crate::jumper::hull::rear::{REAR_CELL, rear_day, rim_inside};
use crate::jumper::laid::Worn;
use crate::jumper::mesh::{Mesh, colour, cross, dot, mat, mul, sub, unit};
use crate::jumper::ramp::{REAR_SUNK, rear_surface};
use crate::jumper::relief::{inset, plain, triangles};
use crate::jumper::shape::{Round, Shape};
use crate::jumper::side::{round_at, round_to};
use crate::jumper::{P2, V3};

/// The seam round it, m.
const SEAM: f64 = 0.008;
/// How deep it is along the ship: at its foot, at its head.
const DEEP: P2 = [0.48, 0.3];

/// A line going up, from so high to so high.
fn between(line: &[P2], lo: f64, hi: f64) -> Vec<P2> {
    let at = |y: f64| {
        let w = line.windows(2).find(|w| w[0][1] <= y && y <= w[1][1]).expect("the line goes past both");
        [w[0][0] + (w[1][0] - w[0][0]) * (y - w[0][1]) / (w[1][1] - w[0][1]), y]
    };
    let mut out = vec![at(lo)];
    out.extend(line.iter().filter(|p| p[1] > lo + 1e-6 && p[1] < hi - 1e-6));
    out.push(at(hi));
    out
}
fn back(line: &[P2]) -> impl Iterator<Item = P2> + '_ {
    line.iter().rev().copied()
}

/// The block, shut: the panel's.
pub fn closing(mesh: &Mesh, s: &Shape, flank: &[Round]) {
    let (hull, surf, col) = (Hull::new(s), rear_surface(s), colour(mat::HULL));
    let day = rear_day(&hull, flank);
    let light = |x: f64, v: f64| day.lit(x, v);
    let (e, up) = (hull.e, unit([0.0, s.tall, -s.rear_run])[1]);
    // (What is set back lies so much higher, straight along the ship, and so far further in.)
    let (higher, sunk) = (-REAR_SUNK * e.rear_out[1], REAR_SUNK / -e.rear_out[2]);
    let flat = |line: &[P2], lift: f64| line.iter().map(|&[x, y]| [x, (y - lift) / up]).collect::<Vec<P2>>();
    let all = inset(&mouth(flank), SEAM);
    let edge = &all[1..all.len() - 1];
    let (foot, head) = (edge[0][1], edge[edge.len() - 1][1]);
    // Its outer side, just within the panel's inner face, bent as that is.
    let out: Vec<P2> = {
        let on = |y: f64| {
            let q = round_at(flank, round_to(flank, y));
            [q.x - q.n[0] * (THICK - 0.005), y]
        };
        let bends = flank.iter().map(|c| c.p[1]).filter(|&y| y > foot + 1e-3 && y < head - 1e-3);
        std::iter::once(foot).chain(bends).chain([head]).map(on).collect()
    };
    let rim = rim_inside(flank, up);
    let (line, low, step) = (between(&rim, foot, head), between(&rim, foot - higher, head - higher), between(&rim, foot, head - higher));
    let raised: Vec<P2> = low.iter().map(|&[x, y]| [x, y + higher]).collect();
    // The rim's piece, its inner edge rubbed as the rim's; what is set back.
    let band: Vec<P2> = out.iter().copied().chain(back(&line)).collect();
    mesh.shaded(&surf, &plain(&flat(&band, 0.0)), 0.0, col, mat::HULL, &light, REAR_CELL);
    let rubbed = |i: usize| i >= out.len() && i + 1 < band.len();
    mesh.worn(&surf, &flat(&band, 0.0), 0.0, col, Worn { light: Some(&light), keep: Some(&rubbed), ..Worn::default() });
    let set_back: Vec<P2> = edge.iter().copied().chain(back(&raised)).collect();
    mesh.shaded(&surf, &plain(&flat(&set_back, higher)), -REAR_SUNK, mul(col, 0.97), mat::HULL, &light, REAR_CELL);
    // The step between them, cut level at its foot and its head; the dark line along its foot.
    let beside: Vec<P2> = step.iter().copied().chain([[edge[0][0], (foot + head) / 2.0]]).collect();
    mesh.wall(&surf, &flat(&beside, 0.0), [-REAR_SUNK, 0.0], mul(col, 0.8), mat::HULL, true, &|i| i + 1 < step.len());
    let place = |[x, y]: P2, by: f64| -> V3 { [x, y, e.rear_at(y) + by] };
    let (top, end) = (line.len() - 1, step.len() - 1);
    for corners in [[place(line[0], 0.0), place([line[0][0], foot + higher], sunk), place(raised[0], sunk)], [place(step[end], 0.0), place(line[top], 0.0), place(raised[raised.len() - 1], sunk)]] {
        mesh.flat(&corners, [-1.0, 0.0, 0.0], mul(col, 0.8), mat::HULL);
    }
    // (Its square ends short of the seam: the line leans.)
    let dark = between(&rim, foot - higher + SEAM, head - higher - SEAM);
    mesh.groove(&surf, &flat(&dark, 0.0), 0.03, -REAR_SUNK, Some(&light));
    // Its sides, in the seam; its fore end, dark.
    let deep = |y: f64| DEEP[0] + (DEEP[1] - DEEP[0]) * (y - foot) / (head - foot);
    let fore = |p: P2| place(p, deep(p[1]));
    let middle = fore([(edge[0][0] + out[0][0]) / 2.0, (foot + head) / 2.0]);
    let side = |corners: &[V3], k: f64| {
        let n = unit(cross(sub(corners[1], corners[0]), sub(corners[2], corners[0])));
        mesh.flat(corners, if dot(n, sub(corners[0], middle)) > 0.0 { n } else { mul(n, -1.0) }, mul(col, k), mat::HULL);
    };
    for w in edge.windows(2) {
        let (a, b) = (w[0], w[1]);
        side(&[place(a, sunk), place(b, sunk), fore(b)], 0.6);
        side(&[place(a, sunk), fore(b), fore(a)], 0.6);
    }
    for (inner, low, high, outer) in [(edge[0], raised[0], line[0], out[0]), (edge[edge.len() - 1], raised[raised.len() - 1], line[top], out[out.len() - 1])] {
        side(&[place(inner, sunk), place(low, sunk), fore(low)], 0.6);
        side(&[place(inner, sunk), fore(low), fore(inner)], 0.6);
        side(&[place(low, sunk), place(high, 0.0), fore(low)], 0.6);
        side(&[place(high, 0.0), place(outer, 0.0), fore(outer)], 0.6);
        side(&[place(high, 0.0), fore(outer), fore(low)], 0.6);
    }
    let whole: Vec<P2> = edge.iter().copied().chain(back(&out)).collect();
    for t in triangles(&whole) {
        mesh.flat(&t.map(|k| fore(whole[k])), [0.0, 0.0, 1.0], mul(col, 0.5), mat::HULL);
    }
}
