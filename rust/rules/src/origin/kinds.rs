//! The common kind's lines, before they are set in their square: each kind of them drawn from the middle, along a way.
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
/// A quarter turn, as today's has it.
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

fn arc(r: &mut Chance, mut way: f64) -> Vec<Stroke> {
    let (bend, n) = (r.one() * r.between(0.5, 1.5), 8);
    let mut curve = vec![MIDDLE];
    for i in 0..n {
        way += bend / n as f64;
        curve.push(on(curve[i], way, 11.0));
    }
    // (Half of them with a straight piece on, as a ladle's.)
    if r.under(0.6) {
        let out = way - r.one() * r.between(0.6, 1.5);
        curve.push(on(curve[n], out, r.between(22.0, 38.0)));
    }
    vec![open(curve, 3)]
}
/// From one side to the other, or curling round: a hook, an open shape.
fn bends(r: &mut Chance, mut way: f64) -> Vec<Stroke> {
    let (curls, side) = (r.under(0.5), r.one());
    let n = 2 + r.whole(3);
    vec![open(path(r, &mut way, n, |r, i| (if curls { side } else { side * zig(i) }) * r.between(0.55, 1.75)), 3)]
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
/// A long bent line, broken at one or two of its bends.
fn broken(r: &mut Chance, mut way: f64) -> Vec<Stroke> {
    let (n, side) = (3 + r.whole(3), r.one());
    let whole = path(r, &mut way, n, |r, i| side * zig(i) * r.between(0.5, 1.5));
    let first_break = 1 + r.whole(n - 1);
    let breaks = [Some(first_break), if r.under(0.55) { Some(1 + r.whole(n - 1)) } else { None }];
    let (mut lines, mut from, mut first) = (Vec::new(), vec![whole[0]], 1);
    for i in 1..=n {
        let here = whole[i];
        if !breaks.contains(&Some(i)) {
            from.push(here);
            continue;
        }
        from.push(on(here, way_of(here, whole[i - 1]), 7.0));
        lines.push(open(std::mem::replace(&mut from, vec![on(here, way_of(here, whole[i + 1]), 7.0)]), first));
        first = 0;
    }
    lines.push(open(from, first + 2));
    lines
}
/// A long loop, rounded off by its many corners.
fn ring(r: &mut Chance, way: f64) -> Vec<Stroke> {
    let n = 6 + r.whole(3);
    let (a, b) = (40.0, r.between(13.0, 21.0));
    let mut round_it = Vec::with_capacity(n);
    for i in 0..n {
        let t = ((i as f64 + r.between(-0.16, 0.16)) * ROUND) / n as f64;
        let k = r.between(0.86, 1.1);
        round_it.push(on(on(MIDDLE, way, a * k * base::sums::cos(t)), way + QUARTER, b * k * base::sums::sin(t)));
    }
    let first = round_it[0];
    let mut lines = vec![round(round_it)];
    if r.under(0.3) {
        let out = way + r.between(-0.5, 0.5);
        lines.push(open(vec![first, on(first, out, r.between(18.0, 28.0))], 2));
    }
    lines
}
/// Two side by side, joined at an end or not.
fn twin(r: &mut Chance, way: f64) -> Vec<Stroke> {
    let long = r.between(60.0, 78.0);
    let off = r.between(20.0, 28.0) * r.one();
    let bend = r.between(-0.5, 0.5);
    let mut a = vec![MIDDLE, on(MIDDLE, way, long * r.between(0.4, 0.6))];
    a.push(on(a[1], way + bend, long * 0.5));
    let from = if r.under(0.5) { 0 } else { 1 };
    let mut b = Vec::new();
    for p in &a[from..] {
        let aside = on(*p, way + QUARTER, off * r.between(0.85, 1.15));
        b.push(on(aside, way, r.between(-5.0, 5.0)));
    }
    if r.under(0.5) {
        a.extend(b.into_iter().rev());
        return vec![open(a, 3)];
    }
    vec![open(a, 3), open(b, 3)]
}
/// A place so far along the way, and so far to its side.
fn laid(way: f64, x: f64, y: f64) -> P {
    on(on(MIDDLE, way, x), way + QUARTER, y)
}
/// Two bowed at one another, held by bars or by what lies between.
fn bone(r: &mut Chance, way: f64) -> Vec<Stroke> {
    let (w, mid) = (r.between(17.0, 24.0), r.between(7.0, 10.0));
    let mut bow = |k: f64| -> [P; 4] {
        let first = laid(way, -40.0, k * w * r.between(0.85, 1.1));
        [first, laid(way, -13.0, k * mid), laid(way, 13.0, k * mid), laid(way, 40.0, k * w * r.between(0.85, 1.1))]
    };
    let (a, b) = (bow(1.0), bow(-1.0));
    let held = r.share();
    if held < 0.45 {
        vec![round(vec![a[0], a[1], a[2], a[3], b[3], b[2], b[1], b[0]])]
    } else if held < 0.75 {
        vec![open(vec![a[0], a[1], b[1], b[0]], 3), open(vec![a[3], a[2], b[2], b[3]], 3)]
    } else {
        vec![open(a.to_vec(), 3), open(b.to_vec(), 3)]
    }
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
fn wedges(r: &mut Chance, way: f64) -> Vec<Stroke> {
    let n = 2 + r.whole(2);
    let turn = r.between(0.0, ROUND);
    let mut lines = Vec::new();
    for i in 0..n {
        let c = on(on(MIDDLE, way, i as f64 * 34.0), way + QUARTER, r.between(-9.0, 9.0));
        let big = r.between(11.0, 16.0);
        lines.push(solid((0..3).map(|k| on(c, turn + f64::from(k) * 2.094 + r.between(-0.25, 0.25), big)).collect()));
    }
    lines
}
/// Two wedges point to point: one piece, narrow at its waist.
fn glass(r: &mut Chance, way: f64) -> Vec<Stroke> {
    let lean = r.between(-10.0, 10.0);
    let mut end = |k: f64| -> [P; 2] {
        let (x, y) = (k * r.between(26.0, 40.0), r.between(13.0, 24.0) + lean * k);
        let (u, v) = (k * r.between(26.0, 40.0), -r.between(13.0, 24.0) + lean * k);
        [laid(way, x, y), laid(way, u, v)]
    };
    let (l, m) = (end(-1.0), end(1.0));
    let mut lines = vec![solid(vec![l[0], laid(way, 0.0, 3.5), m[0], m[1], laid(way, 0.0, -3.5), l[1]])];
    if r.under(0.4) {
        let out = way + r.between(2.2, 3.0);
        lines.push(open(vec![l[0], on(l[0], out, r.between(22.0, 32.0))], 2));
    }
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
        "arc" => arc(r, way),
        "path" => bends(r, way),
        "branch" => branch(r, way),
        "loop" => looped(r, way),
        "broken" => broken(r, way),
        "ring" => ring(r, way),
        "twin" => twin(r, way),
        "bone" => bone(r, way),
        "body" => body(r, way),
        "wedges" => wedges(r, way),
        "glass" => glass(r, way),
        _ => wedge(r, way),
    }
}
