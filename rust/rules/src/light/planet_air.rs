//! Another planet's air as it shows from far off: how its light lies over its disc and round its limb, by its phase.
use base::sums::{cos, exp, pow, sin, smooth};
use serde::{Deserialize, Serialize};
use std::f64::consts::PI;

use super::{V3, each};

/// Its scale height, its radii; straight up, by colour: what its gas scatters, what its dust and its haze do, what all of it takes; how far forward those two
/// send light; its clouds' share of its face, what their deck alone reflects.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct PlanetAir {
    pub height: f64,
    pub rayleigh: V3,
    pub mie: V3,
    pub takes: V3,
    pub g: f64,
    pub clouds: f64,
    pub deck: f64,
}
/// How far up a way grazing it is still drawn, its scale heights.
const AIR_REACH: f64 = 9.0;
/// How far out it is drawn, its planet's radii.
pub fn reach_of(air: Option<&PlanetAir>) -> f64 {
    1.0 + air.map_or(0.0, |a| AIR_REACH * a.height)
}

const RAY: f64 = 3.0 / (16.0 * PI);
const HG: f64 = 1.0 / (4.0 * PI);
impl PlanetAir {
    fn chap(&self) -> f64 {
        (PI / 2.0 / self.height).sqrt()
    }
    /// What it takes of the sunlight, less what its dust and its haze send on.
    fn forward(&self) -> V3 {
        each(|c| self.takes[c] - self.g * self.mie[c])
    }
    /// Its sun's light coming at the sine `e`: how many times its air straight up it crosses, how much of the air it lights from the top down, how high up.
    fn sun_way(&self, e: f64) -> [f64; 3] {
        let chap = self.chap();
        if e >= 0.0 {
            return [chap.min(1.0 / e.max(1e-3)), 1.0, 0.0];
        }
        let high = (1.0 / (1.0 - e * e).max(1e-6).sqrt() - 1.0) / self.height;
        [chap * (2.0 - exp(-high)), exp(-high), high]
    }
    /// `c`: the cosine between its sun and the way the eye looks.
    fn scattered(&self, c: f64) -> V3 {
        let g = self.g;
        let hg = (HG * (1.0 - g * g)) / pow((1.0 + g * g - 2.0 * g * c).max(1e-6), 1.5);
        each(|k| (self.rayleigh[k] * RAY * (1.0 + c * c) + self.mie[k] * hg) / self.takes[k].max(1e-6))
    }
    /// What it sends the eye over its face, the eye's way `m` times its air straight up.
    fn face(&self, e: f64, m: f64, c: f64) -> V3 {
        let ([m0, top, _], f, s) = (self.sun_way(e), self.forward(), self.scattered(c));
        each(|k| {
            let t = self.takes[k].max(1e-6);
            let m1 = (m0 * f[k]) / t;
            ((s[k] * m) / (m + m1)) * (1.0 - exp(-t * top * (m + m1)))
        })
    }
    /// And along a way grazing it, `z` scale heights up.
    fn limb(&self, e: f64, z: f64, column: f64, c: f64) -> V3 {
        let ([m0, _, high], f, s) = (self.sun_way(e), self.forward(), self.scattered(c));
        let lit = if e >= 0.0 { 1.0 } else { exp(-(high - z).max(0.0)) };
        each(|k| s[k] * lit * exp(-f[k] * m0 * exp(-high.max(z))) * (1.0 - exp(-self.takes[k] * column)))
    }
    fn through(&self, m: f64) -> V3 {
        each(|k| {
            let scatters = self.rayleigh[k] + (1.0 - self.g) * self.mie[k];
            let swallows = (self.takes[k] - self.rayleigh[k] - self.mie[k]).max(0.0);
            (exp(-swallows * m) * 2.0) / (2.0 + scatters * m)
        })
    }
    fn back(&self) -> V3 {
        each(|k| {
            let scatters = self.rayleigh[k] + (1.0 - self.g) * self.mie[k];
            scatters / (2.0 + scatters)
        })
    }
    fn under(&self, g: f64) -> f64 {
        let d = self.deck;
        self.clouds * (d + ((1.0 - d) * (1.0 - d) * g) / (1.0 - d * g)) + (1.0 - self.clouds) * g
    }
}

/// A place of its face, per light on it, whatever its ground: what comes from its air by itself, and what for each share its ground gives back
/// (`given_back`); its sun's cosine `mu0` over it, the eye's `mu`.
fn face_parts(air: Option<&PlanetAir>, lambert: bool, mu: f64, mu0: f64, c: f64) -> [V3; 2] {
    let lit = mu0.max(0.0);
    let Some(air) = air.filter(|_| !lambert) else {
        return [[0.0; 3], [if lambert { lit / PI } else { lit / (lit + mu.max(1e-3)) / (4.0 * PI) }; 3]];
    };
    let chap = air.chap();
    let m = chap.min(1.0 / mu.max(1e-3));
    let (down, up) = (air.through(chap.min(1.0 / lit.max(1e-3))), air.through(m));
    [air.face(mu0, m, c), each(|k| (lit / PI) * (down[k] * up[k]))]
}
/// The share of the light that has come down which leaves its ground upwards: what it reflects, its clouds over it, and what its air sends down again.
fn given_back(air: Option<&PlanetAir>, lambert: bool, ground: V3) -> V3 {
    let Some(air) = air.filter(|_| !lambert) else { return ground };
    let back = air.back();
    each(|k| {
        let under = air.under(ground[k]);
        under / (1.0 - back[k] * under)
    })
}
/// Round its limb, `q` of its radii from its middle.
pub fn limb_light(air: &PlanetAir, q: f64, e: f64, c: f64) -> V3 {
    let z = (q - 1.0) / air.height;
    let fade = 1.0 - smooth(AIR_REACH - 2.0, AIR_REACH, z);
    air.limb(e, z, 2.0 * air.chap() * exp(-z), c).map(|v| v * fade)
}

/// All its face's and its limb's light at a phase, whatever its ground: worked out once (some 1,900 places of it, 0.3 ms with air),
/// then told for any ground at no cost.
#[derive(Clone, Copy, Debug)]
pub struct Spread {
    air: V3,
    ground: V3,
}
impl Spread {
    /// `alpha`: radians, 0 full.
    pub fn of(air: Option<&PlanetAir>, lambert: bool, alpha: f64) -> Spread {
        const RINGS: usize = 24;
        const ROUND: usize = 48;
        const STEPS: usize = 16;
        let (s, c) = ([sin(alpha), cos(alpha)], -cos(alpha));
        let round: [f64; ROUND] = std::array::from_fn(|j| cos(((j as f64 + 0.5) / ROUND as f64) * 2.0 * PI));
        let mut sum = Spread { air: [0.0; 3], ground: [0.0; 3] };
        for k in 0..RINGS {
            let q = ((k as f64 + 0.5) / RINGS as f64).sqrt();
            let mu = (1.0 - q * q).sqrt();
            for way in round {
                let [own, back] = face_parts(air, lambert, mu, q * way * s[0] + mu * s[1], c);
                for n in 0..3 {
                    sum.air[n] += (own[n] * PI) / (RINGS * ROUND) as f64;
                    sum.ground[n] += (back[n] * PI) / (RINGS * ROUND) as f64;
                }
            }
        }
        if let Some(air) = air.filter(|_| !lambert) {
            let reach = reach_of(Some(air));
            for k in 0..STEPS {
                let q = 1.0 + ((k as f64 + 0.5) / STEPS as f64) * (reach - 1.0);
                for way in round {
                    let l = limb_light(air, q, way * s[0], c);
                    (0..3).for_each(|n| sum.air[n] += (l[n] * q * ((reach - 1.0) / STEPS as f64) * 2.0 * PI) / ROUND as f64);
                }
            }
        }
        sum
    }
    /// Over a ground that reflects so much, over pi (`air`, `lambert`: those it was worked out for).
    pub fn over(&self, air: Option<&PlanetAir>, lambert: bool, ground: V3) -> V3 {
        let back = given_back(air, lambert, ground);
        each(|k| ((self.air[k] + self.ground[k] * back[k]) / PI).max(1e-12))
    }
}
