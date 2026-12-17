//! A giant's face: its bands, its storm, its rings and its own air, as bright full as its kind is measured.
use base::sums::{asin, exp, pow};
use serde::Serialize;

use crate::color::Hex;
use crate::giant::{GasGiant, GiantAtmosphere, GiantClouds, GiantKind, Ringlet, giant_color, giant_colors, ring_colors};
use crate::light::{V3, each, lum, reflects};

/// Its geometric albedo, in the V band.
pub const fn giant_albedo(kind: GiantKind) -> f64 {
    match kind {
        GiantKind::Jovian => 0.538,
        GiantKind::Saturnian => 0.499,
        GiantKind::Ice => 0.488,
        GiantKind::Neptunian => 0.442,
    }
}
/// From its north down: where each begins, its latitude's sine; what it reflects.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct FaceBand {
    pub top: f64,
    pub albedo: V3,
}
/// Where its middle is, its latitude's sine and its longitude; half as wide, half as high, radians.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct Storm {
    pub lat: f64,
    pub lon: f64,
    pub w: f64,
    pub h: f64,
    pub albedo: V3,
}
#[derive(Clone, Debug, Serialize)]
pub struct FaceRings {
    pub inner: f64,
    pub outer: f64,
    pub albedo: V3,
    pub ringlets: Vec<Ringlet>,
}
/// Its scale height, its radii; how deep its haze is straight up; its gas's share; how far forward its haze sends light, what it gives back, what its methane
/// takes a scale height up.
#[derive(Clone, Copy, Debug, Serialize)]
pub struct GiantAir {
    pub height: f64,
    pub depth: f64,
    pub rayleigh: f64,
    pub g: f64,
    pub haze: V3,
    pub absorb: V3,
}
#[derive(Clone, Debug, Serialize)]
pub struct GiantFace {
    pub bands: Vec<FaceBand>,
    /// On the whole, each band as much as it covers.
    pub mean: V3,
    pub spot: Option<Storm>,
    pub rings: Option<FaceRings>,
    pub air: GiantAir,
}

const JUPITER_HEIGHT: f64 = 2.3e-4;
const GIANT_HEIGHT: f64 = 0.0042;
const GAS_DEPTH: f64 = 0.12;
const METHANE: V3 = [0.26, 0.07, 0.007];
/// What its gas and its haze take, by colour, against their depth.
pub const GAS_TAKES: V3 = [0.25, 0.5, 1.0];
pub const HAZE_TAKES: f64 = 0.6;
pub fn giant_air_of(look: &GasGiant, a: &GiantAtmosphere) -> GiantAir {
    let depth = a.haze.depth
        + match a.clouds {
            GiantClouds::Ammonia => 0.1,
            GiantClouds::Water => 0.15,
            GiantClouds::Clear => 0.0,
        };
    let (c, h) = (giant_color(look), a.haze.color);
    let (own, its) = ([c.r, c.g, c.b].map(|v| v + (255.0 - v) * 0.35), [h.r, h.g, h.b]);
    GiantAir {
        height: 0.0025f64.max(GIANT_HEIGHT * pow(a.height / JUPITER_HEIGHT, 0.4)).min(0.016),
        depth,
        rayleigh: GAS_DEPTH / (GAS_DEPTH + depth),
        g: 0.8 - 0.3 * a.haze.fine,
        haze: each(|k| reflects((its[k] * 0.75 + own[k] * 0.25) / 255.0)),
        absorb: METHANE.map(|v| v * (a.methane / 0.023)),
    }
}
/// What of the light it lets down onto its clouds and back up, at the middle of its full disc.
fn giant_air_through(air: &GiantAir) -> V3 {
    each(|k| exp(-2.0 * (air.depth * (air.rayleigh * GAS_TAKES[k] + (1.0 - air.rayleigh) * HAZE_TAKES * (1.0 - air.haze[k] * air.g)) + air.absorb[k])))
}
fn linear(hex: Hex) -> V3 {
    let c = hex.rgb();
    [c.r, c.g, c.b].map(|v| reflects(v / 255.0))
}
pub fn giant_face(look: &GasGiant, atmosphere: &GiantAtmosphere) -> GiantFace {
    // (As much as it covers of the disc, seen from its equator.)
    let covers = |a: f64, b: f64| {
        let f = |y: f64| 0.5 * (y * (1.0 - y * y).max(0.0).sqrt() + asin(y.min(1.0).max(-1.0)));
        (f(b.min(1.0)) - f(a.max(-1.0))).max(0.0)
    };
    let lin: Vec<V3> = look.bands.iter().map(|b| linear(b.color)).collect();
    let weigh = |of: &dyn Fn(V3) -> V3| {
        let (mut sum, mut all) = ([0.0; 3], 0.0);
        for (i, b) in look.bands.iter().enumerate() {
            let w = covers(b.from, look.bands.get(i + 1).map_or(1.0, |n| n.from));
            all += w;
            let c = of(lin[i]);
            (0..3).for_each(|k| sum[k] += w * c[k]);
        }
        sum.map(|c| c / all.max(1e-9))
    };
    let air = giant_air_of(look, atmosphere);
    let scale = (1.5 * giant_albedo(look.kind)) / (lum(weigh(&|c| c)) * lum(giant_air_through(&air))).max(1e-6);
    let lit = |c: V3| c.map(|v| (v * scale).min(0.95));
    let storm = look.spot.as_ref().zip(look.spot_color.or(giant_colors(look.kind).spot));
    GiantFace {
        bands: look.bands.iter().zip(&lin).map(|(b, c)| FaceBand { top: -b.from, albedo: lit(*c) }).collect(),
        mean: weigh(&lit),
        spot: storm.map(|(s, c)| Storm { lat: -s.y, lon: s.x, w: s.w, h: s.h, albedo: lit(linear(c)) }),
        rings: look.rings.as_ref().map(|r| FaceRings { inner: r.inner, outer: r.outer, albedo: linear(ring_colors(r.material).0), ringlets: r.ringlets.clone() }),
        air,
    }
}
