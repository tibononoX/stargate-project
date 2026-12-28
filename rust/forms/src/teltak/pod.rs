//! One of the Tel'tak's escape pods, standing open in its bay (the owner, 2026-12-28: "open pod | open pod | door | open pod | open pod", "big enough for a human"): a ribbed capsule parted down its
//! middle, a half to either side on a flared foot of its own, one stands between them; behind, a pale back with petals spread at its neck under a lamp, gold badges down it; from the wall over
//! all of it a thick ribbed trunk that ends in a hood. Measured on S03E07, 5:17 and 5:27, S03E12, 6:54 (docs/TELTAK_PLAN.md). In m, from its foot at the wall.
use super::fit::Fit;
use super::paint;
use crate::jumper::mesh::{Corner, How, add, mat, mul, sub, unit};
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use std::f64::consts::PI;

/// Its halves: how far from its middle each one's flat side is, how thick each is; how deep, by half, about so far fore of the wall; how high their feet are, how long they are over those.
const WITHIN: f64 = 0.245;
const THICK: f64 = 0.185;
const DEEP: f64 = 0.24;
const FORE: f64 = 0.49;
const FOOT: f64 = 0.42;
const LONG: f64 = 1.58;
/// Its trunk: how far round its bend goes, that one's middle, fore and up; how wide by half, how thick by half, and in its grooves less.
const BEND: f64 = 0.30;
const ROUND: P2 = [FORE, 1.98];
const TRUNK: P2 = [0.24, 0.155];
const GROOVE: f64 = 0.022;
/// How far round it goes, a half turn's share; how long its hood is.
const ENDS: f64 = 0.71;
const HOOD: f64 = 0.38;

type Ring = Vec<(V3, V3)>;
/// A strip of round pieces from one ring of places, each with its way out, to another.
fn strip(f: &Fit, a: &Ring, b: &Ring, paint: (V3, f64)) {
    for k in 0..a.len() - 1 {
        let c = [a[k], a[k + 1], b[k + 1], b[k]].map(|(p, n)| Corner { p, n, l: None, lit: None });
        f.to.poly(&c, paint.0, paint.1, How::default());
    }
}
fn steel(k: f64) -> (V3, f64) {
    (mul(paint::POD, k), mat::STEEL)
}
/// A block between two level faces, each from side to side and from its back to its front, at their heights.
fn wedge(f: &Fit, at: V3, [low, high]: [(f64, [P2; 2]); 2], paint: (V3, f64)) {
    let ring = |(y, [x, z]): (f64, [P2; 2])| [[x[0], y, z[0]], [x[1], y, z[0]], [x[1], y, z[1]], [x[0], y, z[1]]].map(|p| add(at, p));
    let (a, b) = (ring(low), ring(high));
    let mid = mul(a.iter().chain(&b).fold([0.0; 3], |s, p| add(s, *p)), 0.125);
    for c in [[a[0], a[1], b[1], b[0]], [a[1], a[2], b[2], b[1]], [a[2], a[3], b[3], b[2]], [a[3], a[0], b[0], b[3]], b] {
        let of = mul(c.iter().fold([0.0; 3], |s, p| add(s, *p)), 0.25);
        f.plate(c, add(of, sub(of, mid)), paint);
    }
}
pub fn pod(f: &Fit, at: V3) {
    for s in [1.0, -1.0] {
        half(f, at, s);
        foot(f, at, s);
        // (What holds it to the trunk.)
        wedge(f, at, [1.94, 2.20].map(|y| (y, [[s * 0.28 - 0.045, s * 0.28 + 0.045], [FORE - 0.07, FORE + 0.07]])), steel(0.7));
    }
    back(f, at);
    trunk(f, at);
    hood(f, at);
}
/// How wide a half is so far up it, of its widest: a little in at its foot, a dome at its head.
fn wide(t: f64) -> f64 {
    if t > 0.80 { (1.0 - ((t - 0.80) / 0.21).powi(2)).sqrt() } else { 0.90 + 0.10 * sin((t / 0.35).min(1.0) * PI / 2.0) }
}
/// One half: round and ribbed outside; its flat side, a darker lining let in it.
fn half(f: &Fit, at: V3, s: f64) {
    let (bands, round) = ([7, 6, 4, 2][f.level], [10, 7, 5, 3][f.level]);
    let ring = |t: f64, less: f64| -> Ring {
        let (k, climbs) = (wide(t) * (1.0 - less / DEEP), (wide((t + 0.005).min(1.0)) - wide(t - 0.005)) / (0.01 * LONG));
        (0..=round)
            .map(|k| PI * (f64::from(k) / f64::from(round) - 0.5))
            .map(|a| (add(at, [s * (WITHIN + THICK * k * cos(a)), FOOT + LONG * t, FORE + DEEP * k * sin(a)]), unit([s * cos(a) / THICK, -climbs, sin(a) / DEEP])))
            .collect()
    };
    for b in 0..bands {
        let on = |t: f64| (f64::from(b) + t) / f64::from(bands);
        // (Its dome in shorter pieces: it bends there.)
        let parts = if on(1.0) > 0.80 { [6, 4, 2, 1][f.level] } else { 1 };
        for p in 0..parts {
            let [from, to] = [p, p + 1].map(|p| on(0.94 * f64::from(p) / f64::from(parts)));
            strip(f, &ring(from, 0.0), &ring(to, 0.0), steel(1.0));
        }
        // (A groove in it: down, along, up; but a dark line from further off.)
        if f.level == 0 {
            for (a, b, p, q) in [(0.94, 0.95, 0.0, 0.014), (0.95, 0.99, 0.014, 0.014), (0.99, 1.0, 0.014, 0.0)] {
                strip(f, &ring(on(a), p), &ring(on(b), q), steel(0.3));
            }
        } else {
            strip(f, &ring(on(0.94), 0.0), &ring(on(1.0), 0.0), steel(0.3));
        }
    }
    let flat = |c: Vec<V3>, n: V3, paint: (V3, f64)| f.to.flat(&c, n, paint.0, paint.1);
    flat(ring(1.0, 0.0).into_iter().map(|p| p.0).collect(), [0.0, 1.0, 0.0], steel(1.0));
    // (All round its side: up its front, down its back.)
    let many = [18, 12, 6, 4][f.level];
    let side = |[from, to]: P2, k: f64, off: f64| -> Vec<V3> {
        let of = |i: i32, way: f64| {
            let t = from + (to - from) * f64::from(i) / f64::from(many);
            add(at, [s * (WITHIN - off), FOOT + LONG * t, FORE + way * DEEP * wide(t) * k])
        };
        (0..=many).map(|i| of(i, 1.0)).chain((0..=many).rev().map(|i| of(i, -1.0))).collect()
    };
    flat(side([0.0, 1.0], 1.0, 0.0), [-s, 0.0, 0.0], steel(1.15));
    if f.level < 3 {
        flat(side([0.05, 0.94], 0.78, 0.004), [-s, 0.0, 0.0], steel(0.6));
    }
}
/// What a half stands on: upright at its back, flaring out before it; down that slope a ribbed tongue.
fn foot(f: &Fit, at: V3, s: f64) {
    let across = |out: f64| if s > 0.0 { [WITHIN - 0.01, WITHIN + out] } else { [-WITHIN - out, 0.01 - WITHIN] };
    wedge(f, at, [(0.0, [across(0.250), [FORE - 0.24, FORE + 0.44]]), (FOOT + 0.02, [across(0.185), [FORE - 0.21, FORE + 0.20]])], steel(0.9));
    let on = |t: f64| add(at, [s * (WITHIN + 0.10), FOOT * (1.0 - t), FORE + 0.20 + 0.24 * t]);
    let many = [4, 4, 1, 0][f.level];
    for k in 0..many {
        let t = f64::from(k) / f64::from(many);
        let [a, b] = [0.03, 0.97].map(|n| on(0.90 * (t + n / f64::from(many))));
        f.closed([a, b], [0.165 - 0.095 * t * t, 0.055 - 0.015 * t], [0.0, 0.5, 1.0], steel(1.0));
    }
}
/// Its back, that one stands against (the owner's still, 2026-12-28: "Good view of the escape pods too"): how wide it is by half, how high its rounded foot is and where that ends; where its petals begin
/// to spread, how high their tips are; the ridge down its middle: half how wide, the groove's far side.
const PALE: [f64; 3] = [0.26, 0.44, 0.57];
const SPREAD: P2 = [1.50, 2.02];
const RIDGE: P2 = [0.060, 0.073];
/// Two pale swelling sides whose heads curl out as petals, a broad flat ridge between them, a groove to either side of it, that spreads to a third; gold badges down it, a long lozenge under those.
fn back(f: &Fit, at: V3) {
    let seen = add(at, [0.0, 1.2, 9.0]);
    let pale = |k: f64| (mul(paint::STEEL, k), mat::SATIN);
    wedge(f, at, [(0.0, [[-0.27, 0.27], [0.02, 0.32]]), (FOOT, [[-0.27, 0.27], [0.02, 0.25]])], steel(0.6));
    let (rows, across) = ([11, 8, 5, 3][f.level], [4, 3, 2, 1][f.level]);
    let spread = |y: f64| ((y - SPREAD[0]) / (SPREAD[1] - SPREAD[0])).max(0.0);
    let deep = |x: f64, y: f64| 0.30 - 0.85 * x * x + 0.085 * spread(y).powi(2);
    for s in [1.0, -1.0] {
        let p = |x: f64, y: f64, out: f64| add(at, [s * x, y, deep(x, y) + out]);
        // (From the groove out to its edge, in at its foot; over its neck both go out, its tip slants.)
        let side = |u: f64, y: f64| {
            let (t, low) = (spread(y), ((PALE[2] - y) / (PALE[2] - PALE[1])).clamp(0.0, 1.0));
            let [near, far] = [RIDGE[1] + 0.085 * t.powf(1.7), PALE[0] - 0.13 * low.powf(2.5) + 0.012 * t];
            p(near + (far - near) * u, y - 0.05 * t * t * u, 0.0)
        };
        let up = |k: usize| PALE[1] + (SPREAD[1] - PALE[1]) * (k as f64 / rows as f64).powf(0.9);
        f.to.rounded(40.0, || {
            for k in 0..rows {
                for n in 0..across {
                    let [a, b] = [n, n + 1].map(|n| n as f64 / across as f64);
                    f.piece(&[side(a, up(k)), side(b, up(k)), side(b, up(k + 1)), side(a, up(k + 1))], seen, pale(1.15));
                }
            }
        });
        // (The ridge, a little proud; its head goes in and out again to the middle petal, folded down its middle.)
        let ridge = [[RIDGE[0], PALE[1] + 0.02], [RIDGE[0], SPREAD[0]], [0.043, 1.62], [0.062, 1.80], [0.088, 1.95]];
        let on = |[x, y]: P2| p(x, y, 0.012 + 0.03 * spread(y) - 0.25 * x * spread(y));
        for w in ridge.windows(2) {
            let [a, b] = [w[0], w[1]];
            f.piece(&[on([0.0, a[1]]), on(a), on(b), on([0.0, b[1] + if b[1] > 1.9 { 0.035 } else { 0.0 }])], seen, pale(1.35));
            let out = |[x, y]: P2| p(x + RIDGE[1] - RIDGE[0], y, 0.002);
            f.piece(&[on(a), out(a), out(b), on(b)], seen, (paint::BLACK, mat::ROOM));
        }
        if f.level > 1 {
            continue;
        }
        let gold = (paint::GILT, mat::SATIN);
        for y in [1.47, 1.21, 0.95] {
            f.piece(&[[0.0, 0.102], [0.029, 0.102], [0.053, 0.0], [0.024, 0.0], [0.0, 0.041]].map(|[x, h]| p(x, y + h, 0.020)), seen, gold);
        }
        f.piece(&[[0.0, 0.875], [0.026, 0.855], [0.053, 0.735], [0.0, 0.49]].map(|[x, y]| p(x, y, 0.020)), seen, gold);
    }
    let lamp = [[-0.055, 0.33], [0.055, 0.33], [0.055, 0.42], [-0.055, 0.42]].map(|[x, z]| add(at, [x, LAMP - 0.02, z]));
    f.board(&lamp, add(at, [0.0, 0.0, 0.4]), (paint::LIT, mat::LIT));
    wedge(f, at, [(LAMP - 0.015, [[-0.075, 0.075], [0.31, 0.44]]), (LAMP + 0.05, [[-0.075, 0.075], [0.31, 0.44]])], steel(0.5));
}
/// How high the lamp over its petals is. (Its light: `podFalls_`, in `teltak_room.wgsl`.)
const LAMP: f64 = 2.09;
/// A place on the trunk's middle line, so far round it; the way it goes there; the way out of its bend.
fn bent(t: f64) -> [V3; 3] {
    let (s, c) = (sin(t * PI), cos(t * PI));
    [[0.0, ROUND[1] + BEND * s, ROUND[0] - BEND * c], [0.0, c, s], [0.0, s, -c]]
}
/// Its trunk, out of the wall, up and over its two halves, in thick rings.
fn trunk(f: &Fit, at: V3) {
    let round = [16, 11, 8, 5][f.level];
    let turn = |t: f64, less: f64| -> Ring {
        let ([p, _, out], [w, h]) = (bent(t), TRUNK.map(|r| r - less));
        (0..=round)
            .map(|k| 2.0 * PI * f64::from(k) / f64::from(round))
            .map(|a| (add(at, add(p, add([w * cos(a), 0.0, 0.0], mul(out, h * sin(a))))), unit(add([cos(a) / w, 0.0, 0.0], mul(out, sin(a) / h)))))
            .collect()
    };
    let many = [15, 10, 6, 3][f.level];
    for k in 0..many {
        let [a, b] = [f64::from(k), f64::from(k + 1)].map(|v| ENDS * v / f64::from(many));
        let dark = k % 3 == 2;
        let less = if dark { GROOVE } else { 0.0 };
        strip(f, &turn(a, less), &turn(b, less), steel(if dark { 0.3 } else { 1.0 }));
        if dark {
            // (Its two sides, from the ring before it down, and up to the one after.)
            strip(f, &turn(a, 0.0), &turn(a, less), steel(0.3));
            strip(f, &turn(b, less), &turn(b, 0.0), steel(0.3));
        }
    }
    // (What it comes out of.)
    wedge(f, at, [(1.84, [[-0.20, 0.20], [0.0, 0.30]]), (2.0, [[-0.255, 0.255], [0.0, 0.36]])], steel(0.7));
}
/// Its hood: from the trunk's end down and out over whoever stands there, narrower to its tip, bars across it.
fn hood(f: &Fit, at: V3) {
    let [from, way, out] = bent(ENDS);
    let size = |t: f64| [0.265 - 0.155 * t, 0.17 - 0.12 * t];
    let ring = |t: f64| {
        let [w, h] = size(t);
        [[-w, -h], [w, -h], [w, h], [-w, h]].map(|[x, o]| add(add(at, add(from, mul(way, HOOD * t))), add([x, 0.0, 0.0], mul(out, o))))
    };
    let (a, b) = (ring(-0.04), ring(1.0));
    let mid = add(add(at, from), mul(way, HOOD / 2.0));
    for c in [[a[0], a[1], b[1], b[0]], [a[1], a[2], b[2], b[1]], [a[2], a[3], b[3], b[2]], [a[3], a[0], b[0], b[3]], b, a] {
        let of = mul(c.iter().fold([0.0; 3], |s, p| add(s, *p)), 0.25);
        f.plate(c, add(of, sub(of, mid)), steel(1.1));
    }
    let many = [6, 4, 0, 0][f.level];
    for k in 0..many {
        let t = 0.10 + 0.84 * f64::from(k) / f64::from(many);
        let [_, _, r, l] = ring(t);
        let [r, l] = [[r, l], [l, r]].map(|[p, q]| add(p, mul(sub(q, p), 0.07)));
        f.closed([l, r], [0.036, 0.016], out, (mul(paint::STEEL, 1.25), mat::STEEL));
    }
}
