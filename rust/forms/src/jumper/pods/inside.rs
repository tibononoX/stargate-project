//! A pod's panel, its inner side, after the show's: two toothed racks round its curve that the arm's pinions run on; at its aft end, set in from its
//! skin, a curved band, then a broad fairing, thick under the engine's foot, thinning down along the panel's cut edge to nothing; forward a tray of
//! frames and boxes and, at its fore end, a plate standing in from it; the bars' pins in their lugs.
use super::arm::{AXLE, PINION_WIDE, PINIONS_Z, PITCH, TEETH};
use super::places::{BESIDE, CLIMB};
use super::{BAR, PIN, PIVOTS, THICK};
use crate::jumper::bodies::Paint;
use crate::jumper::engine::{METAL, STEEL};
use crate::jumper::mesh::{Mesh, add, colour, cross, dot, mat, mul, sub, unit};
use crate::jumper::relief::Surface;
use crate::jumper::shape::{SHAPE, ends};
use crate::jumper::{P2, V3};
use std::f64::consts::PI;

/// The panel's inner face, as a surface of its own: off it is into the bay.
fn inner_of<'a>(side: &'a Surface<'_>) -> Surface<'a> {
    Surface::new(move |u, r, h| side.at(u, r, -THICK - h), move |u, r| mul(side.out(u, r), -1.0), side.bends.clone())
}
/// How far along it from the roof's rear end a place along the ship is.
fn along(z: f64) -> f64 {
    z - ends(&SHAPE).rear
}

/// The racks: round the panel from where to where, how thick their beds; how high their teeth.
pub const RACK: P2 = [1.69, 2.27];
const BED: f64 = 0.013;
const TEETH_HIGH: f64 = 0.017;
const TAN: V3 = [0.44, 0.38, 0.29];
fn racks(mesh: &Mesh, inner: &Surface) {
    let half = PINION_WIDE / 2.0 - 0.006;
    for z in PINIONS_Z {
        let u = along(z);
        let bed = |w: f64| vec![[u - w, RACK[0]], [u + w, RACK[0]], [u + w, RACK[1]], [u - w, RACK[1]]];
        mesh.body(inner, &bed(half + 0.028), &[], [-0.01, BED * 0.5], Paint::of(METAL, mul(TAN, 0.45)));
        mesh.body(inner, &bed(half), &[], [0.0, BED], Paint::of(METAL, TAN));
        if mesh.level > 0 {
            continue;
        }
        // (Their teeth as far apart as the pinions', on the line these roll along.)
        for r in teeth(inner) {
            let step = 2.0 * PI * PITCH / TEETH as f64;
            let tooth = [[u - half, r - step * 0.24], [u + half, r - step * 0.24], [u + half, r + step * 0.24], [u - half, r + step * 0.24]];
            mesh.slab(inner, &tooth, BED, BED + TEETH_HIGH, mul(TAN, 1.25), METAL, None);
        }
    }
}
/// Where the racks' teeth are round the panel: one where the pinions are shut, the others as far apart along the line these roll on as their own.
fn teeth(inner: &Surface) -> Vec<f64> {
    let on = |r: f64| inner.at(0.0, r, AXLE - PITCH);
    let step = 2.0 * PI * PITCH / TEETH as f64;
    let mut all = Vec::new();
    for way in [-1.0, 1.0] {
        let (mut r, mut gone, mut next) = (CLIMB[0], 0.0, if way > 0.0 { 0.0 } else { step });
        while r > RACK[0] + 0.012 && r < RACK[1] - 0.012 {
            let d = sub(on(r + way * 0.001), on(r));
            if gone >= next {
                all.push(r);
                next += step;
            }
            gone += dot(d, d).sqrt();
            r += way * 0.001;
        }
    }
    all
}
/// How far off the panel's inner face the racks' teeth reach.
pub const RACK_HIGH: f64 = BED + TEETH_HIGH;
const _: () = assert!(RACK_HIGH < AXLE && AXLE - PITCH < RACK_HIGH);

/// The fairing: so far round the panel, how far in from its inner face it stands there, from where to where along it.
const FAIRING: [[f64; 4]; 12] = [
    [1.86, 0.026, 2.62, 2.66],
    [1.94, 0.05, 2.5, 2.66],
    [2.03, 0.07, 2.39, 2.6],
    [2.12, 0.088, 2.24, 2.58],
    [2.225, 0.1, 2.11, 2.42],
    [2.265, 0.115, 1.46, 2.06],
    [2.33, 0.155, 1.43, 2.04],
    [2.43, 0.2, 1.39, 2.0],
    [2.53, 0.24, 1.35, 1.95],
    [2.63, 0.27, 1.31, 1.89],
    [2.73, 0.29, 1.275, 1.81],
    [2.8, 0.295, 1.25, 1.75],
];
/// The band between it and the panel: how far off the inner face its two sides are; how much further aft than the fairing it runs.
const BAND: [f64; 3] = [0.02, 0.05, 0.05];
/// Where the fairing's own inner side begins, a dark gap before it.
const FROM: f64 = 0.062;
/// A strip along the fairing's rows: between so far off the panel (`lo`, and each row's own `hi`), from each row's aft end (less `by`) to its fore one.
fn sickle(mesh: &Mesh, inner: &Surface, lo: f64, hi: &dyn Fn(f64) -> f64, by: f64, col: V3) {
    let rows: Vec<[V3; 4]> = FAIRING
        .iter()
        .filter(|row| hi(row[1]) > lo + 1e-3)
        .map(|&[r, w, aft, fore]| [inner.at(aft - by, r, lo), inner.at(aft - by, r, hi(w)), inner.at(fore, r, hi(w)), inner.at(fore, r, lo)])
        .collect();
    let face = |c: [V3; 4], within: V3, k: f64| {
        let n = unit(cross(sub(c[2], c[0]), sub(c[3], c[1])));
        let n = if dot(n, sub(c[0], within)) > 0.0 { n } else { mul(n, -1.0) };
        for half in [[c[0], c[1], c[2]], [c[0], c[2], c[3]]] {
            mesh.flat(&half, n, mul(col, k), mat::HULL);
        }
    };
    let middle = |c: &[V3]| c.iter().fold([0.0; 3], |m, p| add(m, mul(*p, 1.0 / c.len() as f64)));
    for w in rows.windows(2) {
        let (a, b) = (w[0], w[1]);
        let within = middle(&[a, b].concat());
        // (Aft, in, fore, against the panel.)
        for (i, k) in [(0, 1.0), (1, 0.92), (2, 0.8), (3, 0.5)] {
            let j = (i + 1) % 4;
            face([a[i], b[i], b[j], a[j]], within, k);
        }
    }
    if let (Some(first), Some(last)) = (rows.first(), rows.last()) {
        let within = middle(&[*first, *last].concat());
        face(*first, within, 0.7);
        face(*last, within, 1.1);
    }
}
fn fairing(mesh: &Mesh, inner: &Surface) {
    let hull = colour(mat::HULL);
    let [near, far, by] = BAND;
    sickle(mesh, inner, near, &|w| far.min(w + near), by, mul(hull, 1.05));
    sickle(mesh, inner, FROM, &|w| w, 0.0, mul(hull, 0.98));
}

/// What its inner side carries.
pub fn dressed(mesh: &Mesh, side: &Surface) {
    let inner = inner_of(side);
    if mesh.level < 3 {
        fairing(mesh, &inner);
    }
    // (The rest shows only close by, the pod out: not at the coarser levels of detail.)
    if mesh.level < 2 {
        racks(mesh, &inner);
        tray(mesh, &inner);
        lugs(mesh);
    }
}
/// Ribs, rails and boxes over the arm's end; forward deeper boxes in a frame, two pipes over them, the plate standing in at its fore end.
#[allow(clippy::approx_constant)]
fn tray(mesh: &Mesh, inner: &Surface) {
    let hull = colour(mat::HULL);
    let (dark, steel): (V3, V3) = ([0.1, 0.105, 0.1], [0.3, 0.305, 0.3]);
    let boxed = |u0: f64, u1: f64, r0: f64, r1: f64, h: f64, col: V3| mesh.slab(inner, &[[u0, r0], [u1, r0], [u1, r1], [u0, r1]], -0.01, h, col, mat::BELLY, None);
    for (u, r) in [(2.78, 2.34), (3.14, 2.3), (3.5, 2.3)] {
        boxed(u, u + 0.05, r, 2.84, 0.022, mul(hull, 0.95));
    }
    boxed(2.12, 3.62, 2.72, 2.77, 0.055, steel);
    boxed(2.12, 3.95, 2.5, 2.55, 0.05, mul(steel, 0.8));
    for (u0, u1, r0, r1, h, k) in [(2.5, 2.74, 2.57, 2.7, 0.045, 1.0), (2.86, 3.1, 2.36, 2.48, 0.04, 1.4), (3.22, 3.46, 2.57, 2.7, 0.05, 0.9), (3.6, 3.82, 2.32, 2.46, 0.04, 1.2)] {
        boxed(u0, u1, r0, r1, h, mul(dark, k * 1.3));
    }
    boxed(4.12, 4.44, 2.34, 2.6, 0.085, mul(hull, 0.8));
    boxed(4.16, 4.4, 2.4, 2.54, 0.11, steel);
    boxed(4.68, 4.9, 1.98, 2.3, 0.08, dark);
    // (The frame round them.)
    for (u0, u1, r0, r1) in
        [(4.02, 4.91, 2.28, 2.315), (4.02, 4.5, 2.6, 2.635), (4.02, 4.06, 2.28, 2.635), (4.46, 4.5, 2.28, 2.635), (4.91, 4.945, 1.9, 2.315), (4.62, 4.655, 1.9, 2.3)]
    {
        boxed(u0, u1, r0, r1, 0.06, mul(hull, 1.05));
    }
    for (y, x) in [(0.7, 1.53), (0.78, 1.53)] {
        mesh.rod([x, y, -0.42], [x, y, 0.2], 0.018, mul(steel, 1.3), mat::BELLY);
    }
    let fin = crate::jumper::bodies::level(0.64);
    mesh.body(&fin, &[[1.66, 0.08], [1.66, 0.4], [1.56, 0.4], [1.24, 0.17], [1.24, 0.1], [1.28, 0.08]], &[], [-0.014, 0.014], Paint::of(mat::HULL, mul(TAN, 0.9)));
}
/// The pins the engine's bars turn on, each between two lugs.
fn lugs(mesh: &Mesh) {
    for (z, by) in PIVOTS.into_iter().zip(BESIDE) {
        mesh.rod([BAR.x + by - 0.009, BAR.y, z], [1.62, BAR.y, z], 0.03, PIN, METAL);
        for way in [-1.0, 1.0] {
            let at = z + way * 0.036;
            mesh.block([1.575, BAR.y - 0.05, at - 0.01], [1.625, BAR.y + 0.05, at + 0.01], mul(STEEL, 0.7), METAL);
        }
    }
}
