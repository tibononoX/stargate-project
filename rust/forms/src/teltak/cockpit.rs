//! The Tel'tak's cockpit: two seats before the windshield, red grips before each, a desk between them, the console behind (`console`); gold counters by the walls; its dark panes
//! parted by thin beams, the ribs it begins by. Measured on S03E12, 6:58, S03E13, 39:03, S04E12, 28:22 and S04E14, 12:37 to 12:55 (docs/TELTAK_PLAN.md).
use super::console::{console, desk, faceted};
use super::fit::{Fit, on};
use super::paint;
use super::room::{BEHIND, DECK, UP, WELL, ledge, middle, section};
use super::shape::pane_in;
use crate::jumper::mesh::{add, mat, mul, sub};
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use std::f64::consts::PI;

pub fn cockpit(f: &Fit) {
    panel(f);
    for side in [1.0, -1.0] {
        seat(f, on(side, [0.47, UP, 5.18]));
        for x in [0.33, 0.60] {
            grip(f, on(side, [x, UP, 5.62]));
        }
        // (One by its wall, one along the deck's edge by the stair.)
        counter(f, side, [[1.06, UP, 3.5], [1.36, UP + 0.40, 4.0]]);
        counter(f, side, [[WELL + 0.06, UP, DECK + 0.05], [1.08, UP + 0.36, DECK + 0.38]]);
        ribs(f, side);
        beams(f, side);
    }
    desk(f);
    console(f);
}
/// The two plated ribs the cockpit begins by: up either wall, over to the ceiling's middle; between them, at a wall's foot, a dark panel under a gold head.
fn ribs(f: &Fit, side: f64) {
    for z in RIBS {
        let [foot, knee, top, mid] = section(z);
        let at = |[x, y]: P2| on(side, [x, y, z]);
        f.plated([at([foot[0] - 0.015, UP]), at([knee[0], knee[1] - 0.103])], [0.22, 0.1], [-side, 0.0, 0.0]);
        f.plated([at(knee), at(top)], [0.22, 0.1], [-side, -0.8, 0.0]);
        f.plated([at(top), at(mid)], [0.22, 0.1], [0.0, -1.0, 0.0]);
    }
    for w in [[DECK + 0.01, 2.70], [2.70, 3.30]] {
        ledge(f, side, w);
    }
}
const RIBS: P2 = [2.84, 3.16];
/// The beams its panes lie between: along the ceiling's middle, along either wall and over its panes' middle, from the ribs to the windshield; round that; and a
/// broader one, bordered with leaves, down along each wall's foot.
fn beams(f: &Fit, side: f64) {
    let thin = (mul(paint::GILT, 0.6), mat::GILT);
    let along = [3.30, 4.4, 5.15];
    let bar = |ends: [V3; 2]| {
        let mid = mul(add(ends[0], ends[1]), 0.5);
        f.bar(ends, [0.055, 0.03], sub(on(0.0, [0.0, -0.1, 4.6]), mid), thin);
    };
    let of = |z: f64, k: usize, t: f64| {
        let s = section(z);
        let next = s[(k + 1).min(3)];
        on(side, [s[k][0] + (next[0] - s[k][0]) * t, s[k][1] + (next[1] - s[k][1]) * t, z])
    };
    for w in along.windows(2) {
        ledge(f, side, [w[0], w[1]]);
        for (k, t) in [(1, 0.5), (2, 0.0)] {
            bar([of(w[0], k, t), of(w[1], k, t)]);
        }
        if side > 0.0 {
            bar([of(w[0], 3, 0.0), of(w[1], 3, 0.0)]);
        }
    }
    let last = along[2];
    let pane = pane_in(BEHIND).map(|p| on(side, p));
    let [head, _, low, out] = pane;
    for ends in [[of(last, 3, 0.0), [0.0, head[1], head[2]]], [of(last, 2, 0.0), out], [of(last, 1, 0.5), mul(add(out, low), 0.5)], [of(last, 1, 0.0), low]] {
        bar(ends);
    }
    // (Round each of its two panes, brighter: the day falls on them.)
    for k in 0..4 {
        let [a, b] = [k, (k + 1) % 4].map(|k| add(mul(pane[k], 0.95), mul(add(pane[0], pane[2]), 0.025)));
        f.bar([a, b], [0.04, 0.022], sub(on(0.0, [0.0, -0.1, 4.6]), mul(add(a, b), 0.5)), (mul(paint::GILT, 0.85), mat::GILT));
    }
}
fn thirds(k: u32, of: u32) -> f64 {
    f64::from(k) / f64::from(of)
}
fn gold() -> (V3, f64) {
    (paint::GILT, mat::GILT)
}
fn black() -> (V3, f64) {
    (paint::BLACK, mat::ROOM)
}
/// The panel under the windshield: dark, carved all over its middle in a brown gold, a small warm lamp here and there along its top.
fn panel(f: &Fit) {
    // (Up to the sill, a shelf from it to that; on a plinth.)
    let at = on(0.0, [0.0, UP + 0.25, 6.12]);
    f.block((on(0.0, [0.0, UP, 6.10]), [0.88, 0.08]), (at, [0.84, 0.07]), black());
    let shelf = [[-0.47, 0.196, 6.16], [0.47, 0.196, 6.16], [0.44, 0.21, 6.56], [-0.44, 0.21, 6.56]].map(|p| on(1.0, p));
    f.piece(&shelf, on(0.0, [0.0, 9.0, 6.3]), (mul(paint::STEEL, 0.3), mat::STEEL));
    f.block((at, [0.84, 0.07]), (add(at, [0.0, 0.68, 0.05]), [0.62, 0.05]), black());
    f.block((add(at, [0.0, 0.68, 0.02]), [0.66, 0.12]), (add(at, [0.0, 0.72, 0.02]), [0.64, 0.11]), (mul(paint::STEEL, 0.4), mat::STEEL));
    let c = [[-0.77, 0.06], [0.77, 0.06], [0.61, 0.58], [-0.61, 0.58]].map(|[x, y]| add(at, [x, y, -0.078 + 0.074 * y]));
    f.piece(&c, middle(4.0), (mul(paint::GILT, 0.42), mat::SCRIPT));
    for k in 0..5 {
        let x = -0.5 + 0.25 * f64::from(k);
        let c = [[-0.05, 0.0], [0.05, 0.0], [0.05, 0.022], [-0.05, 0.022]].map(|[a, b]| add(at, [x + a, 0.61 + b, -0.045]));
        f.piece(&c, middle(4.0), (mul(paint::ROSE, 0.6), mat::LIT));
    }
}
/// A gold counter between two corners, in the unit, on one side: boards on its faces, a border of leaves over them, a dark top let into its rim.
fn counter(f: &Fit, side: f64, [lo, hi]: [V3; 2]) {
    let at = |x: f64, y: f64, z: f64| on(side, [x, y, z]);
    let heart = at((lo[0] + hi[0]) / 2.0, (lo[1] + hi[1]) / 2.0, (lo[2] + hi[2]) / 2.0);
    let edge = hi[1] - 0.113;
    for [a, b] in [[[lo[0], lo[2]], [lo[0], hi[2]]], [[lo[0], lo[2]], [hi[0], lo[2]]], [[lo[0], hi[2]], [hi[0], hi[2]]]] {
        let of = |[x, z]: P2, y: f64| at(x, y, z);
        let mid = mul(add(of(a, edge), of(b, edge)), 0.5);
        let seen = add(mid, mul([mid[0] - heart[0], 0.0, mid[2] - heart[2]], 6.0));
        f.boarded([of(a, lo[1]), of(b, lo[1])], [0.0, of(a, edge)[1] - of(a, lo[1])[1], 0.0], seen, gold());
        f.leafed([of(a, edge), of(b, edge)], [0.0, of(a, hi[1])[1] - of(a, edge)[1], 0.0], seen);
    }
    let sky = add(heart, [0.0, 50.0, 0.0]);
    f.piece(&[at(lo[0], hi[1], lo[2]), at(hi[0], hi[1], lo[2]), at(hi[0], hi[1], hi[2]), at(lo[0], hi[1], hi[2])], sky, gold());
    let d = 0.037;
    let y = hi[1] + 0.003;
    f.piece(&[at(lo[0] + d, y, lo[2] + d), at(hi[0] - d, y, lo[2] + d), at(hi[0] - d, y, hi[2] - d), at(lo[0] + d, y, hi[2] - d)], sky, (mul(paint::ROOM, 0.7), mat::ROOM));
}
/// A seat on its post: dark, its back eight-sided and leaning, a ridge of studs up it behind.
fn seat(f: &Fit, at: V3) {
    let up = |x: f64, h: f64, z: f64| add(at, [x, h, z]);
    f.block((up(0.0, 0.0, 0.0), [0.2, 0.22]), (up(0.0, 0.05, 0.0), [0.17, 0.19]), black());
    f.block((up(0.0, 0.05, 0.0), [0.045, 0.045]), (up(0.0, 0.34, 0.0), [0.045, 0.045]), (mul(paint::STEEL, 0.5), mat::STEEL));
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
        // (Behind, studs of steel in two rows; ribs down either side of it.)
        for k in 0..6 {
            let y = 0.55 + 0.52 * thirds(k, 5);
            for s in [-1.0, 1.0] {
                let x = 0.085 * s;
                f.block((back([x, y], -0.085, 1.0), [0.052, 0.022]), (back([x, y + 0.062], -0.085, 1.0), [0.04, 0.012]), (mul(paint::STEEL, 0.75), mat::STEEL));
                let (a, b) = (back([0.285 * s, y], 0.04, 1.0), back([0.285 * s, y + 0.02], -0.06, 1.0));
                f.bar([a, b], [0.035, 0.012], [s, 0.0, 0.0], (mul(paint::STEEL, 0.55), mat::STEEL));
            }
        }
    }
}
/// A pilot's grip before a seat: a post leaning aft, a red ball lit from within on it, a dark cup behind that, a claw either side.
fn grip(f: &Fit, at: V3) {
    let up = |x: f64, h: f64, z: f64| add(at, [x, h, z]);
    f.block((up(0.0, 0.0, 0.1), [0.07, 0.08]), (up(0.0, 0.5, 0.0), [0.035, 0.04]), black());
    let n = if f.level == 0 { 10 } else { 6 };
    let r = 0.068;
    let ring = |a: f64| -> Vec<V3> { (0..n).map(|k| f64::from(k) * 2.0 * PI / f64::from(n)).map(|b| up(r * cos(a) * cos(b), 0.55 + r * sin(a), r * cos(a) * sin(b))).collect() };
    faceted(f, &[-1.2, -0.6, 0.0, 0.6, 1.2].map(ring), up(0.0, 0.55 + r, 0.0), (mul(paint::RED, 0.7), mat::LIT));
    f.block((up(0.0, 0.47, 0.055), [0.07, 0.02]), (up(0.0, 0.61, 0.075), [0.06, 0.012]), black());
    for s in [-1.0, 1.0] {
        f.bar([up(0.0, 0.48, 0.02), up(0.076 * s, 0.61, 0.0)], [0.03, 0.02], [s, 0.0, 0.0], black());
    }
}
