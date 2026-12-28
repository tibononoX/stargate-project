//! What the Tel'tak is powered up by (the owner, 2026-12-28: "that piece actually opens up to show a ball that lights up green when the ship is powered"): a green glass ball in a ring of dark
//! bronze, a red window with three signs lit in it on either side, three crystals of the same green on its open side, on the console's block; over it a gold hood that turns on two pins at the ring's sides, a pointed visor with a cusp in its lip. Shut, it is
//! down over the prow's head, its opening to the seats; open, it stands fore of the ball. Measured on S05E17, 7:37 and 10:30, and the owner's still from close, then on the prop itself, restored (docs/teltak-plan/cockpit.md, "The ball's housing"). In m.
use super::console::{BLOCK, gold, place};
use super::fit::Fit;
use super::paint;
use crate::jumper::mesh::{Level, Mesh, add, mat, mul, sub};
use crate::jumper::pods::Place;
use crate::jumper::pods::places::put;
use crate::jumper::trig::{cos, sin};
use crate::jumper::{P2, V3};
use std::f64::consts::PI;

/// How far aft of the block's fore edge the pins are, the ring's middle; how high over the deck the block's top is.
const PINS: f64 = -0.264;
const TOP: f64 = 0.80 + BLOCK;
/// How far apart the pins are, half; how far the hood reaches from them, at its lip, in its middle, at its other edge; from what angle over level (aft, shut) to what; how thick it is.
const HALF: f64 = 0.166;
const REACH: [f64; 3] = [0.254, 0.322, 0.306];
const SPAN: f64 = 46.0;
const THICK: f64 = 0.011;
/// How far it turns to open.
const TURNS: f64 = 134.0;
/// The ball's radius and how high it stands; the ring: its windows from here to there, from how far round it to how far (degrees, from fore); its rim.
const BALL: P2 = [0.093, 0.082];
const PANES: P2 = [0.108, 0.146];
const WINDOW: P2 = [66.0, 128.0];
const RIM: f64 = 0.156;

/// The middle of it all, on the block's top.
pub fn heart() -> V3 {
    place(0.0, [0.0, PINS], TOP)
}
/// Where the hood is, so far open: turned fore on its pins.
pub fn hood_at(open: f64) -> Place {
    let a = (TURNS * open.clamp(0.0, 1.0)).to_radians();
    let (s, c) = (sin(a), cos(a));
    let still = Place { x: [1.0, 0.0, 0.0], y: [0.0, c, s], z: [0.0, -s, c], at: [0.0; 3] };
    let axis = add(heart(), [0.0, 0.012, 0.0]);
    Place { at: sub(axis, put(&still, axis)), ..still }
}
/// Where the hood and the ball are looked at, the hood so far open: a box each, of the ship's own frame, the least corner and the greatest; the ball's only once that is out of its way.
pub fn used(open: f64) -> [Option<[V3; 2]>; 2] {
    let of = |a: V3, b: V3| Some([add(heart(), a), add(heart(), b)]);
    if open < 0.6 {
        return [of([-0.18, 0.0, -0.33], [0.18, 0.21, 0.16]), None];
    }
    [of([-0.18, 0.0, 0.10], [0.18, 0.25, 0.27]), of([-0.16, 0.0, -0.16], [0.16, 0.10, 0.099])]
}
/// The hood, shut.
pub fn hood(level: Level) -> Vec<f32> {
    let to = Mesh::new(level);
    let f = Fit { to: &to, level };
    let (across, up) = ([24, 14, 8, 6][level.min(3)], [6, 4, 3, 2][level.min(3)]);
    // (Its section is a pointed arch, of two bows wider than itself, from a pin to the other.)
    let arch = |u: f64| ((1.6_f64.powi(2) - (u.abs() + 0.6).powi(2)).max(0.0) / (1.6 * 1.6 - 0.36)).sqrt();
    let axis = add(heart(), [0.0, 0.012, 0.0]);
    let shell = |i: usize, j: usize, less: f64| {
        let u = -cos(PI * i as f64 / across as f64);
        // (Its lip: cut in either side of a cusp in its middle.)
        let cut = 11.0 * sin(PI * u.abs().powf(0.8)).max(0.0);
        let t = j as f64 / up as f64;
        let a = (SPAN + (0.0 - SPAN) * t - cut * (1.0 - t)).to_radians();
        let far = if t < 0.5 { REACH[0] + (REACH[1] - REACH[0]) * sin(PI * t) } else { REACH[2] + (REACH[1] - REACH[2]) * sin(PI * t) };
        let g = (far - less) * arch(u) + 0.010;
        add(axis, [(HALF - 0.6 * less) * u, g * sin(a), -g * cos(a)])
    };
    let inside = add(axis, [0.0, 0.05, -0.10]);
    to.rounded(38.0, || {
        for (less, out) in [(0.0, 9.0), (THICK, -0.5)] {
            let paint = if out > 0.0 { (mul(paint::GILT, 1.1), mat::SATIN) } else { (mul(paint::GILT, 0.55), mat::SATIN) };
            for i in 0..across {
                for j in 0..up {
                    let c = [shell(i, j, less), shell(i + 1, j, less), shell(i + 1, j + 1, less), shell(i, j + 1, less)];
                    let mid = mul(add(c[0], c[2]), 0.5);
                    // (Not flat, where it bends both ways.)
                    for t in [[0, 1, 2], [0, 2, 3]] {
                        f.piece(&t.map(|k| c[k]), add(inside, mul(sub(mid, inside), 1.0 + out)), paint);
                    }
                }
            }
        }
    });
    if level == 0 {
        // (Fine bows engraved in it.)
        let on = |u: f64, t: f64| {
            let (i, j) = (((u / -1.0).clamp(-1.0, 1.0).acos() / PI * across as f64), t * up as f64);
            let (a, b) = ((i as usize).min(across - 1), (j as usize).min(up - 1));
            let (x, y) = (i - a as f64, j - b as f64);
            let mix = |p: V3, q: V3, t: f64| add(mul(p, 1.0 - t), mul(q, t));
            let [low, high] = [b, b + 1].map(|j| mix(shell(a, j, -0.0016), shell(a + 1, j, -0.0016), x));
            mix(low, high, y)
        };
        for s in [1.0, -1.0] {
            for [from, mid, to] in [[[0.86, 0.30], [0.42, 0.42], [0.03, 0.86]], [[0.80, 0.86], [0.50, 0.50], [0.05, 0.26]], [[0.62, 0.95], [0.46, 0.66], [0.40, 0.22]]] {
                let at = |t: f64, off: f64| {
                    let w = [(1.0 - t) * (1.0 - 2.0 * t), 4.0 * t * (1.0 - t), t * (2.0 * t - 1.0)];
                    let [u, v] = [0, 1].map(|i| from[i] * w[0] + mid[i] * w[1] + to[i] * w[2]);
                    on(s * (u + off), v)
                };
                for n in 0..10 {
                    let [a, b] = [n, n + 1].map(|n| f64::from(n) / 10.0);
                    f.piece(&[at(a, -0.004), at(b, -0.004), at(b, 0.004), at(a, 0.004)], add(inside, mul(sub(at(a, 0.0), inside), 9.0)), (mul(paint::GILT, 0.55), mat::SATIN));
                }
            }
        }
    }
    // (Its two edges, as thick as it is.)
    for (j, way) in [(0, [0.0, 6.0, 6.0]), (up, [0.0, -9.0, 0.0])] {
        for i in 0..across {
            f.bent([shell(i, j, 0.0), shell(i + 1, j, 0.0), shell(i + 1, j, THICK), shell(i, j, THICK)], add(axis, way), gold());
        }
    }
    if level < 2 {
        for s in [-1.0, 1.0] {
            let at = add(axis, [s * (HALF - 0.012), 0.0, 0.0]);
            let out = [s, 0.0, 0.0];
            f.turned((at, out), &[[0.0, 0.012], [0.024, 0.012], [0.028, 0.008], [0.028, 0.0]], 10, gold());
        }
    }
    to.data()
}
/// How high the ring's slope is, so far from its middle: from its rim up to the ball's foot.
fn slope(r: f64) -> f64 {
    0.022 + 0.0155 * (0.152 - r) / 0.051
}
/// A place on the ring or over it: so far from its middle, so far round it (degrees, from fore), so high.
fn round_it(r: f64, a: f64, high: f64) -> V3 {
    let a = a.to_radians();
    add(heart(), [r * sin(a), high, r * cos(a)])
}
/// What it stands over: the ring, its two windows, the ball, its crystals.
pub fn ball(f: &Fit) {
    let (at, up) = (heart(), [0.0, 1.0, 0.0]);
    let many = [32, 24, 16, 8][f.level.min(3)];
    let dark = (paint::RING, mat::SATIN);
    let sky = add(at, [0.0, 50.0, 0.0]);
    f.to.rounded(35.0, || {
        f.turned((at, up), &[[0.0, RIM], [0.004, RIM]], many, gold());
        f.turned((at, up), &[[0.004, RIM - 0.002], [0.018, RIM], [slope(0.152), 0.152], [slope(0.101), 0.101], [0.033, 0.095], [0.026, 0.091]], many, dark);
        let steps = many / 4;
        let round = |k: usize| {
            let a = PI / 2.0 * k as f64 / steps as f64;
            [0.030 + (BALL[1] - 0.018) * sin(a), if k == steps { 0.0 } else { BALL[0] * cos(a) }]
        };
        f.turned((at, up), &(0..=steps).map(round).collect::<Vec<_>>(), many, (paint::GREEN, mat::ORB));
    });
    // (Its windows, by the hood's feet: three signs each, told apart by where on them a place is.)
    let parts = [8, 5, 3, 1][f.level.min(3)];
    for (k, s) in [1.0, -1.0].into_iter().enumerate() {
        let on = |t: f64, r: f64| round_it(r, s * (WINDOW[0] + (WINDOW[1] - WINDOW[0]) * t), slope(r) + 0.0008);
        f.to.rounded(35.0, || {
            for n in 0..parts {
                let [from, to] = [n, n + 1].map(|n| n as f64 / parts as f64);
                let c = [on(from, PANES[1]), on(to, PANES[1]), on(to, PANES[0]), on(from, PANES[0])];
                // (Their writing from left to right as one looks at each from without.)
                let l = |t: f64| if s > 0.0 { t } else { 1.0 - t };
                f.told_as(c, [[l(from), 0.0], [l(to), 0.0], [l(to), 1.0], [l(from), 1.0]], [k as f64, 1.0], sky, (paint::RED, mat::PANES));
            }
        });
    }
    if f.level < 3 {
        // (One long in the middle, out over the rim; one either side.)
        crystal(f, 180.0, [0.064, 0.112, 0.180], 0.024, [0.079, 0.047, 0.030], 0.013);
        [-42.0, 42.0].into_iter().for_each(|a| crystal(f, 180.0 + a, [0.084, 0.116, 0.158], 0.017, [0.060, 0.042, 0.032], 0.011));
    }
    if f.level == 0 {
        // (Fine pale bows scratched in the dark between them.)
        for s in [1.0, -1.0] {
            for [from, mid, to] in [[[133.0, 0.150], [146.0, 0.128], [166.0, 0.104]], [[134.0, 0.106], [150.0, 0.124], [164.0, 0.150]]] {
                let on = |t: f64, off: f64| {
                    let w = [(1.0 - t) * (1.0 - 2.0 * t), 4.0 * t * (1.0 - t), t * (2.0 * t - 1.0)];
                    let [a, r] = [0, 1].map(|i| from[i] * w[0] + mid[i] * w[1] + to[i] * w[2]);
                    round_it(r + off, s * a, slope(r + off) + 0.0005)
                };
                for n in 0..6 {
                    let [a, b] = [n, n + 1].map(|n| f64::from(n) / 6.0);
                    f.piece(&[on(a, -0.0006), on(b, -0.0006), on(b, 0.0006), on(a, 0.0006)], sky, (paint::LINED, mat::ROOM));
                }
            }
        }
    }
}
/// A crystal lying out from the ball: so far round, its inner tip, its widest and its outer tip so far from the middle, half so wide, those so high, its ridge so much higher.
fn crystal(f: &Fit, a: f64, [near, widest, far]: V3, half: f64, high: V3, ridge: f64) {
    let aside = (half / widest).atan().to_degrees();
    let (r, top) = (widest.hypot(half), round_it(widest, a, high[1] + ridge));
    let [inner, outer] = [round_it(near, a, high[0]), round_it(far, a, high[2])];
    let (sky, green) = (add(heart(), [0.0, 50.0, 0.0]), (mul(paint::GREEN, 0.5), mat::ORB));
    for s in [1.0, -1.0] {
        let side = round_it(r, a + s * aside, high[1]);
        f.piece(&[inner, side, top], sky, green);
        f.piece(&[side, outer, top], sky, green);
    }
}
