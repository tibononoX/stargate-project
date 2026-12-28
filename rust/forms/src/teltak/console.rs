//! The console behind the Tel'tak's seats: one wide desk of gold boards, its upper corners cut, a border of leaves along its top; a pointed prow in its middle over a
//! smooth flaring foot, its hood on that; and the smaller desk between the seats. Measured on S04E14, 12:37 to 12:55, and S03E12, 6:57 (docs/TELTAK_PLAN.md). In m.
use super::fit::{Fit, on};
use super::paint;
use super::room::UP;
use crate::jumper::mesh::{add, mat, mul, sub};
use crate::jumper::relief::keep_side;
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use std::f64::consts::PI;

/// Where its middle is along the ship, in the unit.
pub const AT: f64 = 4.52;
/// Half its outline seen from behind: how wide so high, its foot, its corner, its top. Where its border begins.
const FOOT: P2 = [0.64, 0.0];
const CORNER: P2 = [0.60, 0.50];
const TOP: P2 = [0.43, 0.76];
const BORDER: f64 = 0.60;
/// How far aft of its middle its aft face is by the prow, and how much less for each metre out; how far fore its fore one.
const AFT: P2 = [-0.40, 0.353];
const FORE: f64 = 0.24;

fn gold() -> (V3, f64) {
    (paint::GILT, mat::GILT)
}
/// How wide its half is so high.
fn wide(h: f64) -> f64 {
    let [a, b] = if h < CORNER[1] { [FOOT, CORNER] } else { [CORNER, TOP] };
    a[0] + (b[0] - a[0]) * (h - a[1]) / (b[1] - a[1])
}
fn aft(x: f64) -> f64 {
    AFT[0] + AFT[1] * x
}
/// A flat face of boards one over another, dark between them: its outline by its own two ways, where a place of it is, so far out of it.
fn clad(f: &Fit, outline: &[P2], at: &dyn Fn(P2, f64) -> V3, seen: V3) {
    let lay = |of: &[P2], out: &dyn Fn(P2) -> f64, paint: (V3, f64)| f.board(&of.iter().map(|q| at(*q, out(*q))).collect::<Vec<_>>(), seen, paint);
    if f.level > 1 {
        return lay(outline, &|_| 0.0, gold());
    }
    lay(outline, &|_| 0.0, (paint::BLACK, mat::ROOM));
    let high = outline.iter().fold(0.0, |m: f64, q| m.max(q[1]));
    let many = (high / 0.10).round();
    for k in 0..many as usize {
        let [lo, hi] = [0.08, 0.97].map(|t| high * (k as f64 + t) / many);
        let of = keep_side(&keep_side(outline, |q| q[1] - lo), |q| hi - q[1]);
        // (Each leans out to its foot: its edge shows.)
        lay(&of, &|q| 0.003 + 0.013 * (hi - q[1]) / (hi - lo), gold());
    }
}
pub fn console(f: &Fit) {
    let at = on(0.0, [0.0, UP, AT]);
    let up = |x: f64, h: f64, z: f64| add(at, [x, h, z]);
    for s in [1.0, -1.0] {
        for way in [-1.0, 1.0] {
            let z = move |x: f64| if way < 0.0 { aft(x) } else { FORE };
            let place = move |[x, h]: P2, out: f64| up(s * x, h, z(x) + way * out);
            let seen = up(0.3 * s, 0.4, 9.0 * way);
            clad(f, &[[0.0, 0.0], FOOT, CORNER, [wide(BORDER), BORDER], [0.0, BORDER]], &place, seen);
            border(f, &place, [0.0, 0.0, way], seen);
        }
        // Its end, its cut corner, its top.
        let end = |[t, h]: P2, out: f64| {
            let x = wide(h);
            up(s * (x + out), h, aft(x) + (FORE - aft(x)) * t)
        };
        clad(f, &[[0.0, 0.0], [1.0, 0.0], [1.0, CORNER[1]], [0.0, CORNER[1]]], &end, up(9.0 * s, 0.3, 0.0));
        f.bent([end([0.0, CORNER[1]], 0.0), end([1.0, CORNER[1]], 0.0), end([1.0, TOP[1]], 0.0), end([0.0, TOP[1]], 0.0)], up(9.0 * s, 9.0, 0.0), gold());
        let (x, h, d) = (TOP[0], TOP[1], 0.016);
        for t in [0.0, 1.0].into_iter().filter(|_| s > 0.0) {
            // (Its top, whole from end to end; fore, and aft where it goes to a point.)
            let c = if t > 0.0 {
                [up(-x, h, aft(x) - d), up(x, h, aft(x) - d), up(x, h, FORE + d), up(-x, h, FORE + d)]
            } else {
                [up(0.0, h, aft(0.0) - d), up(x, h, aft(x) - d), up(0.0, h, aft(x) - d), up(-x, h, aft(x) - d)]
            };
            f.piece(&c, up(0.0, 50.0, 0.0), gold());
        }
        prow(f, at, s);
    }
    let slab = up(0.0, TOP[1], -0.17);
    f.block((slab, [0.19, 0.185]), (add(slab, [0.0, 0.035, 0.0]), [0.18, 0.175]), gold());
    f.to.rounded(45.0, || hood(f, add(slab, [0.0, 0.035, 0.0])));
}
/// The border along the top of one half of a face: a gold strip, a lip under it, leaves on it up to its cut corner.
fn border(f: &Fit, at: &dyn Fn(P2, f64) -> V3, out: V3, seen: V3) {
    let strip = [[0.0, BORDER], [wide(BORDER), BORDER], TOP, [0.0, TOP[1]]].map(|q| at(q, 0.014));
    f.piece(&strip, seen, gold());
    f.bar([at([0.0, BORDER], 0.0), at([wide(BORDER), BORDER], 0.0)], [0.018, 0.024], out, gold());
    if f.level > 0 {
        return;
    }
    let (from, each) = (0.10, 0.058);
    for k in 0.. {
        let x = from + each * f64::from(k);
        // (As high as the cut corner leaves it.)
        let far = x + each;
        let high = if far < TOP[0] { TOP[1] } else { TOP[1] + (far - TOP[0]) * (CORNER[1] - TOP[1]) / (CORNER[0] - TOP[0]) } - 0.006;
        if high < BORDER + 0.07 {
            break;
        }
        let low = BORDER + 0.012;
        f.leaves([[x, low], [far, low], [far, high], [x, high]].map(|q| at(q, 0.018)), 1.0, seen);
    }
}
/// One side of its prow: a pointed shield with a ridge down it, over a smooth foot that flares to the floor.
fn prow(f: &Fit, at: V3, s: f64) {
    let up = |x: f64, h: f64, out: f64| add(at, [x * s, h, aft(x) - out]);
    let seen = add(at, [0.6 * s, 0.6, -9.0]);
    let bright = (mul(paint::GILT, 1.12), mat::GILT);
    let ridge = [up(0.0, 0.79, 0.095), up(0.0, 0.56, 0.08), up(0.0, 0.33, 0.012)];
    let edge = [up(0.09, 0.79, 0.016), up(0.086, 0.62, 0.016), up(0.054, 0.45, 0.014)];
    f.bent([ridge[0], edge[0], edge[1], ridge[1]], seen, bright);
    f.piece(&[ridge[1], edge[1], edge[2]], seen, bright);
    f.piece(&[ridge[1], edge[2], ridge[2]], seen, bright);
    f.piece(&[ridge[0], edge[0], up(0.09, 0.79, -0.1), up(0.0, 0.79, -0.1)], add(at, [0.0, 50.0, 0.0]), bright);
    let (head, foot) = ([up(0.0, 0.42, 0.016), up(0.03, 0.42, 0.016)], [up(0.0, 0.0, 0.13), up(0.19, 0.0, 0.11)]);
    f.bent([head[0], head[1], foot[1], foot[0]], seen, gold());
    f.piece(&[head[1], up(0.19, 0.0, 0.0), foot[1]], add(at, [9.0 * s, 0.2, 0.0]), gold());
}
/// The hood on its slab: half a pointed shell, open aft; a dark dish in it, a green light in that. Lit round, but for its ridge.
fn hood(f: &Fit, at: V3) {
    let up = |x: f64, h: f64, z: f64| add(at, [x, h, z]);
    let n = if f.level == 0 { 14 } else { 8 };
    let ring = |r: f64, h: f64| -> Vec<V3> { (0..n).map(|k| f64::from(k) * 2.0 * PI / f64::from(n)).map(|a| up(r * cos(a), h, r * sin(a))).collect() };
    faceted(f, &[ring(0.118, 0.0), ring(0.112, 0.022), ring(0.075, 0.026)], up(0.0, 0.02, 0.0), (paint::BLACK, mat::ROOM));
    faceted(f, &[ring(0.062, 0.022), ring(0.05, 0.05), ring(0.026, 0.066)], up(0.0, 0.072, 0.0), (mul(paint::GREEN, 0.35), mat::LIT));
    // (Its section is a pointed arch, of two bows wider than itself.)
    let arch = |u: f64| (1.6_f64.powi(2) - (u.abs() + 0.6).powi(2)).max(0.0).sqrt();
    let shell = |r: f64, i: u32, j: u32| {
        let (u, b) = (cos(PI * f64::from(i) / f64::from(n)), PI * 0.60 * f64::from(j) / 6.0);
        up(r * u, r * arch(u) * sin(b), r * (1.0 - u * u).max(0.0).sqrt() * cos(b))
    };
    for i in 0..n {
        for j in 0..6 {
            for (r, out) in [(0.145, 3.0), (0.130, 0.0)] {
                let mut c = vec![shell(r, i, j), shell(r, i + 1, j), shell(r, i + 1, j + 1), shell(r, i, j + 1)];
                if i == 0 {
                    c.remove(3);
                } else if i == n - 1 {
                    c.remove(2);
                }
                let heart = up(0.0, 0.05, 0.0);
                let mid = mul(add(c[0], c[c.len() - 1]), 0.5);
                let paint = if out > 0.0 { (mul(paint::GILT, 1.1), mat::GILT) } else { (mul(paint::GILT, 0.5), mat::GILT) };
                // (Not flat, where it bends both ways.)
                f.piece(&c[..3], add(heart, mul(sub(mid, heart), out)), paint);
                if c.len() > 3 {
                    f.piece(&[c[0], c[2], c[3]], add(heart, mul(sub(mid, heart), out)), paint);
                }
            }
        }
        // Its open edge, as thick as it is.
        f.bent([shell(0.145, i, 6), shell(0.145, i + 1, 6), shell(0.130, i + 1, 6), shell(0.130, i, 6)], up(0.0, 0.0, -9.0), gold());
    }
}
/// The desk between the seats: a dark body, two gold lobes narrower to their tops, leaves on all their faces, a dark slab between them.
pub fn desk(f: &Fit) {
    let at = on(0.0, [0.0, UP, 5.76]);
    let up = |x: f64, h: f64, z: f64| add(at, [x, h, z]);
    f.block((at, [0.25, 0.18]), (up(0.0, 0.44, 0.0), [0.28, 0.21]), (paint::BLACK, mat::ROOM));
    for s in [-1.0, 1.0] {
        let (foot, top): ((V3, P2), (V3, P2)) = ((up(0.16 * s, 0.44, 0.0), [0.13, 0.2]), (up(0.15 * s, 0.66, -0.02), [0.075, 0.14]));
        f.block(foot, top, gold());
        // (Its corner `c` of a ring, one in from its sides; its four faces, each from one corner to the next.)
        let corner = |(at, [w, d]): (V3, P2), k: usize| add(at, [[-w, 0.0, -d], [w, 0.0, -d], [w, 0.0, d], [-w, 0.0, d]][k % 4]);
        for k in 0..4 {
            let (a, b, c, d) = (corner(foot, k), corner(foot, k + 1), corner(top, k), corner(top, k + 1));
            let out = [[0.0, 0.0, -1.0], [1.0, 0.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0]][k];
            leaves_up(f, [a, b], [c, d], out);
        }
        f.block((up(0.15 * s, 0.66, -0.02), [0.06, 0.12]), (up(0.15 * s, 0.672, -0.02), [0.055, 0.115]), (paint::BLACK, mat::ROOM));
    }
    f.block((up(0.0, 0.44, 0.0), [0.06, 0.18]), (up(0.0, 0.58, -0.01), [0.06, 0.15]), (mul(paint::ROOM, 0.8), mat::ROOM));
}
/// Four pointed leaves standing on a leaning face, from its foot's two corners to its top's; the way out of it.
pub fn leaves_up(f: &Fit, [a, b]: [V3; 2], [c, d]: [V3; 2], out: V3) {
    if f.level > 0 {
        return;
    }
    let at = |x: f64, y: f64| {
        let (lo, hi) = (add(a, mul(sub(b, a), x)), add(c, mul(sub(d, c), x)));
        add(lo, mul(sub(hi, lo), y))
    };
    let seen = add(at(0.5, 0.5), mul(out, 9.0));
    f.leaves([[0.05, 0.04], [0.95, 0.04], [0.95, 0.96], [0.05, 0.96]].map(|[x, y]| add(at(x, y), mul(out, 0.004))), 4.0, seen);
}
/// Rings of places one over another, closed over at the top.
pub fn faceted(f: &Fit, rings: &[Vec<V3>], top: V3, paint: (V3, f64)) {
    let out = |c: &[V3]| {
        let mid = mul(c.iter().fold([0.0; 3], |s, p| add(s, *p)), 1.0 / c.len() as f64);
        [mid[0] * 2.0 - top[0], mid[1] + 0.3, mid[2] * 2.0 - top[2]]
    };
    for w in rings.windows(2) {
        for k in 0..w[0].len() {
            let j = (k + 1) % w[0].len();
            let c = [w[0][k], w[0][j], w[1][j], w[1][k]];
            f.piece(&c, out(&c), paint);
        }
    }
    let Some(last) = rings.last() else { return };
    for k in 0..last.len() {
        let c = [last[k], last[(k + 1) % last.len()], top];
        f.piece(&c, out(&c), paint);
    }
}
