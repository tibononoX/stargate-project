//! A drive pod's engine and what holds it (today's `ships/engine.ts`): a long upright box, dark between white uprights, a light metal shell round
//! its aft end, a cage of pale bars on its head, a collar and the nozzle aft of it; forward of it two square intakes. Made in two halves, one in the
//! other. Each part is a closed body, made folded, upright, in the hull's own frame, its port side. Its piston's lengths and rails are in
//! `engine/piston.rs`. Sums in today's order, to the bit.
pub mod piston;

use super::mesh::{Corner, How, Mesh, colour, mat, mul, unit};
use super::relief::{Surface, area2, inset, least, most, triangles};
use super::{P2, V3};
use crate::jumper::trig::{cos, sin};
use base::sums::length;
pub use piston::{HEAD, RAILS_SHORT, RAMS, Rams, STAGES, plate_of, rails, stage, strut};
use std::f64::consts::PI;

pub(crate) const DARK: V3 = [0.085, 0.09, 0.095];
pub(crate) const STEEL: V3 = [0.4, 0.41, 0.42];
pub(crate) const PALE: V3 = [0.6, 0.62, 0.65];
pub(crate) const WHITE: V3 = [0.78, 0.8, 0.82];
const OLIVE: V3 = [0.17, 0.18, 0.13];
pub(crate) const METAL: f64 = mat::BELLY;

fn at(p: P2, z: f64) -> V3 {
    [p[0], p[1], z]
}
/// An outline across the ship drawn out along it, from one place to another, its ends closed.
fn prism(mesh: &Mesh, outline: &[P2], z0: f64, z1: f64, col: V3, mat: f64) {
    let mut round = outline.to_vec();
    if !(area2(outline) > 0.0) {
        round.reverse();
    }
    for (i, &a) in round.iter().enumerate() {
        let b = round[(i + 1) % round.len()];
        let l = length([b[0] - a[0], b[1] - a[1]]);
        if l > 1e-9 {
            mesh.flat(&[at(a, z0), at(b, z0), at(b, z1), at(a, z1)], [(b[1] - a[1]) / l, -(b[0] - a[0]) / l, 0.0], col, mat);
        }
    }
    for t in triangles(&round) {
        for (z, way) in [(z0, -1.0), (z1, 1.0)] {
            mesh.flat(&t.map(|q| at(round[q], z)), [0.0, 0.0, way], col, mat);
        }
    }
}
/// A box's outline, its four corners rounded off so much: low by the hull, low outside, high outside, high by the hull.
fn rounded([x0, x1]: P2, [y0, y1]: P2, r: [f64; 4]) -> Vec<P2> {
    let corners = [(x0, y0, 180.0), (x1, y0, 270.0), (x1, y1, 0.0), (x0, y1, 90.0)];
    let mut out = Vec::new();
    for (i, (x, y, from)) in corners.into_iter().enumerate() {
        let (cx, cy) = (x + if i == 0 || i == 3 { r[i] } else { -r[i] }, y + if i < 2 { r[i] } else { -r[i] });
        if r[i] == 0.0 {
            out.push([x, y]);
            continue;
        }
        out.extend([0.0, 30.0, 60.0, 90.0].map(|k| [cx + r[i] * cos(((from + k) * PI) / 180.0), cy + r[i] * sin(((from + k) * PI) / 180.0)]));
    }
    out
}

/// One of its halves: across from one side to the other, each part's height (m); how much smaller the one that slides out is all round.
struct Half {
    outer: bool,
    inn: f64,
    out: f64,
    less: f64,
    nozzle: P2,
    intake: P2,
    rail: f64,
    waist: f64,
}
const OUTER: Half = Half { outer: true, inn: 1.13, out: 1.515, less: 0.0, nozzle: [1.235, 1.5], intake: [1.3, 1.49], rail: 1.445, waist: 1.268 };
const INNER: Half = Half { outer: false, inn: 1.145, out: 1.5, less: 0.012, nozzle: [1.155, 1.418], intake: [1.31, 1.48], rail: 1.205, waist: 1.382 };
/// Along it (m, forward) and up: its body (aft, fore, low, high), the shell round its aft end, the collar, the nozzle (aft, low, high each);
/// forward of it the neck (fore, low, high).
const BODY: [f64; 4] = [-1.72, -0.8, 0.3, 1.085];
const SHELL: [f64; 3] = [-2.15, 0.42, 1.1];
const COLLAR: [f64; 3] = [-2.28, 0.5, 1.05];
const NOZZLE: [f64; 3] = [-2.4, 0.545, 1.08];
const NECK: [f64; 3] = [-0.5, 0.35, 0.96];
/// How much higher than it is made it lies folded, and as much further aft (m).
pub const FOLDED: f64 = 0.055;
/// Where the light of each half's nozzle is, shut, for the glow round it: the engine's, its half's (today's `LIGHTS`).
pub fn lights() -> [V3; 2] {
    [OUTER, INNER].map(|h| [(h.nozzle[0] + h.nozzle[1]) / 2.0, (NOZZLE[1] + NOZZLE[2]) / 2.0 + FOLDED, NOZZLE[0] - 0.02 - FOLDED])
}
/// The intakes: low, high; their lips (high, low); how thick, how deep.
const INTAKE: [f64; 2] = [0.42, 0.9];
const LIPS: P2 = [-0.04, 0.1];
const INTAKE_THICK: f64 = 0.022;
const INTAKE_DEEP: f64 = 0.3;

/// The cage on a half's head: up its side, over its head; a rail along each frame, the two joined by a waist.
fn cage(mesh: &Mesh, h: &Half, high: f64) {
    let top = high + 0.008;
    let flat = Surface::new(move |x, z, o| [x, top + o, z], |_, _| [0.0, 1.0, 0.0], Vec::new());
    let bar = |a: P2, b: P2| {
        let wide = 0.026;
        let l = length([b[0] - a[0], b[1] - a[1]]);
        let n = [(-(b[1] - a[1]) / l) * (wide / 2.0), ((b[0] - a[0]) / l) * (wide / 2.0)];
        mesh.slab(&flat, &[[a[0] + n[0], a[1] + n[1]], [b[0] + n[0], b[1] + n[1]], [b[0] - n[0], b[1] - n[1]], [a[0] - n[0], a[1] - n[1]]], -0.02, 0.016, PALE, METAL, None);
    };
    let line = [[h.rail, -0.83], [h.rail, -1.5], [h.waist, -1.62], [h.waist, -1.7], [h.rail, -1.82], [h.rail, -2.13]];
    for l in line.windows(2) {
        bar(l[0], l[1]);
    }
    let middle = if h.outer { h.inn } else { h.out };
    for z in [-0.835, -1.17, -1.495, -1.825, -2.125] {
        bar([middle, z], [h.rail, z]);
    }
}
/// Between a half's uprights: the uprights, pipes, boxes, four white lamps.
fn fittings(mesh: &Mesh, h: &Half, high: f64) {
    let way = if h.outer { 1.0 } else { -1.0 };
    let side = if h.outer { h.out } else { h.inn };
    for (z, low) in [(-0.83, 0.33), (-1.17, 0.33), (-1.5, 0.33), (-1.69, 0.33)] {
        mesh.block([side - 0.02 * way, low, z - 0.016], [side + 0.014 * way, high - 0.04, z + 0.016], PALE, METAL);
    }
    for (y, r, z0, z1, k) in [(0.44, 0.014, -1.68, -0.84, 0.8), (0.5, 0.01, -1.68, -0.84, 0.5), (0.93, 0.012, -1.48, -0.84, 0.6)] {
        mesh.rod([side, y, z0], [side, y, z1], r, mul(STEEL, k), METAL);
    }
    for (z0, z1, y0, y1, k) in [(-1.13, -0.9, 0.6, 0.82, 1.6), (-1.46, -1.36, 0.58, 0.86, 2.1), (-1.28, -1.21, 0.62, 0.74, 1.3)] {
        mesh.block([side - 0.01 * way, y0, z0], [side + 0.01 * way, y1, z1], mul(DARK, k), METAL);
    }
    for y in [0.6, 0.66, 0.78, 0.84] {
        mesh.block([side, y - 0.012, -1.325], [side + 0.008 * way, y + 0.012, -1.3], WHITE, METAL);
    }
}
fn part(mesh: &Mesh, h: &Half) {
    let (d, outer) = (h.less, h.outer);
    let [aft, fore, low, tall] = BODY;
    let high = tall - 2.4 * d;
    // Its body, dark; a lighter lid; the shell round its aft end, four bolts on it.
    prism(mesh, &rounded([h.inn, h.out], [low + d, high], if outer { [0.0, 0.03, 0.07, 0.0] } else { [0.03, 0.0, 0.0, 0.07] }), aft - 0.02, fore - d, DARK, METAL);
    let lid = if outer { [h.inn, h.out - 0.06] } else { [h.inn + 0.06, h.out] };
    prism(mesh, &rounded(lid, [high - 0.01, high + 0.008], [0.0; 4]), aft - 0.02, fore - d - 0.015, mul(STEEL, 0.55), METAL);
    let shell = rounded(
        [h.inn + if outer { 0.0 } else { -0.012 }, h.out + if outer { 0.012 } else { 0.0 }],
        [SHELL[1] + d, SHELL[2] - 2.4 * d],
        if outer { [0.0, 0.03, 0.08, 0.0] } else { [0.03, 0.0, 0.0, 0.08] },
    );
    prism(mesh, &shell, SHELL[0] + d, aft, STEEL, METAL);
    let face = if outer { h.out + 0.012 } else { h.inn - 0.012 };
    let way = if outer { 1.0 } else { -1.0 };
    for z in [-2.08, -1.79] {
        for y in [0.52, 0.94] {
            mesh.rod([face - 0.01 * way, y, z], [face + 0.008 * way, y, z], 0.014, mul(STEEL, 0.5), METAL);
        }
    }
    // Its collar; its nozzle, a light ring round a bright face set in it.
    prism(mesh, &rounded([h.nozzle[0] + 0.02, h.nozzle[1] - 0.015], [COLLAR[1] + d, COLLAR[2] - d], [0.03, 0.03, 0.05, 0.05]), COLLAR[0] + d, SHELL[0] + d + 0.01, OLIVE, METAL);
    nozzle(mesh, &rounded(h.nozzle, [NOZZLE[1] + d, NOZZLE[2] - d], [0.035, 0.035, 0.05, 0.05]), NOZZLE[0] + d, COLLAR[0] + d + 0.01);
    cage(mesh, h, high);
    fittings(mesh, h, high);
    // Its neck, ribbed; its intake, hollow, its lip cut aslant.
    prism(mesh, &rounded([h.inn + 0.03, h.out - 0.025], [NECK[1] + d, NECK[2] - d], [0.04, 0.04, 0.06, 0.06]), fore - 0.02, NECK[0] - d, OLIVE, METAL);
    for z in [-0.74, -0.64, -0.56] {
        let rib = rounded([h.inn + 0.022, h.out - 0.017], [NECK[1] + d - 0.008, NECK[2] - d + 0.008], [0.045, 0.045, 0.065, 0.065]);
        prism(mesh, &rib, z - 0.012, z + 0.012, mul(OLIVE, 1.45), METAL);
    }
    intake(mesh, h.intake, [INTAKE[0] + d, INTAKE[1] - d], NECK[0] - d - 0.01, [LIPS[0] - d, LIPS[1] - d]);
}

/// A nozzle: a ring so long round a face set a little in it, bright, what is round that dark.
fn nozzle(mesh: &Mesh, outline: &[P2], aft: f64, fore: f64) {
    let mut round = outline.to_vec();
    if !(area2(outline) > 0.0) {
        round.reverse();
    }
    let mouth = inset(&round, 0.022);
    let light = inset(&round, 0.042);
    let ring = |a: &[P2], b: &[P2], za: f64, zb: f64, n: &dyn Fn(usize) -> V3, col: V3| {
        for i in 0..a.len() {
            let j = (i + 1) % a.len();
            mesh.flat(&[at(a[i], za), at(a[j], za), at(b[j], zb), at(b[i], zb)], n(i), col, METAL);
        }
    };
    let way = |i: usize, k: f64| -> V3 {
        let (a, b) = (round[i], round[(i + 1) % round.len()]);
        let l = length([b[0] - a[0], b[1] - a[1]]);
        let l = if l == 0.0 { 1.0 } else { l };
        [(k * (b[1] - a[1])) / l, (-k * (b[0] - a[0])) / l, 0.0]
    };
    ring(&round, &round, aft, fore, &|i| way(i, 1.0), mul(PALE, 0.95));
    ring(&round, &mouth, aft, aft, &|_| [0.0, 0.0, -1.0], PALE);
    ring(&mouth, &mouth, aft, aft + 0.03, &|i| way(i, -1.0), mul(STEEL, 0.6));
    ring(&mouth, &light, aft + 0.03, aft + 0.03, &|_| [0.0, 0.0, -1.0], mul(STEEL, 0.3));
    // (Its light: how far across and up it each place of it is, 0 to 1 over it, for the program to have it whiter in the middle.)
    let (xs, ys) = (|| light.iter().map(|p| p[0]), || light.iter().map(|p| p[1]));
    let (x0, y0, w, t) = (least(xs()), least(ys()), most(xs()) - least(xs()), most(ys()) - least(ys()));
    for tri in triangles(&light) {
        let corners = tri.map(|i| Corner { p: at(light[i], aft + 0.03), n: [0.0, 0.0, -1.0], l: Some([(light[i][0] - x0) / w, (light[i][1] - y0) / t]), lit: None });
        mesh.poly(&corners, colour(mat::ENGINE), mat::ENGINE, How { facing: Some([0.0, 0.0, -1.0]), size: Some([1.0, 1.0]), edges: None });
    }
    for t in triangles(&round) {
        mesh.flat(&t.map(|q| at(round[q], fore)), [0.0, 0.0, 1.0], mul(STEEL, 0.5), METAL);
    }
}

/// An intake: a square tube from its foot to its lip, further forward at its lower edge than at its upper one, so thick, dark a little way in.
fn intake(mesh: &Mesh, [x0, x1]: P2, [y0, y1]: P2, aft: f64, [high, low]: P2) {
    let lip = |y: f64| low + ((high - low) * (y - y0)) / (y1 - y0);
    let t = INTAKE_THICK;
    let out = [[x0, y0], [x1, y0], [x1, y1], [x0, y1]];
    let mouth = [[x0 + t, y0 + t], [x1 - t, y0 + t], [x1 - t, y1 - t], [x0 + t, y1 - t]];
    let ways = [[0.0, -1.0, 0.0], [1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [-1.0, 0.0, 0.0]];
    let deep = high - INTAKE_DEEP;
    let front = unit([0.0, low - high, y1 - y0]);
    for (i, n) in ways.into_iter().enumerate() {
        let j = (i + 1) % 4;
        let (a, b, c, d) = (out[i], out[j], mouth[j], mouth[i]);
        // (Dark from its root, then a pale frame round its mouth, standing out of it.)
        let (back, e) = (|y: f64| lip(y) - 0.05, 0.008);
        let raise = |p: P2| [p[0] + if p[0] == x0 { -e } else { e }, p[1] + if p[1] == y0 { -e } else { e }];
        let (ra, rb) = (raise(a), raise(b));
        mesh.flat(&[at(a, aft), at(b, aft), at(b, back(b[1])), at(a, back(a[1]))], n, mul(STEEL, 0.5), METAL);
        mesh.flat(&[at(a, back(a[1])), at(b, back(b[1])), at(rb, back(b[1])), at(ra, back(a[1]))], [0.0, 0.0, -1.0], mul(STEEL, 0.5), METAL);
        mesh.flat(&[at(ra, back(a[1])), at(rb, back(b[1])), at(rb, lip(b[1])), at(ra, lip(a[1]))], n, PALE, METAL);
        mesh.flat(&[at(ra, lip(a[1])), at(rb, lip(b[1])), at(b, lip(b[1])), at(a, lip(a[1]))], front, PALE, METAL);
        mesh.flat(&[at(a, lip(a[1])), at(b, lip(b[1])), at(c, lip(c[1])), at(d, lip(d[1]))], front, PALE, METAL);
        let inner = [(d, true), (c, true), (c, false), (d, false)].map(|(p, front)| Corner {
            p: at(p, if front { lip(p[1]) } else { deep }),
            n: mul(n, -1.0),
            l: None,
            lit: Some(if front { 0.8 } else { 0.1 }),
        });
        mesh.poly(&inner, mul(STEEL, 0.6), METAL, How::facing(mul(n, -1.0)));
    }
    mesh.flat(&mouth.map(|p| at(p, deep)), [0.0, 0.0, 1.0], mul(DARK, 0.25), METAL);
    mesh.flat(&out.map(|p| at(p, aft)), [0.0, 0.0, -1.0], mul(STEEL, 0.5), METAL);
}

/// The half by the panel, the rail at its foot that the bars hold it by, a pin for each (`joints`).
pub fn engine(mesh: &Mesh, joints: &[V3]) {
    part(mesh, &OUTER);
    mesh.block([1.45, 0.3, BODY[0]], [1.522, 0.365, -0.45], mul(STEEL, 0.8), METAL);
    for &[x, y, z] in joints {
        mesh.rod([1.5, y, z], [x + 0.02, y, z], 0.028, WHITE, METAL);
    }
}
/// The half by the hull.
pub fn half(mesh: &Mesh) {
    part(mesh, &INNER);
}
