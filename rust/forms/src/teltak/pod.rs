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
        wedge(f, at, [1.94, 2.20].map(|y| (y, [[s * 0.30 - 0.05, s * 0.30 + 0.05], [FORE - 0.07, FORE + 0.07]])), steel(0.7));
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
    wedge(f, at, [(0.0, [across(0.215), [FORE - 0.24, FORE + 0.44]]), (FOOT + 0.02, [across(0.185), [FORE - 0.21, FORE + 0.20]])], steel(0.9));
    let on = |t: f64| add(at, [s * (WITHIN + 0.10), FOOT * (1.0 - t), FORE + 0.20 + 0.24 * t]);
    let many = [3, 3, 1, 0][f.level];
    for k in 0..many {
        let [a, b] = [0.06, 0.94].map(|t| on(0.04 + 0.82 * (f64::from(k) + t) / f64::from(many)));
        f.closed([a, b], [0.12 - 0.012 * f64::from(k), 0.045], [0.0, 0.5, 1.0], steel(1.1));
    }
}
/// Where its neck begins and ends on either side: a petal comes out of that edge.
const NECK: [P2; 2] = [[0.10, 1.52], [0.035, 1.605]];
/// Its back, that one stands against: two pale faces to a ridge down its middle, in to a neck; three petals out of that, spread under the lamp; gold badges down the ridge.
fn back(f: &Fit, at: V3) {
    let seen = add(at, [0.0, 1.2, 9.0]);
    let pale = |k: f64| (mul(paint::STEEL, k), mat::STEEL);
    let p = |[x, y]: P2, z: f64| add(at, [x, y, z]);
    wedge(f, at, [(0.0, [[-0.27, 0.27], [0.02, 0.32]]), (FOOT, [[-0.27, 0.27], [0.02, 0.30]])], steel(0.6));
    // (Its face falls back from its ridge by one slope, all of it one piece: no seam across it.)
    let on = |s: f64, [x, y]: P2, out: f64| p([s * x, y], 0.30 - 0.2 * x + out);
    let outline = [[0.0, FOOT], [0.25, FOOT], [0.26, 1.05], [0.21, 1.33], NECK[0], NECK[1], [0.0, NECK[1][1]]];
    for s in [1.0, -1.0] {
        f.piece(&outline.map(|q| on(s, q, 0.0)), seen, pale(1.15));
        // (The middle petal, a fold down it, to a tip; one out to the side from the neck's edge, that curls over.)
        f.piece(&[on(s, [0.0, 1.55], 0.004), on(s, [0.03, 1.575], 0.004), p([s * 0.088, 1.90], 0.335), p([0.0, 1.985], 0.372)], seen, pale(1.55));
        let many = [6, 4, 2, 1][f.level];
        let edge = |u: f64| {
            let ([[wide, low], [thin, high]], curl) = (NECK, 0.095 * u * u);
            [p([s * (thin + 0.205 * u.powf(1.7)), high + 0.35 * u], 0.302 - 0.2 * thin + curl), p([s * (wide + 0.163 * u.powf(1.3)), low + 0.45 * u], 0.302 - 0.2 * wide + curl)]
        };
        for k in 0..many {
            let [[a, b], [c, d]] = [k, k + 1].map(|k| edge(f64::from(k) / f64::from(many)));
            f.piece(&[a, b, d, c], seen, pale(1.4));
        }
        if f.level > 1 {
            continue;
        }
        for y in [1.47, 1.22, 0.97] {
            let badge = [[0.0, 0.085], [0.024, 0.085], [0.044, 0.0], [0.020, 0.0], [0.0, 0.034]];
            f.piece(&badge.map(|[x, h]| on(s, [x, y + h], 0.012)), seen, (paint::GILT, mat::GILT));
        }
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
