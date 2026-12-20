//! What is on the puddle jumper's lit desks (today's `ships/controls.ts`): things of clear resin standing on a field of light, which shows at their
//! cut edges: toothed discs with wheels on them, round knobs with dark tops, plates in steps; the port seat's desk another than the starboard
//! one's; between them a cream one. On a desk: across it from its inner end, along it from the seat's edge to the window's, m. To the bit.
use super::mesh::{Mesh, mat, mul};
use super::relief::{Surface, inset, least, most};
use super::{P2, V3};
use crate::jumper::trig::{cos, sin};
use base::sums::round;
use std::f64::consts::PI;

/// A clear thing's cut edges, its top with nothing under it but light.
const EDGE: V3 = [0.72, 0.8, 0.93];
const CLEAR: V3 = [0.47, 0.57, 0.62];
const DARK: V3 = [0.085, 0.07, 0.075];
const WINE: V3 = [0.2, 0.06, 0.05];
const SLATE: V3 = [0.27, 0.38, 0.47];
const ORANGE: V3 = [0.62, 0.21, 0.07];

/// So many places round one, so far from it.
fn about(a: f64, b: f64, r: f64, n: usize) -> Vec<P2> {
    (0..n).map(|k| [a + r * cos((2.0 * PI * (k as f64 + 0.5)) / n as f64), b + r * sin((2.0 * PI * (k as f64 + 0.5)) / n as f64)]).collect()
}
/// A disc's outline with teeth, so many, so deep.
fn gear(a: f64, b: f64, r: f64, teeth: usize, deep: f64) -> Vec<P2> {
    (0..teeth * 4)
        .map(|k| {
            let t = (2.0 * PI * (k as f64 + if k % 2 == 1 { 0.25 } else { 0.0 })) / (teeth * 4) as f64;
            let q = if k % 4 < 2 { r } else { r - deep };
            [a + q * cos(t), b + q * sin(t)]
        })
        .collect()
}
fn bar(a: f64, b: f64, w: f64, l: f64) -> [P2; 4] {
    [[a, b], [a + w, b], [a + w, b + l], [a, b + l]]
}

/// What stands on one desk, put on its surface: `put` where a place of the desk is on it, `off` how far off the surface its light is.
struct Desk<'a> {
    mesh: &'a Mesh,
    surf: &'a Surface<'a>,
    put: &'a dyn Fn(P2) -> P2,
    off: f64,
}
impl Desk<'_> {
    /// A clear thing: its outline, from so high to so high; its edges bright, one facet more than the next, a bright line round its top.
    fn clear_rim(&self, outline: &[P2], lo: f64, hi: f64, top: V3, rim: f64) {
        let o: Vec<P2> = outline.iter().map(|p| (self.put)(*p)).collect();
        let within = inset(&o, rim);
        for (i, &a) in o.iter().enumerate() {
            let j = (i + 1) % o.len();
            self.mesh.wall(self.surf, &o, [self.off + lo, self.off + hi], mul(EDGE, if i % 2 == 1 { 1.0 } else { 0.7 }), mat::LAMP, false, &|k| k == i);
            self.mesh.laid(self.surf, &[a, o[j], within[j], within[i]], self.off + hi, mul(EDGE, 0.95), mat::LAMP, false, None);
        }
        self.mesh.laid(self.surf, &within, self.off + hi, top, mat::LAMP, false, None);
    }
    fn clear(&self, outline: &[P2], lo: f64, hi: f64, top: V3) {
        self.clear_rim(outline, lo, hi, top, 0.0013);
    }
    /// A patch of colour on what is so high.
    fn patch(&self, outline: &[P2], at: f64, col: V3) {
        let o: Vec<P2> = outline.iter().map(|p| (self.put)(*p)).collect();
        self.mesh.laid(self.surf, &o, self.off + at + 0.0005, col, mat::LAMP, false, None);
    }
    /// A round knob.
    fn knob(&self, a: f64, b: f64, r: f64, lo: f64, top: V3) {
        let hi = lo + least([0.017, r * 0.95]);
        self.clear(&about(a, b, r, 12), lo, hi, mul(EDGE, 0.5));
        self.patch(&about(a, b, r * 0.74, 12), hi, top);
    }
    /// One of its dimmers: a clear knob, its top a dial whose pointer the shader turns.
    fn dimmer(&self, a: f64, b: f64, r: f64, hi: f64) {
        self.clear(&about(a, b, r, 12), 0.0, hi, mul(EDGE, 0.5));
        let o: Vec<P2> = about(a, b, r * 0.78, 12).iter().map(|p| (self.put)(*p)).collect();
        self.mesh.laid(self.surf, &o, self.off + hi + 0.0005, DARK, mat::DIAL, false, None);
    }
    /// Part of a ring drawn on what is so high: from one radius to another, from one turn to another.
    #[allow(clippy::too_many_arguments)]
    fn arc(&self, a: f64, b: f64, [r0, r1]: [f64; 2], from: f64, to: f64, at: f64, col: V3) {
        let n = most([1.0, round((to - from) / 0.35)]);
        let on = |r: f64, k: usize| {
            let t = from + ((to - from) * k as f64) / n;
            [a + r * cos(t), b + r * sin(t)]
        };
        for k in 0..n as usize {
            self.patch(&[on(r0, k), on(r0, k + 1), on(r1, k + 1), on(r1, k)], at, col);
        }
    }
}
/// Its dimmers, on the port seat's desk by the brown bars at its end: the cockpit's lamps overhead, its side lamps and lit desks, its holographic
/// displays. Where on the desk, how wide (m), how high their tops; their pointers' turn all up (radians from across the desk, anticlockwise seen
/// from above it), and how far they sweep clockwise up from all down.
pub struct Dimmers {
    pub at: [P2; 3],
    pub r: f64,
    pub high: f64,
    pub up: f64,
    pub sweep: f64,
}
pub const DIMMERS: Dimmers = Dimmers { at: [[0.712, 0.0735], [0.712, 0.035], [0.712, 0.236]], r: 0.0078, high: 0.009, up: 2.4, sweep: 4.8 };

/// The port seat's: a great toothed disc, a wheel and a knob on it; a clear dial, knobs about them.
pub fn port_desk(mesh: &Mesh, surf: &Surface, put: &dyn Fn(P2) -> P2, off: f64) {
    let d = Desk { mesh, surf, put, off };
    d.clear(&[[0.03, 0.06], [0.055, 0.025], [0.14, 0.025], [0.155, 0.06], [0.11, 0.15], [0.14, 0.235], [0.12, 0.265], [0.06, 0.2], [0.03, 0.15]], 0.0, 0.005, SLATE);
    d.clear(&[[0.42, 0.05], [0.53, 0.03], [0.555, 0.08], [0.49, 0.13], [0.45, 0.11]], 0.0, 0.005, SLATE);
    d.knob(0.08, 0.06, 0.026, 0.005, DARK);
    let (a, b) = (0.295, 0.148);
    d.clear_rim(&gear(a, b, 0.134, 15, 0.011), 0.0, 0.011, WINE, 0.0018);
    d.arc(a, b, [0.108, 0.1105], 0.5, 2.6, 0.011, mul(WINE, 2.4));
    d.arc(a, b, [0.108, 0.1105], 3.4, 5.9, 0.011, mul(WINE, 2.4));
    d.arc(a, b, [0.08, 0.104], 2.75, 3.25, 0.011, mul(WINE, 1.9));
    d.arc(a, b, [0.08, 0.104], 0.1, 0.35, 0.011, mul(WINE, 1.9));
    for k in 0..9 {
        d.patch(&bar(a - 0.06 + f64::from(k) * 0.012, b + 0.083 + 0.008 * if k % 3 == 1 { 1.0 } else { 0.0 }, 0.0022, 0.022), 0.011, mul(WINE, 2.6));
    }
    d.clear(&gear(a, b - 0.012, 0.067, 12, 0.004), 0.011, 0.025, [0.33, 0.27, 0.29]);
    d.arc(a, b - 0.012, [0.046, 0.0485], 0.0, 2.0 * PI, 0.025, EDGE);
    for k in 0..6 {
        let k = f64::from(k);
        d.patch(&about(a + 0.055 * cos(k * 1.05), b - 0.012 + 0.055 * sin(k * 1.05), 0.003, 6), 0.025, EDGE);
    }
    d.knob(a, b - 0.012, 0.029, 0.025, DARK);
    d.knob(0.61, 0.045, 0.028, 0.0, DARK);
    d.clear(&gear(0.63, 0.172, 0.07, 10, 0.006), 0.0, 0.011, CLEAR);
    d.arc(0.63, 0.172, [0.05, 0.053], 0.0, 2.0 * PI, 0.011, EDGE);
    d.arc(0.63, 0.172, [0.057, 0.06], 3.4, 5.6, 0.011, mul(CLEAR, 0.6));
    d.knob(0.63, 0.172, 0.028, 0.011, [0.3, 0.36, 0.34]);
    d.clear(&about(0.515, 0.235, 0.041, 6), 0.0, 0.006, ORANGE);
    d.knob(0.515, 0.235, 0.025, 0.006, DARK);
    for [x, y] in [[0.69, 0.052], [0.69, 0.085], [0.69, 0.255]] {
        d.patch(&bar(x, y, 0.04, 0.01), 0.0, [0.42, 0.3, 0.26]);
    }
    for k in 0..8 {
        d.patch(&bar(0.722, 0.118 + f64::from(k) * 0.016, 0.004, 0.005), 0.0, [0.2, 0.28, 0.32]);
    }
    d.patch(&bar(0.17, 0.262, 0.05, 0.003), 0.0, SLATE);
    d.patch(&bar(0.016, 0.02, 0.002, 0.25), 0.0, SLATE);
    for x in [0.17, 0.43] {
        d.patch(&about(x, 0.04, 0.012, 6), 0.0, [0.36, 0.44, 0.4]);
    }
    for [x, y] in DIMMERS.at {
        d.dimmer(x, y, DIMMERS.r, DIMMERS.high);
    }
}
/// The starboard seat's: dark plates in steps along the window's side, rows of small knobs on them; a clear dial like a turbine, red patches,
/// larger knobs.
// (0.318 m, no part of a circle.)
#[allow(clippy::approx_constant)]
pub fn starboard_desk(mesh: &Mesh, surf: &Surface, put: &dyn Fn(P2) -> P2, off: f64) {
    let d = Desk { mesh, surf, put, off };
    d.clear(&[[0.02, 0.15], [0.1, 0.13], [0.19, 0.195], [0.275, 0.2], [0.275, 0.275], [0.02, 0.275]], 0.0, 0.011, DARK);
    d.clear(&[[0.35, 0.225], [0.385, 0.195], [0.6, 0.195], [0.635, 0.165], [0.73, 0.165], [0.73, 0.275], [0.35, 0.275]], 0.0, 0.011, DARK);
    d.clear(&[[0.53, 0.02], [0.73, 0.02], [0.73, 0.148], [0.6, 0.148], [0.53, 0.11]], 0.0, 0.006, mul(DARK, 1.25));
    d.clear(&[[0.37, 0.085], [0.425, 0.06], [0.435, 0.015], [0.505, 0.015], [0.505, 0.175], [0.43, 0.175], [0.42, 0.115]], 0.0, 0.006, [0.36, 0.085, 0.06]);
    let (a, b) = (0.235, 0.096);
    d.clear(&gear(a, b, 0.077, 16, 0.006), 0.0, 0.011, CLEAR);
    for k in 0..16 {
        let t = (f64::from(k) * PI) / 8.0;
        let on = |r: f64, u: f64| [a + r * cos(t + u), b + r * sin(t + u)];
        d.patch(&[on(0.038, 0.0), on(0.066, 0.16), on(0.066, 0.24), on(0.038, 0.12)], 0.011, mul(CLEAR, if k % 2 == 1 { 1.35 } else { 0.65 }));
    }
    d.clear(&about(a, b, 0.035, 12), 0.011, 0.022, mul(CLEAR, 0.75));
    d.patch(&about(a, b, 0.022, 12), 0.022, DARK);
    for [x, y, r] in [[0.318, 0.04, 0.02], [0.35, 0.028, 0.016], [0.33, 0.145, 0.017]] {
        d.clear(&about(x, y, r, 6), 0.0, 0.007, ORANGE);
    }
    d.patch(&about(0.35, 0.18, 0.013, 6), 0.0, [0.16, 0.34, 0.52]);
    d.knob(0.1, 0.088, 0.031, 0.0, [0.46, 0.13, 0.07]);
    d.knob(0.6, 0.083, 0.031, 0.006, DARK);
    d.knob(0.052, 0.243, 0.024, 0.011, [0.17, 0.09, 0.07]);
    d.knob(0.69, 0.06, 0.018, 0.006, [0.16, 0.2, 0.24]);
    let tops: [V3; 5] = [[0.12, 0.13, 0.15], [0.13, 0.2, 0.27], [0.12, 0.12, 0.13], [0.33, 0.14, 0.07], [0.16, 0.19, 0.18]];
    let rows: [P2; 17] = [
        [0.05, 0.185],
        [0.087, 0.168],
        [0.119, 0.187],
        [0.147, 0.212],
        [0.177, 0.238],
        [0.214, 0.238],
        [0.25, 0.238],
        [0.4, 0.232],
        [0.441, 0.232],
        [0.482, 0.232],
        [0.523, 0.232],
        [0.564, 0.232],
        [0.612, 0.215],
        [0.655, 0.2],
        [0.697, 0.2],
        [0.66, 0.245],
        [0.7, 0.245],
    ];
    for (k, [x, y]) in rows.into_iter().enumerate() {
        d.knob(x, y, 0.0142, 0.011, tops[(k * 3) % 5]);
    }
    for k in 0..5 {
        d.patch(&bar(0.03 + f64::from(k) * 0.014, 0.02, 0.007, 0.018 + 0.01 * f64::from(k % 2)), 0.0, if k == 2 { ORANGE } else { SLATE });
    }
}
/// The console's between them, across from its middle: a dial on a dark plate in steps, fore of it a hexagon in layers; small knobs down its
/// starboard side; a lever.
pub fn middle_desk(mesh: &Mesh, surf: &Surface, put: &dyn Fn(P2) -> P2, off: f64) {
    let d = Desk { mesh, surf, put, off };
    let plate =
        [[0.135, 0.085], [0.1, 0.022], [0.06, 0.01], [-0.03, 0.01], [-0.05, 0.026], [-0.09, 0.03], [-0.105, 0.06], [-0.09, 0.096], [-0.05, 0.118], [0.06, 0.12], [0.09, 0.1]];
    d.clear(&plate, 0.0, 0.006, [0.13, 0.07, 0.065]);
    d.clear(&gear(0.02, 0.064, 0.05, 18, 0.003), 0.006, 0.015, [0.3, 0.27, 0.3]);
    d.arc(0.02, 0.064, [0.036, 0.0385], 0.0, 2.0 * PI, 0.015, EDGE);
    d.clear(&gear(0.02, 0.064, 0.029, 8, 0.006), 0.015, 0.027, mul(CLEAR, 0.8));
    d.patch(&about(0.02, 0.064, 0.0135, 12), 0.027, DARK);
    d.patch(&[[0.075, 0.1], [-0.02, 0.107], [-0.03, 0.115], [0.065, 0.116]], 0.006, ORANGE);
    for k in 0..7 {
        d.patch(&bar(0.06 - f64::from(k) * 0.012, 0.105, 0.0025, 0.0105), 0.0065, mul(ORANGE, 0.4));
    }
    d.clear(
        &[[0.11, 0.232], [0.1, 0.2], [-0.085, 0.152], [-0.11, 0.165], [-0.102, 0.206], [-0.07, 0.222], [-0.035, 0.24], [0.015, 0.25], [0.04, 0.24]],
        0.0,
        0.006,
        [0.27, 0.07, 0.055],
    );
    d.clear(&[[0.122, 0.185], [0.1, 0.145], [0.0, 0.128], [-0.095, 0.145], [-0.095, 0.172], [0.0, 0.208], [0.095, 0.208]], 0.006, 0.014, [0.14, 0.085, 0.085]);
    d.clear(&[[0.08, 0.168], [0.0, 0.138], [-0.072, 0.158], [-0.045, 0.18], [0.03, 0.194]], 0.014, 0.022, [0.36, 0.35, 0.38]);
    d.patch(&[[0.065, 0.163], [-0.055, 0.163], [-0.045, 0.17], [0.06, 0.172]], 0.022, EDGE);
    let tops: [V3; 9] =
        [[0.5, 0.3, 0.08], [0.1, 0.28, 0.5], [0.25, 0.4, 0.2], [0.34, 0.3, 0.24], [0.16, 0.34, 0.46], [0.2, 0.44, 0.32], [0.2, 0.36, 0.38], [0.6, 0.06, 0.16], [0.36, 0.4, 0.36]];
    for (k, y) in [0.02, 0.041, 0.062, 0.1, 0.121, 0.142, 0.2, 0.221, 0.242].into_iter().enumerate() {
        d.knob(0.168, y, 0.0088, 0.0, tops[k]);
    }
    d.knob(0.138, 0.118, 0.0155, 0.0, [0.26, 0.08, 0.06]);
    d.patch(&[[0.142, 0.208], [0.13, 0.208], [0.126, 0.246], [0.138, 0.246]], 0.0, [0.78, 0.1, 0.08]);
    // (The lever: a clear blade on edge.)
    d.clear(&[[-0.12, 0.06], [-0.132, 0.06], [-0.132, 0.125], [-0.12, 0.125]], 0.0, 0.052, mul(EDGE, 0.8));
}
