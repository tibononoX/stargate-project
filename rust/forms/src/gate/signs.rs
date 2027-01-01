//! The signs on the gate's ring as they lie on it (today's `gate3d/signs.ts`): each drawn sign (`drawn`) turned, made as big as the others, its bars
//! given their breadth and their feet; an edge grown or shrunk; a gate's own point of origin made as big as the other signs.
use std::f64::consts::PI;

use base::sums::{cos, length, sin};
use rules::glyphs::{OWN_ORIGIN, glyph_by_id};
use rules::origin::origin_of;
use rules::ring::{GateSymbols, ring_of};

use super::drawn::{Bar, SIGNS, TURN, To};
use super::{V2, mix, sign};

/// One edge of a piece of a sign: its corners, in order round it; `hole`: what is inside it is empty.
#[derive(Clone, Debug, PartialEq)]
pub struct Edge {
    pub at: Vec<V2>,
    pub hole: bool,
}

/// How broad a bar is, how broad its foot, how far up the bar that goes, how hollow its sole.
const BAR_WIDE: f64 = 6.0;
const BAR_FOOT: f64 = 13.5;
const BAR_LONG: f64 = 11.0;
const BAR_HOLLOW: f64 = 1.4;
/// How big a sign is as it lies on the ring: from corner to corner of its box, and its height at most, units.
pub const SIZE_ACROSS: f64 = 117.0;
pub const SIZE_TALL: f64 = 88.0;

/// The places a drawn thing goes through.
fn places(to: To) -> Vec<V2> {
    match to {
        To::P(xy) => xy.chunks_exact(2).map(|q| [q[0], q[1]]).collect(),
        To::D(x, y, r, sides) => (0..sides as usize).map(|i| [x + r * sin(((i as f64 + 0.5) / sides) * PI * 2.0), y - r * cos(((i as f64 + 0.5) / sides) * PI * 2.0)]).collect(),
    }
}

/// Places on the curve through these (Catmull-Rom).
fn curve(to: &[V2]) -> Vec<V2> {
    let at = |i: isize| to[i.clamp(0, to.len() as isize - 1) as usize];
    let mut all = vec![to[0]];
    for i in 0..to.len() as isize - 1 {
        for t in [1.0 / 3.0, 2.0 / 3.0, 1.0] {
            let (a, b, c, d) = (at(i - 1), at(i), at(i + 1), at(i + 2));
            let on =
                |k: usize| 0.5 * (2.0 * b[k] + (c[k] - a[k]) * t + (2.0 * a[k] - 5.0 * b[k] + 4.0 * c[k] - d[k]) * t * t + (3.0 * b[k] - a[k] - 3.0 * c[k] + d[k]) * t * t * t);
            all.push([on(0), on(1)]);
        }
    }
    all
}

#[derive(Clone, Copy)]
struct Place {
    x: f64,
    y: f64,
    half: f64,
}
/// A length, or 1 for none: what a way is divided by.
fn or_one(d: f64) -> f64 {
    if d == 0.0 || d.is_nan() { 1.0 } else { d }
}
/// A bar's end spread into a foot (`!`): the list from that end on.
fn spread(list: Vec<Place>, kind: u8, w: f64, curved: bool) -> Vec<Place> {
    if kind != b'!' {
        return list;
    }
    // (A curve's short steps, as far as the foot goes, taken as one.)
    let (end, mut rest) = (list[0], &list[1..]);
    while rest.len() > 1 && curved && length([rest[0].x - end.x, rest[0].y - end.y]) < BAR_LONG {
        rest = &rest[1..];
    }
    let far = length([rest[0].x - end.x, rest[0].y - end.y]);
    let long = BAR_LONG.min(far * 0.75);
    let along = |d: f64, half: f64| Place { x: mix(end.x, rest[0].x, d / far), y: mix(end.y, rest[0].y, d / far), half };
    let mut out = vec![along(0.0, BAR_FOOT / 2.0), along(0.42 * long, mix(w / 2.0, BAR_FOOT / 2.0, 0.4)), along(long, w / 2.0)];
    out.extend_from_slice(rest);
    out
}

/// A bar's edges: one all round it, or, closed on itself, one on each side.
fn edges_of(to: &[V2], bar: &Bar) -> Vec<Edge> {
    let (w, ends, is_loop) = (bar.w.unwrap_or(BAR_WIDE), bar.ends.as_bytes(), bar.ends == "o");
    let mut line: Vec<Place> = if bar.bent { curve(to) } else { to.to_vec() }.iter().map(|&[x, y]| Place { x, y, half: w / 2.0 }).collect();
    if !is_loop {
        line = spread(line, ends[0], w, bar.bent);
        line.reverse();
        line = spread(line, ends[1], w, bar.bent);
        line.reverse();
    }
    let n = line.len() as isize;
    let way = |a: isize, b: isize| -> V2 {
        let (u, v) = (line[((a + n) % n) as usize], line[((b + n) % n) as usize]);
        let d = or_one(length([v.x - u.x, v.y - u.y]));
        [(v.x - u.x) / d, (v.y - u.y) / d]
    };
    // Across each joint, as far out as keeps the bar as broad (a sharp one's point cut short).
    let (mut left, mut right) = (Vec::new(), Vec::new());
    for (i, q) in line.iter().enumerate() {
        let i = i as isize;
        let before = if is_loop || i > 0 { way(i - 1, i) } else { way(i, i + 1) };
        let after = if is_loop || i < n - 1 { way(i, i + 1) } else { before };
        let across = [-(before[1] + after[1]), before[0] + after[0]];
        let size = or_one(length(across));
        let k = (q.half / size) * (2.0 / size).min(3.0);
        left.push([q.x + across[0] * k, q.y + across[1] * k]);
        right.push([q.x - across[0] * k, q.y - across[1] * k]);
    }
    if is_loop {
        let area = |r: &[V2]| r.iter().enumerate().fold(0.0, |sum, (i, [x, y])| sum + x * r[(i + 1) % r.len()][1] - y * r[(i + 1) % r.len()][0]).abs();
        let (outer, inner) = if area(&left) > area(&right) { (left, right) } else { (right, left) };
        return vec![Edge { at: outer, hole: false }, Edge { at: inner, hole: true }];
    }
    let sole = |kind: u8, end: Place, [x, y]: V2| (kind == b'!').then_some([end.x + x * BAR_HOLLOW, end.y + y * BAR_HOLLOW]);
    let mut at = left;
    at.extend(sole(ends[1], line[n as usize - 1], way(n - 1, n - 2)));
    at.extend(right.into_iter().rev());
    at.extend(sole(ends[0], line[0], way(0, 1)));
    vec![Edge { at, hole: false }]
}

/// The box round some pieces: its middle (x, y), its size (w, h).
fn box_of(pieces: &[Vec<Edge>]) -> [f64; 4] {
    let (mut x, mut y) = ([f64::INFINITY, f64::NEG_INFINITY], [f64::INFINITY, f64::NEG_INFINITY]);
    for q in pieces.iter().flatten().flat_map(|e| &e.at) {
        x = [x[0].min(q[0]), x[1].max(q[0])];
        y = [y[0].min(q[1]), y[1].max(q[1])];
    }
    [(x[0] + x[1]) / 2.0, (y[0] + y[1]) / 2.0, x[1] - x[0], y[1] - y[0]]
}

/// A sign's pieces as it lies on the ring, each with its edges, its middle at 0, 0: as big as the others are, its bars as broad. None: no such letter.
pub fn sign_of(letter: char) -> Vec<Vec<Edge>> {
    let Some(index) = SIGNS.iter().position(|s| s.0 == letter) else { return Vec::new() };
    let (drawn, a) = (SIGNS[index].1, (TURN[index] * PI) / 180.0);
    let made = |k: f64| -> Vec<Vec<Edge>> {
        let lay = |[x, y]: V2| -> V2 { [k * ((x - 50.0) * cos(a) - (y - 50.0) * sin(a)), k * ((x - 50.0) * sin(a) + (y - 50.0) * cos(a))] };
        let laid = |to: To| places(to).into_iter().map(lay).collect::<Vec<V2>>();
        let bars = drawn.bars.iter().map(|bar| edges_of(&laid(bar.to), bar));
        bars.chain(drawn.plates.iter().map(|plate| vec![Edge { hole: false, at: laid(*plate) }])).collect()
    };
    // (Its bars and feet don't grow with it: a few tries.)
    let mut k = 1.0;
    for _ in 0..4 {
        let [_, _, w, h] = box_of(&made(k));
        k *= ((SIZE_ACROSS * drawn.small) / length([w, h])).min(SIZE_TALL / h);
    }
    let mut pieces = made(k);
    let [x, y, _, _] = box_of(&pieces);
    for q in pieces.iter_mut().flatten().flat_map(|e| &mut e.at) {
        *q = [q[0] - x, q[1] - y];
    }
    pieces
}

/// An edge with so much more stone all along it, units (less: below 0), its corners kept one for one (a sharp one's cut short).
pub fn grown(edge: &Edge, by: f64) -> Edge {
    let (at, n) = (&edge.at, edge.at.len());
    let turn = at.iter().enumerate().fold(0.0, |sum, (i, [x, y])| sum + x * at[(i + 1) % n][1] - y * at[(i + 1) % n][0]);
    let way = sign(turn) * if edge.hole { -1.0 } else { 1.0 };
    let out = |a: V2, b: V2| -> V2 {
        let d = or_one(length([b[0] - a[0], b[1] - a[1]]));
        [((b[1] - a[1]) / d) * way, (-(b[0] - a[0]) / d) * way]
    };
    let moved = |(i, q): (usize, &V2)| -> V2 {
        let (u, v) = (out(at[(i + n - 1) % n], *q), out(*q, at[(i + 1) % n]));
        let k = (2.0 * by) / ((u[0] + v[0]) * (u[0] + v[0]) + (u[1] + v[1]) * (u[1] + v[1])).max(0.7);
        [q[0] + (u[0] + v[0]) * k, q[1] + (u[1] + v[1]) * k]
    };
    Edge { hole: edge.hole, at: at.iter().enumerate().map(moved).collect() }
}

/// How wide and tall a sign is as it lies on the ring.
pub fn sign_box(letter: char) -> V2 {
    let [_, _, w, h] = box_of(&sign_of(letter));
    [w, h]
}

/// How much is taken off each side of a point of origin's strokes, units: they come down to about the other signs' bars.
const OWN_THIN: f64 = 1.7;
/// A gate's own point of origin as it lies on the ring, as big as the other signs: from its shapes as they are drawn in a square 100 wide (today's
/// `originOf`), each its outline and that of the hole in it.
pub fn origin_sign(shapes: &[(Vec<V2>, Option<Vec<V2>>)]) -> Vec<Vec<Edge>> {
    let piece = |(at, hole): &(Vec<V2>, Option<Vec<V2>>)| {
        std::iter::once(Edge { at: at.clone(), hole: false }).chain(hole.iter().map(|h| Edge { at: h.clone(), hole: true })).collect::<Vec<Edge>>()
    };
    let pieces: Vec<Vec<Edge>> = shapes.iter().map(piece).collect();
    let [x, y, w, h] = box_of(&pieces);
    let k = (SIZE_ACROSS / length([w, h])).min(SIZE_TALL / h);
    let sized = |e: &Edge| grown(&Edge { hole: e.hole, at: e.at.iter().map(|[u, v]| [k * (u - x), k * (v - y)]).collect() }, -OWN_THIN);
    pieces.iter().map(|edges| edges.iter().map(sized).collect()).collect()
}

/// A gate's signs by slot, clockwise from the top at rest, its point of origin the first (rules `ring`, `origin`, by its world's seed): what `ring::ring_mesh` is given.
pub fn ring_signs(gate: GateSymbols, world: u32) -> Vec<Vec<Vec<Edge>>> {
    let sign = |id| if id == OWN_ORIGIN { origin_sign(&origin_of(gate.address, world)) } else { glyph_by_id(id).map_or_else(Vec::new, |g| sign_of(g.letter)) };
    ring_of(gate).into_iter().map(sign).collect()
}
