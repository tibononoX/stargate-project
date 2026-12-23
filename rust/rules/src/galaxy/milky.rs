//! The Milky Way's light along each way from a place: its stars' summed out past its edge, dimmed by the dust before them.
use base::sums::{cos, exp, length, pow, sin};
use std::f64::consts::PI;

use super::Galaxy;
use super::stars::{DUST_HEIGHT, DUST_PER_LY, shifted};
use crate::light::V3;

/// So many longitudes (and the first again), so many latitudes from the south, in the galaxy's ways.
pub const MILKY: [usize; 2] = [128, 64];
/// Its light as its picture keeps it: log2 of its share of the Earth's brightest, from so low to so high.
pub const MILKY_LOG: [f64; 2] = [-14.0, 8.0];
/// The brightest from the Earth's place.
const MILKY_EARTH: f64 = 322.2;
/// Light years; each step farther than the last.
const REACH: f64 = 90_000.0;
const STEPS: u32 = 72;
const REDDENS: V3 = [0.75, 1.0, 1.3];
const DISC_LIGHT: V3 = [1.0, 0.97, 0.93];
const BULGE_LIGHT: V3 = [1.0, 0.88, 0.72];

fn bulge_share(x: f64, y: f64) -> f64 {
    let r = length([x, y]);
    let b = 2.2 * exp(-pow(r / 3600.0, 2.0));
    b / (b + exp(-r / 11_000.0))
}
/// A smooth noise of the galaxy's own, 0 to 1.
fn cloud(p: V3) -> f64 {
    let c = p.map(|v| v.floor());
    let [u, v, w] = core::array::from_fn(|k| {
        let t = p[k] - c[k];
        t * t * (3.0 - 2.0 * t)
    });
    let at = |a: i32, b: i32, d: i32| {
        let mix = |v: f64, by: i32, on: u32| (v as i32).wrapping_add(by).wrapping_mul(on as i32);
        let mut h = mix(c[0], a, 0x27d4_eb2d) ^ mix(c[1], b, 0x1656_67b1) ^ mix(c[2], d, 0x9e37_79b1);
        h = (h ^ shifted(h, 15)).wrapping_mul(0x2c1b_3c6d);
        h ^= shifted(h, 13);
        f64::from(h as u32) / 4_294_967_296.0
    };
    let lerp = |a: f64, b: f64, t: f64| a + (b - a) * t;
    let level = |d: i32| lerp(lerp(at(0, 0, d), at(1, 0, d), u), lerp(at(0, 1, d), at(1, 1, d), u), v);
    lerp(level(0), level(1), w)
}
/// How thick the dust is, a share of its plane's mean: in clouds.
fn dust_at([x, y, z]: V3) -> f64 {
    let c = 0.65 * cloud([x, y, z].map(|v| v / 600.0)) + 0.35 * cloud([x / 150.0 + 17.0, y / 150.0 + 31.0, z / 150.0 + 7.0]);
    exp(-z.abs() / DUST_HEIGHT) * (2.2 * c - 0.45).max(0.0)
}
/// By colour, a share of the Earth's brightest; a row a latitude.
pub fn milky_from(galaxy: &Galaxy, place: V3) -> Vec<[f32; 3]> {
    let [wide, high] = MILKY;
    let ratio = pow(REACH, 1.0 / f64::from(STEPS));
    let ends: Vec<f64> = core::iter::once(0.0).chain((1..=STEPS).map(|k| pow(ratio, f64::from(k)))).collect();
    let mut out = Vec::with_capacity((wide + 1) * high);
    for b in 0..high {
        let lat = ((b as f64 + 0.5) / high as f64 - 0.5) * PI;
        for a in 0..wide {
            let lon = ((a as f64 + 0.5) / wide as f64 - 0.5) * 2.0 * PI;
            let way = [cos(lat) * cos(lon), cos(lat) * sin(lon), sin(lat)];
            let (mut sum, mut tau) = ([0.0; 3], 0.0);
            for s in ends.windows(2) {
                let (at, ds) = (0.5 * (s[0] + s[1]), s[1] - s[0]);
                let p: V3 = core::array::from_fn(|k| place[k] + way[k] * at);
                let (light, warm) = (galaxy.stars_at(p) * ds, bulge_share(p[0], p[1]));
                for c in 0..3 {
                    sum[c] += light * (DISC_LIGHT[c] + (BULGE_LIGHT[c] - DISC_LIGHT[c]) * warm) * exp(-tau * REDDENS[c] * 0.921);
                }
                tau += DUST_PER_LY * dust_at(p) * ds;
            }
            out.push(sum.map(|v| (v / MILKY_EARTH) as f32));
        }
        out.push(out[b * (wide + 1)]);
    }
    out
}
