//! The gate's engraved lines as they are drawn: a curve's pieces cut finer, round the circle their own places lie on, and each piece told where the next one goes at
//! each of its ends, so that two of them meet edge to edge (`gateLines_corners.wgsl`). The meshes keep the lines as today's game has them.
use std::collections::HashMap;

use super::LINE;

/// Numbers a joined line: a line's own, then the place its neighbour comes from at its start, the one its neighbour goes to at its end (its own end again: none).
pub const JOINED: usize = LINE + 6;

type P = [f32; 3];
/// The widest turn between two pieces of one curve (its cosine): a hole of six pieces is round, a wider turn is a corner and stays one.
const CURVE: f32 = 0.45;
/// How far a piece may stay from its curve (radii: 0.05 mm), and how much it may turn; the most pieces made of one.
const OFF: f32 = 1.5e-5;
const TURN: f32 = 0.07;
const MOST: f32 = 12.0;

fn less(a: P, b: P) -> P {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
/// What two ends have in common that are one line's: the place, the look.
type End = [u32; 6];
fn end(p: P, how: [f32; 3]) -> End {
    // (No 0 below 0: the same place, other bits.)
    let bits = |x: f32| (x + 0.0).to_bits();
    [bits(p[0]), bits(p[1]), bits(p[2]), bits(how[0]), bits(how[1]), bits(how[2])]
}
/// A piece as its mesh has it: from, to; half its width, how light, how fine.
struct Piece {
    ends: [P; 2],
    how: [f32; 3],
}

/// The way of a curve at `b`, coming from `a` and going on to `c`: along the circle through the three. None where it turns a corner there, or leaves the gate's face.
fn way(a: P, b: P, c: P) -> Option<[f32; 2]> {
    let (p, q) = (less(b, a), less(c, b));
    let (s, t) = (p[0].hypot(p[1]), q[0].hypot(q[1]));
    if s < 1e-6 || t < 1e-6 || p[2].abs() > 0.2 * s || q[2].abs() > 0.2 * t || p[0] * q[0] + p[1] * q[1] < CURVE * s * t {
        return None;
    }
    let to = [p[0] / (s * s) + q[0] / (t * t), p[1] / (s * s) + q[1] / (t * t)];
    let size = to[0].hypot(to[1]);
    Some([to[0] / size, to[1] / size])
}
/// The places a piece goes through, its two ends among them: more than those along a curve (`before`, `after`: where its neighbours lead).
fn rounded(piece: &Piece, before: Option<P>, after: Option<P>) -> Vec<P> {
    let [a, b] = piece.ends;
    let straight = vec![a, b];
    // (Half its width below 0: along a curve.)
    if piece.how[0] >= 0.0 {
        return straight;
    }
    let along = less(b, a);
    let long = along[0].hypot(along[1]);
    if long < 1e-6 {
        return straight;
    }
    let d = [along[0] / long, along[1] / long];
    // (At an end with no curve past it, as much as at the other: a circle's piece.)
    let mirrored = |t: [f32; 2]| {
        let on = 2.0 * (t[0] * d[0] + t[1] * d[1]);
        [on * d[0] - t[0], on * d[1] - t[1]]
    };
    let (from, to) = match (before.and_then(|p| way(p, a, b)), after.and_then(|p| way(a, b, p))) {
        (Some(s), Some(t)) => (s, t),
        (Some(s), None) => (s, mirrored(s)),
        (None, Some(t)) => (mirrored(t), t),
        (None, None) => return straight,
    };
    let lean = |t: [f32; 2]| (t[0] * d[0] + t[1] * d[1]).clamp(0.0, 1.0);
    let turn = lean(from).acos() + lean(to).acos();
    let many = (turn / TURN).ceil().min((long * turn / 8.0 / OFF).sqrt().ceil()).clamp(1.0, MOST);
    // A circle's piece as a curve of four places.
    let arm = |t: [f32; 2]| long * (2.0 / 3.0) / (1.0 + lean(t));
    let (p, q) = ([a[0] + from[0] * arm(from), a[1] + from[1] * arm(from)], [b[0] - to[0] * arm(to), b[1] - to[1] * arm(to)]);
    let mut all = vec![a];
    for i in 1..many as usize {
        let t = i as f32 / many;
        let u = 1.0 - t;
        let at = |k: usize| u * u * u * a[k] + 3.0 * u * u * t * p[k] + 3.0 * u * t * t * q[k] + t * t * t * b[k];
        all.push([at(0), at(1), a[2] + along[2] * t]);
    }
    all.push(b);
    all
}

/// A mesh's lines, `LINE` numbers each, as they are drawn: `JOINED` each, more of them.
pub fn joined(lines: &[f32]) -> Vec<f32> {
    let pieces: Vec<Piece> = lines
        .chunks_exact(LINE)
        .filter_map(|l| match *l {
            [x0, y0, x1, y1, z0, half, light, fine, z1] => Some(Piece { ends: [[x0, y0, z0], [x1, y1, z1]], how: [half, light, fine] }),
            _ => None,
        })
        .collect();
    // Which ends lie at one place, of one look: two of them are one line going on.
    let mut met: HashMap<End, Vec<(usize, usize)>> = HashMap::new();
    for (i, p) in pieces.iter().enumerate() {
        for (k, at) in p.ends.iter().enumerate() {
            met.entry(end(*at, p.how)).or_default().push((i, k));
        }
    }
    let next = |i: usize, k: usize| -> Option<(usize, usize)> {
        let p = pieces.get(i)?;
        match met.get(&end(*p.ends.get(k)?, p.how))?.as_slice() {
            [a, b] if a.0 != b.0 => Some(if a.0 == i { *b } else { *a }),
            _ => None,
        }
    };
    let far = |(i, k): (usize, usize)| pieces.get(i).and_then(|p| p.ends.get(1 - k)).copied();
    let ways: Vec<Vec<P>> = pieces.iter().enumerate().map(|(i, p)| rounded(p, next(i, 0).and_then(far), next(i, 1).and_then(far))).collect();
    // The place next to a piece's end, along it.
    let beside = |(i, k): (usize, usize)| ways.get(i).and_then(|w| if k == 0 { w.get(1) } else { w.iter().rev().nth(1) }).copied();
    let mut all = Vec::with_capacity(lines.len() * 2);
    for (i, (p, w)) in pieces.iter().zip(&ways).enumerate() {
        let (first, last) = (next(i, 0).and_then(beside).unwrap_or(p.ends[0]), next(i, 1).and_then(beside).unwrap_or(p.ends[1]));
        for (k, two) in w.windows(2).enumerate() {
            let (a, b) = (two[0], two[1]);
            let before = if k == 0 { first } else { w[k - 1] };
            let after = w.get(k + 2).copied().unwrap_or(last);
            all.extend([a[0], a[1], b[0], b[1], a[2], p.how[0], p.how[1], p.how[2], b[2]]);
            all.extend(before.into_iter().chain(after));
        }
    }
    all
}
