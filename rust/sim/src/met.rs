//! What whoever walks meets of the stones and the stumps round them (today's `camera/rockSolids.ts`): each piece of each
//! rock where it lies, turned and laid as it is drawn, its outline seen from above and its top there; the ground they make where one stands on
//! them; round posts for what is round. Pure.
use std::sync::Arc;

use base::sums::{atan2, cos, length, round, sin, smooth};
use core::f64::consts::PI;
use forms::rocks::kinds::Turned;
use forms::rocks::shape::{Open, SIDE, Shape};

use crate::foot::{Outline, Solid};

/// How a stone of a kind came to rest (`forms::rocks::kinds::Stone`): how it is turned, how far aslant on its ground.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lies {
    pub turned: Turned,
    pub lean: f64,
}
/// From a stone's own frame to the world's, nine numbers by columns: turned by its own share (`turn`, 0 to 2π, one of 1024), on ground whose way up is
/// `ground`; every other one but the bedrock its form's mirror image, across it.
/// A CHANGE TO THIS IS A CHANGE TO draw/shaders/stones/kinds.wgsl `stoneLaid_`: it is drawn where it is met.
pub fn laid(lies: Lies, turn_in: f64, ground: [f64; 3]) -> [f64; 9] {
    let unit = |v: [f64; 3]| v.map(|c| c / length(v));
    let up = unit(ground);
    let (mut g, mut turn) = (up, turn_in);
    if lies.turned == Turned::Alike {
        g = unit([g[0], g[1] + 1.0, g[2]]);
        turn *= 0.05;
    } else if lies.turned == Turned::Upright {
        g = unit([g[0], g[1] + 6.0, g[2]]);
    } else {
        if lies.lean > 0.0 {
            g = unit([g[0] + lies.lean * sin(7.0 * turn), g[1], g[2] + lies.lean * cos(7.0 * turn)]);
        }
        if lies.turned != Turned::Any {
            // (Down its slope, less so the flatter it is.)
            let slope = length([up[0], up[2]]) / up[1];
            let off = (turn_in / PI - 1.0) * (0.14 + 0.86 * (1.0 - smooth(0.02, 0.12, slope)));
            let either = lies.turned == Turned::DownSlope && (turn_in * 5.0).fract() > 0.5;
            turn = (if slope > 1e-5 { atan2(up[2], up[0]) } else { 0.0 }) + PI * off + if either { PI } else { 0.0 };
        }
    }
    let mirrored = lies.turned != Turned::Alike && round(turn_in / PI * 512.0) as i64 & 1 == 1;
    let (c, s, side) = (cos(turn), sin(turn), if mirrored { -1.0 } else { 1.0 });
    let x = unit([g[1], -g[0], 0.0]);
    let z = [x[1] * g[2] - x[2] * g[1], x[2] * g[0] - x[0] * g[2], x[0] * g[1] - x[1] * g[0]];
    [c * x[0] + s * z[0], c * x[1] + s * z[1], c * x[2] + s * z[2], g[0], g[1], g[2], side * (c * z[0] - s * x[0]), side * (c * z[1] - s * x[1]), side * (c * z[2] - s * x[2])]
}

/// A rock where it lies: its foot on the chart, m; how big; from its own frame to the world's; its shape.
#[derive(Clone, Debug)]
pub struct RockHere {
    pub at: [f64; 3],
    pub size: f64,
    pub to: [f64; 9],
    pub shape: Arc<Shape>,
}
/// How high a shape's top is over a place of its own frame; under 0: none of it there. Between its grid's cells, as their heights go.
fn height_in(shape: &Shape, x: f64, z: f64) -> f64 {
    let cell = (2.0 * shape.half) / SIDE as f64;
    let (u, v) = ((x + shape.half) / cell - 0.5, (z + shape.half) / cell - 0.5);
    let (i, j) = (round(u), round(v));
    let side = SIDE as f64;
    let at = |i: f64, j: f64| f64::from(shape.heights[j as usize * SIDE + i as usize]);
    if i < 0.0 || j < 0.0 || i >= side || j >= side || at(i, j) < 0.0 {
        return -1.0;
    }
    let (i0, j0) = (u.floor(), v.floor());
    let (mut sum, mut weight) = (0.0, 0.0);
    for (a, b) in [(0.0, 0.0), (1.0, 0.0), (0.0, 1.0), (1.0, 1.0)] {
        let (ci, cj) = (i0 + a, j0 + b);
        if ci < 0.0 || cj < 0.0 || ci >= side || cj >= side {
            continue;
        }
        let h = at(ci, cj);
        let w = (if a > 0.0 { u - i0 } else { 1.0 - (u - i0) }) * (if b > 0.0 { v - j0 } else { 1.0 - (v - j0) });
        if h < 0.0 || w <= 0.0 {
            continue;
        }
        sum += h * w;
        weight += w;
    }
    if weight > 0.0 { sum / weight } else { at(i, j) }
}
impl RockHere {
    /// Whether a place of the chart lies in under it for one whose feet are at `y`: its underside there higher than they are.
    pub fn roofs(&self, [x, y, z]: [f64; 3]) -> bool {
        let Some(open) = &self.shape.open else { return false };
        // (Where its top is, so that both are asked of one cell.)
        let [u, _, w] = self.own([x, self.top(x, z).max(y), z]);
        let cell = |v: f64| ((v + self.shape.half) / (2.0 * self.shape.half) * SIDE as f64).floor();
        let (i, j, side) = (cell(u), cell(w), SIDE as f64);
        let under = if i < 0.0 || j < 0.0 || i >= side || j >= side { -1.0 } else { f64::from(open.under[j as usize * SIDE + i as usize]) };
        under > 0.0 && self.placed(&[u as f32, under as f32, w as f32])[1] > y + 0.5
    }
    /// A place of the chart in its own frame.
    fn own(&self, p: [f64; 3]) -> [f64; 3] {
        let d: [f64; 3] = core::array::from_fn(|k| (p[k] - self.at[k]) / self.size);
        core::array::from_fn(|k| self.to[3 * k] * d[0] + self.to[3 * k + 1] * d[1] + self.to[3 * k + 2] * d[2])
    }
    /// How high its top is over a place of the chart, m; none of it there: minus infinity. The way straight down there, taken into its own frame
    /// and met with its top: a few steps, for it leans a little at most.
    pub fn top(&self, x: f64, z: f64) -> f64 {
        let (m, size) = (&self.to, self.size);
        let (dx, dz) = (x - self.at[0], z - self.at[2]);
        let mut t = 0.0;
        for _ in 0..3 {
            let h = height_in(&self.shape, (m[0] * dx + m[1] * t + m[2] * dz) / size, (m[6] * dx + m[7] * t + m[8] * dz) / size);
            if h < 0.0 {
                return f64::NEG_INFINITY;
            }
            t = (h * size - m[3] * dx - m[5] * dz) / m[4];
        }
        self.at[1] + t
    }
    /// A point of its own frame where it is on the chart.
    fn placed(&self, p: &[f32]) -> [f64; 3] {
        let (m, s) = (&self.to, self.size);
        let [x, y, z] = [f64::from(p[0]), f64::from(p[1]), f64::from(p[2])];
        [self.at[0] + s * (m[0] * x + m[3] * y + m[6] * z), self.at[1] + s * (m[1] * x + m[4] * y + m[7] * z), self.at[2] + s * (m[2] * x + m[5] * y + m[8] * z)]
    }
    /// Each of its pieces as whoever walks meets it: its outline where it lies, its top over each place of it.
    pub fn solids(self: &Arc<RockHere>, into: &mut Vec<Solid>) {
        if let Some(open) = &self.shape.open {
            self.stands(open, into);
        }
        for (outline, peak) in self.shape.pieces.iter().skip(usize::from(self.shape.open.is_some())) {
            into.push(self.solid(outline.chunks_exact(3).map(|p| self.placed(p)), (self.placed(peak)[1], None), self.shape.open.is_none()));
        }
    }
    /// A part of it as whoever walks meets it: what holds these places seen from above, its peak, its underside; its top as the
    /// whole rock's is there, or level (what lies under another part of it).
    fn solid(self: &Arc<RockHere>, places: impl Iterator<Item = [f64; 3]>, (top, low): (f64, Option<f64>), whole: bool) -> Solid {
        let hull = hull_of(places.map(|p| [p[0], p[2]]).collect());
        let ends = |k: usize, most: bool| hull.iter().map(|p| p[k]).fold(if most { f64::NEG_INFINITY } else { f64::INFINITY }, if most { f64::max } else { f64::min });
        let rock = self.clone();
        Solid {
            x0: ends(0, false),
            x1: ends(0, true),
            z0: ends(1, false),
            z1: ends(1, true),
            top0: top,
            top1: top,
            low,
            poly: Some(Outline::Many(hull.iter().flatten().copied().collect())),
            surface: whole.then(|| -> Arc<dyn Fn(f64, f64) -> f64 + Send + Sync> { Arc::new(move |x, z| rock.top(x, z)) }),
        }
    }
    /// What one goes in under: slices of it as thick as a man, each by what of it is as low as he is tall; then its underside, in squares.
    fn stands(self: &Arc<RockHere>, open: &Open, into: &mut Vec<Solid>) {
        let (half, tall) = (self.shape.half, PASSES / self.size);
        let many = (self.size / SLICE).ceil().max(4.0);
        let peak = self.placed(&[0.0, 2.0 * half as f32, 0.0])[1];
        for i in 0..many as usize {
            let x = [i, i + 1].map(|i| 2.0 * half * i as f64 / many - half);
            let of = |t: &[[f32; 3]; 3]| cut(&cut(&cut(&t.map(|p| p.map(f64::from)), 0, x[0], 1.0), 0, x[1], -1.0), 1, tall, -1.0);
            let places: Vec<[f64; 3]> = open.low.iter().flat_map(of).filter(|p| p[1] > -0.02).collect();
            if places.len() > 2 {
                into.push(self.solid(places.iter().map(|p| self.placed(&p.map(|v| v as f32))), (peak, None), true));
            }
        }
        const EACH: usize = 4;
        let cell = 2.0 * half / SIDE as f64;
        for (i, j) in (0..SIDE / EACH).flat_map(|j| (0..SIDE / EACH).map(move |i| (i * EACH, j * EACH))) {
            let lows = || (0..EACH * EACH).map(|k| f64::from(open.under[(j + k / EACH) * SIDE + i + k % EACH])).filter(|u| *u > tall);
            let low = lows().fold(f64::INFINITY, f64::min);
            if low.is_finite() {
                let ends = [i, i + EACH, j, j + EACH].map(|k| k as f64 * cell - half);
                let corners = [[ends[0], ends[2]], [ends[1], ends[2]], [ends[1], ends[3]], [ends[0], ends[3]]].map(|[x, z]| self.placed(&[x as f32, low as f32, z as f32]));
                let low = corners.iter().map(|p| p[1]).fold(f64::INFINITY, f64::min);
                into.push(self.solid(corners.into_iter(), (peak, Some(low)), true));
            }
        }
    }
}
/// One goes in under what is so high over the ground, m; what he goes in under is met in slices so thick, m.
const PASSES: f64 = 2.1;
const SLICE: f64 = 0.8;
/// What of a polygon lies past a place along one of its axes, on the side told.
fn cut(of: &[[f64; 3]], axis: usize, at: f64, side: f64) -> Vec<[f64; 3]> {
    let mut out = Vec::with_capacity(of.len() + 2);
    for (i, a) in of.iter().enumerate() {
        let b = &of[(i + 1) % of.len()];
        let [u, v] = [a, b].map(|p| (p[axis] - at) * side);
        if u >= 0.0 {
            out.push(*a);
        }
        if (u >= 0.0) != (v >= 0.0) {
            out.push(core::array::from_fn(|k| a[k] + (b[k] - a[k]) * u / (u - v)));
        }
    }
    out
}
/// The highest of the rocks' tops over a place of the chart, m, for one whose feet are at `y`: none of what he is in under; no rock there: minus infinity.
pub fn rocks_top(rocks: &[Arc<RockHere>], [x, y, z]: [f64; 3]) -> f64 {
    rocks.iter().filter(|r| !r.roofs([x, y, z])).fold(f64::NEG_INFINITY, |top, r| top.max(r.top(x, z)))
}
/// A set of points' outline seen from above (Andrew's monotone chain), going one way round.
fn hull_of(mut points: Vec<[f64; 2]>) -> Vec<[f64; 2]> {
    let by = |a: f64, b: f64| a.partial_cmp(&b).unwrap_or(core::cmp::Ordering::Equal);
    points.sort_by(|a, b| by(a[0], b[0]).then(by(a[1], b[1])));
    let turn = |o: [f64; 2], a: [f64; 2], b: [f64; 2]| (a[0] - o[0]) * (b[1] - o[1]) - (a[1] - o[1]) * (b[0] - o[0]);
    let chain = |list: &mut dyn Iterator<Item = [f64; 2]>| {
        let mut out: Vec<[f64; 2]> = Vec::new();
        for p in list {
            while out.len() >= 2 && turn(out[out.len() - 2], out[out.len() - 1], p) <= 0.0 {
                out.pop();
            }
            out.push(p);
        }
        out.pop();
        out
    };
    let mut hull = chain(&mut points.iter().copied());
    hull.extend(chain(&mut points.iter().rev().copied()));
    hull
}
/// Something round (a stump) as whoever walks meets it: a post of eight sides round its middle, so tall none climbs it (today's `roundSolid`: 99 m
/// over the gate's ground).
pub fn round_solid(x: f64, z: f64, r: f64) -> Solid {
    let poly = core::array::from_fn::<f64, 16, _>(|k| {
        let a = (k >> 1) as f64 * core::f64::consts::PI / 4.0;
        if k % 2 == 1 { z + r * sin(a) } else { x + r * cos(a) }
    });
    Solid { poly: Some(Outline::few(poly)), ..Solid::boxed([x - r, x + r], [z - r, z + r], 99.0) }
}
/// The same standing on ground `foot` m high (a stump, a tree's trunk): as tall over it, wherever its ground is (today's posts are 99 m over the gate's
/// ground: on land higher than that, one walked through them); its eight sides round its circle, not in it, so none walks into its bark (by a big
/// trunk's 1.4 m, 11 cm of it).
pub fn round_post(x: f64, z: f64, r: f64, foot: f64) -> Solid {
    let top = foot.max(0.0) + 99.0;
    Solid { top0: top, top1: top, ..round_solid(x, z, round_out(r)) }
}
/// The box round the post `round_post` makes of a circle of `r` m at `x`, `z` (x0, x1, z0, z1): what a post kept is known again by.
pub fn post_around(x: f64, z: f64, r: f64) -> [f64; 4] {
    let r = round_out(r);
    [x - r, x + r, z - r, z + r]
}
/// How far its eight sides' corners are from its middle, for them to go round a circle of `r` m.
fn round_out(r: f64) -> f64 {
    r / cos(core::f64::consts::PI / 8.0)
}
/// What of a gate stops whoever walks, on its own chart (x to its right, z towards who faces it; today's `CameraTrial.tsx` `BUILT`, `SHUT`): the
/// ring's two feet where it goes into the ground, its DHD (where Play in 3D has it: `forms::dhd::told::SPOT`) a post as wide as its base, and, while
/// a wormhole is there but not calm yet (`shut`), its event horizon a wall. So tall none climbs them.
pub fn gate_built(shut: bool, out: &mut Vec<Solid>) {
    let post = |x: f64, z: f64, r: f64| Solid::boxed([x - r, x + r], [z - r, z + r], 99.0);
    let [dx, dz, _] = forms::dhd::told::SPOT;
    out.extend([-2.75, 2.75].map(|x| Solid { x0: x - 0.75, x1: x + 0.75, ..post(x, 0.0, 0.3) }));
    out.push(post(dx, dz, 0.5));
    if shut {
        out.push(Solid::boxed([-2.5, 2.5], [-0.06, 0.06], 99.0));
    }
}
/// What stops one in the place behind the gate's water: none leaves it but by the water. Walls to its sides, and one far enough in never to be met.
pub fn within_built(out: &mut Vec<Solid>) {
    let [side, end] = [2.35, -5.5];
    out.push(Solid::boxed([-side - 1.0, -side], [end - 1.0, -0.2], 99.0));
    out.push(Solid::boxed([side, side + 1.0], [end - 1.0, -0.2], 99.0));
    out.push(Solid::boxed([-side - 1.0, side + 1.0], [end - 1.0, end], 99.0));
}
