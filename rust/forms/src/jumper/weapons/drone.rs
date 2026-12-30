//! A drone, after the show's own (the owner's picture of it, 2026-12-22): a yellow bulb, veined by its foot, under a cowl that runs back in long
//! points round its openings; a dark neck in teal leaves; under each opening a grey knuckle, two ringed arms out of it, drawn together aft. It lies
//! along the ship, its nose forward.
use crate::jumper::mesh::{Corner, How, Mesh, add, dot, mat, mul, unit};
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use std::f64::consts::PI;

/// How long it is, from its arms' ends to its nose; how far out its cowl's points stand (m).
pub const LONG: f64 = 0.53;
pub const WIDE: f64 = 0.0875;
/// Its bulb's own radius; how many openings its cowl has.
const R: f64 = 0.078;
const ROUND: usize = 5;
const YELLOW: V3 = [0.93, 0.78, 0.07];
const OLIVE: V3 = [0.3, 0.25, 0.05];
const INK: V3 = [0.045, 0.05, 0.075];
const TEAL: V3 = [0.03, 0.16, 0.15];
const GREY: V3 = [0.115, 0.115, 0.135];
/// Its lathe-turned parts, from its arms' ends on (of its length) and out from its middle (of its bulb's radius).
const BULB: [P2; 8] = [[0.4, 0.5], [0.46, 0.66], [0.56, 0.82], [0.7, 0.9], [0.84, 0.8], [0.92, 0.58], [0.97, 0.34], [0.99, 0.0]];
const CAP: [P2; 6] = [[0.86, 0.86], [0.91, 0.72], [0.95, 0.54], [0.98, 0.34], [0.995, 0.16], [1.0, 0.0]];
const NECK: [P2; 5] = [[0.2, 0.0], [0.24, 0.36], [0.31, 0.5], [0.37, 0.46], [0.41, 0.52]];
/// The cowl's points end here, its openings' heads are there; its edge flares out so much towards the points.
const POINTS: P2 = [0.47, 0.8];
const FLARE: f64 = 0.45;

/// Where it lies: the end of its arms.
#[derive(Clone, Copy)]
struct Lain([f64; 3]);
impl Lain {
    /// So far along it (of its length), out (of its bulb's radius) and round.
    fn at(self, a: f64, r: f64, turn: f64) -> V3 {
        add(self.0, [r * R * cos(turn), r * R * sin(turn), a * LONG])
    }
}
fn radial(turn: f64, ahead: f64) -> V3 {
    unit([cos(turn), sin(turn), ahead])
}
fn mixed(a: V3, b: V3, k: f64) -> V3 {
    add(mul(a, 1.0 - k), mul(b, k))
}
fn within(v: f64) -> f64 {
    v.clamp(0.0, 1.0)
}

/// The cowl aft of its cap: drawn down from that to its edge, which comes to a point between every two openings.
fn cowl(mesh: &Mesh, lain: Lain) {
    let (fine, rings) = if mesh.level == 0 { (4, 4) } else { (4, 2) };
    let edge = |k: usize| {
        let s = (2.0 * (k % fine) as f64 / fine as f64 - 1.0).abs();
        // (0 at a point, 1 at an opening's head.)
        let s = 1.0 - s;
        POINTS[0] + (POINTS[1] - POINTS[0]) * (1.0 - (1.0 - s) * (1.0 - s))
    };
    let out = |a: f64| CAP[0][1] + (0.12 * within((CAP[0][0] - a) / 0.12)) + FLARE * (POINTS[1] - 0.06 - a).max(0.0);
    let turn = |k: usize| (k as f64 / (fine * ROUND) as f64) * 2.0 * PI;
    let on = |k: usize, i: usize| {
        let a = CAP[0][0] + (edge(k) - CAP[0][0]) * (i as f64 / rings as f64);
        (lain.at(a, out(a), turn(k)), a)
    };
    for k in 0..fine * ROUND {
        for i in 0..rings {
            let four = [on(k, i), on(k + 1, i), on(k + 1, i + 1), on(k, i + 1)];
            let turns = [turn(k), turn(k + 1), turn(k + 1), turn(k)];
            let middle = four.iter().map(|p| p.1).sum::<f64>() / 4.0;
            let col = mixed(YELLOW, OLIVE, within((0.8 - middle) / 0.27));
            for (way, k) in [(1.0, 1.0), (-1.0, 0.7)] {
                // (Its inner side a hair within, not in the same place.)
                let c: [Corner; 4] = std::array::from_fn(|j| Corner::at(add(four[j].0, mul(radial(turns[j], 0.0), 0.0008 * (way - 1.0))), mul(radial(turns[j], 0.12), way)));
                mesh.poly(&c, mul(col, k), mat::BELLY, How::facing(mul(radial((turns[0] + turns[1]) / 2.0, 0.0), way)));
            }
        }
    }
}
/// A ringed arm: from its knuckle out, aft, then in to its end, each of its rings a little wider than the next one's root.
fn arm(mesh: &Mesh, lain: Lain, from: f64, sway: f64) {
    let (rings, sides) = if mesh.level == 0 { (8, 4) } else { (3, 3) };
    let on = |t: f64| {
        let r = 0.5 + 0.34 * sin(PI * within(t * 1.15)) - 0.24 * t * t;
        lain.at(0.26 * (1.0 - t), r, from + sway * sin(PI * t * 0.9))
    };
    let thick = |t: f64| 0.0125 * (1.0 - 0.82 * t);
    let rim = |t: f64, k: f64, j: usize| {
        let turn = 2.0 * PI * j as f64 / sides as f64;
        let way = [cos(turn), sin(turn), 0.0];
        (add(on(t), mul(way, thick(t) * k)), way)
    };
    for i in 0..rings {
        let (a, b) = (i as f64 / rings as f64, (i + 1) as f64 / rings as f64);
        for j in 0..sides {
            let four = [rim(a, 1.12, j), rim(a, 1.12, j + 1), rim(b, 0.8, j + 1), rim(b, 0.8, j)];
            let out = add(four[0].1, four[1].1);
            mesh.poly(&four.map(|(p, n)| Corner::at(p, n)), mul(GREY, if i % 2 == 0 { 1.0 } else { 0.86 }), mat::BELLY, How::facing(out));
        }
    }
}
/// A teal leaf along the neck, bowed out from it.
fn leaf(mesh: &Mesh, lain: Lain, turn: f64) {
    let line = [(0.45, 0.68, 0.02), (0.4, 0.63, 0.1), (0.34, 0.68, 0.19), (0.28, 0.7, 0.13), (0.23, 0.58, 0.01)];
    for w in line.windows(2) {
        let side = |(a, r, wide): (f64, f64, f64), way: f64| lain.at(a, r, turn + way * wide / r);
        let four = [side(w[0], -1.0), side(w[0], 1.0), side(w[1], 1.0), side(w[1], -1.0)];
        for way in [1.0, -1.0] {
            let four = four.map(|p| add(p, mul(radial(turn, 0.0), 0.0008 * (way - 1.0))));
            mesh.flat(&four, mul(radial(turn, 0.0), way), mul(TEAL, if way > 0.0 { 1.0 } else { 0.5 }), mat::BELLY);
        }
    }
}
/// The veins on its bulb in an opening: a stem up from its foot, a branch to either side.
fn veins(mesh: &Mesh, lain: Lain, turn: f64) {
    let on = |a: f64, t: f64| {
        let k = BULB.windows(2).find(|w| w[0][0] <= a && a <= w[1][0]).map_or(BULB[3][1], |w| w[0][1] + ((w[1][1] - w[0][1]) * (a - w[0][0])) / (w[1][0] - w[0][0]));
        lain.at(a, k + 0.02, turn + t)
    };
    for [a, b] in [[[0.41, 0.0], [0.5, 0.03]], [[0.5, 0.03], [0.62, -0.12]], [[0.5, 0.03], [0.58, 0.24]], [[0.46, 0.015], [0.55, -0.27]]] {
        let thin = 0.022;
        let four = [on(a[0], a[1] - thin), on(a[0], a[1] + thin), on(b[0], b[1] + thin * 0.4), on(b[0], b[1] - thin * 0.4)];
        mesh.flat(&four, radial(turn, 0.0), mul(OLIVE, 1.5), mat::BELLY);
    }
}
/// A drone, the middle of it so far across and up, its arms' ends so far along the ship.
pub(super) fn drone(mesh: &Mesh, [x, y]: P2, from: f64) {
    let lain = Lain([x, y, from]);
    let turned = |line: &[P2], sides: usize, col: V3| {
        let line: Vec<P2> = line.iter().map(|[a, r]| [a * LONG, r * R]).collect();
        mesh.turned(lain.0, [0.0, 0.0, 1.0], &line, sides, (col, mat::BELLY));
    };
    turned(&CAP, 20, YELLOW);
    turned(&BULB[..5], 14, mul(YELLOW, 1.05));
    turned(&NECK, 10, INK);
    if mesh.level > 1 {
        return turned(&[[0.02, 0.2], [0.2, 0.6], [0.3, 0.5]], 6, GREY);
    }
    cowl(mesh, lain);
    let step = 2.0 * PI / ROUND as f64;
    for k in 0..ROUND {
        // (A point of its cowl where `k` is whole, an opening half way to the next.)
        let turn = (k as f64 + 0.5) * step;
        for way in [-1.0, 1.0] {
            arm(mesh, lain, turn + way * 0.21, way * 0.12);
        }
        if mesh.level > 0 {
            continue;
        }
        mesh.rounded(45.0, || leaf(mesh, lain, k as f64 * step));
        veins(mesh, lain, turn);
        let (tip, root) = (lain.at(0.37, 0.46, turn), lain.at(0.225, 0.56, turn));
        let way = add(root, mul(tip, -1.0));
        let long = dot(way, way).sqrt();
        mesh.turned(tip, way, &[[0.0, 0.0], [long * 0.25, 0.0125], [long * 0.65, 0.02], [long, 0.013]], 7, (mul(GREY, 1.15), mat::BELLY));
    }
}
