//! A small moon's shape (today's rock.ts): three axes, as Phobos's 27 by 22 by 18 km, a few broad lumps, the bigger the rounder (its own pull rounds it). Told as
//! its heights over its sphere, so that its map, its tiles and its land read it as any world's land.
use base::stream::Stream;
use base::sums::{cbrt, cos, exp, sqrt};

use super::climate::sunward_of;
use super::ways::{V3, dot, unit};

/// Under so much of radius, m, a moon is a rock: no plates, air, water nor climate shape it.
pub const ROCK_UNDER: f64 = 300_000.0;
/// From so small, m, its shape is as lumpy as a rock's gets (Phobos, 11 km; Deimos, 6 km); as round as a ball by `ROCK_UNDER`.
const LUMPIEST: f64 = 20_000.0;
pub const LUMPS: usize = 8;

/// A broad lump: its middle's way; how wide, as the rule reads it (1 over 1 less the cosine of its width, radians); how high over its radius (a share of it,
/// below none).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lump {
    pub way: V3,
    pub wide: f64,
    pub high: f64,
}
/// Its mean radius, m; its three half axes over it (their product 1); its lumps, in its own ways (today's: its prime meridian, east, its axis); its prime
/// meridian on its map (`climate::sunward_of`, its x and z: its map's y is its axis).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct RockShape {
    pub radius: f64,
    pub axes: V3,
    pub lumps: [Lump; LUMPS],
    pub meridian: [f64; 2],
}

/// A way on the sphere, even over it, from two draws.
fn way_of(u: f64, v: f64) -> V3 {
    let z = 2.0 * u - 1.0;
    let s = sqrt((1.0 - z * z).max(0.0));
    let a = 2.0 * core::f64::consts::PI * v;
    [s * cos(a), s * base::sums::sin(a), z]
}

impl RockShape {
    /// Its shape from its own seed (its stream 77) and its mean radius, m. Its axes as rocks' go (Phobos 1 : 0.81 : 0.67, Deimos 1 : 0.83 : 0.69), less apart
    /// the bigger it is; eight broad lumps, some 6 % high at most.
    pub fn new(seed: u32, radius: f64) -> RockShape {
        let mut random = Stream::new(seed, 77);
        let rough = ((ROCK_UNDER - radius) / (ROCK_UNDER - LUMPIEST)).max(0.0).min(1.0);
        let b = 1.0 - rough * (0.12 + 0.12 * random.share());
        let c = b - rough * (0.08 + 0.1 * random.share());
        let scale = cbrt(b * c);
        let axes = [1.0 / scale, b / scale, c / scale];
        let lumps = core::array::from_fn(|_| {
            let way = way_of(random.share(), random.share());
            let wide = 0.5 + 0.8 * random.share();
            Lump { way, wide: 1.0 / (1.0 - cos(wide)), high: rough * 0.06 * (2.0 * random.share() - 1.0) }
        });
        let m = sunward_of(seed);
        RockShape { radius, axes, lumps, meridian: [m[0], m[2]] }
    }
    /// A way of its map in its own ways.
    pub fn own(&self, d: V3) -> V3 {
        let [m0, m2] = self.meridian;
        [d[0] * m0 + d[2] * m2, d[0] * m2 - d[2] * m0, d[1]]
    }
    /// How far its ground is from its middle along a way of its own (any length), in its radii, without its craters: its ellipsoid and its lumps.
    pub fn base_of(&self, way: V3) -> f64 {
        let (d, a) = (unit(way), self.axes);
        let ellipsoid = 1.0 / sqrt((d[0] / a[0]).powi(2) + (d[1] / a[1]).powi(2) + (d[2] / a[2]).powi(2));
        let k = self.lumps.iter().fold(0.0, |k, l| k + l.high * exp((dot(d, l.way) - 1.0) * l.wide));
        ellipsoid * (1.0 + k)
    }
    /// Its ground over its sphere along a way of its map, m (under it, below none).
    pub fn height(&self, way: V3) -> f64 {
        self.radius * (self.base_of(self.own(way)) - 1.0)
    }
}
