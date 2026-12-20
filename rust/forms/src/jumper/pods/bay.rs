//! The bay a pod comes out of (today's `ships/pods.ts` `bay`), cut in the base behind its panel, a ledge left all round that the panel covers:
//! straight in from its edge to its back, dark; a hole low in its back to the well under the bench where its piston's root is; two rows of cylinders
//! under its head, a strut aft.
use super::{PIN, SIDE_DEEP, SLIDE_Z, WELL};
use crate::jumper::mesh::{Corner, How, Mesh, colour, cross, mat, mul, sub, unit, with_holes};
use crate::jumper::relief::triangles;
use crate::jumper::shape::{Round, Shape};
use crate::jumper::side::side_surface;
use crate::jumper::{P2, V3};
use base::sums::length;

/// Its aft edge and its fore one, each from its foot up (along, round); how far out from the hull's middle its back is.
const AFT: [P2; 3] = [[2.97, 1.615], [2.022, 2.204], [1.46, 2.88]];
const FORE: [P2; 5] = [[4.97, 1.615], [4.97, 2.365], [4.5, 2.655], [3.85, 2.655], [3.6, 2.88]];
pub const BAY_BACK: f64 = 1.115;
/// How far round its edges' corners are, each once (today's `BAY.steps`).
pub fn bay_steps() -> Vec<f64> {
    let mut steps: Vec<f64> = Vec::new();
    for [_, r] in AFT.into_iter().chain(FORE) {
        if !steps.contains(&r) {
            steps.push(r);
        }
    }
    steps
}
/// Between two corners round the base: where a bay is open there, along the hull at each of them, from its aft edge to its fore one.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Open {
    pub aft: P2,
    pub fore: P2,
}
pub fn open_at(lo: f64, hi: f64) -> Option<Open> {
    let middle = (lo + hi) / 2.0;
    let edge = |line: &[P2]| -> Option<P2> {
        let i = (1..line.len()).find(|&k| line[k - 1][1] < middle && middle < line[k][1])?;
        let (a, b) = (line[i - 1], line[i]);
        let at = |r: f64| a[0] + ((b[0] - a[0]) * (r - a[1])) / (b[1] - a[1]);
        Some([at(lo), at(hi)])
    };
    Some(Open { aft: edge(&AFT)?, fore: edge(&FORE)? })
}
/// The way out of a wall straight across the hull, from one place up it to another, facing fore (1) or aft (-1).
pub(crate) fn aft_way(a: V3, b: V3, fore: f64) -> V3 {
    let n = unit(cross([1.0, 0.0, 0.0], sub(b, a)));
    if n[2] * fore > 0.0 { n } else { mul(n, -1.0) }
}
/// A strip of a bay between two corners round the base.
#[derive(Clone, Copy)]
pub(crate) struct Strip {
    pub lo: f64,
    pub hi: f64,
    pub aft: P2,
    pub fore: P2,
}
/// A bay's back's outline (along the ship, up): up its aft edge and down its fore one; corners the same as the one before left out.
pub(crate) fn back_of(strips: &[Strip], at: &dyn Fn(f64, f64, bool) -> V3) -> Vec<P2> {
    let mut edge: Vec<V3> = strips.iter().flat_map(|s| [at(s.aft[0], s.lo, true), at(s.aft[1], s.hi, true)]).collect();
    edge.extend(strips.iter().rev().flat_map(|s| [at(s.fore[1], s.hi, true), at(s.fore[0], s.lo, true)]));
    let all: Vec<P2> = edge.iter().map(|p| [p[2], p[1]]).collect();
    let n = all.len();
    (0..n).filter(|&i| length([all[i][0] - all[(i + n - 1) % n][0], all[i][1] - all[(i + n - 1) % n][1]]) > 1e-6).map(|i| all[i]).collect()
}

/// The well: its floor, its head, its ends and its back, darker the further in; the socket's two tracks down its back.
fn well(mesh: &Mesh, dark: V3) {
    let face = |corners: [V3; 4], n: V3| {
        let c = corners.map(|p| Corner { p, n, l: None, lit: Some(if p[0] > BAY_BACK - 0.01 { 0.22 } else { 0.08 }) });
        mesh.poly(&c, dark, mat::BELLY, How::facing(n));
    };
    let (x0, x1, y0, y1, z0, z1) = (WELL.back, BAY_BACK, WELL.low, WELL.high, WELL.aft, WELL.fore);
    face([[x0, y0, z0], [x1, y0, z0], [x1, y0, z1], [x0, y0, z1]], [0.0, 1.0, 0.0]);
    face([[x0, y1, z0], [x1, y1, z0], [x1, y1, z1], [x0, y1, z1]], [0.0, -1.0, 0.0]);
    face([[x0, y0, z0], [x1, y0, z0], [x1, y1, z0], [x0, y1, z0]], [0.0, 0.0, 1.0]);
    face([[x0, y0, z1], [x1, y0, z1], [x1, y1, z1], [x0, y1, z1]], [0.0, 0.0, -1.0]);
    face([[x0, y0, z0], [x0, y1, z0], [x0, y1, z1], [x0, y0, z1]], [1.0, 0.0, 0.0]);
    // (The socket's two tracks down the well's back: their faces and their sides, the rest against the well.)
    for way in [1.0, -1.0] {
        let (za, zb, front) = (SLIDE_Z + way * (z1 - SLIDE_Z - 0.028), SLIDE_Z + way * (z1 - SLIDE_Z - 0.006), x0 + 0.03);
        mesh.flat(&[[front, y0, za], [front, y0, zb], [front, y1, zb], [front, y1, za]], [1.0, 0.0, 0.0], mul(PIN, 0.5), mat::BELLY);
        for (z, n) in [(za, -way), (zb, way)] {
            mesh.flat(&[[x0, y0, z], [front, y0, z], [front, y1, z], [x0, y1, z]], [0.0, 0.0, n], mul(PIN, 0.4), mat::BELLY);
        }
    }
}

/// The bay, and what in it stays.
pub fn bay(mesh: &Mesh, s: &Shape, flank: &[Round]) {
    let surf = side_surface(s, flank, 1.0);
    let dark = mul(colour(mat::BELLY), 0.75);
    let at = |u: f64, r: f64, back: bool| -> V3 {
        let p = surf.at(u, r, -SIDE_DEEP);
        if back { [BAY_BACK, p[1], p[2]] } else { p }
    };
    // (The less of the day reaches a place the further in it is.)
    let face = |line: [(f64, f64, bool); 4], n: V3| {
        let c = line.map(|(u, r, back)| Corner { p: at(u, r, back), n, l: None, lit: Some(if back { 0.22 } else { 0.8 }) });
        mesh.poly(&c, dark, mat::BELLY, How::facing(n));
    };
    let strips: Vec<Strip> = flank.windows(2).filter_map(|w| open_at(w[0].s, w[1].s).map(|o| Strip { lo: w[0].s, hi: w[1].s, aft: o.aft, fore: o.fore })).collect();
    for (k, &Strip { lo, hi, aft, fore }) in strips.iter().enumerate() {
        face([(aft[0], lo, false), (aft[1], hi, false), (aft[1], hi, true), (aft[0], lo, true)], aft_way(at(aft[0], lo, true), at(aft[1], hi, true), 1.0));
        face([(fore[0], lo, false), (fore[1], hi, false), (fore[1], hi, true), (fore[0], lo, true)], aft_way(at(fore[0], lo, true), at(fore[1], hi, true), -1.0));
        // (Its floor, its head, and where one of its edges steps in, a piece of head.)
        match k.checked_sub(1).map(|u| strips[u]) {
            None => face([(aft[0], lo, false), (fore[0], lo, false), (fore[0], lo, true), (aft[0], lo, true)], [0.0, 1.0, 0.0]),
            Some(under) if under.fore[1] > fore[0] + 1e-4 => {
                face([(fore[0], lo, false), (under.fore[1], lo, false), (under.fore[1], lo, true), (fore[0], lo, true)], [0.0, -1.0, 0.0]);
            }
            _ => {}
        }
        if k + 1 == strips.len() {
            face([(aft[1], hi, false), (fore[1], hi, false), (fore[1], hi, true), (aft[1], hi, true)], [0.0, -1.0, 0.0]);
        }
    }
    // (Its back, in one, round the hole: up its aft edge and down its fore one, along the ship and up.)
    let outline = back_of(&strips, &at);
    let back = with_holes(&outline, &[vec![[WELL.aft, WELL.low], [WELL.fore, WELL.low], [WELL.fore, WELL.high], [WELL.aft, WELL.high]]]);
    for tri in triangles(&back) {
        let c = tri.map(|i| Corner { p: [BAY_BACK, back[i][1], back[i][0]], n: [1.0, 0.0, 0.0], l: None, lit: Some(0.22) });
        mesh.poly(&c, dark, mat::BELLY, How::facing([1.0, 0.0, 0.0]));
    }
    well(mesh, dark);
    // (Its cylinders just under its head, over the folded engine: not at the coarser levels of detail.)
    if mesh.level >= 2 {
        return;
    }
    let pale = [0.4, 0.41, 0.41];
    for x in [1.27, 1.45] {
        for (z0, z1) in [(-2.62, -2.2), (-2.12, -1.7), (-1.62, -1.2)] {
            mesh.rod([x, 1.208, z0], [x, 1.208, z1], 0.03, pale, mat::BELLY);
        }
        mesh.rod([x, 1.208, -2.7], [x, 1.208, -1.12], 0.018, mul(pale, 0.4), mat::BELLY);
    }
    mesh.rod([1.12, 0.78, -2.56], [1.5, 1.14, -2.78], 0.035, mul(pale, 0.8), mat::BELLY);
    mesh.rod([1.12, 0.7, -2.5], [1.5, 0.98, -2.66], 0.02, mul(pale, 0.5), mat::BELLY);
}
