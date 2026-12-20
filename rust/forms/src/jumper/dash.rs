//! The puddle jumper's dashboard (today's `ships/dash.ts`), under its window: its fore side, which is what shows through the windshield: in the
//! middle a hump with a plate of seven lit slots sloping to the window, ridges down either side of it; on either hand a deck in steps, fins across
//! it, rows of slots, a block. Its aft side (`dash/aft.rs`): a console between the two seats, its top cream, the dialling board at its end, and
//! before each seat a lit desk (what is on them: controls.rs). Heights over its floor, m. Sums in today's order, to the bit.
mod aft;

use super::controls::DIMMERS;
use super::mesh::{Mesh, mat, mul, unit};
use super::relief::{Surface, area2, least, most};
use super::{P2, V3};
use crate::jumper::trig::{cos, sin};
use base::sums::length;
use std::f64::consts::PI;

const PAINT: V3 = [0.315, 0.36, 0.415];
const DARK: V3 = [0.045, 0.048, 0.05];
const CREAM: V3 = [0.86, 0.79, 0.62];
/// Where it is along the cabin, forward of the bulkhead (m): the board's end, where it meets the cream top; that's crest; the dashboard's aft edge,
/// its front; how high its keys are.
pub struct Dash {
    pub board: f64,
    pub top: f64,
    pub cream: f64,
    pub crest: f64,
    pub aft: f64,
    pub front: f64,
    pub keys: f64,
}
pub const DASH: Dash = Dash { board: 1.94, top: 2.26, cream: 2.4, crest: 2.662, aft: 2.505, front: 2.99, keys: 0.79 };

/// Drawn out across it: a closed outline from its side (along, up), from one place to another (x); `cols`: each of its faces' own colour.
#[allow(clippy::too_many_arguments)]
fn prism(mesh: &Mesh, floor: f64, line: &[P2], x0: f64, x1: f64, col: V3, mat: f64, cols: Option<&dyn Fn(usize) -> V3>) {
    let turn = if area2(line) > 0.0 { 1.0 } else { -1.0 };
    for (i, &a) in line.iter().enumerate() {
        let b = line[(i + 1) % line.len()];
        let n = unit([0.0, -turn * (b[0] - a[0]), turn * (b[1] - a[1])]);
        mesh.flat(&[[x0, floor + a[1], a[0]], [x1, floor + a[1], a[0]], [x1, floor + b[1], b[0]], [x0, floor + b[1], b[0]]], n, cols.map_or(col, |f| f(i)), mat);
    }
    for (x, way) in [(least([x0, x1]), -1.0), (most([x0, x1]), 1.0)] {
        mesh.laid(&Surface::new(move |z, h, _| [x, floor + h, z], |_, _| [1.0, 0.0, 0.0], Vec::new()), line, 0.0, mul(col, 0.8), mat, way < 0.0, None);
    }
}
/// The face of it between two places of an outline (along, up): across it, from the first to the second, out of it; how long it is.
struct Face {
    surf: Surface<'static>,
    long: f64,
}
fn face(floor: f64, a: P2, b: P2) -> Face {
    let long = length([b[0] - a[0], b[1] - a[1]]);
    let (dz, dh) = ((b[0] - a[0]) / long, (b[1] - a[1]) / long);
    // (Its way out: up, or fore where it stands upright.)
    let n = if dz >= 0.0 { [0.0, dz, -dh] } else { [0.0, -dz, dh] };
    Face { surf: Surface::new(move |x, d, o| [x, floor + a[1] + dh * d + n[1] * o, a[0] + dz * d + n[2] * o], move |_, _| n, Vec::new()), long }
}
/// The port seat's desk: its surface, and where a place on it (controls.rs) is on that surface; how far off it its light is.
fn port_desk_on(floor: f64, from: f64) -> (Face, impl Fn(P2) -> P2, f64) {
    let top = face(floor, [from + 2.23, 0.8], [from + DASH.aft, 0.935]);
    let (x0, long) = (0.25, top.long);
    (top, move |[a, b]: P2| [x0 + 0.005 + a * 0.985, 0.012 + (b * (long - 0.02)) / 0.29], 0.0074)
}
/// One of its dimmers in its own frame: its top's middle, its way out, its way across the desk (its pointer's zero).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Dimmer {
    pub at: V3,
    pub out: V3,
    pub across: V3,
}
/// Its dimmers in its own frame (`from` the bulkhead).
pub fn dimmers_at(floor: f64, from: f64) -> [Dimmer; 3] {
    let (top, put, off) = port_desk_on(floor, from);
    DIMMERS.at.map(|p| {
        let [x, d] = put(p);
        let at = top.surf.at(x, d, off + DIMMERS.high + 0.0005);
        let next = top.surf.at(x + 0.01, d, off + DIMMERS.high + 0.0005);
        Dimmer { at, out: top.surf.out(x, d), across: unit([next[0] - at[0], next[1] - at[1], next[2] - at[2]]) }
    })
}
fn rect(a0: f64, a1: f64, b0: f64, b1: f64) -> [P2; 4] {
    [[a0, b0], [a1, b0], [a1, b1], [a0, b1]]
}
fn six(a: f64, b: f64, r: f64) -> Vec<P2> {
    (0..6).map(|k| [a + r * cos((f64::from(k) * PI) / 3.0), b + r * sin((f64::from(k) * PI) / 3.0)]).collect()
}

/// All of it: `floor` how high its floor is, `from` where the bulkhead's face is.
pub fn dash(mesh: &Mesh, floor: f64, from: f64) {
    let z = |d: f64| from + d;
    // --- Its fore side. A deck in steps, down to a plate that runs on under the window's foot.
    let steps = [
        [z(DASH.aft), 0.5],
        [z(DASH.aft), 0.946],
        [z(2.515), 0.955],
        [z(2.702), 0.955],
        [z(2.708), 0.936],
        [z(2.825), 0.925],
        [z(2.833), 0.9],
        [z(2.838), 0.877],
        [z(2.898), 0.865],
        [z(2.9), 0.846],
        [z(DASH.front), 0.838],
        [z(3.31), 0.74],
        [z(3.31), 0.5],
    ];
    for side in [1.0, -1.0] {
        deck(mesh, floor, from, &steps, side);
    }
    hump(mesh, floor, from);
    aft::aft(mesh, floor, from);
}
/// One side's deck: its steps, eight slots down each, three fins across it, a block outboard of the slots, cuts in the plate at its foot.
fn deck(mesh: &Mesh, floor: f64, from: f64, steps: &[P2; 13], side: f64) {
    let z = |d: f64| from + d;
    let x_ = |x: f64| side * x;
    let slot = |a: P2, b: P2, x: f64, wide: f64, from: f64, to: f64| {
        let on = face(floor, a, b);
        mesh.laid(&on.surf, &rect(x - wide / 2.0, x + wide / 2.0, on.long * from, on.long * to), 0.0008, DARK, mat::GAP, false, None);
    };
    let shades = |i: usize| {
        mul(
            PAINT,
            if i == 2 || i == 4 || i == 8 {
                1.0
            } else if i == 9 || i == 10 {
                1.08
            } else {
                0.88
            },
        )
    };
    prism(mesh, floor, steps, x_(0.2), x_(1.33), PAINT, mat::CABIN, Some(&shades));
    // (Eight slots, one after another down each of its steps; two apart by the fins.)
    for k in 0..8 {
        let x = x_(0.452 + 0.02 * f64::from(k));
        slot(steps[2], steps[3], x, 0.0045, 0.12, 1.0);
        // (From a little under each step's edge: the line lies off it, and would show over that from aft.)
        slot(steps[3], steps[4], x, 0.0055, 0.12, 1.0);
        slot(steps[5], steps[6], x, 0.0055, 0.12, 1.0);
        slot(steps[7], steps[8], x, 0.0055, 0.05, 0.95);
    }
    for x in [0.33, 0.383] {
        for (a, b) in [(5, 6), (7, 8)] {
            slot(steps[a], steps[b], x_(x), 0.007, 0.12, 0.95);
        }
    }
    // Three fins across its deck, the dark between them; the hollow beside the hump.
    let fin = [[z(2.53), 0.86], [z(2.53), 0.95], [z(2.545), 0.985], [z(2.675), 0.985], [z(2.765), 0.947], [z(2.815), 0.92], [z(2.815), 0.86]];
    for (a, b) in [(0.309, 0.345), (0.357, 0.391), (0.404, 0.438)] {
        prism(mesh, floor, &fin, x_(a), x_(b), mul(PAINT, 1.04), mat::CABIN, None);
    }
    let step = face(floor, steps[2], steps[3]);
    for (a, b) in [(0.345, 0.357), (0.391, 0.404)] {
        mesh.laid(&step.surf, &rect(x_(a), x_(b), 0.02, 0.18), 0.002, DARK, mat::GAP, false, None);
    }
    mesh.laid(&step.surf, &[[x_(0.243), 0.09], [x_(0.262), 0.06], [x_(0.297), 0.075], [x_(0.297), 0.16], [x_(0.243), 0.17]], 0.002, DARK, mat::GAP, false, None);
    // A block outboard of the slots, and a lower one beyond it to the wall.
    let block = [[z(2.49), 0.84], [z(2.49), 0.965], [z(2.505), 0.979], [z(2.712), 0.979], [z(2.75), 0.948], [z(2.8), 0.915], [z(2.8), 0.84]];
    prism(mesh, floor, &block, x_(0.632), x_(0.78), mul(PAINT, 1.02), mat::CABIN, None);
    let lower = [[z(2.49), 0.84], [z(2.49), 0.965], [z(2.505), 0.979], [z(2.68), 0.979], [z(2.73), 0.935], [z(2.78), 0.915], [z(2.78), 0.84]];
    prism(mesh, floor, &lower, x_(0.792), x_(1.33), PAINT, mat::CABIN, None);
    // Cuts in the plate at its foot, as of writing.
    let plate = face(floor, steps[9], steps[10]);
    for k in 0..22u32 {
        let x = 0.225 + f64::from(k) * 0.034;
        let (tall, at) = (0.03 + 0.03 * if (k * 5) % 3 == 0 { 1.0 } else { 0.0 }, 0.012 + 0.012 * f64::from((k * 7) % 3));
        mesh.laid(&plate.surf, &rect(x_(x), x_(x + 0.0035), at, at + tall), 0.001, mul(PAINT, 0.35), mat::GAP, false, None);
        if k % 4 == 1 {
            mesh.laid(&plate.surf, &rect(x_(x), x_(x + 0.02), at, at + 0.0035), 0.001, mul(PAINT, 0.35), mat::GAP, false, None);
        }
    }
}
/// The hump in the middle: its slope to the window, on it a plate of seven slots of light, four screws, ridges down either side.
fn hump(mesh: &Mesh, floor: f64, from: f64) {
    let z = |d: f64| from + d;
    let hump = [[z(DASH.crest), 0.7], [z(DASH.crest), 0.99], [z(2.755), 0.99], [z(2.868), 0.868], [z(2.871), 0.846], [z(2.871), 0.7]];
    let low = [[z(DASH.crest), 0.7], [z(DASH.crest), 0.965], [z(2.72), 0.965], [z(2.85), 0.85], [z(2.95), 0.842], [z(2.95), 0.7]];
    prism(mesh, floor, &hump, -0.114, 0.114, mul(PAINT, 0.86), mat::CABIN, None);
    prism(mesh, floor, &low, -0.205, 0.205, mul(PAINT, 0.95), mat::CABIN, None);
    prism(mesh, floor, &[[z(2.84), 0.8], [z(2.84), 0.868], [z(2.882), 0.866], [z(2.888), 0.843], [z(2.888), 0.8]], -0.155, 0.155, mul(PAINT, 1.12), mat::CABIN, None);
    let slope = face(floor, [z(2.755), 0.992], [z(2.868), 0.87]);
    mesh.slab(&slope.surf, &rect(-0.1, 0.1, -0.004, slope.long - 0.004), -0.03, 0.014, mul(PAINT, 0.78), mat::CABIN, None);
    for k in 0..7 {
        let k = f64::from(k);
        mesh.laid(&slope.surf, &rect(-0.073, 0.073, 0.024 + k * 0.0145, 0.0295 + k * 0.0145), 0.0155, CREAM, mat::LAMP, false, None);
    }
    for x in [-0.088, 0.088] {
        for d in [0.012, slope.long - 0.018] {
            mesh.slab(&slope.surf, &six(x, d, 0.004), 0.014, 0.017, mul(PAINT, 1.5), mat::CABIN, None);
        }
    }
    for side in [1.0, -1.0] {
        for (a, b, by) in [(0.118, 0.137, 0.004), (0.158, 0.18, -0.008)] {
            let ridge = [[z(DASH.crest), 0.988 + by], [z(2.752), 0.988 + by], [z(2.862), 0.87 + by], [z(2.862), 0.77], [z(DASH.crest), 0.77]];
            prism(mesh, floor, &ridge, side * a, side * b, mul(PAINT, 1.02), mat::CABIN, None);
        }
    }
}
