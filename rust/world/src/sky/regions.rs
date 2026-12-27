//! A sun's restless regions (docs/rust-plan/19-the-suns/08-a-suns-life.md): where they lie on it, and the arches and the fans of threads that stand in them. Told once a frame for the
//! card's shaders (draw/shaders/close.wgsl `sunBows_`, life.wgsl `sunFans_`), which worked them out again for every pixel.
use base::sums::{exp, log, sin_cos};
use rules::light::V3;
use rules::vec3::{add3, cross3, dot3, scale3};
use std::f64::consts::PI;

use super::faces::{SunTold, four};
use super::hour::unit;

/// The most regions a sun has.
pub const REGIONS: usize = 14;
/// How many arches stand in one of a sun that lives, and fans at the most.
pub const ARCHES: usize = 3;
pub const FANS: usize = 7;
/// One of either, as the shaders take it: the way to its foot, and how tall it is, in radii (0: there is none); then an arch's way along the ground and half its width, or the way a
/// fan's plane looks and how far it leans in it.
pub type Stands = [[f32; 4]; 2];

impl SunTold {
    /// Its restless regions laid where its arches stand: on its spots, as many as it has, then in the two belts spots keep to; two in five of them great ones; and what stands in each.
    /// By the shader's own numbers (`sunThree_`), which have the rest of each.
    pub fn settled(&mut self) {
        let [prime, north] = [self.prime, self.north].map(way);
        let (third, own, spots) = (cross3(prime, north), self.prime[3] as u32, self.disc[3] as usize);
        for i in 0..REGIONS.min(self.close[1] as usize) {
            let [a, b] = [5, 6].map(|n| three([i as u32 + 1, own, n]));
            let z = (0.12 + 0.5 * a[0]) * if a[1] < 0.5 { 1.0 } else { -1.0 };
            let ((sin, cos), flat) = (sin_cos(2.0 * PI * a[2]), (1.0 - z * z).sqrt());
            let belt = add3(scale3(add3(scale3(prime, cos), scale3(third, sin)), flat), scale3(north, z));
            let up = self.spots.get(i).filter(|_| i < spots).map_or(belt, |s| unit(way(*s)));
            let reach = between(0.045, 0.15, b[1] * b[1]) * if a[0] > 0.6 { 1.15 } else { 0.75 };
            self.places[i] = four(up, reach);
            self.bows[i] = [0, 1, 2].map(|j| arch(up, north, reach, (a, b), j));
            self.fans[i] = core::array::from_fn(|j| {
                let [a, b] = [71, 72].map(|n| three([i as u32, own + j as u32, n]));
                if a[0] > 0.85 { [[0.0; 4]; 2] } else { fan(up, north, reach, (a, b)) }
            });
        }
    }
    /// The arch its flare lights, where that is.
    pub(super) fn flared(&mut self) {
        let own = self.prime[3] as u32;
        let [mut foot, along] = arch(unit(way(self.flare)), way(self.north), 0.1, (three([0, own, 5]), three([0, own, 6])), 0);
        // (Taller than another there would be, and as much wider.)
        foot[3] *= 1.3;
        self.flares = [foot, [along[0], along[1], along[2], along[3] * 1.3]];
    }
}
fn way(v: [f32; 4]) -> V3 {
    [0, 1, 2].map(|c| f64::from(v[c]))
}
/// Between two ways square to `up`, that one of them, so far round from the east. (By the star's own north: they stay as they are however the sky is turned.)
fn round(up: V3, north: V3, turned: f64) -> V3 {
    let east = unit(cross3(north, up));
    let (sin, cos) = sin_cos(turned);
    add3(scale3(east, cos), scale3(cross3(up, east), sin))
}
/// The `j`th arch of a region, each lower than the last and turned its own way, by two of the region's numbers.
fn arch(at: V3, north: V3, reach: f64, (a, b): (V3, V3), j: usize) -> Stands {
    let mut up = at;
    if j > 0 {
        let aside = add3(scale3(round(at, north, 0.0), a[1] - 0.5), scale3(round(at, north, 0.5 * PI), a[2] - 0.5));
        up = unit(add3(at, scale3(aside, reach * [0.0, 1.6, -1.8][j])));
    }
    let tall = (0.045 + 0.105 * b[1] * b[1]) * [1.0, 0.62, 0.38][j];
    [four(up, tall), four(round(up, north, PI * b[0] + 0.8 * j as f64), tall * (0.45 + 0.45 * b[2]))]
}
/// A fan of a region, that leans out from its middle, its plane turned any way.
fn fan(at: V3, north: V3, reach: f64, (a, b): (V3, V3)) -> Stands {
    let aside = round(at, north, 2.0 * PI * a[1]);
    let up = unit(add3(at, scale3(aside, reach * (0.35 + 0.6 * a[2]))));
    let along = round(up, north, PI * b[0]);
    let over = unit(add3(cross3(up, along), scale3(up, 0.5 * (b[1] - 0.5))));
    [four(up, reach * (1.1 + 1.9 * b[2] * b[2])), four(over, 0.8 * dot3(aside, along))]
}
/// Between two amounts by their logarithms.
fn between(a: f64, b: f64, share: f64) -> f64 {
    exp(log(a) + (log(b) - log(a)) * share)
}
/// `sunThree_` (close.wgsl): three numbers of a place, each 0 to 1.
fn three(at: [u32; 3]) -> V3 {
    let mixed = |v: &mut [u32; 3]| {
        v[0] = v[0].wrapping_add(v[1].wrapping_mul(v[2]));
        v[1] = v[1].wrapping_add(v[2].wrapping_mul(v[0]));
        v[2] = v[2].wrapping_add(v[0].wrapping_mul(v[1]));
    };
    let mut v = at.map(|c| c.wrapping_mul(1_664_525).wrapping_add(1_013_904_223));
    mixed(&mut v);
    v = v.map(|c| c ^ (c >> 16));
    mixed(&mut v);
    v.map(|c| f64::from(c >> 8) / 16_777_215.0)
}
