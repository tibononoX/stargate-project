//! A drive pod's engine and the bars it swings up on: a long upright box, dark between white uprights, a light metal shell round its aft end, a cage
//! of pale bars on its head, a collar and the nozzle aft of it; forward of it two square intakes, side by side. In two halves: the one by the panel
//! a hollow sleeve, open towards the hull; the other a smaller body that lies wholly in it, slides out of it, then comes aft, so that the two make
//! one nozzle after the show's, one rim round a dark plate, on it two upright strips of separate lights. Each made folded, upright, in the hull's
//! own frame, its port side.

use super::mesh::{Corner, How, Mesh, colour, mat, mul, unit};
use super::relief::{Surface, area2, inset, triangles};
use super::{P2, V3};
use crate::jumper::trig::{cos, sin};
use base::sums::length;
use std::f64::consts::PI;

/// The plate behind a nozzle's lights.
const SLATE: V3 = [0.16, 0.185, 0.215];
pub(crate) const DARK: V3 = [0.085, 0.09, 0.095];
pub(crate) const STEEL: V3 = [0.4, 0.41, 0.42];
pub(crate) const PALE: V3 = [0.6, 0.62, 0.65];
pub(crate) const WHITE: V3 = [0.78, 0.8, 0.82];
const OLIVE: V3 = [0.17, 0.18, 0.13];
pub(crate) const METAL: f64 = mat::BELLY;

fn at(p: P2, z: f64) -> V3 {
    [p[0], p[1], z]
}
/// An outline across the ship drawn out along it, from one place to another, its ends closed; lit round where it is.
fn prism(mesh: &Mesh, outline: &[P2], z0: f64, z1: f64, col: V3, mat: f64) {
    mesh.rounded(ROUND, || prism_of(mesh, outline, [z0, z1], col, mat));
}
/// Sharper than this, degrees, an edge of it is lit as one.
const ROUND: f64 = 30.0;
fn prism_of(mesh: &Mesh, outline: &[P2], [z0, z1]: P2, col: V3, mat: f64) {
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

/// A length of one of its halves: from where to where across, up, along (m).
#[derive(Clone, Copy)]
struct Length {
    x: P2,
    y: P2,
    z: P2,
}
/// One of its halves, its lengths from its body aft; across, its neck and intake, the middle of its strip of lights, the cage's rail and its waist.
struct Half {
    outer: bool,
    body: Length,
    shell: Length,
    collar: Length,
    nozzle: Length,
    neck: P2,
    strip: f64,
    rail: f64,
    waist: f64,
}
const OUTER: Half = Half {
    outer: true,
    body: Length { x: [1.13, 1.515], y: [0.3, 1.085], z: [-1.72, -0.8] },
    shell: Length { x: [1.13, 1.519], y: [0.3, 1.1], z: [-1.98, -1.72] },
    collar: Length { x: [1.15, 1.485], y: [0.445, 1.075], z: [-2.11, -1.98] },
    nozzle: Length { x: [1.15, 1.5], y: [0.425, 1.11], z: [-2.23, -2.11] },
    neck: [1.33, 1.49],
    strip: 1.385,
    rail: 1.445,
    waist: 1.268,
};
/// How thick the sleeve is; how much room the other half has in it.
const THICK: f64 = 0.018;
const ROOM: f64 = 0.01;
/// The other half: each length within the sleeve's own, short of what closes that; its nozzle fore of the sleeve's plate, no wider than it slides.
const INNER: Half = Half {
    outer: false,
    body: Length { x: [1.145, 1.485], y: [0.335, 1.031], z: [-1.75, -0.83] },
    shell: Length { x: [1.133, 1.487], y: [0.328, 1.046], z: [-1.98 + THICK + ROOM + AFT, -1.75] },
    collar: Length { x: [1.16, 1.37], y: [0.475, 1.045], z: [-2.138, -1.98 + THICK + ROOM + AFT] },
    nozzle: Length { x: [1.145, 1.385], y: [0.455, 1.08], z: [-2.23 + AFT, -2.138] },
    neck: [1.155, 1.305],
    strip: 1.26,
    rail: 1.205,
    waist: 1.382,
};
/// How far it slides out of the sleeve towards the hull, then aft, its nozzle level with the sleeve's.
pub const APART: f64 = 0.24;
pub const AFT: f64 = RIM[2] + PLATE + ROOM;
/// Forward of its body its neck (fore, low, high).
const NECK: [f64; 3] = [-0.5, 0.35, 0.96];
/// How much higher than it is made it lies folded, and as much further aft (m).
pub const FOLDED: f64 = 0.055;
/// Where the light of each half's nozzle is, shut, for the glow round it: the engine's, its half's.
pub fn lights() -> [V3; 2] {
    [OUTER, INNER].map(|h| [h.strip, (h.nozzle.y[0] + h.nozzle.y[1]) / 2.0 + FOLDED, h.nozzle.z[0] - 0.02 - FOLDED])
}
/// The intakes: low, high; their lips (high, low); how thick, how deep.
const INTAKE: [f64; 2] = [0.42, 0.9];
const LIPS: P2 = [-0.04, 0.1];
const INTAKE_THICK: f64 = 0.022;
const INTAKE_DEEP: f64 = 0.3;

/// The cage on a half's head: up its side, over its head; a rail along each frame, the two joined by a waist.
fn cage(mesh: &Mesh, h: &Half) {
    let top = h.body.y[1] + 0.008;
    let (aft, fore) = (h.shell.z[0] + 0.022, h.body.z[1] - 0.035);
    let flat = Surface::new(move |x, z, o| [x, top + o, z], |_, _| [0.0, 1.0, 0.0], Vec::new());
    let bar = |a: P2, b: P2| {
        let wide = 0.026;
        let l = length([b[0] - a[0], b[1] - a[1]]);
        let n = [(-(b[1] - a[1]) / l) * (wide / 2.0), ((b[0] - a[0]) / l) * (wide / 2.0)];
        mesh.slab(&flat, &[[a[0] + n[0], a[1] + n[1]], [b[0] + n[0], b[1] + n[1]], [b[0] - n[0], b[1] - n[1]], [a[0] - n[0], a[1] - n[1]]], -0.02, 0.016, PALE, METAL, None);
    };
    let line = [[h.rail, fore + 0.005], [h.rail, -1.5], [h.waist, -1.6], [h.waist, -1.67], [h.rail, -1.77], [h.rail, aft - 0.005]];
    for l in line.windows(2) {
        bar(l[0], l[1]);
    }
    let middle = if h.outer { h.body.x[0] } else { h.body.x[1] - 0.05 };
    for z in [fore, -1.17, -1.495, -1.775, aft] {
        bar([middle, z], [h.rail, z]);
    }
}
/// Between a half's uprights: the uprights, pipes, boxes, four white lamps.
fn fittings(mesh: &Mesh, h: &Half) {
    let way = if h.outer { 1.0 } else { -1.0 };
    let (side, [low, high]) = (if h.outer { h.body.x[1] } else { h.body.x[0] }, h.body.y);
    for z in [h.body.z[1] - 0.03, -1.17, -1.5, -1.69] {
        mesh.block([side - 0.01 * way, low + 0.1, z - 0.016], [side + 0.014 * way, high - 0.04, z + 0.016], PALE, METAL);
    }
    for (y, r, z0, z1, k) in [(0.44, 0.014, -1.68, -0.86, 0.8), (0.5, 0.01, -1.68, -0.86, 0.5), (0.93, 0.012, -1.48, -0.86, 0.6)] {
        mesh.rod([side, y, z0], [side, y, z1], r, mul(STEEL, k), METAL);
    }
    for (z0, z1, y0, y1, k) in [(-1.13, -0.9, 0.6, 0.82, 1.6), (-1.46, -1.36, 0.58, 0.86, 2.1), (-1.28, -1.21, 0.62, 0.74, 1.3)] {
        mesh.block([side - 0.01 * way, y0, z0], [side + 0.01 * way, y1, z1], mul(DARK, k), METAL);
    }
    for y in [0.6, 0.66, 0.78, 0.84] {
        mesh.block([side, y - 0.012, -1.325], [side + 0.008 * way, y + 0.012, -1.3], WHITE, METAL);
    }
}
/// A length's outline, its two corners away from the other half rounded so much, low and high.
fn round_of(h: &Half, of: &Length, [low, high]: P2) -> Vec<P2> {
    rounded(of.x, of.y, if h.outer { [0.0, low, high, 0.0] } else { [low, 0.0, 0.0, high] })
}
/// The room in a length of the sleeve.
fn room_of(of: &Length, [low, high]: P2) -> Vec<P2> {
    rounded([of.x[0], of.x[1] - THICK], [of.y[0] + THICK, of.y[1] - THICK], [0.0, low, high, 0.0].map(|r| if r > THICK { r - THICK } else { 0.0 }))
}
/// Between an outline and another within it, both open towards the hull, drawn out along the ship: dark inside.
fn channel(mesh: &Mesh, out: &[P2], within: &[P2], [z0, z1]: P2, col: V3) {
    let whole: Vec<P2> = out.iter().chain(within.iter().rev()).copied().collect();
    for (i, &a) in whole.iter().enumerate() {
        let b = whole[(i + 1) % whole.len()];
        let l = length([b[0] - a[0], b[1] - a[1]]);
        if l > 1e-9 {
            let col = if i < out.len() { col } else { mul(DARK, 0.6) };
            mesh.flat(&[at(a, z0), at(b, z0), at(b, z1), at(a, z1)], [(b[1] - a[1]) / l, -(b[0] - a[0]) / l, 0.0], col, METAL);
        }
    }
    for t in triangles(&whole) {
        for (z, way) in [(z0, -1.0), (z1, 1.0)] {
            mesh.flat(&t.map(|q| at(whole[q], z)), [0.0, 0.0, way], col, METAL);
        }
    }
}
/// A length of a half: of the sleeve hollow, of the other solid.
fn drawn(mesh: &Mesh, h: &Half, of: &Length, round: P2, col: V3) {
    if h.outer {
        mesh.rounded(ROUND, || channel(mesh, &round_of(h, of, round), &room_of(of, round), of.z, col));
    } else {
        prism(mesh, &round_of(h, of, round), of.z[0], of.z[1], col, METAL);
    }
}
const BODY_ROUND: P2 = [0.03, 0.07];
const SHELL_ROUND: P2 = [0.03, 0.08];
const COLLAR_ROUND: P2 = [0.05, 0.08];
const NOZZLE_ROUND: P2 = [0.06, 0.1];
fn part(mesh: &Mesh, h: &Half) {
    let Half { outer, body, shell, collar, nozzle, .. } = h;
    let (high, [aft, fore]) = (body.y[1], body.z);
    // Its body, dark; a lighter lid; the shell round its aft end, four bolts on it.
    drawn(mesh, h, body, BODY_ROUND, DARK);
    let lid = if *outer { [body.x[0], body.x[1] - 0.06] } else { [body.x[0] + 0.06, body.x[1]] };
    prism(mesh, &rounded(lid, [high - 0.01, high + 0.008], [0.0; 4]), aft, fore - 0.015, mul(STEEL, 0.55), METAL);
    drawn(mesh, h, shell, SHELL_ROUND, STEEL);
    let (face, way) = if *outer { (shell.x[1], 1.0) } else { (shell.x[0], -1.0) };
    for z in [shell.z[0] + 0.04, shell.z[1] - 0.04] {
        for y in [0.48, 0.94] {
            mesh.rod([face - 0.01 * way, y, z], [face + 0.008 * way, y, z], 0.014, mul(STEEL, 0.5), METAL);
        }
    }
    // Its collar; its nozzle, which with the other half's makes one; what closes the sleeve where one length steps down to the next, and fore.
    drawn(mesh, h, collar, COLLAR_ROUND, OLIVE);
    let faced = aft_face(mesh, h, &round_of(h, nozzle, NOZZLE_ROUND));
    drawn(mesh, h, &Length { z: [faced, nozzle.z[1]], ..*nozzle }, NOZZLE_ROUND, mul(STEEL, 0.95));
    if *outer {
        let hole = room_of(collar, COLLAR_ROUND);
        channel(mesh, &room_of(shell, SHELL_ROUND), &hole, [shell.z[0], shell.z[0] + THICK], STEEL);
        channel(mesh, &room_of(nozzle, NOZZLE_ROUND), &hole, [nozzle.z[1] - THICK, nozzle.z[1]], STEEL);
        mesh.block([h.neck[0] - 0.008, body.y[0] + 0.01, fore - THICK], [body.x[1] - 0.01, high - 0.01, fore - 0.001], DARK, METAL);
    }
    cage(mesh, h);
    fittings(mesh, h);
    // Its neck, ribbed; its intake, hollow, its lip cut aslant.
    let [x0, x1] = h.neck;
    prism(mesh, &rounded(h.neck, [NECK[1], NECK[2]], [0.04, 0.04, 0.06, 0.06]), fore - 0.02, NECK[0], OLIVE, METAL);
    for z in [-0.74, -0.64, -0.56] {
        let rib = rounded([x0 - 0.006, x1 + 0.006], [NECK[1] - 0.006, NECK[2] + 0.006], [0.045, 0.045, 0.065, 0.065]);
        prism(mesh, &rib, z - 0.012, z + 0.012, mul(OLIVE, 1.45), METAL);
    }
    intake(mesh, h.neck, INTAKE, NECK[0] - 0.01, LIPS);
}

/// How far in from a nozzle's edge its rim's face goes, then the slope inside that, down to its plate, so deep.
const RIM: [f64; 3] = [0.026, 0.062, 0.03];
/// How thick that is.
const PLATE: f64 = 0.008;
/// A half's nozzle's aft face: a rim along its own side, its head and its foot, open to the other half's; a paler slope down to a dark plate; its
/// lights. Where it ends, fore.
fn aft_face(mesh: &Mesh, h: &Half, outline: &[P2]) -> f64 {
    let (aft, fore) = (h.nozzle.z[0], h.nozzle.z[0] + RIM[2] + PLATE);
    let mut round = outline.to_vec();
    if !(area2(outline) > 0.0) {
        round.reverse();
    }
    let open = if h.outer { h.nozzle.x[0] } else { h.nozzle.x[1] };
    let on_open = |i: usize| (round[i][0] - open).abs() < 1e-6;
    // (Set in from its edge, but where it is open: there straight on up and down it.)
    let line = |by: f64| -> Vec<P2> { inset(&round, by).into_iter().enumerate().map(|(i, p)| if on_open(i) { [open, p[1]] } else { p }).collect() };
    let [flat, slope, deep] = RIM;
    let (mouth, plate) = (line(flat), line(slope));
    let ring = |a: &[P2], b: &[P2], za: f64, zb: f64, n: &dyn Fn(usize) -> V3, col: V3| {
        for i in 0..a.len() {
            let j = (i + 1) % a.len();
            if !(on_open(i) && on_open(j)) || za == zb - fore + aft {
                mesh.flat(&[at(a[i], za), at(a[j], za), at(b[j], zb), at(b[i], zb)], n(i), col, METAL);
            }
        }
    };
    let way = |i: usize, k: f64, z: f64| -> V3 {
        let (a, b) = (round[i], round[(i + 1) % round.len()]);
        unit([k * (b[1] - a[1]), -k * (b[0] - a[0]), z * length([b[0] - a[0], b[1] - a[1]])])
    };
    ring(&round, &round, aft, fore, &|i| way(i, 1.0, 0.0), mul(STEEL, 0.95));
    ring(&round, &mouth, aft, aft, &|_| [0.0, 0.0, -1.0], mul(STEEL, 1.1));
    ring(&mouth, &plate, aft, aft + deep, &|i| way(i, -1.0, -1.0), PALE);
    for t in triangles(&plate) {
        mesh.flat(&t.map(|q| at(plate[q], aft + deep)), [0.0, 0.0, -1.0], SLATE, METAL);
    }
    for t in triangles(&round) {
        mesh.flat(&t.map(|q| at(round[q], fore)), [0.0, 0.0, 1.0], mul(STEEL, 0.5), METAL);
    }
    lights_on(mesh, h, [OUTER.nozzle.y[0] + slope + 0.045, OUTER.nozzle.y[1] - slope - 0.045], aft + deep);
    fore
}
/// The lights of a strip, from its foot up: each an outline across it (0 to 1, outward) and up it (0 to 1).
const LIGHTS: [&[P2]; 6] = [
    &[[0.0, 0.0], [1.0, 0.0], [1.0, 0.25], [0.12, 0.25], [0.0, 0.225]],
    &[[0.06, 0.275], [1.0, 0.275], [1.0, 0.44], [0.8, 0.44], [0.8, 0.375], [0.45, 0.375], [0.45, 0.44], [0.06, 0.44]],
    &[[0.06, 0.465], [0.45, 0.465], [0.45, 0.52], [0.8, 0.52], [0.8, 0.465], [1.0, 0.465], [1.0, 0.72], [0.06, 0.72]],
    &[[0.0, 0.76], [0.62, 0.76], [0.62, 0.79], [0.2, 0.79], [0.2, 0.88], [0.0, 0.88]],
    &[[0.72, 0.76], [1.0, 0.76], [1.0, 0.9]],
    &[[0.0, 0.93], [1.0, 0.93], [1.0, 0.95], [0.0, 0.95]],
];
/// A half's strip of lights on its plate, between two pale strakes.
fn lights_on(mesh: &Mesh, h: &Half, [low, high]: P2, plate: f64) {
    let (wide, proud) = (0.105, 0.012);
    let way = if h.outer { 1.0 } else { -1.0 };
    let on = |[a, b]: P2| [h.strip + way * (a - 0.5) * wide, low + b * (high - low)];
    for outline in LIGHTS {
        for tri in triangles(outline) {
            let c = tri.map(|i| Corner { p: at(on(outline[i]), plate - proud), n: [0.0, 0.0, -1.0], l: Some(outline[i]), lit: None });
            mesh.poly(&c, colour(mat::ENGINE), mat::ENGINE, How { facing: Some([0.0, 0.0, -1.0]), size: Some([1.0, 1.0]), edges: None });
        }
        for (i, &a) in outline.iter().enumerate().filter(|_| mesh.level < 2) {
            let (p, q) = (on(a), on(outline[(i + 1) % outline.len()]));
            let n = unit([way * (q[1] - p[1]), -way * (q[0] - p[0]), 0.0]);
            mesh.flat(&[at(p, plate - proud), at(q, plate - proud), at(q, plate), at(p, plate)], n, PALE, METAL);
        }
    }
    if mesh.level < 2 {
        for x in [-0.074, 0.066] {
            mesh.block([h.strip + x, low - 0.01, plate - proud * 0.6], [h.strip + x + 0.008, high, plate + 0.002], mul(PALE, 0.8), METAL);
        }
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

/// The half by the panel, the sleeve; the rail at its foot that the bars hold it by, a pin out to each (`joints`, where they end).
pub fn engine(mesh: &Mesh, joints: &[V3]) {
    part(mesh, &OUTER);
    mesh.block([1.47, 0.3, OUTER.body.z[1]], [1.505, 0.365, -0.34], mul(STEEL, 0.8), METAL);
    for &[x, y, z] in joints {
        mesh.rod([1.49, y, z], [x, y, z], 0.026, WHITE, METAL);
    }
}
/// The half by the hull.
pub fn half(mesh: &Mesh) {
    part(mesh, &INNER);
}
/// A bar between two pins, so long: along its own z from the first, flat, its edges cut.
pub fn strut(mesh: &Mesh, long: f64) {
    let line = Surface::new(|z, y, o| [o, y, z], |_, _| [1.0, 0.0, 0.0], Vec::new());
    let shape: [P2; 8] =
        [[-0.028, -0.014], [-0.016, -0.026], [long + 0.016, -0.026], [long + 0.028, -0.014], [long + 0.028, 0.014], [long + 0.016, 0.026], [-0.016, 0.026], [-0.028, 0.014]];
    mesh.slab(&line, &shape, -0.009, 0.009, PALE, METAL, None);
    mesh.laid(&line, &shape, -0.009, PALE, METAL, true, None);
}
