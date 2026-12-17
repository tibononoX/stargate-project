//! The galaxy's own stars seen from a place in it: the same for every world, each as bright as it is from there. Space is cut in cubes, each one's stars from a
//! seed of its own.
use base::sums::{atan, cos, exp, log, log10, power, round, sin, sqrt};
use std::f64::consts::PI;

use super::{Galaxy, TEN_PC};
use crate::light::V3;
use base::sums::length;

/// `way`: in the galaxy's axes; `mag`: as it looks; K; light years.
#[derive(Clone, Copy, Debug)]
pub struct GalaxyStar {
    pub way: V3,
    pub mag: f64,
    pub temperature: f64,
    pub far: f64,
}
/// Its absolute magnitude, and how much that spreads; K; its share of all stars; the disc's thin middle it keeps to, light years (0: as all).
struct Kind(f64, f64, f64, f64, f64);
/// O, B, A, F, G, K, M, giants, supergiants.
const KINDS: [Kind; 9] = [
    Kind(-4.5, 1.0, 38_000.0, 3e-7, 150.0),
    Kind(-1.2, 1.1, 16_000.0, 1.2e-3, 150.0),
    Kind(1.4, 0.6, 8800.0, 6e-3, 300.0),
    Kind(3.3, 0.6, 6600.0, 0.03, 0.0),
    Kind(4.9, 0.6, 5600.0, 0.076, 0.0),
    Kind(6.6, 1.0, 4400.0, 0.12, 0.0),
    Kind(11.5, 2.0, 3200.0, 0.76, 0.0),
    Kind(0.6, 0.9, 4600.0, 4e-3, 0.0),
    Kind(-6.0, 1.2, 9000.0, 1e-6, 150.0),
];
const SUPERGIANT: usize = 8;
const NEAR_SUN: f64 = 1.5;
/// The faintest the sky draws, and the brightest its cells tell.
pub const FAINTEST: f64 = 7.5;
pub const BRIGHTEST: f64 = -2.0;
const REACH_MOST: f64 = 16_000.0;
/// The disc's dust: magnitudes a light year in its plane, and how fast it thins out of it.
pub(super) const DUST_PER_LY: f64 = 0.00055;
pub(super) const DUST_HEIGHT: f64 = 350.0;

pub fn dust_between(a: V3, b: V3) -> f64 {
    let far = length([b[0] - a[0], b[1] - a[1], b[2] - a[2]]);
    let (z0, z1, h) = (a[2], b[2], DUST_HEIGHT);
    let layer = |z: f64| if z == 0.0 { 0.0 } else { z.signum() * (1.0 - exp(-z.abs() / h)) * h };
    let mean = if (z1 - z0).abs() < 1e-6 { exp(-z0.abs() / h) } else { (layer(z1) - layer(z0)).abs() / (z1 - z0).abs() };
    DUST_PER_LY * far * mean
}

/// A cube's own numbers, by its place and the kind.
pub(super) struct Own(i32);
impl Own {
    pub(super) fn of(i: i32, j: i32, k: i32, kind: i32) -> Own {
        let mix = |v: i32, by: u32| v.wrapping_mul(by as i32);
        let s = mix(i, 0x27d4_eb2d) ^ mix(j, 0x1656_67b1) ^ mix(k, 0x9e37_79b1) ^ mix(kind + 1, 0x85eb_ca77);
        Own(mix(s ^ shifted(s, 15), 0x2c1b_3c6d))
    }
    pub(super) fn share(&mut self) -> f64 {
        self.0 = self.0.wrapping_add(0x6d2b_79f5);
        let s = self.0;
        let mut t = (s ^ shifted(s, 15)).wrapping_mul(1 | s);
        t = t.wrapping_add((t ^ shifted(t, 7)).wrapping_mul(61 | t)) ^ t;
        f64::from((t ^ shifted(t, 14)) as u32) / 4_294_967_296.0
    }
    fn gauss(&mut self) -> f64 {
        let far = sqrt(-2.0 * log(self.share().max(1e-12)));
        far * cos(2.0 * PI * self.share())
    }
    fn poisson(&mut self, mean: f64) -> u32 {
        if mean > 30.0 {
            return round(mean + sqrt(mean) * self.gauss()).max(0.0) as u32;
        }
        let l = exp(-mean);
        let (mut n, mut p) = (0, self.share());
        while p > l {
            n += 1;
            p *= self.share();
        }
        n
    }
}
pub(super) fn shifted(v: i32, by: u32) -> i32 {
    ((v as u32) >> by) as i32
}

/// Those brighter than `FAINTEST`, light years.
pub fn stars_from(galaxy: &Galaxy, place: V3) -> Vec<GalaxyStar> {
    let mut out = Vec::new();
    for (n, kind) in KINDS.iter().enumerate() {
        let reach = REACH_MOST.min(TEN_PC * power(10.0, (FAINTEST - (kind.0 - 2.5 * kind.1)) / 5.0));
        let cube = (reach / 16.0).max(4.0);
        let many = (reach / cube).ceil() as i32;
        let c = place.map(|v| (v / cube).floor() as i32);
        let side = |at: i32| at - many..=at + many;
        for (i, j, l) in side(c[0]).flat_map(|i| side(c[1]).flat_map(move |j| side(c[2]).map(move |l| (i, j, l)))) {
            let corner = [i, j, l].map(f64::from);
            let mid = corner.map(|v| (v + 0.5) * cube);
            if length([mid[0] - place[0], mid[1] - place[1], mid[2] - place[2]]) - 0.87 * cube > reach {
                continue;
            }
            let kept = if kind.4 > 0.0 { exp(-mid[2].abs() / kind.4) } else { 1.0 };
            let mean = galaxy.stars_at(mid) * kind.3 * NEAR_SUN * power(cube, 3.0) * kept;
            if mean > 1e-7 {
                of_a_cube(&mut out, (n, kind), place, (corner, cube, reach), &mut Own::of(i, j, l, n as i32), mean);
            }
        }
    }
    out
}
fn of_a_cube(out: &mut Vec<GalaxyStar>, (n, kind): (usize, &Kind), place: V3, (corner, cube, reach): (V3, f64, f64), r: &mut Own, mean: f64) {
    for _ in 0..r.poisson(mean) {
        let at = corner.map(|v| (v + r.share()) * cube);
        let abs = kind.0 + kind.1 * r.gauss();
        let temperature = kind.2 * exp((if n == SUPERGIANT { 0.6 } else { 0.08 }) * r.gauss());
        let to = [at[0] - place[0], at[1] - place[1], at[2] - place[2]];
        let far = length(to);
        // (Within a light year there is the system's own.)
        if far < 1.0 || far > reach {
            continue;
        }
        let mag = abs + 5.0 * log10(far / TEN_PC) + dust_between(place, at);
        if mag <= FAINTEST {
            out.push(GalaxyStar { way: to.map(|v| v / far), mag, temperature, far });
        }
    }
}
/// One sun, by its luminosity (the Sun's 1).
pub fn sun_seen(place: V3, at: V3, luminosity: f64, temperature: f64) -> Option<GalaxyStar> {
    let to = [at[0] - place[0], at[1] - place[1], at[2] - place[2]];
    let far = length(to);
    let mag = 4.83 - 2.5 * log10(luminosity.max(1e-9)) + 5.0 * log10(far / TEN_PC) + dust_between(place, at);
    (far >= 1.0 && mag <= FAINTEST).then(|| GalaxyStar { way: to.map(|v| v / far), mag, temperature, far })
}

/// The galaxy's ways turned into a system's, by columns: any way at all, by its seed.
pub fn galaxy_turn(seed: u32) -> [f64; 9] {
    let mut r = Own::of(seed as i32, 7, 11, 13);
    let [u1, u2, u3] = core::array::from_fn(|_| r.share());
    let (a, b) = (sqrt(1.0 - u1), sqrt(u1));
    let (x, y, z, w) = (a * sin(2.0 * PI * u2), a * cos(2.0 * PI * u2), b * sin(2.0 * PI * u3), b * cos(2.0 * PI * u3));
    [
        1.0 - 2.0 * (y * y + z * z),
        2.0 * (x * y + w * z),
        2.0 * (x * z - w * y),
        2.0 * (x * y - w * z),
        1.0 - 2.0 * (x * x + z * z),
        2.0 * (y * z + w * x),
        2.0 * (x * z + w * y),
        2.0 * (y * z - w * x),
        1.0 - 2.0 * (x * x + y * y),
    ]
}
pub fn turned(turn: &[f64; 9], v: V3) -> V3 {
    core::array::from_fn(|r| turn[r] * v[0] + turn[3 + r] * v[1] + turn[6 + r] * v[2])
}

/// How many a side of each of a cube's six faces.
pub const STAR_CELLS: usize = 180;
/// A way's: its face, its column, its row; where in it.
fn cell_of(s: V3) -> (usize, [usize; 2], [f64; 2]) {
    let a = s.map(f64::abs);
    let side = |v: f64| usize::from(v <= 0.0);
    let (face, f) = if a[0] >= a[1] && a[0] >= a[2] {
        (side(s[0]), [s[1], s[2], a[0]])
    } else if a[1] >= a[2] {
        (2 + side(s[1]), [s[2], s[0], a[1]])
    } else {
        (4 + side(s[2]), [s[0], s[1], a[2]])
    };
    let on = |v: f64| (atan(v / f[2]) * (4.0 / PI) * 0.5 + 0.5) * STAR_CELLS as f64;
    let g = [on(f[0]), on(f[1])];
    let cell = g.map(|v| (v.floor() as usize).min(STAR_CELLS - 1));
    (face, cell, [g[0] - cell[0] as f64, g[1] - cell[1] as f64])
}
/// The hottest 0, bluish, to the coolest 1, orange.
fn hue_of(temperature: f64) -> f64 {
    (log(30_000.0 / temperature) / log(30_000.0 / 2800.0)).max(0.0).min(1.0)
}
/// The sky's cells, rows of the six faces side by side, the brightest star of each: where in it, its magnitude, its colour (0: none there), a byte each.
pub fn star_cells(stars: impl Iterator<Item = GalaxyStar>) -> Vec<u8> {
    let mut out = vec![0; 6 * STAR_CELLS * STAR_CELLS * 4];
    let mut kept = vec![f32::INFINITY; 6 * STAR_CELLS * STAR_CELLS];
    let byte = |v: f64| round(v.max(0.0).min(1.0) * 255.0) as u8;
    for s in stars {
        let (face, [x, y], d) = cell_of(s.way);
        let at = y * 6 * STAR_CELLS + face * STAR_CELLS + x;
        if s.mag < f64::from(kept[at]) {
            kept[at] = s.mag as f32;
            let [dx, dy] = d.map(|v| byte((v.max(0.2).min(0.8) - 0.2) / 0.6));
            out[at * 4..at * 4 + 4].copy_from_slice(&[dx, dy, byte((s.mag - BRIGHTEST) / (FAINTEST - BRIGHTEST)), 1 + round(hue_of(s.temperature) * 254.0) as u8]);
        }
    }
    out
}
