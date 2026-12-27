//! The Tel'tak's cockpit: two seats before the windshield, red grips before each; between them a desk with two lobes bordered with leaves; behind that the pedestal of its
//! hooded dome between two slanting tables; gold counters by the walls. Measured on S03E12, 6:58, S03E13, 39:03 and S04E12, 28:22 (docs/TELTAK_PLAN.md).
use super::fit::{Fit, on};
use super::paint;
use super::room::{STEP, UP, middle, section};
use crate::jumper::mesh::{add, mat, mul, sub};
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use std::f64::consts::PI;

pub fn cockpit(f: &Fit) {
    panel(f);
    for side in [1.0, -1.0] {
        seat(f, on(side, [0.62, UP, 4.98]));
        for x in [0.44, 0.80] {
            grip(f, on(side, [x, UP, 5.60]));
        }
        counter(f, side, [[1.14, UP, 3.08], [1.50, -0.32, 3.92]]);
        // The beam up either wall, from the step to the windshield; a post where it begins.
        f.plated([on(side, [1.36, 0.02, 3.05]), on(side, [0.9, -0.12, 5.3])], [0.2, 0.09], [-side, 0.35, 0.0]);
        let [foot, knee, top, _] = section(STEP + 0.12);
        let at = |[x, y]: P2| on(side, [x, y, STEP + 0.12]);
        f.plated([at([foot[0] - 0.02, UP]), at(knee)], [0.24, 0.1], [-side, 0.0, 0.0]);
        f.plated([at(knee), at(top)], [0.24, 0.1], [-side, -0.8, 0.0]);
    }
    desk(f);
    pedestal(f);
}
fn gold() -> (V3, f64) {
    (paint::GILT, mat::GILT)
}
fn black() -> (V3, f64) {
    (paint::BLACK, mat::ROOM)
}
/// The panel under the windshield: dark, signs all over it, a small warm lamp here and there along its top.
fn panel(f: &Fit) {
    let at = on(0.0, [0.0, UP, 6.12]);
    f.block((at, [0.84, 0.07]), (add(at, [0.0, 0.7, 0.05]), [0.62, 0.05]), black());
    f.block((add(at, [0.0, 0.7, 0.02]), [0.66, 0.12]), (add(at, [0.0, 0.74, 0.02]), [0.64, 0.11]), (mul(paint::STEEL, 0.4), mat::ROOM));
    let c = [[-0.76, 0.06], [0.76, 0.06], [0.6, 0.58], [-0.6, 0.58]].map(|[x, y]| add(at, [x, y, -0.078 + 0.075 * y]));
    f.piece(&c, middle(4.0), (mul(paint::STEEL, 0.42), mat::SCRIPT));
    for k in 0..5 {
        let x = -0.5 + 0.25 * f64::from(k);
        let c = [[-0.05, 0.0], [0.05, 0.0], [0.05, 0.022], [-0.05, 0.022]].map(|[a, b]| add(at, [x + a, 0.63 + b, -0.045]));
        f.piece(&c, middle(4.0), (mul(paint::ROSE, 0.6), mat::LIT));
    }
}
/// A gold counter between two corners, in the unit, on one side: boards on its faces, a border of leaves over them, a dark top let into its rim.
fn counter(f: &Fit, side: f64, [lo, hi]: [V3; 2]) {
    let at = |x: f64, y: f64, z: f64| on(side, [x, y, z]);
    let heart = at((lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, (lo[2] + hi[2]) / 2.0);
    let edge = hi[1] - 0.15;
    for [a, b] in [[[lo[0], lo[2]], [lo[0], hi[2]]], [[lo[0], lo[2]], [hi[0], lo[2]]], [[lo[0], hi[2]], [hi[0], hi[2]]]] {
        let of = |[x, z]: P2, y: f64| at(x, y, z);
        let mid = mul(add(of(a, edge), of(b, edge)), 0.5);
        let seen = add(mid, mul([mid[0] - heart[0], 0.0, mid[2] - heart[2]], 6.0));
        f.boarded([of(a, lo[1]), of(b, lo[1])], [0.0, of(a, edge)[1] - of(a, lo[1])[1], 0.0], seen, gold());
        f.leafed([of(a, edge), of(b, edge)], [0.0, of(a, hi[1])[1] - of(a, edge)[1], 0.0], seen);
    }
    let sky = add(heart, [0.0, 50.0, 0.0]);
    f.piece(&[at(lo[0], hi[1], lo[2]), at(hi[0], hi[1], lo[2]), at(hi[0], hi[1], hi[2]), at(lo[0], hi[1], hi[2])], sky, gold());
    let d = 0.05;
    let y = hi[1] + 0.004;
    f.piece(&[at(lo[0] + d, y, lo[2] + d), at(hi[0] - d, y, lo[2] + d), at(hi[0] - d, y, hi[2] - d), at(lo[0] + d, y, hi[2] - d)], sky, (mul(paint::ROOM, 0.7), mat::ROOM));
}
/// The desk between the seats: a boarded body, two lobes narrower to their tops with leaves on their faces, a dark slab between them.
fn desk(f: &Fit) {
    let at = on(0.0, [0.0, UP, 5.32]);
    let up = |x: f64, h: f64, z: f64| add(at, [x, h, z]);
    for (a, b) in [([-0.27, -0.2], [0.27, -0.2]), ([-0.27, 0.2], [0.27, 0.2]), ([-0.27, -0.2], [-0.27, 0.2]), ([0.27, -0.2], [0.27, 0.2])] {
        let of = |[x, z]: P2| up(x, 0.0, z);
        let seen = mul(add(of(a), of(b)), 0.5);
        f.boarded([of(a), of(b)], [0.0, 0.44, 0.0], add(seen, mul(sub(seen, at), 6.0)), gold());
    }
    for s in [-1.0, 1.0] {
        let (foot, top): ((V3, P2), (V3, P2)) = ((up(0.16 * s, 0.44, 0.0), [0.13, 0.2]), (up(0.15 * s, 0.66, -0.02), [0.075, 0.14]));
        f.block(foot, top, gold());
        // (A leafed face fore and aft, leaning with the lobe.)
        for way in [-1.0, 1.0] {
            let z = |(_, d): (V3, P2)| d[1] * way;
            let (a, b) = (add(foot.0, [-0.12, 0.012, z(foot) + 0.004 * way]), add(foot.0, [0.12, 0.012, z(foot) + 0.004 * way]));
            let seen = add(foot.0, [0.0, 0.1, 9.0 * way]);
            leaves_up(f, [a, b], [add(top.0, [-0.07, -0.012, z(top) + 0.004 * way]), add(top.0, [0.07, -0.012, z(top) + 0.004 * way])], seen);
        }
        f.block((up(0.15 * s, 0.66, -0.02), [0.06, 0.12]), (up(0.15 * s, 0.672, -0.02), [0.055, 0.115]), black());
    }
    f.block((up(0.0, 0.44, 0.0), [0.06, 0.18]), (up(0.0, 0.58, -0.01), [0.06, 0.15]), (mul(paint::ROOM, 0.8), mat::ROOM));
}
/// Four pointed leaves standing on a leaning face, from its foot's two corners to its top's.
fn leaves_up(f: &Fit, [a, b]: [V3; 2], [c, d]: [V3; 2], seen: V3) {
    if f.level > 0 {
        return;
    }
    let at = |x: f64, y: f64| {
        let (lo, hi) = (add(a, mul(sub(b, a), x)), add(c, mul(sub(d, c), x)));
        add(lo, mul(sub(hi, lo), y))
    };
    for k in 0..4 {
        let x = |t: f64| (f64::from(k) + t) / 4.0;
        for (c, dark) in [([at(x(0.14), 0.3), at(x(0.5), 0.06), at(x(0.5), 0.94)], 0.34), ([at(x(0.5), 0.06), at(x(0.86), 0.3), at(x(0.5), 0.94)], 0.55)] {
            f.piece(&c, seen, (mul(paint::GILT, dark), mat::GILT));
        }
    }
}
/// A seat on its post: dark, its back eight-sided and leaning, a ridge of studs up it behind.
fn seat(f: &Fit, at: V3) {
    let up = |x: f64, h: f64, z: f64| add(at, [x, h, z]);
    f.block((up(0.0, 0.0, 0.0), [0.2, 0.22]), (up(0.0, 0.05, 0.0), [0.17, 0.19]), black());
    f.block((up(0.0, 0.05, 0.0), [0.045, 0.045]), (up(0.0, 0.34, 0.0), [0.045, 0.045]), (mul(paint::STEEL, 0.5), mat::ROOM));
    f.block((up(0.0, 0.34, 0.02), [0.2, 0.2]), (up(0.0, 0.40, 0.02), [0.26, 0.25]), black());
    f.block((up(0.0, 0.40, 0.02), [0.26, 0.25]), (up(0.0, 0.46, 0.02), [0.23, 0.22]), black());
    // (Its back: across, up it, from its foot; how far behind the seat it is there.)
    let outline: [P2; 8] = [[-0.2, 0.40], [-0.28, 0.56], [-0.28, 0.98], [-0.16, 1.2], [0.16, 1.2], [0.28, 0.98], [0.28, 0.56], [0.2, 0.40]];
    let back = |[x, y]: P2, out: f64, less: f64| up(x * less, 0.8 + (y - 0.8) * less, -0.25 - 0.16 * (y - 0.4) + out);
    let col = (mul(paint::BLACK, 1.5), mat::ROOM);
    let heart = up(0.0, 0.8, -0.3);
    for (out, face, way) in [(0.045, 0.075, 1.0), (-0.045, -0.075, -1.0)] {
        // (Its edges cut off: a smaller face over a larger one.)
        f.piece(&outline.map(|q| back(q, face, 0.86)), add(heart, [0.0, 0.0, 9.0 * way]), col);
        for k in 0..8 {
            let (p, q) = (outline[k], outline[(k + 1) % 8]);
            let c = [back(p, out, 1.0), back(q, out, 1.0), back(q, face, 0.86), back(p, face, 0.86)];
            f.piece(&c, add(mul(add(c[0], c[2]), 0.5), [0.0, 0.0, 9.0 * way]), col);
        }
    }
    for k in 0..8 {
        let (p, q) = (outline[k], outline[(k + 1) % 8]);
        let c = [back(p, -0.045, 1.0), back(q, -0.045, 1.0), back(q, 0.045, 1.0), back(p, 0.045, 1.0)];
        f.piece(&c, add(heart, mul(sub(mul(add(c[0], c[2]), 0.5), heart), 5.0)), col);
    }
    if f.level < 2 {
        for k in 0..7 {
            let y = 0.54 + 0.09 * f64::from(k);
            let wide = 0.055 - 0.004 * f64::from(k);
            f.block((back([0.0, y], -0.095, 1.0), [wide, 0.03]), (back([0.0, y + 0.055], -0.095, 1.0), [wide - 0.012, 0.02]), (mul(paint::STEEL, 0.45), mat::ROOM));
        }
    }
}
/// The pedestal behind the desk: a narrow foot that widens to its table; the dome in it under a hood open aft; a slanting table either side, boarded, bordered.
fn pedestal(f: &Fit) {
    let at = on(0.0, [0.0, UP, 4.32]);
    let up = |x: f64, h: f64, z: f64| add(at, [x, h, z]);
    f.block((up(0.0, 0.0, 0.0), [0.2, 0.2]), (up(0.0, 0.5, 0.02), [0.11, 0.11]), gold());
    f.block((up(0.0, 0.5, 0.02), [0.11, 0.11]), (up(0.0, 0.74, 0.0), [0.22, 0.22]), gold());
    f.block((up(0.0, 0.74, 0.0), [0.235, 0.235]), (up(0.0, 0.78, 0.0), [0.225, 0.225]), gold());
    let n = if f.level == 0 { 12 } else { 8 };
    let ring = |r: f64, h: f64| -> Vec<V3> { (0..n).map(|k| f64::from(k) * 2.0 * PI / f64::from(n)).map(|a| up(r * cos(a), h, r * sin(a) - 0.02)).collect() };
    let ball: Vec<Vec<V3>> = (0..5).map(|k| f64::from(k) * PI / 10.0).map(|a| ring(0.115 * cos(a), 0.78 + 0.115 * sin(a))).collect();
    faceted(f, &ball, up(0.0, 0.895, -0.02), (mul(paint::STEEL, 0.6), mat::ROOM));
    // The hood: a quarter of a ball's shell, from its aft lip over to its fore edge.
    let shell = |r: f64, i: u32, j: u32| {
        let (a, b) = (PI * f64::from(i) / 10.0, PI * 0.62 * f64::from(j) / 5.0);
        up(r * cos(a), 0.78 + 1.12 * r * sin(a) * sin(b), r * sin(a) * cos(b))
    };
    let heart = up(0.0, 0.78, 0.0);
    for i in 0..10 {
        for j in 0..5 {
            for (r, out) in [(0.215, 3.0), (0.195, 0.0)] {
                let mut c = vec![shell(r, i, j), shell(r, i + 1, j), shell(r, i + 1, j + 1), shell(r, i, j + 1)];
                if i == 0 {
                    c.remove(3);
                } else if i == 9 {
                    c.remove(2);
                }
                let mid = mul(add(c[0], c[c.len() - 1]), 0.5);
                f.piece(&c, add(heart, mul(sub(mid, heart), out)), if out > 0.0 { gold() } else { (mul(paint::GILT, 0.5), mat::GILT) });
            }
        }
    }
    for s in [-1.0, 1.0] {
        table(f, up(0.0, 0.0, 0.0), s);
    }
}
/// One of the two tables: higher by the pedestal, its top slanting down outward, dark in a gold rim.
fn table(f: &Fit, at: V3, s: f64) {
    let (a, b, d) = (0.25, 0.56, 0.24);
    let high = |x: f64| 0.70 - 0.36 * (x - a) / (b - a);
    let up = |x: f64, h: f64, z: f64| add(at, [x * s, h, z]);
    for way in [-1.0, 1.0] {
        let seen = up(0.4, 0.4, 9.0 * way);
        f.boarded([up(a, 0.0, d * way), up(b, 0.0, d * way)], [0.0, high(b) - 0.1, 0.0], seen, gold());
        f.piece(&[up(a, high(b) - 0.1, d * way), up(b, high(b) - 0.1, d * way), up(b, high(b), d * way), up(a, high(a), d * way)], seen, gold());
        let on = |x: f64, down: f64| up(x, high(x) - down, (d + 0.004) * way);
        leaves_up(f, [on(a, 0.13), on(b, 0.13)], [on(a, 0.01), on(b, 0.01)], seen);
    }
    f.boarded([up(b, 0.0, -d), up(b, 0.0, d)], [0.0, high(b), 0.0], up(9.0, 0.3, 0.0), gold());
    let top = |i: f64, lift: f64| {
        [up(a + i, high(a + i) + lift, -d + i), up(b - i, high(b - i) + lift, -d + i), up(b - i, high(b - i) + lift, d - i), up(a + i, high(a + i) + lift, d - i)]
    };
    let sky = add(at, [0.4 * s, 50.0, 0.0]);
    f.piece(&top(0.0, 0.0), sky, gold());
    f.piece(&top(0.035, 0.005), sky, (mul(paint::ROOM, 0.7), mat::ROOM));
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
/// A pilot's grip before a seat: a post leaning aft, a red ball lit from within on it, in a dark claw.
fn grip(f: &Fit, at: V3) {
    let up = |x: f64, h: f64, z: f64| add(at, [x, h, z]);
    f.block((up(0.0, 0.0, 0.1), [0.07, 0.08]), (up(0.0, 0.5, 0.0), [0.035, 0.04]), black());
    let n = if f.level == 0 { 10 } else { 6 };
    let r = 0.05;
    let ring = |a: f64| -> Vec<V3> { (0..n).map(|k| f64::from(k) * 2.0 * PI / f64::from(n)).map(|b| up(r * cos(a) * cos(b), 0.55 + r * sin(a), r * cos(a) * sin(b))).collect() };
    faceted(f, &[-1.2, -0.6, 0.0, 0.6, 1.2].map(ring), up(0.0, 0.55 + r, 0.0), (mul(paint::RED, 0.7), mat::LIT));
    for s in [-1.0, 1.0] {
        f.bar([up(0.0, 0.48, 0.02), up(0.058 * s, 0.6, 0.0)], [0.03, 0.02], [s, 0.0, 0.0], black());
    }
}
