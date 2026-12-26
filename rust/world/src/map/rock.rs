//! A small moon's shape (today's rock.ts): three axes, as Phobos's 27 by 22 by 18 km, a few broad lumps, the bigger the rounder (its own pull rounds it). Told as
//! its heights over its sphere, so that its map, its tiles and its land read it as any world's land.
use base::stream::Stream;
use base::sums::{cbrt, cos, exp, sqrt};

use super::climate::sunward_of;
use super::craters::{CraterSurface, CraterWorld, craters_over, worn_of, young_share};
use super::volcanoes::{Kind, State, Volcano};
use super::ways::{V3, dot, unit};

/// Under so much of radius, m, a moon is a rock: no plates, air, water nor climate shape it.
pub const ROCK_UNDER: f64 = 300_000.0;
/// From so small, m, its shape is as lumpy as a rock's gets (Phobos, 11 km; Deimos, 6 km); as round as a ball by `ROCK_UNDER`.
const LUMPIEST: f64 = 20_000.0;
pub const LUMPS: usize = 8;
/// Its craters from so wide on (a share of its sphere's radius) are its map's, the largest nine tenths of its radius (a Stickney); finer, its land's
/// lattices' (`craters.wgsl`, `widest_`).
pub const CRATERS_FROM: f64 = 0.07;
/// No more than so many on its map (each a test wherever its ground is asked for).
const MOST_CRATERS: f64 = 260.0;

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

/// One of its craters as its stream draws it: its middle's way, in its own ways; how wide, km; whether young, else how worn (1 as made).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Drawn {
    pub way: V3,
    pub wide: f64,
    pub young: bool,
    pub worn: f64,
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
    /// Its craters, the widest first (today's `rockShape`, its stream on after its lumps): as many as its surface makes over its area from `from` km wide
    /// to nine tenths of its radius, `MOST_CRATERS` at most; each as wide as their counts fall with width, its way, young or worn.
    pub fn craters(&self, seed: u32, s: CraterSurface, from: f64) -> Vec<Drawn> {
        let mut random = Stream::new(seed, 77);
        for _ in 0..2 + 4 * LUMPS {
            random.share();
        }
        let km = self.radius / 1000.0;
        let (lo, hi) = (from, 0.9 * km);
        let over = |d: f64| craters_over(d, s);
        let count = MOST_CRATERS.min((4.0 * core::f64::consts::PI * km * km * over(lo) + random.share()).floor());
        let mut sizes: Vec<f64> = (0..count as usize)
            .map(|_| {
                let target = random.share() * over(lo);
                if target <= over(hi) {
                    return hi;
                }
                let (mut a, mut z) = (base::sums::log(lo), base::sums::log(hi));
                for _ in 0..40 {
                    let m = (a + z) / 2.0;
                    if over(exp(m)) > target { a = m } else { z = m }
                }
                exp((a + z) / 2.0)
            })
            .collect();
        sizes.sort_by(|x, y| y.total_cmp(x));
        sizes
            .into_iter()
            .map(|wide| {
                let way = way_of(random.share(), random.share());
                let young = random.share() < young_share(wide, s);
                Drawn { way, wide, young, worn: if young { 1.0 } else { worn_of(random.share()) } }
            })
            .collect()
    }
    /// Its craters as its map lays them (`Volcano::rise`), from `CRATERS_FROM` of its sphere's radius (km) on, by its world's crater rule.
    pub fn craters_on(&self, seed: u32, w: &CraterWorld, sphere_km: f64) -> Vec<Volcano> {
        if w.rate <= 0.0 || w.old <= 0.0 {
            return Vec::new();
        }
        let km = self.radius / 1000.0;
        let laid = |c: Drawn| {
            let (deep, high, complex) = w.depths_of(c.wide, c.worn);
            let radius = c.wide / 2.0 / km;
            let kind = if complex { Kind::Basin } else { Kind::Impact };
            Volcano { at: self.on_map(c.way), kind, wide: 2.0 * radius, high, crater: radius, deep, age: if c.young { 0.0 } else { 1.0 }, state: State::Extinct, chain: -1 }
        };
        self.craters(seed, CraterSurface { age: w.old, rate: w.rate }, CRATERS_FROM * sphere_km).into_iter().map(laid).collect()
    }
    /// A way of its own on its map.
    pub fn on_map(&self, o: V3) -> V3 {
        let [m0, m2] = self.meridian;
        [o[0] * m0 + o[1] * m2, o[2], o[0] * m2 - o[1] * m0]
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

#[cfg(test)]
mod tests {
    /// The near land knows such a moon by its radius (its ice lies over its rock, however high its lumps stand): the same one.
    #[test]
    fn the_near_land_knows_a_rock_by_the_same_radius() {
        let rules = include_str!("../../rules/made/ground.wgsl");
        let under = rules.lines().find_map(|l| l.strip_prefix("const ROCK_UNDER_: f32 = ")?.strip_suffix(';')?.parse::<f64>().ok());
        assert_eq!(under, Some(super::ROCK_UNDER));
        assert!(rules.contains("if (world_.R_ < ROCK_UNDER_) {"), "ground.wgsl asks no more whether it is one");
    }
}
