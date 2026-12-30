//! How a rock breaks: blocks as cracks cut them, their corners and edges broken off; beds piled on one another; basalt's columns; rock that splinters;
//! and lumps, with no crack to follow. What a kind's stones are made of: `ways.rs`.
use core::f64::consts::PI;

use base::stream::Stream;
use base::sums::{cos, length, sin, sqrt};

use super::kinds::Stone;
use super::solid::Side;
use super::{V3, dot, spun, unit};

/// One solid piece of a rock: its sides and the way across its beds; how worn (0: as it broke, its edges' rims alone), how uneven then; how wide its
/// edges' rim; its own tone; drawn as it is told, where no flat sides hold it (`arches.rs`).
#[derive(Clone, Debug)]
pub struct Piece {
    pub sides: Vec<Side>,
    pub up: V3,
    pub wear: u32,
    pub rough: f64,
    pub rim: f64,
    pub tone: f64,
    pub drawn: Option<super::arches::Drawn>,
}
/// A solid not yet a piece: its sides, its beds' way.
pub(super) type Solid = (Vec<Side>, V3);
/// How a block is cut: how far off square, how many of its corners and of its edges broke off.
pub(super) type Cut = (f64, u32, u32);
const ROUND: f64 = 2.0 * PI;
const UP: V3 = [0.0, 1.0, 0.0];

pub(super) fn between(r: &mut Stream, a: f64, b: f64) -> f64 {
    a + (b - a) * r.share()
}
pub(super) fn sign(r: &mut Stream) -> f64 {
    if r.share() < 0.5 { 1.0 } else { -1.0 }
}
/// (Nothing of nothing.)
fn sign_of(v: f64) -> f64 {
    if v > 0.0 {
        1.0
    } else if v < 0.0 {
        -1.0
    } else {
        v
    }
}

/// A block as cracks cut it: three pairs of sides, nearly square to one another (`askew`), `size` its halves along x, y and z; then some of its
/// corners and edges broken off, and its broad sides in two, one part at a slant to the other.
pub(super) fn block(r: &mut Stream, size: V3, (askew, corners, chips): Cut, deep: f64) -> Solid {
    let least = size[0].min(size[1]).min(size[2]);
    let mut sides: Vec<Side> = Vec::new();
    for (k, long) in size.iter().enumerate() {
        for s in [1.0, -1.0] {
            let mut way = [0.0; 3];
            for (i, w) in way.iter_mut().enumerate() {
                *w = if i == k { s } else { (r.share() - 0.5) * 2.0 * askew };
            }
            let n = unit(way);
            sides.push(Side { n, d: long * between(r, 0.9, 1.06) });
        }
    }
    let off = |sides: &mut Vec<Side>, way: V3, at: V3, depth: f64| {
        let n = unit(way);
        sides.push(Side { n, d: dot(n, at) - depth });
    };
    for _ in 0..corners {
        let s = [sign(r), sign(r), sign(r)];
        let mut way = [0.0; 3];
        for k in 0..3 {
            way[k] = s[k] * between(r, 0.55, 1.25) * least / size[k];
        }
        let at: V3 = core::array::from_fn(|k| s[k] * size[k]);
        let depth = least * between(r, 0.12, 0.62) * deep;
        off(&mut sides, way, at, depth);
    }
    for _ in 0..chips {
        let k = (r.share() * 3.0).floor() as usize;
        let s = [sign(r), sign(r), sign(r)];
        let mut way = [0.0; 3];
        for j in 0..3 {
            way[j] = if j == k { (r.share() - 0.5) * 0.5 } else { s[j] * between(r, 0.45, 1.2) };
        }
        let at: V3 = core::array::from_fn(|j| if j == k { 0.0 } else { s[j] * size[j] });
        let depth = least * between(r, 0.04, 0.22) * deep;
        off(&mut sides, way, at, depth);
    }
    for i in 0..4 {
        let k = (r.share() * 3.0).floor() as usize;
        let s = if i > 0 { sign(r) } else { 1.0 };
        let which = if i > 0 { k } else { 1 };
        let mut tilt = [0.0; 3];
        for (j, t) in tilt.iter_mut().enumerate() {
            *t = if j == which { s } else { (r.share() - 0.5) * 0.7 };
        }
        let at: V3 = core::array::from_fn(|j| if j == which { s * size[j] } else { 0.0 });
        let depth = least * between(r, 0.0, 0.1);
        off(&mut sides, tilt, at, depth);
    }
    (sides, UP)
}
/// Sides turned round a way, then moved.
pub(super) fn turned((sides, up): Solid, axis: V3, a: f64) -> Solid {
    (sides.into_iter().map(|s| Side { n: spun(s.n, axis, a), d: s.d }).collect(), spun(up, axis, a))
}
pub(super) fn moved((sides, up): Solid, to: V3) -> Solid {
    (sides.into_iter().map(|s| Side { n: s.n, d: s.d + dot(s.n, to) }).collect(), up)
}
pub(super) fn turned_piece(p: Piece, axis: V3, a: f64) -> Piece {
    let (sides, up) = turned((p.sides, p.up), axis, a);
    Piece { sides, up, ..p }
}
pub(super) fn moved_piece(p: Piece, to: V3) -> Piece {
    let (sides, up) = moved((p.sides, p.up), to);
    Piece { sides, up, ..p }
}
/// A block laid: leaning a little any way, turned about the up way, its middle there.
pub(super) fn laid(r: &mut Stream, solid: Solid, lean: f64, at: V3) -> Solid {
    let way = [cos(r.share() * ROUND), 0.0, sin(r.share() * ROUND)];
    let about = r.share() * ROUND;
    let by = lean * (r.share() - 0.5) * 2.0;
    moved(turned(turned(solid, UP, about), unit(way), by), at)
}
pub(super) fn whole((sides, up): Solid, style: &Stone, wear: u32, tone: f64) -> Piece {
    Piece { sides, up, wear, rough: if wear > 0 { style.rough } else { 0.0 }, rim: style.rim, tone, drawn: None }
}

/// A block in its beds: piled on one another, each a little wider or narrower than the next, its own corners broken.
pub(super) fn bedded(r: &mut Stream, size: V3, style: &Stone, wear: u32, thick: f64) -> Vec<Piece> {
    let (all, _) = block(r, size, (style.askew, style.corners, 1), 1.0);
    let mut out = Vec::new();
    let mut y = -size[1];
    while y < size[1] - 0.02 {
        let top = size[1].min(y + thick * between(r, 0.65, 1.45));
        let high = if size[1] - top < 0.4 * thick { size[1] } else { top };
        let (x, z) = ((r.share() - 0.5) * 0.06, (r.share() - 0.5) * 0.06);
        let k = between(r, 0.88, 1.04);
        let mut own: Vec<Side> = all.iter().filter(|s| s.n[1].abs() < 0.8).map(|s| Side { n: s.n, d: s.d * k + s.n[0] * x + s.n[2] * z }).collect();
        for _ in 0..4 {
            let a = r.share() * ROUND;
            let n = unit([cos(a), (r.share() - 0.5) * 0.7, sin(a)]);
            own.push(Side { n, d: dot(n, [sign_of(n[0]) * size[0], (y + high) / 2.0, sign_of(n[2]) * size[2]]) - between(r, 0.05, 0.3) * size[2] });
        }
        own.push(Side { n: UP, d: high });
        own.push(Side { n: [0.0, -1.0, 0.0], d: -y + 0.01 });
        let tone = between(r, 0.95, 1.05);
        out.push(Piece { sides: own, up: UP, wear, rough: if wear > 0 { style.rough * 0.5 } else { 0.0 }, rim: style.rim.min(0.3 * (high - y)), tone, drawn: None });
        y = high;
    }
    out
}
/// A basalt column of about so many sides (3 to 8), `long` its half length along y.
pub(super) fn column(r: &mut Stream, radius: f64, long: f64, at: V3, sides: u32) -> Solid {
    let many = if r.share() < 0.35 { (sides + 1).min(8) } else { sides };
    let from = r.share();
    let mut round: Vec<Side> = Vec::new();
    for i in 0..many {
        let a = ((f64::from(i) + from + (r.share() - 0.5) * 0.28) / f64::from(many)) * 2.0 * PI;
        round.push(Side { n: [cos(a), 0.0, sin(a)], d: radius * between(r, 0.9, 1.08) });
    }
    for s in [1.0, -1.0] {
        let n = unit([(r.share() - 0.5) * 0.3, s, (r.share() - 0.5) * 0.3]);
        round.push(Side { n, d: long });
    }
    for _ in 0..3 {
        let a = r.share() * ROUND;
        let n = unit([cos(a), between(r, 0.5, 1.6), sin(a)]);
        round.push(Side { n, d: dot(n, [cos(a) * radius, long, sin(a) * radius]) - radius * between(r, 0.08, 0.4) });
    }
    moved((round, UP), at)
}
/// Rock that splinters: no pair of sides alike, a dozen flat ones any way.
pub(super) fn splinter(r: &mut Stream, size: V3) -> Solid {
    let mut sides = Vec::new();
    for i in 0..13 {
        let up = 1.0 - (2.0 * (f64::from(i) + 0.5)) / 13.0;
        let a = f64::from(i) * 2.4 + (r.share() - 0.5) * 0.9;
        let flat = sqrt(1.0 - up * up);
        let n = unit([cos(a) * flat + (r.share() - 0.5) * 0.3, up, sin(a) * flat + (r.share() - 0.5) * 0.3]);
        sides.push(Side { n, d: length([n[0] * size[0], n[1] * size[1], n[2] * size[2]]) * between(r, 0.72, 1.0) });
    }
    let up = unit([r.share() - 0.5, r.share(), r.share() - 0.5]);
    (sides, up)
}
/// A lump, no crack to follow: `many` small sides any way round its three halves, each so far out (its share of the way to its ellipsoid).
pub(super) fn lump(r: &mut Stream, size: V3, many: u32, [least, most]: [f64; 2]) -> Solid {
    let from = r.share() * ROUND;
    let sides = (0..many)
        .map(|i| {
            let up = 1.0 - (2.0 * (f64::from(i) + 0.5)) / f64::from(many);
            let a = from + f64::from(i) * 2.399_963 + (r.share() - 0.5) * 0.3;
            let flat = sqrt(1.0 - up * up);
            // (Ways even over a ball, drawn out as the lump is: even over it too.)
            let n = unit([cos(a) * flat / size[0], up / size[1], sin(a) * flat / size[2]]);
            Side { n, d: length([n[0] * size[0], n[1] * size[1], n[2] * size[2]]) * between(r, least, most) }
        })
        .collect();
    (sides, UP)
}

