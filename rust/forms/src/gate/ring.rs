//! The symbol ring (today's `gate3d/mesh.ts` `ringMesh`, `raise`), the sign of slot 0 at the top: its panels, the three ridges between two, its
//! straight cuts, and each slot's sign standing out of the stone.
use base::sums::{cos, length, sin};

use super::build::Build;
use super::carving::{RING_CUTS, RING_PANELS};
use super::frame::straight;
use super::layout::{BAND, RISE, SYMBOLS, polar, ring_at};
use super::signs::{Edge, grown};
use super::triangulate::{ring_area, triangulate};
use super::{Mesh, V2, V3, mix, part, stone};

/// A sign's unit, how far from the middle it is; how much narrower its top is than it, how far past it its bevel's foot and the shade round it go,
/// in its own units; a plate that has room for it (`room`, the size of the circle that fits in it) is the ring's own stone but for its worn edge, so broad.
pub struct Sign {
    pub unit: f64,
    pub at: f64,
    pub fine: f64,
    pub bevel: f64,
    pub edge: f64,
    pub worn: f64,
    pub room: f64,
}
pub const SIGN: Sign = Sign { unit: 0.0008, at: 0.8683, fine: 0.95, bevel: 0.35, edge: 1.1, worn: 3.4, room: 6.4 };

/// The three ridges between two panels, from and to how far out: from under the rim to under the lip.
const RIDGE: V2 = [BAND.rim - 0.001, BAND.lip + 0.002];

/// The three ridges between two panels, at the panel's edge.
fn ridges(b: &mut Build, edge: f64) {
    let turned = |x: f64, r: f64, up: f64| -> V3 {
        let (s, c) = (sin(edge), cos(edge));
        [x * c + r * s, r * c - x * s, ring_at(r) + up]
    };
    for x in [-0.0044, 0.0, 0.0044] {
        let ([r0, r1], half, lean, z) = (RIDGE, 0.001, 0.0005, 0.0);
        let across = [cos(edge), -sin(edge), 0.0];
        let away = [-across[0], -across[1], 0.0];
        b.face(&[turned(x - half, r0, RISE.ridge), turned(x + half, r0, RISE.ridge), turned(x + half, r1, RISE.ridge), turned(x - half, r1, RISE.ridge)], stone::RIDGE);
        b.face_as(
            &[turned(x - half, r0, RISE.ridge), turned(x - half, r1, RISE.ridge), turned(x - half - lean, r1, z), turned(x - half - lean, r0, z)],
            stone::SIGN_SIDE,
            part::STONE,
            0.0,
            away,
        );
        b.face_as(
            &[turned(x + half, r0, RISE.ridge), turned(x + half, r1, RISE.ridge), turned(x + half + lean, r1, z), turned(x + half + lean, r0, z)],
            stone::SIGN_SIDE,
            part::STONE,
            0.0,
            across,
        );
    }
    for x in [-0.007, -0.0022, 0.0022, 0.007] {
        b.line(&[turned(x, RIDGE[0], 0.0), turned(x, RIDGE[1], 0.0)], 0.0008, 0.45, 0.0);
    }
}

/// The symbol ring, the sign of slot 0 at the top; `signs`: each slot's pieces, clockwise (`signs::sign_of`, `signs::origin_sign`).
pub fn ring_mesh(signs: &[Vec<Vec<Edge>>]) -> Mesh {
    let mut b = Build::default();
    let step = (2.0 * std::f64::consts::PI) / SYMBOLS as f64;
    // The straight cuts, under the signs and the ridges (and a little way under the rim and the lip).
    for i in (0..SYMBOLS).step_by(RING_PANELS) {
        for [u0, u1] in RING_CUTS {
            let (p, q) = (polar(BAND.rim, (i as f64 + u0 + 0.5) * step), polar(BAND.lip, (i as f64 + u1 + 0.5) * step));
            let past = |k: f64| -> V2 { [mix(p[0], q[0], k), mix(p[1], q[1], k)] };
            b.groove(&straight(past(-0.015), past(1.03), &ring_at), -0.00045, 0.46, 0.1, 1.25);
        }
    }
    for (i, pieces) in signs.iter().enumerate().take(SYMBOLS) {
        let a = i as f64 * step;
        b.band_as(
            [BAND.rim - 0.002, ring_at(BAND.rim - 0.002)],
            [BAND.lip + 0.004, ring_at(BAND.lip + 0.004)],
            [a - step / 2.0, a + step / 2.0],
            stone::RING,
            part::PANEL,
            i as f64,
        );
        ridges(&mut b, a + step / 2.0);
        sign(&mut b, pieces, a, i as f64);
    }
    b.done()
}

/// What stands out of the stone: from how high, to how high; how much narrower its top is than it, how far past it its bevel's foot and the shade
/// round it go.
pub struct Relief {
    pub low: f64,
    pub high: f64,
    pub fine: f64,
    pub bevel: f64,
    pub edge: f64,
}
/// A piece standing out of the stone: the shade round it, its bevels (`side`: of what), its top. `at`: where a place of it is, so high.
pub fn raise(b: &mut Build, edges: &[Edge], at: &dyn Fn(V2, f64) -> V3, relief: &Relief, stone: f64, to: V3, side: f64) {
    let Relief { low, high, fine, bevel, edge } = *relief;
    if edge != 0.0 {
        flat(b, edges, edge, &|q| at(q, low + ((high - low) / 3.0).min(0.0005)), [stone::DEEP, part::UNDER, if high - low < 0.002 { 1.0 } else { 0.0 }], to);
    }
    flat(b, edges, -fine, &|q| at(q, high), [stone, part::STONE, 0.0], to);
    for e in edges {
        let (top, foot) = (grown(e, -fine).at, grown(e, bevel).at);
        for (i, q) in top.iter().enumerate() {
            let j = (i + 1) % top.len();
            b.face_as(&[at(*q, high), at(top[j], high), at(foot[j], low), at(foot[i], low)], side, part::STONE, 0.0, to);
        }
    }
}

/// A flat piece within some edges, so much broader; `look`: its stone, its part, its number.
fn flat(b: &mut Build, edges: &[Edge], by: f64, at: &dyn Fn(V2) -> V3, [stone, part, seed]: [f64; 3], to: V3) {
    let rings: Vec<Vec<f64>> = edges.iter().map(|e| turned_as(grown(e, by).at.into_iter().flatten().collect(), e)).collect();
    for t in triangulate(&rings).chunks_exact(6) {
        b.face_as(&[at([t[0], t[1]]), at([t[2], t[3]]), at([t[4], t[5]])], stone, part, seed, to);
    }
}

/// A raised sign: each of its pieces whole, as high as the others, so one sees one.
fn sign(b: &mut Build, pieces: &[Vec<Edge>], a: f64, panel: f64) {
    let (s, c) = (sin(a), cos(a));
    let at = |[x, y]: V2, up: f64| -> V3 {
        let (u, r) = (x * SIGN.unit, SIGN.at - y * SIGN.unit);
        [u * c + r * s, r * c - u * s, ring_at(r) + up]
    };
    let relief = Relief { low: 0.0003, high: RISE.symbol, fine: SIGN.fine, bevel: SIGN.bevel, edge: SIGN.edge };
    for edges in pieces {
        raise(b, edges, &at, &relief, stone::SIGN, [0.0, 0.0, 1.0], stone::SIGN_SIDE);
        if room_in(edges) > SIGN.room {
            flat(b, edges, -SIGN.worn, &|q| at(q, RISE.symbol + 0.0002), [stone::RING, part::PANEL, panel], [0.0, 0.0, 1.0]);
        }
    }
}

/// About how big a circle fits in a piece of a sign (a bar's is half its width).
fn room_in(edges: &[Edge]) -> f64 {
    let around = |at: &[V2]| at.iter().enumerate().fold(0.0, |all, (i, [x, y])| all + length([at[(i + 1) % at.len()][0] - x, at[(i + 1) % at.len()][1] - y]));
    let long = edges.iter().fold(0.0, |sum, e| sum + around(&e.at));
    let area = |e: &Edge| (if e.hole { -1.0 } else { 1.0 }) * ring_area(&e.at.iter().flatten().copied().collect::<Vec<f64>>()).abs();
    edges.iter().fold(0.0, |sum, e| sum + area(e)).abs() / long
}

/// An edge's corners in the order the triangles are cut by: a hole's the other way round from what it is in.
fn turned_as(ring: Vec<f64>, edge: &Edge) -> Vec<f64> {
    if (ring_area(&ring) > 0.0) != edge.hole {
        return ring;
    }
    ring.chunks_exact(2).rev().flatten().copied().collect()
}
