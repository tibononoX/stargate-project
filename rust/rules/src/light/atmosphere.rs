//! What an air does to light straight up through it, by colour (red 680 nm, green 550, blue 440); a star's colour; how bright a world's day is to the eye.
use base::sums::{acos, cos, exp, pow, sin, smooth};

use super::{V3, each, lum};
use crate::environment::{Atmosphere, Environment, Gases, mean_molar_mass, normalized_gases};
use crate::{RAD, clamp};

const LAMBDA: V3 = [680e-9, 550e-9, 440e-9];
/// Earth's air's, 1 bar of it.
const RAYLEIGH_EARTH: V3 = [0.04, 0.097, 0.236];
/// Beside nitrogen's.
const SCATTER: Gases = Gases { n2: 1.0, o2: 0.87, ar: 0.86, co2: 2.5, ch4: 2.2, h2o: 0.6, so2: 5.0 };
const EARTH_SCATTER: f64 = 0.78 * 1.0 + 0.21 * 0.87 + 0.0093 * 0.86;
const ABSORB_CH4: V3 = [2.0, 0.25, 0.01];
const ABSORB_SO2: V3 = [0.0, 0.4, 8.0];
const ABSORB_H2O: V3 = [2.0, 0.1, 0.0];
const OZONE: V3 = [0.015, 0.035, 0.002];
pub const DUST_ALBEDO: V3 = [0.97, 0.85, 0.6];
/// How far forward dust sends light, by colour.
pub const DUST_G: V3 = [0.62, 0.7, 0.8];
pub const HAZE_ALBEDO: V3 = [0.95, 0.72, 0.42];
pub const HAZE_G: f64 = 0.6;

/// The colour of its air's own glow at night with starlight, as bright as 1.
pub fn night_glow(atmosphere: &Atmosphere) -> V3 {
    let x = normalized_gases(atmosphere);
    let parts: [(V3, f64); 10] = [
        ([0.55, 1.0, 0.5], x.o2 * 6.0),
        ([1.0, 0.55, 0.4], x.co2),
        ([1.0, 0.65, 0.3], x.ch4),
        ([1.0, 0.9, 0.4], x.so2),
        ([0.6, 0.6, 1.0], x.n2),
        ([0.6, 0.6, 1.0], x.ar),
        ([1.0, 0.6, 0.5], x.h2o),
        ([1.0, 0.7, 0.35], atmosphere.haze * 1.5),
        ([0.9, 0.7, 0.5], atmosphere.dust * 0.8),
        ([0.8, 0.85, 1.0], 0.35),
    ];
    let total = parts.iter().fold(0.0, |t, p| t + p.1);
    let mixed = each(|c| parts.iter().fold(0.0, |t, (hue, w)| t + hue[c] * w) / total);
    let l = lum(mixed);
    mixed.map(|v| v / l)
}

/// Straight up through it, by colour: what its gases scatter, what they take, its dust, its haze, all of it.
#[derive(Clone, Copy, Debug)]
pub struct Optics {
    pub rayleigh: V3,
    pub absorb: V3,
    pub dust: V3,
    pub haze: V3,
    pub extinction: V3,
    pub pressure: f64,
    /// The longest way of the sun's light counted: light scattered many times comes by shorter ones.
    pub max_path: f64,
    /// 0 clear, 1 opaque.
    pub thick: f64,
    /// Of `absorb`, its ozone's.
    pub ozone: V3,
}
pub fn optics(atmosphere: &Atmosphere) -> Optics {
    let x = normalized_gases(atmosphere);
    let p = atmosphere.pressure;
    let column = p * (29.0 / mean_molar_mass(atmosphere));
    let s = SCATTER;
    let scatter = (x.n2 * s.n2 + x.o2 * s.o2 + x.ar * s.ar + x.co2 * s.co2 + x.ch4 * s.ch4 + x.h2o * s.h2o + x.so2 * s.so2) / EARTH_SCATTER;
    let rayleigh = each(|c| RAYLEIGH_EARTH[c] * column * scatter);
    let ozone = (x.o2 / 0.209) * column.min(1.0);
    let absorb = each(|c| column * (x.ch4 * ABSORB_CH4[c] + x.so2 * ABSORB_SO2[c] + x.h2o * ABSORB_H2O[c]) + ozone * OZONE[c]);
    // Dust and haze need air to stay up.
    let dust = each(|c| atmosphere.dust * 1.2 * smooth(0.0, 0.004, p) * [0.9, 1.0, 1.1][c]);
    let haze = each(|c| atmosphere.haze * 3.0 * smooth(0.0, 0.05, p) * [0.6, 1.0, 1.6][c]);
    let extinction = each(|c| rayleigh[c] + absorb[c] + dust[c] + haze[c]);
    let mean = (extinction[0] + extinction[1] + extinction[2]) / 3.0;
    let (max_path, thick) = ((6.0 / mean.max(1e-6)).min(40.0), smooth(0.5, 3.0, mean));
    Optics { rayleigh, absorb, dust, haze, extinction, pressure: p, max_path, thick, ozone: OZONE.map(|c| ozone * c) }
}

/// Of its haze, the share that lies over all of it, the rest where its climate puts it, low (plan, part 11, B2, the look from high up alone): a quarter
/// up to a haze of 0.2 (the Earth's clean air, some 0.045 at 550 nm of world 3000's 0.18), rising to all of it at 0.5, a Titan's, which fills its air.
/// By how high its haze reaches over its gas (`air_layers`), which the card knows too (`world/rules/fromHigh.wgsl`, `hazeRest`).
pub fn haze_everywhere(haze: f64) -> f64 {
    0.25 + 0.75 * smooth(0.0, 0.5, smooth(0.2, 0.8, haze))
}
/// The same of the air where its haze is that share of it.
pub fn optics_everywhere(atmosphere: &Atmosphere) -> Optics {
    let mut o = optics(atmosphere);
    let share = haze_everywhere(atmosphere.haze);
    o.extinction = each(|c| o.extinction[c] - o.haze[c] * (1.0 - share));
    o.haze = o.haze.map(|c| c * share);
    o
}

/// How many times its air straight up a way so high crosses, degrees (Kasten and Young).
pub fn air_mass(altitude: f64) -> f64 {
    let a = altitude.max(0.0);
    1.0 / (sin(a * RAD) + 0.50572 * pow(a + 6.07995, -1.6364))
}
fn planck(lambda: f64, t: f64) -> f64 {
    1.0 / (pow(lambda, 5.0) * (exp(0.014388 / (lambda * t)) - 1.0))
}
/// A star's colour outside the air, the Sun's white, as bright as 1.
pub fn star_color(temperature: f64) -> V3 {
    let rgb = LAMBDA.map(|l| planck(l, temperature) / planck(l, 5778.0));
    let l = lum(rgb);
    rgb.map(|v| v / l)
}

fn rayleigh_phase(cos: f64) -> f64 {
    (3.0 / (16.0 * std::f64::consts::PI)) * (1.0 + cos * cos)
}
fn hg_phase(g: f64, cos: f64) -> f64 {
    (1.0 - g * g) / (4.0 * std::f64::consts::PI * pow(1.0 + g * g - 2.0 * g * cos, 1.5))
}
/// Light sent to the eye from so high, `cos_theta` from a light of `e` which is `light_altitude` up, degrees.
fn radiance(o: &Optics, e: V3, light_altitude: f64, elevation: f64, cos_theta: f64) -> V3 {
    let mv = air_mass(elevation);
    let ms = o.max_path.min(air_mass(light_altitude) * (0.35 + 0.65 * (1.0 - sin(elevation.max(0.0) * RAD))));
    each(|c| {
        let t = o.extinction[c];
        if t < 1e-7 {
            return 0.0;
        }
        let (dust, haze) = (o.dust[c] * DUST_ALBEDO[c], o.haze[c] * HAZE_ALBEDO[c]);
        let phase = o.rayleigh[c] * rayleigh_phase(cos_theta) + dust * hg_phase(DUST_G[c], cos_theta) + haze * hg_phase(HAZE_G, cos_theta);
        let path = if (mv - ms).abs() < 1e-3 { t * mv * exp(-t * mv) } else { (mv / (mv - ms)) * (exp(-t * ms) - exp(-t * mv)) };
        let scattered = o.rayleigh[c] + dust + haze;
        let multiple = 0.03 * (scattered / t) * (1.0 - exp(-scattered)) * exp(-1.66 * o.absorb[c]) * 0.05f64.max(sin(light_altitude.max(0.0) * RAD));
        e[c] * ((phase / t) * path + multiple)
    })
}
/// Of a light of that colour, so strong above the air.
fn irradiance((color, strong): (V3, f64), altitude: f64, o: &Optics) -> V3 {
    let twilight = if altitude >= 0.0 { 1.0 } else { exp(altitude * 0.55) };
    let diffused = 1.0 - o.thick + o.thick * pow(0.02f64.max(sin(altitude.max(0.0) * RAD)), 0.7);
    let k = strong * twilight * diffused;
    color.map(|c| c * k)
}
/// The sky 32° up, 150° round from a sun 60° up: how bright a day is.
fn noon_sky(atmosphere: &Atmosphere, light: (V3, f64)) -> f64 {
    let o = optics(atmosphere);
    let away = sin(32.0 * RAD) * sin(60.0 * RAD) + cos(32.0 * RAD) * cos(60.0 * RAD) * cos(150.0 * RAD);
    lum(radiance(&o, irradiance(light, 60.0, &o), 60.0, 32.0, away))
}
const EXPOSURE: f64 = 98.0;
/// Earth's air as days are measured by: without clouds.
pub const EARTH_DAY: Atmosphere =
    Atmosphere { pressure: 1.0, gases: Gases { n2: 0.78, o2: 0.209, ar: 0.0093, co2: 0.0004, ch4: 0.0, h2o: 0.01, so2: 0.0 }, dust: 0.05, haze: 0.0, clouds: 0.0 };
/// How far the eye opens by a world's day.
pub fn sky_exposure(env: &Environment) -> f64 {
    exposure_to(&env.atmosphere, (star_color(env.star.temperature), env.star.insolation))
}
/// The same, to a light of that colour, so strong above that air (the Sun's from the Earth: white, 1).
pub fn exposure_to(atmosphere: &Atmosphere, light: (V3, f64)) -> f64 {
    EXPOSURE * clamp(pow(noon_sky(&EARTH_DAY, (star_color(5778.0), 1.0)) / noon_sky(atmosphere, light).max(1e-9), 0.8), 0.3, 200.0)
}

/// The sun's radius as drawn, px on a full screen.
fn sun_radius(env: &Environment) -> f64 {
    clamp(16.0 * env.star.insolation.sqrt() * pow(5778.0 / env.star.temperature, 2.0), 5.0, 90.0)
}
/// How much of its disc is over the horizon, 0 to 1.
pub fn sun_above(env: &Environment, altitude: f64) -> f64 {
    let h = (-1f64).max(1f64.min(sin(altitude * RAD) / (sun_radius(env) / (0.95 * 500.0))));
    1.0 - (acos(h) - h * (1.0 - h * h).sqrt()) / std::f64::consts::PI
}
/// How much it is night, 0 to 1: its sun so high, so much of it hidden.
pub fn night(env: &Environment, altitude: f64, eclipsed: f64) -> f64 {
    let bare = 1.0 - smooth(0.0, 0.02, env.atmosphere.pressure);
    let day = smooth(-8.0, 6.0, altitude) * (1.0 - bare) + sun_above(env, altitude) * bare;
    1.0 - (day * (1.0 - 0.98 * clamp(eclipsed, 0.0, 1.0))).min(1.0)
}
/// How much of the sky its clouds hide, 0 to 1.
pub fn overcast(atmosphere: &Atmosphere) -> f64 {
    smooth(0.55, 1.0, atmosphere.clouds) * 0.95 * smooth(0.0, 0.02, atmosphere.pressure)
}
