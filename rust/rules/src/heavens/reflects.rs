//! What a body's ground and its air reflect, how its light goes with its phase, what hides what.
use base::sums::{acos, cos, exp, length, pow, sin};
use std::f64::consts::PI;

use crate::clamp;
use crate::light::air::AirLayers;
use crate::light::{V3, each};
use crate::moons::MoonSurface;
use crate::vec3::{add3, cross3, dot3, scale3, sub3, unit3};

/// How much fainter as it goes from full: magnitudes a degree, and times the degrees to the fourth.
pub type PhaseLaw = [f64; 2];
pub const MOON_LAW: PhaseLaw = [0.026, 4e-9];
/// Beside its full.
pub fn moon_phase(alpha: f64, law: PhaseLaw) -> f64 {
    let deg = (alpha.max(0.0).min(PI) * 180.0) / PI;
    pow(10.0, -0.4 * (law[0] * deg + law[1] * pow(deg, 4.0)))
}
/// What the Moon is drawn by, for its 0.12 as measured.
const MOON_ALBEDO: f64 = 0.15;
const fn measured(surface: MoonSurface) -> (f64, PhaseLaw) {
    match surface {
        MoonSurface::Rock => (0.12, MOON_LAW),
        MoonSurface::Dark => (0.075, MOON_LAW),
        MoonSurface::Ice => (0.56, [0.0162, 8e-9]),
        MoonSurface::Sulphur => (0.62, [0.0208, 6.1e-9]),
        MoonSurface::Haze => (0.22, MOON_LAW),
    }
}
pub fn albedo_of(surface: MoonSurface) -> f64 {
    (MOON_ALBEDO * measured(surface).0) / measured(MoonSurface::Rock).0
}
pub fn law_of(surface: MoonSurface) -> PhaseLaw {
    measured(surface).1
}
/// A Lambert ball's, beside its full.
pub fn lambert_phase(beta: f64) -> f64 {
    let b = beta.max(0.0).min(PI);
    (sin(b) + (PI - b) * cos(b)) / PI
}
/// The angle between two ways.
pub fn apart(a: V3, b: V3) -> f64 {
    acos(clamp(dot3(a, b), -1.0, 1.0))
}
/// A planet's light on its moon, a share of its star's for each share it reflects. `moon`: from its middle, m.
pub fn planetshine(moon: V3, sun: V3, radius: f64) -> f64 {
    let far = length(moon);
    let beta = acos(clamp((moon[0] * sun[0] + moon[1] * sun[1] + moon[2] * sun[2]) / far, -1.0, 1.0));
    (2.0 / 3.0) * lambert_phase(beta) * pow(radius / far, 2.0)
}

/// Open sea, ice; a planet's clouds: how thick, how far forward their drops send light.
pub const SEA_REFLECTS: f64 = 0.06;
pub const ICE_REFLECTS: f64 = 0.8;
pub const CLOUD_DEPTH: f64 = 3.7;
pub const CLOUD_G: f64 = 0.85;
/// What is over a planet's ground: its air, its clouds' share of its face, how thick they are.
#[derive(Clone, Copy, Debug)]
pub struct Veil {
    pub air: AirLayers,
    pub clouds: f64,
    pub cloud_depth: f64,
}
/// What it reflects on the whole, its ground reflecting so much under it.
pub fn planet_over(p: &Veil, ground: V3) -> V3 {
    let a = &p.air;
    let cloud = (1.0 - CLOUD_G) * p.cloud_depth;
    each(|c| {
        let g = ground[c];
        let scatters = a.gas_scatters[c] * a.gas + (1.0 - a.dust_g[c]) * a.dust_scatters[c] * a.dust + (1.0 - a.haze_g) * a.haze_scatters[c] * a.haze;
        let takes = (a.gas_takes[c] - a.gas_scatters[c]) * a.gas
            + (a.dust_takes[c] - a.dust_scatters[c]) * a.dust
            + (a.haze_takes[c] - a.haze_scatters[c]) * a.haze
            + a.ozone_takes[c] * a.ozone[1];
        let through = exp(-2.0 * takes);
        let over = |tau: f64, share: f64| {
            let r = tau / (2.0 + tau);
            share * (r + (pow(1.0 - r, 2.0) * g * through) / (1.0 - r * g))
        };
        over(scatters + cloud, p.clouds) + over(scatters, 1.0 - p.clouds)
    })
}
/// `sea`, `ice`: their shares of its face; `land`: what its land reflects.
pub fn planet_albedo(veil: &Veil, sea: f64, ice: f64, land: V3) -> V3 {
    planet_over(veil, land.map(|l| sea * SEA_REFLECTS + ice * ICE_REFLECTS + (1.0 - sea - ice).max(0.0) * l))
}

/// How much of a moon's face is lit, seen from `eye`.
pub fn lit_share(moon: V3, eye: V3, sun: V3) -> f64 {
    (1.0 + dot3(unit3(sub3(eye, moon)), sun)) / 2.0
}
/// How much of the sun's light reaches a moon past its world, 0 to 1.
pub fn sun_on_moon(moon: V3, moon_radius: f64, sun: V3, sun_radius: f64, radius: f64) -> f64 {
    let along = -dot3(moon, sun);
    if along <= 0.0 {
        return 1.0;
    }
    let off = length([moon[0] + sun[0] * along, moon[1] + sun[1] * along, moon[2] + sun[2] * along]);
    let (umbra, penumbra) = (radius - along * sun_radius, radius + along * sun_radius);
    if off >= penumbra + moon_radius {
        return 1.0;
    }
    let t = clamp((off - umbra + moon_radius) / (penumbra - umbra + 2.0 * moon_radius).max(1e-6), 0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// How much of a disc of radius `a` one of radius `b` hides, their middles so far apart, radians.
pub fn covered(a: f64, b: f64, apart: f64) -> f64 {
    if apart >= a + b {
        return 0.0;
    }
    if apart <= (b - a).abs() {
        return if b >= a { 1.0 } else { (b * b) / (a * a) };
    }
    let x = (apart * apart + a * a - b * b) / (2.0 * apart);
    let y = apart - x;
    let part = |r: f64, d: f64| (r * r * acos(clamp(d / r, -1.0, 1.0)), d * (r * r - d * d).max(0.0).sqrt());
    let ((p, q), (r, s)) = (part(a, x), part(b, y));
    clamp((p - q + r - s) / (PI * a * a), 0.0, 1.0)
}

/// A disc before the sun: the way to its middle, its radius, radians.
#[derive(Clone, Copy, Debug)]
pub struct Cover {
    pub way: V3,
    pub radius: f64,
}
/// The middle of what is seen of the sun past them: its own where none of it is hidden, or all.
pub fn seen_middle(sun: V3, radius: f64, covers: &[Cover]) -> V3 {
    const POINTS: usize = 256;
    let near = || covers.iter().filter(|c| apart(c.way, sun) < c.radius + radius);
    if near().next().is_none() {
        return sun;
    }
    let u = unit3(cross3(sun, if sun[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }));
    let v = cross3(u, sun);
    let (mut sum, mut seen) = ([0.0; 3], 0);
    for i in 0..POINTS {
        let (r, a) = (((i as f64 + 0.5) / POINTS as f64).sqrt(), i as f64 * 2.399963229728653);
        let p = unit3(add3(add3(sun, scale3(u, radius * (r * cos(a)))), scale3(v, radius * (r * sin(a)))));
        if near().any(|c| apart(c.way, p) < c.radius) {
            continue;
        }
        sum = add3(sum, p);
        seen += 1;
    }
    if seen > 0 && seen < POINTS { unit3(sum) } else { sun }
}
