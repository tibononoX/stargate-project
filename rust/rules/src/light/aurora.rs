//! The aurora's numbers at a moment: where its oval is, how bright, how high, of what light; what it sends down to the land.
use base::sums::{asin, cos, exp, length, pow, sin, smooth};
use serde::Serialize;
use std::f64::consts::PI;

use super::{SUN_CD, V3, each, lum};
use crate::environment::{Environment, normalized_gases};
use crate::system::{Oval, PlanetBody};
use crate::vec3::{cross3, dot3, scale3, sub3, unit3};
use crate::{RAD, clamp};
use base::stream::Stream;

const BREAKUP_SLOT: f64 = 240_000.0;
/// How far into a breakup it is, 0 to 1; none on a quiet day.
pub fn aurora_dance(seed: u32, now: f64, activity: f64) -> f64 {
    let a = clamp(activity, 0.0, 1.0);
    if a < 0.3 {
        return 0.0;
    }
    let slot = (now / BREAKUP_SLOT).floor();
    let mut dance = 0f64;
    for s in [slot - 1.0, slot] {
        let mut random = Stream::new(seed.wrapping_mul(2_246_822_519) ^ ((s as i64 as i32) as u32).wrapping_mul(3_266_489_917), 92);
        if random.share() > 0.15 + 0.5 * (a - 0.3) {
            continue;
        }
        let dt = (now - (s + random.share() * 0.8) * BREAKUP_SLOT) / 1000.0;
        if dt < 0.0 {
            continue;
        }
        dance = dance.max((0.5 + 0.5 * a) * (1.0 - exp(-dt / 4.0)) * exp(-dt / (50.0 + 70.0 * random.share())) * 1.6);
    }
    dance.min(1.0)
}

/// Its edges on the night's side, magnetic latitude, and how far it is shifted there, degrees.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct OvalNow {
    pub equatorward: f64,
    pub poleward: f64,
    pub shift: f64,
}
fn squeeze(latitude: f64, by: f64) -> f64 {
    let l = 1.0 / pow(sin((90.0 - latitude) * RAD), 2.0);
    90.0 - asin((1.0 / (l * by).max(1.02)).sqrt()) / RAD
}
pub fn aurora_oval(activity: f64, oval: Option<Oval>, giant: bool) -> Option<OvalNow> {
    let own = oval.or(giant.then_some(Oval { equatorward: 40.0, poleward: 52.0 }))?;
    let a = clamp(activity, 0.0, 1.0);
    let (equatorward, poleward) = (squeeze(own.equatorward, 1.0 - 0.54 * a), squeeze(own.poleward, 1.0 - 0.2 * a));
    Some(OvalNow { equatorward, poleward, shift: 0.45 * (poleward - equatorward) })
}

/// A line of its light: nm, and how the eye takes it (x, y, z).
struct Line(f64, V3);
const GREEN: Line = Line(557.7, [0.5566, 0.9973, 0.0047]);
const RED: Line = Line(630.0, [0.6424, 0.265, 0.0]);
const BLUE: Line = Line(427.8, [0.2535, 0.0097, 1.233]);
const FIRST: Line = Line(670.0, [0.0874, 0.032, 0.0]);
impl Line {
    /// Cd/m² a kilorayleigh.
    fn cd(&self) -> f64 {
        (683.0 * self.1[1] * 1e13 * 6.62607e-34 * 2.99792e8) / (4.0 * PI * self.0 * 1e-9)
    }
    fn color(&self) -> V3 {
        let [x, y, z] = self.1;
        let c = [3.2406 * x - 1.5372 * y - 0.4986 * z, -0.9689 * x + 1.8758 * y + 0.0415 * z, 0.0557 * x - 0.204 * y + 1.057 * z];
        let lo = c.iter().fold(0f64, |m, v| m.min(*v));
        let shown = c.map(|v| v - lo);
        shown.map(|v| v / lum(shown))
    }
}
/// Its light a kilorayleigh, by colour, as a share of the sun's: its green and what is with it, its red top, its low edge.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct AuroraLight {
    pub main: V3,
    pub top: V3,
    pub low: V3,
}
pub fn aurora_light(env: &Environment) -> AuroraLight {
    let x = normalized_gases(&env.atmosphere);
    let (o, n) = (((x.o2 + 0.1 * x.co2) / 0.209).min(2.0), (x.n2 / 0.781).min(2.0));
    let of = |line: &Line, kr: f64| line.color().map(|c| (c * line.cd() * kr) / SUN_CD);
    let sum = |a: V3, b: V3| each(|i| a[i] + b[i]);
    AuroraLight { main: sum(of(&GREEN, o), of(&BLUE, 0.29 * n)), top: of(&RED, 0.2 * o), low: sum(of(&FIRST, 0.6 * n), of(&BLUE, 0.29 * n)) }
}
/// Km, and their scale beside Earth's.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Heights {
    pub k: f64,
    pub floor: f64,
    pub base: f64,
    pub top: f64,
}
fn heights(activity: f64, scale_km: f64) -> Heights {
    let k = clamp(scale_km / 8.0, 0.2, 5.0);
    Heights { k, floor: 88.0 * k, base: 100.0 * k, top: (230.0 + 300.0 * clamp(activity, 0.0, 1.0)) * k }
}

#[derive(Clone, Copy, Debug, Serialize)]
pub struct AuroraNow {
    #[serde(flatten)]
    pub oval: OvalNow,
    pub activity: f64,
    pub dance: f64,
    /// Its brightest.
    pub kr: f64,
    pub heights: Heights,
    pub light: AuroraLight,
    pub seed: u32,
}
/// None where no air glows, or no field guides it. `activity`: its system's space weather; `seed`: the world's own; `giant`: it goes round one.
pub fn aurora_at(env: &Environment, seed: u32, body: &PlanetBody, giant: bool, now: f64, activity: f64) -> Option<AuroraNow> {
    if env.atmosphere.pressure <= 0.05 {
        return None;
    }
    let oval = aurora_oval(activity, body.oval, giant)?;
    let dance = aurora_dance(seed, now, activity);
    let kr = pow(10.0, 2.5 * clamp(activity, 0.0, 1.0)) * (1.0 + 3.0 * clamp(dance, 0.0, 1.0));
    Some(AuroraNow { oval, activity, dance, kr, heights: heights(activity, body.scale_height), light: aurora_light(env), seed })
}

/// How far poleward of the oval's edge its last ribbon is, km.
pub const LAST_RIBBON: f64 = 360.0;
/// Where a way from `o` leaves a ball of that radius about the middle.
fn sphere(o: V3, d: V3, r: f64) -> f64 {
    let b = dot3(o, d);
    let disc = b * b - (dot3(o, o) - r * r);
    if disc < 0.0 { f64::NAN } else { -b + disc.sqrt() }
}
/// Its light down the place `up`: on level ground by colour, the way it comes from on the whole, the sky's mean over its upper half.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct OnLand {
    pub light: V3,
    pub from: V3,
    pub sky: V3,
}
/// `pole`, `night`: the ways to its magnetic pole and away from the sun.
pub fn aurora_on_land(now: &AuroraNow, up: V3, pole: V3, night: V3, radius_km: f64) -> OnLand {
    const N: usize = 24;
    const M: usize = 8;
    let across = unit3(cross3(up, if up[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }));
    let ahead = cross3(across, up);
    let o = scale3(up, radius_km);
    let (mut sum, mut from, mut sky, mut weight) = ([0.0; 3], [0.0; 3], [0.0; 3], 0.0);
    for k in 0..N * M {
        let (mu, phi) = (((k % M) as f64 + 0.5) / M as f64, (((k / M) as f64 + 0.5) / N as f64) * 2.0 * PI);
        let s = (1.0 - mu * mu).sqrt();
        let d = each(|k| across[k] * s * cos(phi) + ahead[k] * s * sin(phi) + up[k] * mu);
        let column = column_along(now, (o, d), pole, night, radius_km);
        if column <= 0.0 {
            continue;
        }
        let kr = (now.kr * column) / ((45.0 + 65.0 * now.activity) * now.heights.k * 0.65);
        let radiance = now.light.main.map(|c| c * kr);
        let solid = (2.0 * PI) / (N * M) as f64;
        for k in 0..3 {
            sum[k] += radiance[k] * mu * solid;
            sky[k] += radiance[k] * solid;
            from[k] += lum(radiance) * mu * solid * d[k];
        }
        weight += lum(radiance) * mu * solid;
    }
    OnLand { light: sum, from: if weight > 0.0 { unit3(from) } else { up }, sky: sky.map(|c| c / (2.0 * PI)) }
}
/// How much of its green a way crosses, km of its brightest.
fn column_along(now: &AuroraNow, (o, d): (V3, V3), pole: V3, night: V3, radius: f64) -> f64 {
    const STEPS: usize = 24;
    let (Heights { k, floor, base, top }, e) = (now.heights, now.oval.equatorward * RAD);
    let (t0, t1) = (sphere(o, d, radius + floor), sphere(o, d, radius + top));
    if !(t1 > t0) {
        return 0.0;
    }
    let dt = (t1 - t0) / STEPS as f64;
    let sweep = (300.0 + 250.0 * now.activity) / radius;
    let far = e + LAST_RIBBON / radius;
    (0..STEPS).fold(0.0, |column, n| {
        let t = t0 + (n as f64 + 0.5) * dt;
        let q = each(|i| o[i] + d[i] * t);
        let w = unit3(q);
        let nightward = dot3(unit3(sub3(w, scale3(pole, dot3(w, pole)))), night);
        let at = asin(dot3(w, pole).abs()) - (0.5 - 0.5 * nightward) * now.oval.shift * RAD;
        let in_band = smooth(e - sweep, e - 0.5 * sweep, at) * (1.0 - smooth(far + 0.5 * sweep, far + sweep, at));
        if in_band <= 0.0 {
            return column;
        }
        let above = length(q) - radius - base;
        let green = if above < -4.0 * k { 0.0 } else { exp(-above.max(0.0) / ((45.0 + 65.0 * now.activity) * k)) };
        let share = ((3.0 * 20.0) / ((LAST_RIBBON / radius + 1.5 * sweep) * radius)).min(1.0);
        column + green * share * in_band * (0.25 + 0.75 * (0.5 + 0.5 * nightward)) * dt
    })
}
