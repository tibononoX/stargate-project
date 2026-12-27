//! The Tel'tak's hold: the rings' plate in its floor, a lit band with marks round it; lit niches over the ledge; blocks over those; chests; leaning beams; by the door a
//! console and two wall lamps. Measured on S03E13, 40:07 and S04E12, 24:37 (docs/TELTAK_PLAN.md). Its aft wall is not known from the show: made as its sides.
use super::bulkhead::{AT, DOOR, HALF};
use super::fit::{Fit, on};
use super::paint;
use super::pod_room::beam;
use super::room::{AFT, FLOOR, ledge, middle, section};
use super::shape::{SCALE, placed};
use crate::jumper::mesh::{add, cross, mat, mul, sub, unit};
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use std::f64::consts::PI;

/// The middle of the rings' plate along the ship, in the unit; how far out the plate, its rim, the lit band and what holds that go, m.
const RINGS: f64 = -3.2;
const PLATE: [f64; 4] = [0.92, 0.98, 1.24, 1.32];

pub fn hold(f: &Fit) {
    rings(f);
    let fore = AT - HALF;
    for side in [1.0, -1.0] {
        ledge(f, side, [AFT, fore]);
        beam(f, side, -1.72);
        beam(f, side, -4.68);
        for z in [-2.4, -3.2, -4.0] {
            niche(f, side, z);
        }
        blocks(f, side, [AFT, fore]);
        for z in [-2.55, -3.85] {
            chest(f, on(side, [1.62, FLOOR, z]));
        }
        // A lamp either side of the door, against the wall.
        let x = if side > 0.0 { DOOR[1] + 0.36 } else { DOOR[0] - 0.42 };
        let lamp = on(1.0, [x, -0.18, fore - 0.03]);
        f.block((add(lamp, [0.0, -0.2, 0.0]), [0.05, 0.03]), (add(lamp, [0.0, 0.2, 0.0]), [0.05, 0.03]), (paint::LIT, mat::LIT));
        for y in [-0.24, 0.2] {
            f.block((add(lamp, [0.0, y, 0.0]), [0.075, 0.05]), (add(lamp, [0.0, y + 0.05, 0.0]), [0.075, 0.05]), (paint::GILT, mat::GILT));
        }
    }
    // The ledge across its aft wall and by the door.
    let y = HOLD_LEDGE;
    let up = [0.0, 0.14 * SCALE, 0.0];
    f.leafed([on(1.0, [-1.98, y - 0.14, AFT + 0.06]), on(1.0, [1.98, y - 0.14, AFT + 0.06])], up, middle(0.0));
    for [a, b] in [[-1.98, DOOR[0] - 0.2], [DOOR[1] + 0.2, 1.98]] {
        f.leafed([on(1.0, [a, y - 0.14, fore - 0.05]), on(1.0, [b, y - 0.14, fore - 0.05])], up, middle(AFT));
    }
    console(f, on(1.0, [-0.45, FLOOR, fore - 0.36]));
}
/// How high its ledge is: where its walls begin to lean.
const HOLD_LEDGE: f64 = 0.3;

fn round(at: V3, r: f64, up: f64, k: usize, n: usize) -> V3 {
    let a = 2.0 * PI * k as f64 / n as f64;
    add(at, [r * cos(a), up, r * sin(a)])
}
/// The plate its rings come up round: dark and polished, a gold rim, a band lit from under round it with marks across, a gold lip.
fn rings(f: &Fit) {
    let at = placed([0.0, FLOOR, RINGS]);
    let n = [48, 32, 20, 12][f.level];
    let sky = add(at, [0.0, 50.0, 0.0]);
    let [plate, rim, band, lip] = PLATE;
    let steps: [(f64, f64, f64, f64, (V3, f64)); 6] = [
        (0.0, 0.05, plate, 0.05, (mul(paint::POD, 0.3), mat::DECKED)),
        (plate, 0.05, rim, 0.05, (paint::GILT, mat::GILT)),
        (rim, 0.05, rim, 0.006, (mul(paint::GILT, 0.6), mat::GILT)),
        (rim, 0.006, band, 0.006, (mul(paint::GLOW, 0.30), mat::LIT)),
        (band, 0.006, band, 0.03, (mul(paint::GILT, 0.5), mat::GILT)),
        (band, 0.03, lip, 0.004, (mul(paint::GILT, 0.7), mat::GILT)),
    ];
    for (ra, ya, rb, yb, paint) in steps {
        for k in 0..n {
            let mut c = vec![round(at, ra, ya, k, n), round(at, ra, ya, k + 1, n), round(at, rb, yb, k + 1, n), round(at, rb, yb, k, n)];
            if ra == 0.0 {
                c.remove(1);
            }
            // (What stands upright is seen from outside, but the lip's own, from the band.)
            let way = if ra == rb { round(at, if ra == rim { 9.0 } else { 0.0 }, 0.02, k, n) } else { sky };
            f.piece(&c, way, paint);
        }
    }
    if f.level > 1 {
        return;
    }
    for k in 0..36 {
        let a = 2.0 * PI * f64::from(k) / 36.0;
        let (out, side) = ([cos(a), 0.0, sin(a)], [-sin(a), 0.0, cos(a)]);
        let long = if k % 4 == 0 { [rim + 0.02, band - 0.02] } else { [rim + 0.12, band - 0.05] };
        let c = [[long[0], -1.0], [long[1], -1.0], [long[1], 1.0], [long[0], 1.0]].map(|[r, s]| add(at, add(mul(out, r), add(mul(side, 0.008 * s), [0.0, 0.011, 0.0]))));
        f.piece(&c, sky, (paint::BLACK, mat::ROOM));
    }
}
/// How its leaning wall goes at a place along it: from its ledge up, its way out into the room.
fn lean(side: f64, z: f64) -> [V3; 3] {
    let [_, knee, top, _] = section(z);
    let (a, b) = (on(side, [knee[0], knee[1], z]), on(side, [top[0], top[1], z]));
    let n = unit(cross(sub(b, a), [0.0, 0.0, 1.0]));
    [a, sub(b, a), if n[0] * side > 0.0 { mul(n, -1.0) } else { n }]
}
/// A gold niche over the ledge: two rows of lit plates in a dark box, bars across it.
fn niche(f: &Fit, side: f64, z: f64) {
    let [a, up, n] = lean(side, z);
    let at = |s: f64, t: f64, out: f64| add(add(a, mul(up, t)), add(mul(n, out), [0.0, 0.0, s]));
    let seen = add(a, mul(n, 4.0));
    let (w, lo, hi) = (0.32, 0.10, 0.36);
    f.piece(&[at(-w, lo, 0.03), at(w, lo, 0.03), at(w, hi, 0.03), at(-w, hi, 0.03)], seen, (paint::BLACK, mat::ROOM));
    for (t0, t1) in [(lo + 0.03, lo + 0.115), (lo + 0.145, hi - 0.03)] {
        for k in 0..4 {
            let s = -w + 0.05 + (2.0 * w - 0.1) * f64::from(k) / 4.0;
            let e = s + (2.0 * w - 0.1) / 4.0 - 0.03;
            f.piece(&[at(s, t0, 0.036), at(e, t0, 0.036), at(e, t1, 0.036), at(s, t1, 0.036)], seen, (mul(paint::LIT, 0.55), mat::LIT));
        }
    }
    for t in [lo, (lo + hi) / 2.0, hi] {
        f.bar([at(-w, t, 0.03), at(w, t, 0.03)], [0.045, 0.06], n, (paint::GILT, mat::GILT));
    }
    for s in [-w, 0.0, w] {
        f.bar([at(s, lo, 0.03), at(s, hi, 0.03)], [0.045, 0.06], n, (paint::GILT, mat::GILT));
    }
}
/// Blocks standing out of its leaning wall over the niches, one with a smaller one on it, in two rows.
fn blocks(f: &Fit, side: f64, [from, to]: P2) {
    if f.level > 1 {
        return;
    }
    let many = 11;
    for k in 0..many {
        let z = from + (to - from) * (f64::from(k) + 0.5) / f64::from(many);
        let [a, up, n] = lean(side, z);
        let seen = add(a, mul(n, 4.0));
        for (lo, hi) in [(0.45, 0.69), (0.73, 0.97)] {
            for (inset, out, paint) in [(0.0, 0.035, paint::BLOCK), (0.055, 0.06, mul(paint::BLOCK, 1.35))] {
                let half = (to - from) / f64::from(many) / 2.0 * SCALE - 0.03 - inset;
                let at = |s: f64, t: f64, out: f64| add(add(a, mul(up, t)), add(mul(n, out), [0.0, 0.0, s * half]));
                let (lo, hi) = (lo + inset * 0.6, hi - inset * 0.6);
                let top = [at(-1.0, lo, out), at(1.0, lo, out), at(1.0, hi, out), at(-1.0, hi, out)];
                let foot = [at(-1.0, lo, 0.0), at(1.0, lo, 0.0), at(1.0, hi, 0.0), at(-1.0, hi, 0.0)];
                f.piece(&top, seen, (paint, mat::ROOM));
                let mid = mul(add(top[0], top[2]), 0.5);
                for i in 0..4 {
                    let j = (i + 1) % 4;
                    let side = mul(add(top[i], top[j]), 0.5);
                    f.piece(&[foot[i], foot[j], top[j], top[i]], add(side, sub(side, mid)), (mul(paint, 0.7), mat::ROOM));
                }
            }
        }
    }
}
/// A chest by the wall: dark, eight-sided from its end, ribs over its lid.
fn chest(f: &Fit, at: V3) {
    let dark = (mul(paint::STEEL, 0.32), mat::ROOM);
    let profile = [[-0.2, 0.03], [-0.24, 0.12], [-0.24, 0.26], [-0.14, 0.38], [0.14, 0.38], [0.24, 0.26], [0.24, 0.12], [0.2, 0.03]];
    let body = |half: f64, grow: f64, paint: (V3, f64), from: f64| {
        let p = |[x, y]: P2, s: f64| add(at, [x * grow, 0.03 + (y - 0.03) * grow, from + s * half]);
        let heart = add(at, [0.0, 0.2, from]);
        for w in profile.windows(2) {
            let c = [p(w[0], -1.0), p(w[1], -1.0), p(w[1], 1.0), p(w[0], 1.0)];
            f.piece(&c, add(heart, mul(sub(mul(add(c[0], c[2]), 0.5), heart), 4.0)), paint);
        }
        for s in [-1.0, 1.0] {
            f.piece(&profile.map(|q| p(q, s)), add(heart, [0.0, 0.0, 9.0 * s]), paint);
        }
    };
    body(0.42, 1.0, dark, 0.0);
    if f.level < 2 {
        for k in 0..5 {
            body(0.03, 1.07, (mul(paint::STEEL, 0.55), mat::ROOM), -0.32 + 0.16 * f64::from(k));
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
    f.piece(&[lid(-0.29, 0.1, 0.01), lid(0.29, 0.1, 0.01), lid(0.29, 0.9, 0.01), lid(-0.29, 0.9, 0.01)], seen, (mul(paint::GLOW, 0.10), mat::LIT));
    f.piece(&[lid(-0.34, 1.0, 0.0), lid(0.34, 1.0, 0.0), add(at, [0.36, 0.7, 0.2]), add(at, [-0.36, 0.7, 0.2])], up(1.0, 9.0), dark);
    for s in [-1.0, 1.0] {
        f.piece(&[lid(0.34 * s, 0.0, 0.0), lid(0.34 * s, 1.0, 0.0), add(at, [0.34 * s, 0.7, 0.2])], add(at, [9.0 * s, 0.8, 0.0]), dark);
    }
    for k in 0..6 {
        let x = -0.25 + 0.1 * f64::from(k);
        let c = [[-0.035, 0.63], [0.035, 0.63], [0.035, 0.67], [-0.035, 0.67]].map(|[a, y]| add(at, [x + a, y, -0.223]));
        f.piece(&c, seen, (mul(paint::LIT, 0.5), mat::LIT));
    }
}
