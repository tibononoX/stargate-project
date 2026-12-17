//! What the whole sky sends down to level ground, per unit of its star's light: scattered once by its air's parts, and many times.
use base::sums::{acos, cos, exp, pow, sin};
use std::f64::consts::PI;

use super::air::{AirLayers, densities, far, high_of, sun_left, sun_of, takes_at, way_out};
use super::{V3, each};

/// The table's columns, by the sine of the star's height; its rows, by height.
pub const SKY_LIGHT: [usize; 2] = [64, 16];
pub fn sky_light_sun(column: usize) -> f64 {
    sun_of(column as f64 / (SKY_LIGHT[0] - 1) as f64)
}
pub fn sky_light_high(row: usize, top: f64) -> f64 {
    high_of(row as f64 / (SKY_LIGHT[1] - 1) as f64, top)
}
/// The table as a card made it, or `sky_light_at` at each place, read between them.
#[derive(Clone, Debug)]
pub struct SkyLight {
    pub values: Vec<V3>,
    pub top: f64,
}
impl SkyLight {
    /// So high, its star's height's sine `sun`.
    pub fn on(&self, high: f64, sun: f64) -> V3 {
        let [wide, tall] = SKY_LIGHT;
        let side = if sun == 0.0 { 0.0 } else { sun.signum() };
        let x = (0.5 + 0.5 * side * sun.abs().min(1.0).sqrt()) * (wide - 1) as f64;
        let y = (high / self.top).max(0.0).min(1.0).sqrt() * (tall - 1) as f64;
        let (i, j) = ((x.floor() as usize).min(wide - 2), (y.floor() as usize).min(tall - 2));
        let (fx, fy) = (x - i as f64, y - j as f64);
        let v = |ii: usize, jj: usize, c: usize| self.values[jj * wide + ii][c];
        each(|c| (v(i, j, c) * (1.0 - fx) + v(i + 1, j, c) * fx) * (1.0 - fy) + (v(i, j + 1, c) * (1.0 - fx) + v(i + 1, j + 1, c) * fx) * fy)
    }
}

fn phase_r(c: f64) -> f64 {
    0.0596831 * (1.0 + c * c)
}
fn phase_cs(g: f64, c: f64) -> f64 {
    (0.1193662 * (1.0 - g * g) * (1.0 + c * c)) / ((2.0 + g * g) * pow(1e-4f64.max(1.0 + g * g - 2.0 * g * c), 1.5))
}
fn within(x: f64) -> f64 {
    if x < 1e-3 { 1.0 - 0.5 * x } else { (1.0 - exp(-x)) / x }
}
fn sphere(n: usize) -> Vec<V3> {
    let way = |i: usize, j: usize| {
        let (th, ph) = ((2.0 * PI * (i as f64 + 0.5)) / n as f64, acos(1.0 - (2.0 * (j as f64 + 0.5)) / n as f64));
        [sin(ph) * cos(th), cos(ph), sin(ph) * sin(th)]
    };
    (0..n * n).map(|k| way(k / n, k % n)).collect()
}

/// The light scattered many times, per unit of scattering: by the star's height's sine, from -1 to 1, and the height.
#[derive(Clone, Debug)]
pub struct Many {
    size: usize,
    pub values: Vec<V3>,
    top: f64,
}
/// How many a side; how many ways round a place, squared; how many steps along each.
const MANY: [usize; 3] = [8, 6, 12];
impl Many {
    pub fn at(&self, high: f64, sun: f64) -> V3 {
        let last = (self.size - 1) as f64;
        let x = (((sun + 1.0) / 2.0) * last).max(0.0).min(last);
        let y = ((high / self.top) * last).max(0.0).min(last);
        let (i, j) = ((x.floor() as usize).min(self.size - 2), (y.floor() as usize).min(self.size - 2));
        let (fx, fy) = (x - i as f64, y - j as f64);
        let v = |ii: usize, jj: usize, c: usize| self.values[jj * self.size + ii][c];
        each(|c| (v(i, j, c) * (1.0 - fx) + v(i + 1, j, c) * fx) * (1.0 - fy) + (v(i, j + 1, c) * (1.0 - fx) + v(i + 1, j + 1, c) * fx) * fy)
    }
}
pub fn many_table(a: &AirLayers) -> Many {
    let size = MANY[0];
    let dirs = sphere(MANY[1]);
    let values = (0..size * size)
        .map(|k| many_value(a, &dirs, -1.0 + (2.0 * (k % size) as f64) / (size - 1) as f64, 1e-7f64.max(((k / size) as f64 / (size - 1) as f64) * a.top)))
        .collect();
    Many { size, values, top: a.top }
}
fn many_value(a: &AirLayers, dirs: &[V3], mu: f64, high: f64) -> V3 {
    let sun = [(1.0 - mu * mu).max(0.0).sqrt(), mu, 0.0];
    let (mut second, mut back) = ([0.0; 3], [0.0; 3]);
    for d in dirs {
        let (end, ground) = way_out([0.0, 1.0 + high, 0.0], *d, a.top);
        let dt = end / MANY[2] as f64;
        let (mut thr, mut light, mut sends) = ([1.0; 3], [0.0; 3], [0.0; 3]);
        for k in 0..MANY[2] {
            let t = k as f64 + 0.5;
            let p = [d[0] * t * dt, 1.0 + high + d[1] * t * dt, d[2] * t * dt];
            let r = far(p);
            let h = (r - 1.0).max(0.0);
            let n = densities(a, h);
            let ext = takes_at(a, n);
            let left = sun_left(a, h, (p[0] * sun[0] + p[1] * sun[1]) / r);
            for c in 0..3 {
                let scatter = a.gas_scatters[c] * n[0] + a.dust_scatters[c] * n[1] + a.haze_scatters[c] * n[2];
                let w = within(ext[c] * dt) * dt;
                light[c] += thr[c] * left[c] * scatter * 0.0795775 * w;
                sends[c] += thr[c] * scatter * w;
                thr[c] *= exp(-ext[c] * dt);
            }
        }
        if ground {
            let g = [d[0] * end, 1.0 + high + d[1] * end, d[2] * end];
            let lit = (g[0] * sun[0] + g[1] * sun[1]) / far(g);
            let left = sun_left(a, 0.0, lit);
            for c in 0..3 {
                light[c] += (thr[c] * left[c] * lit.max(0.0) * 0.25) / PI;
            }
        }
        for c in 0..3 {
            second[c] += light[c] / dirs.len() as f64;
            back[c] += sends[c] / dirs.len() as f64;
        }
    }
    each(|c| second[c] / (1.0 - back[c].min(0.95)))
}

/// On level ground so high, its star's height's sine `sun`: coarser than a card's table.
pub fn sky_light_at(a: &AirLayers, high: f64, sun: f64, many: &Many) -> V3 {
    const WAYS: usize = 6;
    const STEPS: u32 = 12;
    let up = [(1.0 - sun * sun).max(0.0).sqrt(), sun];
    let from = [up[0] * (1.0 + high), up[1] * (1.0 + high), 0.0];
    let e1 = [sun, -up[0]];
    let mut sum = [0.0; 3];
    for k in 0..WAYS * WAYS {
        let (u1, ph) = (((k / WAYS) as f64 + 0.5) / WAYS as f64, (2.0 * PI * ((k % WAYS) as f64 + 0.5)) / WAYS as f64);
        let (cz, s) = ((1.0 - u1).sqrt(), u1.sqrt());
        let d = [up[0] * cz + s * cos(ph) * e1[0], up[1] * cz + s * cos(ph) * e1[1], s * sin(ph)];
        let (end, _) = way_out(from, d, a.top);
        if end <= 0.0 {
            continue;
        }
        let (mut thr, mut before, c) = ([1.0; 3], 0.0, d[1]);
        for k in 0..STEPS {
            let to = pow(f64::from(k + 1) / f64::from(STEPS), 1.7);
            let (dt, t) = ((to - before) * end, ((before + to) / 2.0) * end);
            before = to;
            let p = [from[0] + d[0] * t, from[1] + d[1] * t, from[2] + d[2] * t];
            let r = far(p);
            let h = (r - 1.0).max(0.0);
            let n = densities(a, h);
            let (ext, there) = (takes_at(a, n), p[1] / r);
            let (left, m) = (sun_left(a, h, there), many.at(h, there));
            for ch in 0..3 {
                let (sg, sd, sh) = (a.gas_scatters[ch] * n[0], a.dust_scatters[ch] * n[1], a.haze_scatters[ch] * n[2]);
                let sent = left[ch] * (sg * phase_r(c) + sd * phase_cs(a.dust_g[ch], c) + sh * phase_cs(a.haze_g, c)) + m[ch] * (sg + sd + sh);
                sum[ch] += thr[ch] * sent * within(ext[ch] * dt) * dt;
                thr[ch] *= exp(-ext[ch] * dt);
            }
        }
    }
    sum.map(|v| (v * PI) / (WAYS * WAYS) as f64)
}
