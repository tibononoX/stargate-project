//! The puddle jumper kept from its planet's middle, high up, where the chart no longer holds a place true (today's `camera/jumperFly.ts`
//! `flownAloft`): where it is in the land's frame, which turns with the planet, its speed there, its turn, its turning. Each beat it is flown in a
//! frame of its own where it is, level as the land would lie under it, by the same step as near the ground (`ship::flown`), nothing under it but a
//! small moon's own shape; then told from the middle again. And between the two: onto the chart and off it, its orbit as Kepler has it. Pure.
use base::sums::length;

use crate::ship::{Ask, Body, Flight, Near, Q, V3, World, add, cross, dot, flown, matrix_of, out_of, round_up, spun, times, unit};

/// It from its planet's middle: where (m, the land's frame), its speed in that frame, its turn (its own frame to the land's), its turning about
/// its own axes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Aloft {
    pub p: V3,
    pub v: V3,
    pub q: Q,
    pub w: V3,
}
/// Another body about it: where it is in the same frame, its radius, how fast it goes there, m/s.
#[derive(Clone, Copy, Debug)]
pub struct Other {
    pub at: V3,
    pub radius: f64,
    pub v: Option<V3>,
}
/// A body that pulls it: where, and G times its mass.
#[derive(Clone, Copy, Debug)]
pub struct Pull {
    pub at: V3,
    pub mu: f64,
}
/// Where it is, from its world's middle: its pull at its `radius`, the land's frame's turning; its sea, what its air lets it go so high over it,
/// the top of that air, the fastest it goes, how fast it may close on it, what its speed is held against; the other bodies about; what else
/// carries it; how much of its world's pull is its own (the rest a moon's that carries it) and what else pulls; over a small moon, how far its
/// ground is from its middle along a way from there.
pub struct Space<'a> {
    pub gravity: f64,
    pub radius: f64,
    pub spin: V3,
    pub sea: Option<f64>,
    pub air: Option<&'a dyn Fn(f64) -> f64>,
    pub top: Option<f64>,
    pub fastest: Option<f64>,
    pub closes: Option<f64>,
    pub still: Option<V3>,
    pub bodies: &'a [Other],
    pub drift: Option<V3>,
    pub own: Option<f64>,
    pub pulls: &'a [Pull],
    pub shape: Option<&'a dyn Fn(V3) -> f64>,
    /// In orbit mode (`World::coasts`).
    pub coasts: bool,
}
impl Space<'_> {
    /// A world of nothing but its pull, turning so.
    pub fn plain(gravity: f64, radius: f64, spin: V3) -> Space<'static> {
        Space { gravity, radius, spin, sea: None, air: None, top: None, fastest: None, closes: None, still: None, bodies: &[], drift: None, own: None, pulls: &[], shape: None, coasts: false }
    }
}
/// Within so many of its radii of a body, how fast that body goes is counted by its guard; beyond, it is taken as still.
pub const MOVING_NEAR: f64 = 50.0;
/// The most other bodies its guard counts in a beat.
pub const OTHERS: usize = 16;

/// A frame's turn as a quaternion, from its axes (its x, y and z, in the frame it is turned into).
pub fn quat_of([x, y, z]: [V3; 3]) -> Q {
    let t = x[0] + y[1] + z[2];
    if t > 0.0 {
        let s = 2.0 * (1.0 + t).sqrt();
        return unit([s / 4.0, (y[2] - z[1]) / s, (z[0] - x[2]) / s, (x[1] - y[0]) / s]);
    }
    if x[0] > y[1] && x[0] > z[2] {
        let s = 2.0 * (1.0 + x[0] - y[1] - z[2]).sqrt();
        return unit([(y[2] - z[1]) / s, s / 4.0, (y[0] + x[1]) / s, (z[0] + x[2]) / s]);
    }
    if y[1] > z[2] {
        let s = 2.0 * (1.0 + y[1] - x[0] - z[2]).sqrt();
        return unit([(z[0] - x[2]) / s, (y[0] + x[1]) / s, s / 4.0, (z[1] + y[2]) / s]);
    }
    let s = 2.0 * (1.0 + z[2] - x[0] - y[1]).sqrt();
    unit([(x[1] - y[0]) / s, (z[0] + x[2]) / s, (z[1] + y[2]) / s, s / 4.0])
}
fn conj(q: Q) -> Q {
    [q[0], -q[1], -q[2], -q[3]]
}
/// From a frame's own ways to the land's (`f`: its right, up and back, the land's ways), and back.
fn land_way(f: &[V3; 3], v: V3) -> V3 {
    [0, 1, 2].map(|i| f[0][i] * v[0] + f[1][i] * v[1] + f[2][i] * v[2])
}
fn own_way(f: &[V3; 3], v: V3) -> V3 {
    [dot(f[0], v), dot(f[1], v), dot(f[2], v)]
}
/// It on the chart kept from the planet's middle from now on: `up`, the way under it; `frame`, the chart's right, up and back there.
pub fn aloft_of(b: &Body, up: V3, frame: &[V3; 3], radius: f64) -> Aloft {
    let r = radius + b.at[1];
    let k = r / radius;
    Aloft { p: [up[0] * r, up[1] * r, up[2] * r], v: land_way(frame, [b.v[0] * k, b.v[1], b.v[2] * k]), q: unit(times(quat_of(*frame), b.q)), w: b.w }
}
/// And back on the chart, at its place there (`x`, `z`; `frame`, the chart's ways there): the rest of it as it was.
pub fn chart_of(b: &Body, a: &Aloft, [x, z]: [f64; 2], frame: &[V3; 3], radius: f64) -> Body {
    let r = length(a.p);
    let (k, v) = (r / radius, own_way(frame, a.v));
    Body { at: [x, r - radius, z], v: [v[0] / k, v[1], v[2] / k], q: unit(times(conj(quat_of(*frame)), a.q)), w: a.w, ..*b }
}
/// It kept from the planet's middle, `dt` s on (`frame`: the level frame where it is, from the way up there).
pub fn flown_aloft(b: &Body, a: &Aloft, ask: &Ask, world: &Space, frame: &dyn Fn(V3) -> [V3; 3], dt: f64, f: &Flight) -> (Body, Aloft) {
    let r = length(a.p);
    let l = frame([a.p[0] / r, a.p[1] / r, a.p[2] / r]);
    let (ql, y0, mu) = (quat_of(l), r - world.radius, world.gravity * world.radius * world.radius);
    let field = |at: V3, v: V3| {
        let p = add(a.p, land_way(&l, [at[0], at[1] - y0, at[2]]), 1.0);
        let d = length(p);
        let mut pull = add([0.0; 3], p, (-mu * world.own.unwrap_or(1.0)) / (d * d * d));
        for o in world.pulls {
            let off = add(p, o.at, -1.0);
            let e = length(off);
            if e > 0.0 {
                pull = add(pull, off, -o.mu / (e * e * e));
            }
        }
        own_way(&l, add(pull, spun(world.spin, land_way(&l, v), p), 1.0))
    };
    let local = Body { at: [0.0, y0, 0.0], v: own_way(&l, a.v), q: unit(times(conj(ql), a.q)), w: a.w, asleep: false, touching: false, ..*b };
    let sea = world.sea.unwrap_or(0.0);
    let mut bodies = [Near { way: [0.0; 3], height: 0.0, goes: 0.0 }; OTHERS];
    let count = world.bodies.len().min(OTHERS);
    for (near, o) in bodies.iter_mut().zip(world.bodies) {
        let off = add(a.p, o.at, -1.0);
        let d = length(off);
        let out = [off[0] / d, off[1] / d, off[2] / d];
        let goes = o.v.filter(|_| d - o.radius < MOVING_NEAR * o.radius).map_or(0.0, |v| dot(v, out));
        *near = Near { way: own_way(&l, out), height: d - o.radius - b.shape().stands, goes };
    }
    // (Its ground so far aside, as high as it is in its own frame: over its radius, as it stands from its middle there.)
    let shaped = world.shape.map(|shape| {
        move |x: f64, z: f64| {
            let g = shape(land_way(&l, [x, r, z]));
            (g * g - x * x - z * z).max(0.0).sqrt() - world.radius
        }
    });
    let (none, flat) = (|_: f64, _: f64| -1e15, move |_: f64, _: f64| sea);
    let (ground, radio): (&dyn Fn(f64, f64) -> f64, &dyn Fn(f64, f64) -> f64) = match &shaped {
        Some(g) => (g, g),
        None => (&none, &flat),
    };
    let (drift, still) = (world.drift.map(|d| own_way(&l, d)), world.still.map(|s| own_way(&l, s)));
    let near = World { gravity: world.gravity, ground, radio: Some(radio), stands: None, sea: world.sea, air: world.air, top: world.top, fastest: world.fastest, closes: world.closes, drift, still, bodies: &bodies[..count], field: Some(&field), coasts: world.coasts };
    let next = flown(&local, ask, &near, dt, f);
    let aloft = Aloft { p: add(a.p, land_way(&l, [next.at[0], next.at[1] - y0, next.at[2]]), 1.0), v: land_way(&l, next.v), q: unit(times(ql, next.q)), w: next.w };
    (next, aloft)
}
/// Its orbit as Kepler has it, round a planet of `gravity` at its `radius` (`p` from its middle; `v` as the stars see it): how high it goes and
/// how low over that radius, m (its highest none, falling off for good).
pub fn apses_of(p: V3, v: V3, gravity: f64, radius: f64) -> [f64; 2] {
    let (mu, r) = (gravity * radius * radius, length(p));
    let (energy, h) = (dot(v, v) / 2.0 - mu / r, length(cross(p, v)));
    let e = (1.0 + (2.0 * energy * h * h) / (mu * mu)).max(0.0).sqrt();
    if energy >= 0.0 {
        return [f64::INFINITY, (h * h) / mu / (1.0 + e) - radius];
    }
    let axis = -mu / (2.0 * energy);
    [axis * (1.0 + e) - radius, axis * (1.0 - e) - radius]
}
/// It where the chart has moved it (its new place, a heading turned by `turn`): nothing of it on the planet moves.
pub fn carried(b: &Body, [x, z]: [f64; 2], turn: f64) -> Body {
    let q = round_up(-turn);
    Body { at: [x, b.at[1], z], q: unit(times(q, b.q)), v: out_of(&matrix_of(q), b.v), ..*b }
}
