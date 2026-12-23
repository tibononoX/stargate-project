//! A world's air by height: each part of it thinning out from where it is thickest; how much of a star's light comes through to any height; a weather's fog and
//! dust near the ground. Lengths in the planet's radius but where said.
use base::num::V4;
use base::sums::{exp, length, pow, smooth};
use serde::{Deserialize, Serialize};

use super::atmosphere::{DUST_ALBEDO, DUST_G, HAZE_ALBEDO, HAZE_G, Optics, optics, optics_everywhere};
use super::{V3, each};
use crate::environment::{Environment, normalized_gases};
use crate::weather::Weather;

/// Its gas, its dust, its haze: each one's scale height; per radius, where each is thickest, what it scatters and what it takes; how far forward it sends light.
/// Its ozone and what glows at night: a layer's middle and half its width. `top`: where it ends.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct AirLayers {
    pub gas: f64,
    pub dust: f64,
    pub haze: f64,
    pub ozone: [f64; 2],
    pub top: f64,
    pub glow: [f64; 2],
    pub gas_scatters: V3,
    pub gas_takes: V3,
    pub ozone_takes: V3,
    pub dust_scatters: V3,
    pub dust_takes: V3,
    pub haze_scatters: V3,
    pub haze_takes: V3,
    pub dust_g: V3,
    pub haze_g: f64,
}
/// Where dust lies, m; with much of it the wind mixes it up through the gas.
const DUST_HIGH: f64 = 1500.0;
/// Earth's ozone and its airglow: their middles and half their widths, m, for its gas's scale height.
const OZONE: [f64; 2] = [25_000.0, 15_000.0];
const GLOW: [f64; 2] = [95_000.0, 10_000.0];
const EARTH_SCALE: f64 = 8000.0;
/// Droplets', where there is no methane to make tholins of.
const WHITE_HAZE: V3 = [0.96, 0.95, 0.93];
const WHITE_HAZE_G: f64 = 0.75;
const OZONE_BANDS: V3 = [0.85, 1.0, 0.06];
/// How many of its scale heights up its gas ends.
const ENDS: f64 = 12.0;
/// What an airless world's layers are shaped by, m: they hold nothing.
const EMPTY_AIR_HEIGHT: f64 = 1000.0;

/// `scale_height`, `radius`: m.
pub fn air_layers(env: &Environment, scale_height: f64, radius: f64) -> AirLayers {
    layers_of(env, &optics(&env.atmosphere), scale_height, radius)
}
/// The same with only the share of its haze that lies over all of it (`haze_everywhere`): the look from high up's, whose rest is laid by place.
pub fn air_layers_everywhere(env: &Environment, scale_height: f64, radius: f64) -> AirLayers {
    layers_of(env, &optics_everywhere(&env.atmosphere), scale_height, radius)
}
fn layers_of(env: &Environment, o: &Optics, scale_height: f64, radius: f64) -> AirLayers {
    let air = &env.atmosphere;
    let high = scale_height.max(EMPTY_AIR_HEIGHT);
    let gas = high / radius;
    let dust = (DUST_HIGH + (high - DUST_HIGH) * smooth(0.1, 0.6, air.dust)) / radius;
    let haze = (high * (0.5 + 1.5 * smooth(0.2, 0.8, air.haze))) / radius;
    let layer = |of: [f64; 2]| of.map(|m| (m * high) / EARTH_SCALE / radius);
    let (ozone, glow) = (layer(OZONE), layer(GLOW));
    let tholin = smooth(0.002, 0.03, normalized_gases(air).ch4);
    let haze_albedo = each(|c| WHITE_HAZE[c] + (HAZE_ALBEDO[c] - WHITE_HAZE[c]) * tholin);
    AirLayers {
        gas,
        dust,
        haze,
        ozone,
        top: (ENDS * gas).max(ozone[0] + ozone[1]).max(glow[0] + 2.0 * glow[1]),
        glow,
        gas_scatters: o.rayleigh.map(|c| c / gas),
        gas_takes: each(|c| (o.rayleigh[c] + o.absorb[c] - o.ozone[c]) / gas),
        ozone_takes: OZONE_BANDS.map(|c| (o.ozone[1] * c) / ozone[1]),
        dust_scatters: each(|c| (o.dust[c] * DUST_ALBEDO[c]) / dust),
        dust_takes: o.dust.map(|c| c / dust),
        haze_scatters: each(|c| (o.haze[c] * haze_albedo[c]) / haze),
        haze_takes: o.haze.map(|c| c / haze),
        dust_g: DUST_G,
        haze_g: WHITE_HAZE_G + (HAZE_G - WHITE_HAZE_G) * tholin,
    }
}

/// How thick each is so high up: the gas, the dust, the haze, the ozone.
pub fn densities(a: &AirLayers, high: f64) -> [f64; 4] {
    [exp(-high / a.gas), exp(-high / a.dust), exp(-high / a.haze), (1.0 - (high - a.ozone[0]).abs() / a.ozone[1]).max(0.0)]
}
pub fn takes_at(a: &AirLayers, d: [f64; 4]) -> V3 {
    each(|c| a.gas_takes[c] * d[0] + a.dust_takes[c] * d[1] + a.haze_takes[c] * d[2] + a.ozone_takes[c] * d[3])
}

/// The table's columns, by the sine of the sun's height; its rows, by height.
pub const TABLE: [usize; 2] = [256, 64];
pub fn sun_of(u: f64) -> f64 {
    let v = u - 0.5;
    (if v == 0.0 { 0.0 } else { v.signum() }) * pow(2.0 * v.abs(), 2.0)
}
pub fn high_of(v: f64, top: f64) -> f64 {
    v * v * top
}
/// The Sun's radius from Earth, as the table has it.
pub const SUN_WIDE: f64 = 0.0047;
/// From so high towards the sun, its height's sine `sun`: what the air takes, as its optical depth; how much of its disc (`wide`: its radius, radians) shows
/// over the planet's edge.
pub fn sun_path(a: &AirLayers, high: f64, sun: f64, wide: f64) -> (V3, f64) {
    const STEPS: u32 = 80;
    let r = 1.0 + high;
    let dip = -(1.0 - 1.0 / (r * r)).max(0.0).sqrt();
    let shows = ((sun - dip) / (2.0 * wide) + 0.5).max(0.0).min(1.0);
    let b = r * sun.max(dip);
    let far = (-b + (b * b - r * r + pow(1.0 + a.top, 2.0)).max(0.0).sqrt()).max(0.0);
    let mut depth = [0.0; 3];
    let at = |i: u32| far * pow(f64::from(i) / f64::from(STEPS), 1.5);
    let mut t0 = at(0);
    for i in 0..STEPS {
        let t1 = at(i + 1);
        let t = (t0 + t1) / 2.0;
        let k = takes_at(a, densities(a, ((r * r + 2.0 * b * t + t * t).sqrt() - 1.0).max(0.0)));
        for c in 0..3 {
            depth[c] += k[c] * (t1 - t0);
        }
        t0 = t1;
    }
    (depth, shows)
}
pub fn sun_left(a: &AirLayers, high: f64, sun: f64) -> V3 {
    let (depth, shows) = sun_path(a, high, sun, SUN_WIDE);
    depth.map(|d| shows * exp(-d))
}
/// On the land: a world without water's heights are over its lowest ground, whose horizon its sun sets at.
pub fn sun_on_land(a: &AirLayers, high: f64, sun: f64, dry: bool) -> V3 {
    let left = sun_left(a, high, sun);
    if !dry {
        return left;
    }
    let shows = sun_path(a, 0.0, sun, SUN_WIDE).1;
    left.map(|c| c * shows)
}
/// A row of `air_mass_table`: each place's optical depth to the sun, and how much of its disc shows.
pub fn air_mass_row(a: &AirLayers, row: usize) -> impl Iterator<Item = V4<f32>> + '_ {
    let high = high_of(row as f64 / (TABLE[1] - 1) as f64, a.top);
    (0..TABLE[0]).map(move |i| {
        let (depth, shows) = sun_path(a, high, sun_of(i as f64 / (TABLE[0] - 1) as f64), SUN_WIDE);
        // (Half floats hold no more than 65504: deeper is dark.)
        let d = depth.map(|d| d.min(6e4) as f32);
        V4::new(d[0], d[1], d[2], shows as f32)
    })
}
pub fn air_mass_table(a: &AirLayers) -> Vec<V4<f32>> {
    (0..TABLE[1]).flat_map(|row| air_mass_row(a, row)).collect()
}

/// A weather's fog and blown dust: how far one sees in each at its thickest, how high it lies, m.
const FOG: [f64; 2] = [200.0, 200.0];
const DUST: [f64; 2] = [500.0, 1500.0];
/// What each takes of the light a metre at the gate's ground, and how high it lies, m: the fog's two, the dust's two.
pub fn mist_of(w: &Weather) -> [f64; 4] {
    let takes = |v: f64, [sees, high]: [f64; 2]| [(3.912 * v.min(1.0).max(0.0)) / sees, high];
    let ([f, fh], [d, dh]) = (takes(w.fog, FOG), takes(w.dust, DUST));
    [f, fh, d, dh]
}
/// The same where an eye is, `y` m over the gate's ground. None where there is none, whatever its height: nothing as high as nothing, under the
/// gate's ground, was no number, and all the land's light with it (the view black there, world 66 at -48.40, -8.22).
pub fn mist_at_eye(mist: [f64; 4], y: f64) -> [f64; 4] {
    let h = y.max(-300.0);
    let there = |thick: f64, high: f64| if thick > 0.0 { thick * exp(-h / high) } else { 0.0 };
    [there(mist[0], mist[1]), mist[1], there(mist[2], mist[3]), mist[3]]
}
/// What is left of a light straight down its way (`sine` of its height), and of the sky's, once through them: what they take goes on down into the sky's.
pub fn mist_veil(mist: [f64; 4], sine: f64, direct: V3, ambient: V3) -> (V3, V3) {
    if mist[0] + mist[2] <= 0.0 {
        return (direct, ambient);
    }
    let up = sine.max(0.05);
    let (tf, td) = ((mist[0] * mist[1]) / up, (mist[2] * mist[3]) / up);
    let (lf, ld) = (1.0 - exp(-tf), 1.0 - exp(-td));
    let (df, dd) = (1.0 - (tf * 0.15) / (2.0 + tf * 0.15), 1.0 - (td * 0.3) / (2.0 + td * 0.3));
    let gone = direct.map(|c| c * sine.max(0.0));
    (direct.map(|c| c * (1.0 - lf) * (1.0 - ld)), each(|i| ambient[i] + gone[i] * (lf * df + (1.0 - lf) * ld * dd * DUST_ALBEDO[i])))
}

/// Where a way from a place meets the air's top, or the ground; and whether it does.
pub(super) fn way_out(from: V3, d: V3, top: f64) -> (f64, bool) {
    let b = from[0] * d[0] + from[1] * d[1] + from[2] * d[2];
    let r2 = from[0] * from[0] + from[1] * from[1] + from[2] * from[2];
    let sg = b * b - r2 + 1.0;
    let ground = sg >= 0.0 && b < 0.0;
    let end = if ground { -b - sg.sqrt() } else { -b + (b * b - r2 + pow(1.0 + top, 2.0)).max(0.0).sqrt() };
    (end.max(0.0), ground)
}
pub(super) fn far(p: V3) -> f64 {
    length(p)
}
