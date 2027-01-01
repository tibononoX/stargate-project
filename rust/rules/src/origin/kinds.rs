//! Stars' lines, before they are set in their square: each kind of them drawn from the middle, along a way.
use super::stroke::{on, way_of};
use super::{Chance, HALF, P, ROUND};

/// A line of a symbol: a path, closed or not, its ends flared (1 the first, 2 the last); `full`: a solid piece, its outline.
pub(super) struct Stroke {
    pub path: Vec<P>,
    pub ends: u8,
    pub closed: bool,
    pub full: bool,
}
fn open(path: Vec<P>, ends: u8) -> Stroke {
    Stroke { path, ends, closed: false, full: false }
}
fn round(path: Vec<P>) -> Stroke {
    Stroke { path, ends: 0, closed: true, full: false }
}
fn solid(path: Vec<P>) -> Stroke {
    Stroke { path, ends: 0, closed: false, full: true }
}
const MIDDLE: P = [0.0, 0.0];
/// A quarter turn.
const QUARTER: f64 = 1.571;

/// A path of so many pieces from the middle, each turned from the last.
fn path(r: &mut Chance, way: &mut f64, n: usize, mut turns: impl FnMut(&mut Chance, usize) -> f64) -> Vec<P> {
    let mut out = vec![MIDDLE];
    for i in 0..n {
        let long = r.between(24.0, 52.0);
        out.push(on(out[i], *way, long));
        *way += turns(r, i);
    }
    out
}
/// One way, then the other: a zigzag's turns.
fn zig(i: usize) -> f64 {
    if i % 2 == 1 { -1.0 } else { 1.0 }
}
/// A piece out of a place, so long; with these odds another on it, turned so far.
fn spur(r: &mut Chance, from: P, way: f64, long: [f64; 2], odds: f64, turn: [f64; 2]) -> Vec<P> {
    let first = on(from, way, r.between(long[0], long[1]));
    if r.under(odds) {
        let bent = way + r.one() * r.between(turn[0], turn[1]);
        vec![from, first, on(first, bent, r.between(18.0, 28.0))]
    } else {
        vec![from, first]
    }
}

fn branch(r: &mut Chance, mut way: f64) -> Vec<Stroke> {
    let side = r.one();
    let n = 2 + r.whole(2);
    let main = path(r, &mut way, n, |r, i| side * zig(i) * r.between(0.4, 1.3));
    let at = 1 + r.whole(main.len() - 2);
    let (a, p, b) = (main[at - 1], main[at], main[at + 1]);
    // (Out on the side its bend leaves open.)
    let out = way_of([(a[0] + b[0]) / 2.0, (a[1] + b[1]) / 2.0], p) + r.between(-0.5, 0.5);
    vec![open(main, 3), open(spur(r, p, out, [22.0, 38.0], 0.3, [0.7, 1.4]), 2)]
}
fn looped(r: &mut Chance, way: f64) -> Vec<Stroke> {
    let n = if r.under(0.55) { 3 } else { 4 };
    let mut ring = Vec::with_capacity(n);
    for i in 0..n {
        let to = way + ((i as f64 + r.between(-0.2, 0.2)) * ROUND) / n as f64;
        ring.push(on(MIDDLE, to, r.between(22.0, 44.0)));
    }
    // (A bare triangle is one of the glyphs': always a tail.)
    if n == 3 || r.under(0.75) {
        let c = ring[r.whole(n)];
        let tail = way_of(MIDDLE, c) + r.between(-0.7, 0.7);
        return vec![round(ring), open(spur(r, c, tail, [20.0, 36.0], 0.4, [0.7, 1.5]), 2)];
    }
    vec![round(ring)]
}
/// A place so far along the way, and so far to its side.
fn laid(way: f64, x: f64, y: f64) -> P {
    on(on(MIDDLE, way, x), way + QUARTER, y)
}
/// A solid body on two legs, or with two arms.
fn body(r: &mut Chance, way: f64) -> Vec<Stroke> {
    let (a, b) = (r.between(13.0, 20.0), r.between(20.0, 28.0));
    let first = laid(way, -a, r.between(-5.0, 5.0));
    let second = laid(way, a, r.between(-5.0, 5.0));
    let third = laid(way, b, -r.between(24.0, 32.0));
    let flat = vec![first, second, third, laid(way, -b, -r.between(20.0, 30.0))];
    let mut lines = Vec::new();
    for (k, c) in [(-1.0, first), (1.0, second)] {
        let out = way + QUARTER - k * r.between(0.1, 0.6);
        let knee = on(c, out, r.between(17.0, 24.0));
        let leg = if r.under(0.6) {
            let down = way + QUARTER + k * r.between(-0.3, 0.8);
            vec![c, knee, on(knee, down, r.between(17.0, 24.0))]
        } else {
            vec![c, knee]
        };
        lines.push(open(leg, 2));
    }
    lines.insert(0, solid(flat));
    lines
}
/// A wedge, with a stroke out of its base or its tip.
fn wedge(r: &mut Chance, way: f64) -> Vec<Stroke> {
    let base = r.between(26.0, 40.0);
    let tip = on(MIDDLE, way, r.between(26.0, 40.0));
    let full = solid(vec![on(MIDDLE, way + 1.57, base / 2.0), on(MIDDLE, way - 1.57, base / 2.0), tip]);
    let out = if r.under(0.5) { way + HALF + r.between(-0.5, 0.5) } else { way + r.one() * r.between(1.1, 1.9) };
    let from_tip = !r.under(0.5);
    let start = if from_tip { tip } else { MIDDLE };
    let to = if from_tip { way + r.between(-0.6, 0.6) } else { out };
    let first = on(start, to, r.between(26.0, 46.0));
    let stroke = if r.under(0.6) {
        let bent = way_of(start, first) + r.one() * r.between(0.6, 1.5);
        vec![start, first, on(first, bent, r.between(20.0, 36.0))]
    } else {
        vec![start, first]
    };
    vec![full, open(stroke, 2)]
}

/// A kind's lines, from the middle, along this way.
pub(super) fn lines_of(kind: &str, r: &mut Chance, way: f64) -> Vec<Stroke> {
    match kind {
        "branch" => branch(r, way),
        "loop" => looped(r, way),
        "body" => body(r, way),
        _ => wedge(r, way),
    }
}
