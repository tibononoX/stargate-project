//! Whether a point of origin can be cut in stone (the ring's signs: forms `gate::signs`): no outline of it folds over itself, nor once its strokes are
//! thinned or given a bevel.
use super::stroke::{far, most, or_one};
use super::{OriginShape, P};

/// JavaScript's `Math.sign`.
fn sign(x: f64) -> f64 {
    if x > 0.0 {
        1.0
    } else if x < 0.0 {
        -1.0
    } else {
        x
    }
}
/// Twice the area a line goes round, its sign by which way.
fn turn_of(l: &[P]) -> f64 {
    l.iter().enumerate().fold(0.0, |s, (i, p)| {
        let q = l[(i + 1) % l.len()];
        s + p[0] * q[1] - q[0] * p[1]
    })
}
/// A line round with so much more all along it (less: below 0).
fn wider(at: &[P], by: f64) -> Vec<P> {
    let (n, way) = (at.len(), sign(turn_of(at)) * by);
    let out = |a: P, b: P| -> P {
        let d = or_one(far(a, b));
        [((b[1] - a[1]) / d) * way, (-(b[0] - a[0]) / d) * way]
    };
    let moved = |(i, q): (usize, &P)| -> P {
        let (u, v) = (out(at[(i + n - 1) % n], *q), out(*q, at[(i + 1) % n]));
        let k = (2.0 * by * by) / most(0.7 * by * by, (u[0] + v[0]) * (u[0] + v[0]) + (u[1] + v[1]) * (u[1] + v[1]));
        [q[0] + (u[0] + v[0]) * k, q[1] + (u[1] + v[1]) * k]
    };
    at.iter().enumerate().map(moved).collect()
}
fn side(a: P, b: P, c: P) -> f64 {
    (b[0] - a[0]) * (c[1] - a[1]) - (b[1] - a[1]) * (c[0] - a[0])
}
/// Whether a line round crosses itself.
fn crossed(l: &[P]) -> bool {
    let n = l.len();
    (0..n).any(|i| {
        let (a, b) = (l[i], l[(i + 1) % n]);
        (0..n).any(|j| {
            if j < i + 2 || (i == 0 && j == n - 1) {
                return false;
            }
            let (c, d) = (l[j], l[(j + 1) % n]);
            side(a, b, c) * side(a, b, d) < 0.0 && side(c, d, a) * side(c, d, b) < 0.0
        })
    })
}
/// By how much its outlines are tried: thinned, as they are, with a bevel.
const CUT: [f64; 4] = [-3.4, -1.7, 0.0, 1.7];
pub(super) fn is_clean(shapes: &[OriginShape]) -> bool {
    let holds = |l: &Vec<P>| {
        CUT.iter().all(|by| {
            let cut = if *by == 0.0 { l.clone() } else { wider(l, *by) };
            turn_of(&cut) * turn_of(l) > 0.0 && !crossed(&cut)
        })
    };
    shapes.iter().all(|(at, hole)| holds(at) && hole.as_ref().is_none_or(holds))
}
