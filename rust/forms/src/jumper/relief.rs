//! The jumper's relief (today's `ships/relief.ts`): outlines drawn on one of its surfaces (its tube unrolled, its face, its rear, its floor), cut into
//! triangles, moved in or out, cut where a surface bends. A surface maps its own two numbers (along and across it, m) and a height off it to a place
//! and a way out. Sums in today's order, to the bit. Its cells (`cells`, `joined`) are in `cells.rs`.
use super::{P2, V3};
use base::sums::length;

/// A surface: where its point (a, b) is, `h` m off it, and the way out of it there; the values of `b` where it bends (none: flat).
pub struct Surface<'a> {
    pub at: Box<dyn Fn(f64, f64, f64) -> V3 + 'a>,
    pub out: Box<dyn Fn(f64, f64) -> V3 + 'a>,
    pub bends: Vec<f64>,
}
impl<'a> Surface<'a> {
    pub fn new(at: impl Fn(f64, f64, f64) -> V3 + 'a, out: impl Fn(f64, f64) -> V3 + 'a, bends: Vec<f64>) -> Surface<'a> {
        Surface { at: Box::new(at), out: Box::new(out), bends }
    }
    pub fn at(&self, a: f64, b: f64, h: f64) -> V3 {
        (self.at)(a, b, h)
    }
    pub fn out(&self, a: f64, b: f64) -> V3 {
        (self.out)(a, b)
    }
}

/// JavaScript's `Math.min` and `Math.max` of a list (none: the infinities; -0 under 0).
pub fn least(of: impl IntoIterator<Item = f64>) -> f64 {
    of.into_iter().fold(f64::INFINITY, |m, v| if v < m || (v == m && v.is_sign_negative()) { v } else { m })
}
pub fn most(of: impl IntoIterator<Item = f64>) -> f64 {
    of.into_iter().fold(f64::NEG_INFINITY, |m, v| if v > m || (v == m && v.is_sign_positive()) { v } else { m })
}
/// JavaScript's `Math.sign`.
pub fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}

/// Twice a polygon's area, positive anticlockwise.
pub fn area2(p: &[P2]) -> f64 {
    let mut s = 0.0;
    for i in 0..p.len() {
        let (a, b) = (p[i], p[(i + 1) % p.len()]);
        s += a[0] * b[1] - b[0] * a[1];
    }
    s
}

/// A simple polygon cut into triangles (ear by ear), as index triples into it.
pub fn triangles(poly: &[P2]) -> Vec<[usize; 3]> {
    let n = poly.len();
    if n < 3 {
        return Vec::new();
    }
    let ccw = area2(poly) > 0.0;
    let mut left: Vec<usize> = (0..n).map(|i| if ccw { i } else { n - 1 - i }).collect();
    let mut out = Vec::new();
    let cross = |o: P2, a: P2, b: P2| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    let in_tri = |p: P2, a: P2, b: P2, c: P2| cross(a, b, p) >= -1e-12 && cross(b, c, p) >= -1e-12 && cross(c, a, p) >= -1e-12;
    let mut guard = 0;
    while left.len() > 3 && guard < 10 * n {
        guard += 1;
        let mut cut = None;
        for i in 0..left.len() {
            let (ia, ib, ic) = (left[(i + left.len() - 1) % left.len()], left[i], left[(i + 1) % left.len()]);
            let (a, b, c) = (poly[ia], poly[ib], poly[ic]);
            if cross(a, b, c) <= 1e-14 {
                continue;
            }
            let ear = !left.iter().any(|&k| {
                let p = poly[k];
                k != ia && k != ib && k != ic && p != a && p != b && p != c && in_tri(p, a, b, c)
            });
            if ear {
                out.push([ia, ib, ic]);
                cut = Some(i);
                break;
            }
        }
        // (Nothing left to cut cleanly: what is left goes as a fan.)
        match cut {
            Some(i) => left.remove(i),
            None => break,
        };
    }
    for k in 1..left.len().saturating_sub(1) {
        out.push([left[0], left[k], left[k + 1]]);
    }
    out
}

pub(crate) fn norm(v: P2) -> P2 {
    let l = length(v);
    let l = if l == 0.0 { 1.0 } else { l };
    [v[0] / l, v[1] / l]
}

/// A polygon moved in (`by` > 0) or out by so much, each corner along the line that halves it (mitred, kept within reason).
pub fn inset(poly: &[P2], by: f64) -> Vec<P2> {
    let n = poly.len();
    let sign = if area2(poly) > 0.0 { 1.0 } else { -1.0 };
    let mut out: Vec<P2> = (0..n)
        .map(|i| {
            let (p, a, b) = (poly[i], poly[(i + n - 1) % n], poly[(i + 1) % n]);
            let e1 = norm([p[0] - a[0], p[1] - a[1]]);
            let e2 = norm([b[0] - p[0], b[1] - p[1]]);
            // (Inward of each edge: left of it, for an anticlockwise polygon.)
            let n1 = [-e1[1] * sign, e1[0] * sign];
            let n2 = [-e2[1] * sign, e2[0] * sign];
            let m = norm([n1[0] + n2[0], n1[1] + n2[1]]);
            let k = least([4.0, 1.0 / most([0.25, m[0] * n1[0] + m[1] * n1[1]])]);
            [p[0] + m[0] * by * k, p[1] + m[1] * by * k]
        })
        .collect();
    // (Where a corner is sharper than the inset is deep, the short edges by it come out turned back on themselves: each run of them is closed up to
    // the point where the nearest whole inset edges either side of it meet, again until none turns back.)
    let at = |i: i64| i.rem_euclid(n as i64) as usize;
    let line = |i: i64| {
        let (a, b) = (poly[at(i)], poly[at(i + 1)]);
        let e = norm([b[0] - a[0], b[1] - a[1]]);
        ([a[0] - e[1] * sign * by, a[1] + e[0] * sign * by], e)
    };
    for _ in 0..n {
        let turned = |i: i64| {
            let (a, b, c, d) = (poly[at(i)], poly[at(i + 1)], out[at(i)], out[at(i + 1)]);
            (d[0] - c[0]) * (b[0] - a[0]) + (d[1] - c[1]) * (b[1] - a[1]) < -1e-12
        };
        let gone = |i: i64| {
            let (c, d) = (out[at(i)], out[at(i + 1)]);
            length([d[0] - c[0], d[1] - c[1]]) < 1e-9
        };
        let Some(i) = (0..n as i64).find(|&i| turned(i)) else { break };
        let (mut lo, mut hi) = (i, i);
        while hi - lo < n as i64 - 3 && (turned(lo - 1) || gone(lo - 1)) {
            lo -= 1;
        }
        while hi - lo < n as i64 - 3 && (turned(hi + 1) || gone(hi + 1)) {
            hi += 1;
        }
        let ((up, ud), (wp, wd)) = (line(lo - 1), line(hi + 1));
        let den = ud[0] * wd[1] - ud[1] * wd[0];
        if den.abs() < 1e-9 {
            break;
        }
        let t = ((wp[0] - up[0]) * wd[1] - (wp[1] - up[1]) * wd[0]) / den;
        let meet = [up[0] + ud[0] * t, up[1] + ud[1] * t];
        for k in lo..=hi + 1 {
            out[at(k)] = meet;
        }
    }
    out
}

/// An outline without the corners that change nothing of it: the same as the one before, or in line with both their neighbours.
pub fn plain(poly: &[P2]) -> Vec<P2> {
    let before = |of: &[P2], i: usize| of[(i + of.len() - 1) % of.len()];
    let out: Vec<P2> = (0..poly.len()).filter(|&i| length([poly[i][0] - before(poly, i)[0], poly[i][1] - before(poly, i)[1]]) > 1e-6).map(|i| poly[i]).collect();
    (0..out.len())
        .filter(|&i| {
            let (p, a, b) = (out[i], before(&out, i), out[(i + 1) % out.len()]);
            ((p[0] - a[0]) * (b[1] - a[1]) - (p[1] - a[1]) * (b[0] - a[0])).abs() > 1e-6 * length([b[0] - a[0], b[1] - a[1]])
        })
        .map(|i| out[i])
        .collect()
}

/// A convex polygon (or a line, two points) cut along a line: the part where `side` is over 0 (a straight line's own sign either side).
pub fn keep_side(poly: &[P2], side: impl Fn(P2) -> f64) -> Vec<P2> {
    let mut out = Vec::new();
    let n = poly.len();
    for i in 0..(if n == 2 { 1 } else { n }) {
        let (a, b) = (poly[i], poly[(i + 1) % n]);
        let (da, db) = (side(a), side(b));
        if da >= 0.0 {
            out.push(a);
        }
        if (da < 0.0 && db > 0.0) || (da > 0.0 && db < 0.0) {
            let t = da / (da - db);
            out.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
        }
        if n == 2 && db >= 0.0 {
            out.push(b);
        }
    }
    if out.len() < n.min(3) { Vec::new() } else { out }
}

/// A convex polygon cut to `lo <= b <= hi`.
fn band(poly: &[P2], lo: f64, hi: f64) -> Vec<P2> {
    let mut out = poly.to_vec();
    for (k, edge) in [(1.0, lo), (-1.0, hi)] {
        let mut next = Vec::new();
        for i in 0..out.len() {
            let (a, b) = (out[i], out[(i + 1) % out.len()]);
            let (da, db) = (k * (a[1] - edge), k * (b[1] - edge));
            if da >= 0.0 {
                next.push(a);
            }
            if (da < 0.0 && db > 0.0) || (da > 0.0 && db < 0.0) {
                let t = da / (da - db);
                next.push([a[0] + (b[0] - a[0]) * t, a[1] + (b[1] - a[1]) * t]);
            }
        }
        out = next;
        if out.len() < 3 {
            return Vec::new();
        }
    }
    out
}

/// A triangle (a, b on the surface) cut where the surface bends: the convex pieces between its bends.
pub fn pieces(tri: &[P2], bends: &[f64]) -> Vec<Vec<P2>> {
    let lo = least(tri.iter().map(|p| p[1]));
    let hi = most(tri.iter().map(|p| p[1]));
    let cuts: Vec<f64> = bends.iter().copied().filter(|&b| b > lo && b < hi).collect();
    if cuts.is_empty() {
        return vec![tri.to_vec()];
    }
    let mut edges = vec![lo];
    edges.extend(&cuts);
    edges.push(hi);
    edges.windows(2).map(|e| band(tri, e[0], e[1])).filter(|p| p.len() >= 3).collect()
}

/// A line on the surface from one point to another, cut where the surface bends.
pub fn along(a: P2, b: P2, bends: &[f64]) -> Vec<P2> {
    let mut out = vec![a];
    let (lo, hi) = (least([a[1], b[1]]), most([a[1], b[1]]));
    let mut cuts: Vec<f64> = bends.iter().copied().filter(|&x| x > lo + 1e-9 && x < hi - 1e-9).collect();
    cuts.sort_by(|x, y| if b[1] > a[1] { x.total_cmp(y) } else { y.total_cmp(x) });
    for c in cuts {
        let t = (c - a[1]) / (b[1] - a[1]);
        out.push([a[0] + (b[0] - a[0]) * t, c]);
    }
    out.push(b);
    out
}

/// A polyline's band so wide either side, as quads (mitred at its corners): for a groove.
pub fn ribbon(line: &[P2], wide: f64) -> Vec<Vec<P2>> {
    let n = line.len();
    let side = |i: usize| -> P2 {
        let (p, a, b) = (line[i], line[i.saturating_sub(1)], line[(i + 1).min(n - 1)]);
        let e1 = norm(if i > 0 { [p[0] - a[0], p[1] - a[1]] } else { [b[0] - p[0], b[1] - p[1]] });
        let e2 = norm(if i < n - 1 { [b[0] - p[0], b[1] - p[1]] } else { [p[0] - a[0], p[1] - a[1]] });
        let m = norm([-(e1[1] + e2[1]), e1[0] + e2[0]]);
        let k = least([3.0, 1.0 / most([0.3, m[0] * -e1[1] + m[1] * e1[0]])]);
        [m[0] * wide * k, m[1] * wide * k]
    };
    (0..n.saturating_sub(1))
        .map(|i| {
            let (a, b, sa, sb) = (line[i], line[i + 1], side(i), side(i + 1));
            vec![[a[0] - sa[0], a[1] - sa[1]], [b[0] - sb[0], b[1] - sb[1]], [b[0] + sb[0], b[1] + sb[1]], [a[0] + sa[0], a[1] + sa[1]]]
        })
        .collect()
}
