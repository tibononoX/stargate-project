//! The Tel'tak's cockpit: from the windshield aft, a dark panel under it with its small lamps, two gold desks, two high black seats facing them, a red globe on its
//! stand; behind the seats the gold console with its faceted dome, as the still of it and the plan have them.
use super::paint;
use super::room::{Fit, UP, on};
use crate::jumper::mesh::{add, mat, mul};
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use std::f64::consts::PI;

pub fn cockpit(f: &Fit) {
    panel(f);
    for side in [1.0, -1.0] {
        seat(f, on(side, [0.5, UP, 5.0]));
        desk(f, on(side, [0.3, UP, 5.72]));
        // The beam up either wall, from the step to the windshield.
        f.plated([on(side, [1.36, 0.02, 3.05]), on(side, [0.9, -0.12, 5.3])], [0.2, 0.09], [-side, 0.35, 0.0]);
    }
    console(f);
    globe(f, on(-1.0, [0.64, UP, 5.58]));
}
fn gold() -> (V3, f64) {
    (paint::GILT, mat::GILT)
}
/// The panel under the windshield: black, in raised uprights, a small warm lamp over every other.
fn panel(f: &Fit) {
    let at = on(0.0, [0.0, UP, 6.12]);
    let black = (paint::BLACK, mat::ROOM);
    f.block((at, [0.84, 0.07]), (add(at, [0.0, 0.7, 0.05]), [0.62, 0.05]), black);
    f.block((add(at, [0.0, 0.7, 0.02]), [0.66, 0.12]), (add(at, [0.0, 0.74, 0.02]), [0.64, 0.11]), (mul(paint::STEEL, 0.4), mat::ROOM));
    let many = if f.level == 0 { 9 } else { 5 };
    for k in 0..many {
        let x = -0.56 + 1.12 * f64::from(k) / f64::from(many - 1);
        let foot = add(at, [x, 0.1, -0.07]);
        f.block((foot, [0.045, 0.025]), (add(foot, [0.0, 0.5, 0.05]), [0.035, 0.02]), (mul(paint::STEEL, 0.45), mat::ROOM));
        if k % 2 == 1 {
            let c = [[-0.05, 0.0], [0.05, 0.0], [0.05, 0.022], [-0.05, 0.022]].map(|[a, b]| add(at, [x + a, 0.65 + b, -0.045]));
            f.piece(&c, add(at, [0.0, 0.6, -2.0]), (paint::ROSE, mat::LIT));
        }
    }
}
/// A desk before a seat: a gold block, narrower to its top, a dark face on it.
fn desk(f: &Fit, at: V3) {
    let up = |h: f64, z: f64| add(at, [0.0, h, z]);
    f.block((up(0.0, 0.0), [0.2, 0.14]), (up(0.42, 0.0), [0.13, 0.09]), (paint::BLACK, mat::ROOM));
    f.block((up(0.42, 0.0), [0.24, 0.17]), (up(0.62, -0.02), [0.15, 0.1]), gold());
    f.block((up(0.62, -0.02), [0.135, 0.085]), (up(0.632, -0.02), [0.13, 0.08]), (paint::BLACK, mat::ROOM));
}
/// A seat: black, its back high and ribbed, narrower to its head.
fn seat(f: &Fit, at: V3) {
    let black = (paint::BLACK, mat::ROOM);
    let up = |h: f64, z: f64| add(at, [0.0, h, z]);
    f.block((up(0.0, 0.0), [0.17, 0.2]), (up(0.34, 0.0), [0.13, 0.15]), black);
    f.block((up(0.34, 0.03), [0.25, 0.26]), (up(0.44, 0.03), [0.24, 0.25]), black);
    f.block((up(0.4, -0.24), [0.25, 0.06]), (up(1.24, -0.36), [0.15, 0.045]), black);
    let many = if f.level == 0 { 8 } else { 4 };
    for k in 0..many {
        let t = (f64::from(k) + 0.5) / f64::from(many);
        let (wide, y, z) = (0.27 - 0.1 * t, 0.42 + 0.8 * t, -0.24 - 0.12 * t);
        let half = 0.26 / f64::from(many);
        f.block((up(y - half, z), [wide, 0.075]), (up(y + half, z - 0.01), [wide - 0.012, 0.07]), (mul(paint::STEEL, 0.28), mat::ROOM));
    }
}
/// The console: a waisted foot, a table with a wing either side sloping off, its dome in eight faces on a collar.
fn console(f: &Fit) {
    let at = on(0.0, [0.0, UP, 3.75]);
    let up = |x: f64, h: f64| add(at, [x, h, 0.0]);
    f.block((up(0.0, 0.0), [0.42, 0.3]), (up(0.0, 0.62), [0.26, 0.2]), gold());
    f.block((up(0.0, 0.62), [0.4, 0.32]), (up(0.0, 0.76), [0.44, 0.35]), gold());
    f.block((up(0.0, 0.76), [0.24, 0.22]), (up(0.0, 0.83), [0.22, 0.2]), gold());
    for side in [1.0, -1.0] {
        f.block((up(0.62 * side, 0.52), [0.2, 0.26]), (up(0.6 * side, 0.72), [0.18, 0.24]), gold());
        f.block((up(0.62 * side, 0.0), [0.1, 0.12]), (up(0.62 * side, 0.52), [0.08, 0.1]), (paint::BLACK, mat::ROOM));
    }
    let ring = |r: f64, h: f64, turn: f64| -> Vec<V3> { (0..8).map(|k| f64::from(k) * PI / 4.0 + turn).map(|a| add(up(0.0, h), [r * cos(a), 0.0, r * sin(a)])).collect() };
    faceted(f, &[ring(0.2, 0.83, 0.0), ring(0.185, 0.92, 0.0), ring(0.11, 1.02, 0.0)], up(0.0, 1.06), gold());
}
/// Rings of places one over another, closed over at the top.
fn faceted(f: &Fit, rings: &[Vec<V3>], top: V3, paint: (V3, f64)) {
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
/// The red globe on its stand, a black band over it.
fn globe(f: &Fit, at: V3) {
    let (r, high): (f64, f64) = (0.13, 0.62);
    f.block((at, [0.14, 0.14]), (add(at, [0.0, high - r * 0.8, 0.0]), [0.07, 0.07]), (paint::BLACK, mat::ROOM));
    let round: P2 = if f.level == 0 { [14.0, 8.0] } else { [8.0, 5.0] };
    let place = |a: f64, b: f64, r: f64| {
        let (a, b) = (a * 2.0 * PI / round[0], b * PI / round[1]);
        add(at, [r * sin(b) * cos(a), high + r * cos(b), r * sin(b) * sin(a)])
    };
    for i in 0..round[0] as usize {
        for j in 0..round[1] as usize {
            let (a, b) = (i as f64, j as f64);
            let mut c = vec![place(a, b, r), place(a + 1.0, b, r), place(a + 1.0, b + 1.0, r), place(a, b + 1.0, r)];
            // (At its two ends, three corners.)
            if j == 0 {
                c.remove(1);
            } else if j + 1 == round[1] as usize {
                c.remove(2);
            }
            let mid = mul(c.iter().fold([0.0; 3], |s, p| add(s, *p)), 1.0 / c.len() as f64);
            let from = add(at, [0.0, high, 0.0]);
            f.piece(&c, [mid[0] * 2.0 - from[0], mid[1] * 2.0 - from[1], mid[2] * 2.0 - from[2]], (paint::RED, mat::LIT));
        }
    }
    f.bar([add(at, [0.0, high - r, -r - 0.004]), add(at, [0.0, high + r, -r - 0.004])], [0.035, 0.02], [0.0, 0.0, -1.0], (paint::BLACK, mat::ROOM));
}
