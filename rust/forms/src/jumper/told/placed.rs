//! Where the jumper stands in a world and what that makes of places and ways (today's `ships/glShip.ts` `Parked`, `turnOf`, `parkedMatrix`,
//! `intoShip`, `outOfShip`, `times`); its picture from the sun (`steadyWay`, `sunView`, `lightable`); the glows drawn over it (`glowAt`).
use super::super::V3;
use super::super::engine::lights;
use super::super::hull::Jumper;
use super::super::hull::measures::headlight;
use super::super::mesh::mat;
use super::super::pods::Place;
use super::super::ramp::{LONG, hinge, rear_surface};
use super::super::relief::least;
use super::super::shape::{SHAPE, ends};
use super::super::trig::{cos, sin};
use base::sums::{length, round};

/// Where it stands on the chart (the place under its own frame's foot) and its turn: its own x, y and z on the chart, column by column.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Parked {
    pub at: V3,
    pub turn: [f64; 9],
}
/// Its turn on the ground: so far about the upright (radians: 0 its nose along +z, π along -z). In flight its whole turn is given instead.
pub fn turn_of(yaw: f64) -> [f64; 9] {
    [cos(yaw), 0.0, -sin(yaw), 0.0, 1.0, 0.0, sin(yaw), 0.0, cos(yaw)]
}
/// Its own frame to the chart's (column by column).
pub fn parked_matrix(p: &Parked) -> [f64; 16] {
    let r = p.turn;
    [r[0], r[1], r[2], 0.0, r[3], r[4], r[5], 0.0, r[6], r[7], r[8], 0.0, p.at[0], p.at[1], p.at[2], 1.0]
}
/// A place on the chart in its own frame; a way (`way`: no place) the same.
pub fn into_ship(p: &Parked, q: V3, way: bool) -> V3 {
    let r = p.turn;
    let [dx, dy, dz] = if way { q } else { [q[0] - p.at[0], q[1] - p.at[1], q[2] - p.at[2]] };
    [r[0] * dx + r[1] * dy + r[2] * dz, r[3] * dx + r[4] * dy + r[5] * dz, r[6] * dx + r[7] * dy + r[8] * dz]
}
/// A place in its own frame on the chart.
pub fn out_of_ship(p: &Parked, q: V3) -> V3 {
    let r = p.turn;
    [p.at[0] + r[0] * q[0] + r[3] * q[1] + r[6] * q[2], p.at[1] + r[1] * q[0] + r[4] * q[1] + r[7] * q[2], p.at[2] + r[2] * q[0] + r[5] * q[1] + r[8] * q[2]]
}
/// a times b, 4 by 4, column by column: summed in 64 bits, kept in 32.
pub fn times(a: &[f64; 16], b: &[f64; 16]) -> [f32; 16] {
    std::array::from_fn(|k| (0..4).fold(0.0, |m, i| m + a[i * 4 + (k % 4)] * b[(k / 4) * 4 + i]) as f32)
}
/// A part's place, as the shader takes it.
pub fn matrix(&Place { x, y, z, at }: &Place) -> [f32; 16] {
    [x[0], x[1], x[2], 0.0, y[0], y[1], y[2], 0.0, z[0], z[1], z[2], 0.0, at[0], at[1], at[2], 1.0].map(|v| v as f32)
}
/// A part moved so far, not turned.
pub fn moved(at: V3) -> [f32; 16] {
    matrix(&Place { x: [1.0, 0.0, 0.0], y: [0.0, 1.0, 0.0], z: [0.0, 0.0, 1.0], at })
}

/// The side of its picture from the sun, px (a depth of 24 bits: LINEAR, held at its edges, read by comparing, LEQUAL); how steep a face must
/// be to the light before it shades itself, and the step the sun's way is rounded to (today's `SUN_SHADOW`).
pub const SUN_PX: usize = 2048;
pub const SUN_SLOPE: f64 = 0.012;
pub const SUN_STEP: f64 = 1e-3;
/// The sun's way, each part rounded to `SUN_STEP` and made a unit again.
pub fn steady_way(way: V3) -> V3 {
    let r = way.map(|v| round(v / SUN_STEP) * SUN_STEP);
    let l = length(r);
    let l = if l == 0.0 { 1.0 } else { l };
    [r[0] / l, r[1] / l, r[2] / l]
}
/// What the sun can light of it but its skin, from one corner to the other: its cabin, and its ramp's inner side once that is turned down so far.
pub fn lightable(turn: f64) -> [V3; 2] {
    let rear = rear_surface(&SHAPE);
    let (top, foot) = (rear.at(0.0, LONG, 0.0), rear.at(0.0, 0.0, 0.0));
    let up = [top[0] - foot[0], top[1] - foot[1], top[2] - foot[2]];
    let (c, s, h) = (cos(turn), sin(turn), hinge());
    let end = [h[0] + up[1] * c + up[2] * s, h[1] + up[2] * c - up[1] * s];
    if turn > 0.0 { [[-1.3, least([0.1, end[0] - 0.15]), least([-3.8, end[1] - 0.2])], [1.3, 2.5, 3.4]] } else { [[-1.3, 0.1, -3.8], [1.3, 2.5, 3.4]] }
}
/// What puts a place of the hull on the picture drawn from the sun: straight along its light, as wide and as high as what it can light inside,
/// as deep as the sphere that holds the ship.
pub fn sun_view(sun: V3, ship: &Jumper, turn: f64) -> [f32; 16] {
    let (c, r) = (ship.centre, ship.radius * 1.01);
    let flat = length([sun[0], sun[2]]);
    let right = if flat > 1e-3 { [sun[2] / flat, 0.0, -sun[0] / flat] } else { [1.0, 0.0, 0.0] };
    let up = [sun[1] * right[2] - sun[2] * right[1], sun[2] * right[0] - sun[0] * right[2], sun[0] * right[1] - sun[1] * right[0]];
    let rows = [right, up, [-sun[0], -sun[1], -sun[2]]];
    let corners = ship.lightable.unwrap_or_else(|| lightable(turn));
    let mut m = [0.0f32; 16];
    for (i, row) in rows.iter().enumerate() {
        let reach = |far: bool| (0..3).fold(0.0, |s, k| s + row[k] * corners[usize::from((row[k] > 0.0) == far)][k]);
        let (lo, hi) = (reach(false), reach(true));
        let (mid, half) = if i < 2 { ((lo + hi) / 2.0, (hi - lo) / 2.0) } else { ((0..3).fold(0.0, |s, k| s + row[k] * c[k]), r) };
        for k in 0..3 {
            m[k * 4 + i] = (row[k] / half) as f32;
        }
        m[12 + i] = (-mid / half) as f32;
    }
    m[15] = 1.0;
    m
}

/// A nozzle's glow, round its light: a picture so wide and so high either way (m), facing aft; the headlight's, a little out of its slot.
pub const GLOW: [f64; 2] = [0.5, 0.72];
pub const HEAD_GLOW: [f64; 2] = [1.0, 0.3];
/// A glow's square, two triangles, as the hull's corners are: its middle, the way it faces, white, which corner, its size, its material.
pub fn glow_at(at: V3, way: V3, size: [f64; 2], material: f64) -> Vec<f32> {
    let corners = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]];
    let all = corners.iter().flat_map(|c| [at[0], at[1], at[2], way[0], way[1], way[2], 1.0, 1.0, 1.0, c[0], c[1], size[0], size[1], material, 0.0, 0.0]);
    all.map(|v| v as f32).collect()
}
/// The nozzles' glows, shut: port's engine and its half, then starboard's (`Part::Glow`).
pub fn glows() -> [Vec<f32>; 4] {
    let l = lights();
    [(1.0, l[0]), (1.0, l[1]), (-1.0, l[0]), (-1.0, l[1])].map(|(side, at)| glow_at([side * at[0], at[1], at[2]], [0.0, 0.0, -1.0], GLOW, mat::ENGINE))
}
/// The headlight's glow.
pub fn head_glow() -> Vec<f32> {
    let (ahead, h) = (ends(&SHAPE).face_out, headlight());
    glow_at([h.at[0] + ahead[0] * 0.04, h.at[1] + ahead[1] * 0.04, h.at[2] + ahead[2] * 0.04], ahead, HEAD_GLOW, mat::HEAD)
}
