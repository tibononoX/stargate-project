//! What a point of origin is drawn with: places and ways, a stroke along a path as one outline, the rarer kind's parts as shapes.
use std::f64::consts::PI;

use base::sums::{atan2, cos, length, sin};

use super::{OriginShape, P};

/// A piece of a stroke: from a place to the next.
pub(super) type Piece = [P; 2];
/// A stroke's end spread out: from so far back, to so far past it, so much to each side, cut so much aslant.
#[derive(Clone, Copy)]
pub(super) struct Flare {
    pub back: f64,
    pub out: f64,
    pub big: f64,
    pub lean: f64,
}
/// A part of the rarer kind: a line (its `ends` those flared: 1 the first, 2 the last), an area, a disc (x, y, r), a ring (x, y, r, its breadth).
pub(super) enum Part {
    Line { at: Vec<P>, ends: u8, closed: bool, wide: f64 },
    Area(Vec<P>),
    Disc(f64, f64, f64),
    Ring(f64, f64, f64, f64),
}
/// How broad the rarer kind's lines are.
pub(super) const WIDE: f64 = 9.5;

/// JavaScript's `Math.min` and `Math.max`: what is no number wins, and -0 is under 0.
pub(super) fn least(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a < b || (a == b && a.is_sign_negative()) {
        a
    } else {
        b
    }
}
pub(super) fn most(a: f64, b: f64) -> f64 {
    if a.is_nan() || b.is_nan() {
        f64::NAN
    } else if a > b || (a == b && a.is_sign_positive()) {
        a
    } else {
        b
    }
}
/// A length, or 1 for none: what a way is divided by.
pub(super) fn or_one(d: f64) -> f64 {
    if d == 0.0 || d.is_nan() { 1.0 } else { d }
}

pub(super) fn far(a: P, b: P) -> f64 {
    length([a[0] - b[0], a[1] - b[1]])
}
pub(super) fn on(p: P, way: f64, long: f64) -> P {
    [p[0] + cos(way) * long, p[1] + sin(way) * long]
}
pub(super) fn way_of(a: P, b: P) -> f64 {
    atan2(b[1] - a[1], b[0] - a[0])
}
/// A path's pieces; `closed`: the first from its last place to its first.
pub(super) fn pieces(path: &[P], closed: bool) -> Vec<Piece> {
    let n = path.len();
    if closed { (0..n).map(|i| [path[(i + n - 1) % n], path[i]]).collect() } else { path.windows(2).map(|w| [w[0], w[1]]).collect() }
}
/// How far a piece of a stroke is from another.
pub(super) fn gap(a: Piece, b: Piece) -> f64 {
    let mut near = 1e9;
    for i in 0..=6 {
        for j in 0..=6 {
            let (s, t) = (f64::from(i) / 6.0, f64::from(j) / 6.0);
            let x = a[0][0] + (a[1][0] - a[0][0]) * s - b[0][0] - (b[1][0] - b[0][0]) * t;
            let y = a[0][1] + (a[1][1] - a[0][1]) * s - b[0][1] - (b[1][1] - b[0][1]) * t;
            near = least(near, length([x, y]));
        }
    }
    near
}
/// What these places take: left, top, right, bottom.
pub(super) fn box_of<'a>(paths: impl IntoIterator<Item = &'a [P]>) -> [f64; 4] {
    let mut b = [1e9, 1e9, -1e9, -1e9];
    for [x, y] in paths.into_iter().flatten() {
        b = [least(b[0], *x), least(b[1], *y), most(b[2], *x), most(b[3], *y)];
    }
    b
}

/// An end's corners, going out, from the side that is on its left; `w`, `v`: how broad the stroke is at its end `p`, and at the place before, `q`.
fn end(f: Flare, p: P, q: P, w: f64, v: f64) -> [P; 4] {
    let (out, long) = (way_of(q, p), far(p, q));
    let back = least(f.back, long * 0.6);
    let b = on(p, out, -back);
    let held = (w + ((v - w) * back) / long) / 2.0;
    [on(b, out + PI / 2.0, held), on(on(p, out, f.out + f.lean), out + PI / 2.0, f.big), on(on(p, out, f.out - f.lean), out - PI / 2.0, f.big), on(b, out - PI / 2.0, held)]
}
/// A stroke along a path, so wide at each of its places, its corners come to their point: one outline (closed, with a hole), so that it has no seams.
pub(super) fn stroke_of(path: &[P], wide: &[f64], closed: bool, first: Option<Flare>, last: Option<Flare>) -> OriginShape {
    let n = path.len();
    let at = |i: isize| if closed { path[(i + n as isize) as usize % n] } else { path[i.clamp(0, n as isize - 1) as usize] };
    let (mut left, mut right) = (Vec::with_capacity(n), Vec::with_capacity(n));
    for (i, &p) in path.iter().enumerate() {
        let (a, b) = (at(i as isize - 1), at(i as isize + 1));
        // (An open stroke's first place has none before it, its last none after.)
        let (is_first, is_last) = (!closed && i == 0, !closed && i == n - 1);
        let w1 = if is_first { way_of(p, b) } else { way_of(a, p) };
        let w2 = if is_last { way_of(a, p) } else { way_of(p, b) };
        let half = atan2(sin(w2 - w1), cos(w2 - w1)) / 2.0;
        let (m, long) = (w1 + half + PI / 2.0, wide[i] / 2.0 / most(0.3, cos(half)));
        left.push(on(p, m, long));
        right.push(on(p, m, -long));
    }
    if closed {
        let size = |l: &[P]| {
            let [x0, y0, x1, y1] = box_of([l]);
            (x1 - x0) * (y1 - y0)
        };
        return if size(&left) > size(&right) { (left, Some(right)) } else { (right, Some(left)) };
    }
    let mut all = left[1..n - 1].to_vec();
    match last {
        Some(f) => all.extend(end(f, path[n - 1], path[n - 2], wide[n - 1], wide[n - 2])),
        None => all.extend([left[n - 1], right[n - 1]]),
    }
    all.extend(right[1..n - 1].iter().rev());
    match first {
        Some(f) => all.extend(end(f, path[0], path[1], wide[0], wide[1])),
        None => all.extend([right[0], left[0]]),
    }
    (all, None)
}

fn round(x: f64, y: f64, r: f64) -> impl Iterator<Item = P> {
    (0..20).map(move |i| on([x, y], (f64::from(i) * PI) / 10.0, r))
}
/// A part of the rarer kind's as a shape, each place moved so.
pub(super) fn shape_of(p: &Part, to: &dyn Fn(P) -> P) -> OriginShape {
    match p {
        Part::Area(area) => (area.iter().map(|q| to(*q)).collect(), None),
        Part::Disc(x, y, r) => (round(*x, *y, *r).map(to).collect(), None),
        Part::Ring(x, y, r, w) => (round(*x, *y, r + w / 2.0).map(to).collect(), Some(round(*x, *y, r - w / 2.0).map(to).collect())),
        Part::Line { at, ends, closed, wide } => {
            let s = wide / WIDE;
            let flare = Flare { back: 12.0 * s, out: 3.0 * s, big: 9.0 * s, lean: 0.0 };
            let line: Vec<P> = at.iter().map(|q| to(*q)).collect();
            stroke_of(&line, &vec![*wide; at.len()], *closed, (ends & 1 != 0).then_some(flare), (ends & 2 != 0).then_some(flare))
        }
    }
}
