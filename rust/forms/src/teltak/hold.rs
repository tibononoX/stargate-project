//! The Tel'tak's hold: the rings' plate in its floor; lit gold barrels on the ledge of its dark side walls; blocks over its door's wall, more hanging over the ledge of its
//! aft one; thick leaning beams; chests; wall lamps; by the door a console. Measured on S03E13, 40:07, S04E12, 24:37 and S04E14, 12:27 (docs/TELTAK_PLAN.md).
use super::bulkhead::{AT, BACK, DOOR, OVER};
use super::fit::{Fit, on};
use super::paint;
use super::room::{AFT, FLOOR, HOLD_LEDGE, HOLD_WIDE, ledge, middle, section};
use super::shape::{SCALE, placed};
use crate::jumper::mesh::{add, cross, mat, mul, sub, unit};
use crate::jumper::relief::keep_side;
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use std::f64::consts::PI;

/// The middle of the rings' plate along the ship, in the unit; how far out from it the ring goes, from and to, m.
const RINGS: f64 = -2.88;
const RING: P2 = [1.06, 1.45];
/// Its lamps, in the unit: across, how far fore; which way each looks. Their light is in the shaders' `roomLit_`.
const LAMPS: [(P2, f64); 4] = [([DOOR[1] + 0.29, AT - BACK], -1.0), ([DOOR[0] - 0.29, AT - BACK], -1.0), ([1.05, AFT], 1.0), ([-1.05, AFT], 1.0)];

pub fn hold(f: &Fit) {
    rings(f);
    let fore = AT - BACK;
    for side in [1.0, -1.0] {
        ledge(f, side, [AFT, fore]);
        for (foot, head) in [(-2.08, fore - 0.20), (-3.68, AFT + 0.36)] {
            // (On a block its slanted foot goes into.)
            let at = on(side, [1.74, FLOOR, foot]);
            f.block((at, [0.24, 0.32]), (add(at, [0.0, 0.17, 0.0]), [0.22, 0.30]), (paint::GILT, mat::GILT));
            f.beam([on(side, [1.74, FLOOR + 0.045, foot]), on(side, [1.00, 0.355, head])], [0.34, 0.46], true);
        }
        for z in [-1.62, -2.46, -3.30, -4.14] {
            f.to.rounded(45.0, || barrel(f, side, z));
        }
        chest(f, on(1.0, [0.56 * side, FLOOR, AFT + 0.22]));
    }
    for x in [1.68, -1.68] {
        chest(f, on(1.0, [x, FLOOR, fore - 0.22]));
    }
    for ([x, z], way) in LAMPS {
        lamp(f, on(1.0, [x, -1.09, z + 0.022 * way]), way);
    }
    // The blocks over the door's wall; those that hang over the aft one's ledge, each row's foot out of the next one's head.
    blocks(f, (fore, -1.0), &[[OVER + 0.15, 0.16], [0.18, 0.375]], [0.0, 0.0]);
    blocks(f, (AFT, 1.0), &[[-0.53, -0.24], [-0.22, 0.07], [0.09, 0.375]], [0.118, 0.074]);
    let (y, wide) = (HOLD_LEDGE, HOLD_WIDE - 0.02);
    f.leafed([on(1.0, [-wide, y - 0.103, AFT + 0.044]), on(1.0, [wide, y - 0.103, AFT + 0.044])], [0.0, 0.103 * SCALE, 0.0], middle(0.0));
    f.piece(&[[-wide, AFT], [wide, AFT], [wide, AFT + 0.044], [-wide, AFT + 0.044]].map(|[x, z]| on(1.0, [x, y, z])), middle(0.0).map(|v| v + 9.0), (paint::GILT, mat::GILT));
    console(f, on(1.0, [-1.02, FLOOR, fore - 0.265]));
}
/// A wall lamp: an upright lit tube between two gold clasps.
fn lamp(f: &Fit, at: V3, way: f64) {
    let out = [0.0, 0.0, 0.03 * way];
    let up = |y: f64| add(at, add(out, [0.0, y, 0.0]));
    f.block((up(-0.17), [0.045, 0.03]), (up(0.17), [0.045, 0.03]), (paint::LIT, mat::LIT));
    for y in [-0.23, 0.17] {
        f.block((up(y), [0.07, 0.05]), (up(y + 0.06), [0.07, 0.05]), (paint::GILT, mat::GILT));
    }
}

fn round(at: V3, r: f64, up: f64, k: usize, n: usize) -> V3 {
    let a = 2.0 * PI * k as f64 / n as f64;
    add(at, [r * cos(a), up, r * sin(a)])
}
/// The ring its rings come up by: flat, of a pale grey blue, let into the floor; dark at its edges, marks across it, every fourth from edge to edge.
fn rings(f: &Fit) {
    let at = placed([0.0, FLOOR, RINGS]);
    let n = [48, 32, 20, 12][f.level];
    let sky = add(at, [0.0, 50.0, 0.0]);
    let [from, to] = RING;
    let dark = (paint::BLACK, mat::ROOM);
    for (ra, rb, lift, paint) in
        [(from - 0.02, to + 0.02, 0.004, dark), (from, to, 0.008, (paint::RINGED, mat::STEEL)), (from + 0.05, from + 0.062, 0.011, dark), (to - 0.062, to - 0.05, 0.011, dark)]
    {
        if f.level > 1 && lift > 0.01 {
            continue;
        }
        for k in 0..n {
            f.piece(&[round(at, ra, lift, k, n), round(at, ra, lift, k + 1, n), round(at, rb, lift, k + 1, n), round(at, rb, lift, k, n)], sky, paint);
        }
    }
    if f.level > 1 {
        return;
    }
    for k in 0..72 {
        let a = 2.0 * PI * f64::from(k) / 72.0;
        let (out, side) = ([cos(a), 0.0, sin(a)], [-sin(a), 0.0, cos(a)]);
        let long = if k % 4 == 0 { [from, to] } else { [from + 0.10, to - 0.10] };
        let c = [[long[0], -1.0], [long[1], -1.0], [long[1], 1.0], [long[0], 1.0]].map(|[r, s]| add(at, add(mul(out, r), add(mul(side, 0.006 * s), [0.0, 0.011, 0.0]))));
        f.piece(&c, sky, dark);
    }
}
/// How its leaning wall goes at a place along it: from its ledge up, its way out into the room.
fn lean(side: f64, z: f64) -> [V3; 3] {
    let [_, knee, top, _] = section(z);
    let (a, b) = (on(side, [knee[0], knee[1], z]), on(side, [top[0], top[1], z]));
    let n = unit(cross(sub(b, a), [0.0, 0.0, 1.0]));
    [a, sub(b, a), if n[0] * side > 0.0 { mul(n, -1.0) } else { n }]
}
/// A gold barrel lying on the ledge against its dark wall: hoops over it, lit between them, a gold band along its middle. (Lit round where it is made.)
fn barrel(f: &Fit, side: f64, z: f64) {
    let [a, up, n] = lean(side, z);
    let up = unit(up);
    let (half, r) = (0.33, 0.14);
    let many = [7, 5, 3, 3][f.level];
    let at = |k: usize, s: f64, more: f64| {
        let t = PI * (k as f64 / many as f64 - 0.5);
        add(add(a, mul(up, 0.03 + r + (r + more) * sin(t))), add(mul(n, 0.005 + (r + more) * cos(t)), [0.0, 0.0, s]))
    };
    let heart = add(a, mul(up, 0.03 + r));
    let out = |c: &[V3]| add(heart, mul(sub(mul(add(c[0], c[2]), 0.5), heart), 9.0));
    let gold = (paint::GILT, mat::GILT);
    for k in 0..many {
        let c = [at(k, -half, 0.0), at(k, half, 0.0), at(k + 1, half, 0.0), at(k + 1, -half, 0.0)];
        let lit = k > 0 && k + 1 < many && 2 * k + 1 != many;
        f.board(&c, out(&c), if lit { (mul(paint::LIT, 0.5), mat::LIT) } else { gold });
        for h in 0..5 {
            let s = half * (f64::from(h) / 2.0 - 1.0);
            let [p, q] = [s - 0.028, s + 0.028];
            let c = [at(k, p, 0.022), at(k, q, 0.022), at(k + 1, q, 0.022), at(k + 1, p, 0.022)];
            f.piece(&c, out(&c), gold);
            if f.level > 0 {
                continue;
            }
            for (s, way) in [(p, -1.0), (q, 1.0)] {
                let c = [at(k, s, 0.0), at(k + 1, s, 0.0), at(k + 1, s, 0.022), at(k, s, 0.022)];
                f.piece(&c, add(c[0], [0.0, 0.0, way]), (mul(paint::GILT, 0.6), mat::GILT));
            }
        }
    }
    for s in [-1.0, 1.0] {
        let ring: Vec<V3> = (0..=many).map(|k| at(k, half * s, 0.02)).collect();
        f.piece(&ring, add(heart, [0.0, 0.0, 9.0 * s]), (mul(paint::GILT, 0.5), mat::GILT));
    }
}
/// Dark blocks standing out of one of its two end walls, each with a smaller one on it: that wall, and the way it looks; from where to where up it each row goes; how
/// far out a row hangs, and how much further its foot does. As far across as the side walls lean in.
fn blocks(f: &Fit, (z, way): (f64, f64), rows: &[P2], [hang, more]: P2) {
    if f.level > 1 {
        return;
    }
    let [_, knee, top, _] = section(AFT);
    // (How far inside of a side wall a place of the wall is.)
    let room = |[x, y]: P2| knee[0] - 0.015 + (top[0] - knee[0]) * (y - knee[1]) / (top[1] - knee[1]) - x.abs();
    let many = 12;
    let wide = 2.0 * knee[0] / f64::from(many);
    for &[lo, hi] in rows {
        for k in 0..many {
            let (a, b) = (-knee[0] + wide * f64::from(k) + 0.015, -knee[0] + wide * f64::from(k + 1) - 0.015);
            for (inset, out, tone) in [(0.0, 0.033, 1.0), (0.044, 0.052, 1.4)] {
                let square = [[a + inset, lo + inset], [b - inset, lo + inset], [b - inset, hi - inset * 0.6], [a + inset, hi - inset * 0.6]];
                // (Its two edges by a side wall cut to it, one at a time: a place is on one side of the ship or the other.)
                let c = keep_side(&square, |q| room(q) - inset);
                if c.len() < 3 {
                    continue;
                }
                let at = |[x, y]: P2, out: f64| on(1.0, [x, y, z + way * (hang + more * (hi - y) / (hi - lo) + out)]);
                let seen = on(1.0, [0.0, lo - 0.4, z + 9.0 * way]);
                let paint = (mul(paint::BLOCK, tone), mat::STEEL);
                f.board(&c.iter().map(|q| at(*q, out)).collect::<Vec<_>>(), seen, paint);
                let heart = c.iter().fold([0.0; 2], |s, q| [0, 1].map(|n| s[n] + q[n] / c.len() as f64));
                for i in 0..c.len() {
                    let (p, q) = (c[i], c[(i + 1) % c.len()]);
                    let away = [0, 1].map(|n| 3.0 * (p[n] + q[n]) / 2.0 - 2.0 * heart[n]);
                    let back = if inset > 0.0 { 0.0 } else { -hang.min(0.074) };
                    f.piece(&[at(p, back), at(q, back), at(q, out), at(p, out)], at(away, out / 2.0), (mul(paint.0, 0.7), mat::STEEL));
                }
            }
        }
    }
}
/// A chest along an end wall: dark, eight-sided from its end, ribs over its lid.
fn chest(f: &Fit, at: V3) {
    let dark = (mul(paint::STEEL, 0.32), mat::STEEL);
    let profile = [[-0.2, 0.03], [-0.24, 0.12], [-0.24, 0.26], [-0.14, 0.38], [0.14, 0.38], [0.24, 0.26], [0.24, 0.12], [0.2, 0.03]];
    let body = |half: f64, grow: f64, paint: (V3, f64), from: f64| {
        let p = |[x, y]: P2, s: f64| add(at, [from + s * half, 0.03 + (y - 0.03) * grow, x * grow]);
        let heart = add(at, [from, 0.2, 0.0]);
        for w in profile.windows(2) {
            let c = [p(w[0], -1.0), p(w[1], -1.0), p(w[1], 1.0), p(w[0], 1.0)];
            f.piece(&c, add(heart, mul(sub(mul(add(c[0], c[2]), 0.5), heart), 4.0)), paint);
        }
        for s in [-1.0, 1.0] {
            f.piece(&profile.map(|q| p(q, s)), add(heart, [9.0 * s, 0.0, 0.0]), paint);
        }
    };
    body(0.42, 1.0, dark, 0.0);
    if f.level < 2 {
        for k in 0..5 {
            body(0.03, 1.07, (mul(paint::STEEL, 0.55), mat::STEEL), -0.32 + 0.16 * f64::from(k));
        }
    }
}
/// The console by the door: a dark chest, a row of lit keys, its slanted lid a pale screen.
fn console(f: &Fit, at: V3) {
    let up = |y: f64, z: f64| add(at, [0.0, y, z]);
    let dark = (paint::ROOM, mat::ROOM);
    f.block((up(0.0, 0.0), [0.34, 0.2]), (up(0.62, 0.0), [0.3, 0.17]), (mul(paint::GILT, 0.5), mat::GILT));
    f.block((up(0.62, 0.0), [0.36, 0.22]), (up(0.7, 0.0), [0.36, 0.22]), dark);
    let seen = up(3.0, -9.0);
    let lid = |x: f64, t: f64, out: f64| add(at, [x, 0.72 + 0.34 * t, -0.17 + 0.3 * t - out]);
    f.piece(&[lid(-0.34, 0.0, 0.0), lid(0.34, 0.0, 0.0), lid(0.34, 1.0, 0.0), lid(-0.34, 1.0, 0.0)], seen, dark);
    f.board(&[lid(-0.29, 0.1, 0.01), lid(0.29, 0.1, 0.01), lid(0.29, 0.9, 0.01), lid(-0.29, 0.9, 0.01)], seen, (mul(paint::GLOW, 0.30), mat::LIT));
    f.piece(&[lid(-0.34, 1.0, 0.0), lid(0.34, 1.0, 0.0), add(at, [0.36, 0.7, 0.2]), add(at, [-0.36, 0.7, 0.2])], up(1.0, 9.0), dark);
    for s in [-1.0, 1.0] {
        f.piece(&[lid(0.34 * s, 0.0, 0.0), lid(0.34 * s, 1.0, 0.0), add(at, [0.34 * s, 0.7, 0.2])], add(at, [9.0 * s, 0.8, 0.0]), dark);
    }
    for k in 0..6 {
        let x = -0.25 + 0.1 * f64::from(k);
        let c = [[-0.035, 0.63], [0.035, 0.63], [0.035, 0.67], [-0.035, 0.67]].map(|[a, y]| add(at, [x + a, y, -0.223]));
        f.board(&c, seen, (mul(paint::LIT, 0.5), mat::LIT));
    }
}
