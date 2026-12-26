use base::sums::{log10, pow};
use rules::environment::{Environment, mean_molar_mass, normalized_gases};
use rules::palette::usable_light;
use rules::system::{PlanetBody, StarSystem, star_winds};
use serde::{Deserialize, Serialize};

pub fn clamp(x: f64) -> f64 {
    within(x, 0.0, 1.0)
}
pub fn within(x: f64, lo: f64, hi: f64) -> f64 {
    hi.min(lo.max(x))
}
pub fn lerp(a: f64, b: f64, t: f64) -> f64 {
    a + (b - a) * t
}

/// A world as its trees feel it: g; bar, g/mol, oxygen's share, carbon dioxide in millionths of a bar; its star (K) and its light (the Earth's 1); how much of
/// its star's flares come down, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TreeWorld {
    pub gravity: f64,
    pub pressure: f64,
    pub mass: f64,
    pub oxygen: f64,
    pub co2: f64,
    pub star: f64,
    pub sun: f64,
    pub harsh: f64,
}
impl TreeWorld {
    pub fn of(env: &Environment, system: &StarSystem, body: &PlanetBody) -> TreeWorld {
        let gases = normalized_gases(&env.atmosphere);
        let pressure = env.atmosphere.pressure;
        let wind = star_winds(system).first().map_or(1.0, |w| w.wind);
        let flares = clamp(log10(1f64.max(wind)) / 2.5);
        TreeWorld {
            gravity: body.gravity,
            pressure,
            mass: mean_molar_mass(&env.atmosphere),
            oxygen: gases.o2,
            co2: gases.co2 * pressure * 1e6,
            star: env.star.temperature,
            sun: env.star.insolation,
            harsh: flares * (1.0 - 0.5 * clamp(body.magnetic / 0.5)) * clamp(1.25 - 0.4 * pressure),
        }
    }
    pub fn light(&self) -> f64 {
        usable_light(self.star, self.sun)
    }
    /// Its air's weight against the Earth's, at so many °C.
    pub(crate) fn density(&self, warm: f64) -> f64 {
        ((self.pressure * self.mass) / 29.0) * (288.0 / (273.0 + warm))
    }
}

/// A year's four moments, from its summer's middle on.
pub type Four = [f64; 4];
/// Where a kind grows: °C and m a year then; what its air could dry up, m a year; m/s; how far apart its trees stand, 0 a closed wood.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct TreePlace {
    pub warmth: Four,
    pub rain: Four,
    pub drying: f64,
    pub wind: f64,
    pub open: f64,
}
fn mean_of(v: &Four) -> f64 {
    (v[0] + v[1] + v[2] + v[3]) / 4.0
}
impl TreePlace {
    pub fn mean(&self) -> f64 {
        mean_of(&self.warmth)
    }
    pub fn coldest(&self) -> f64 {
        self.warmth.iter().fold(f64::INFINITY, |least, t| least.min(*t))
    }
    /// How steady its year is, 0 to 1: all where neither its warmth nor its rain hardly changes.
    pub fn steady(&self) -> f64 {
        let half = (self.warmth.iter().fold(f64::NEG_INFINITY, |m, t| m.max(*t)) - self.coldest()) / 2.0;
        let least = self.rain.iter().fold(f64::INFINITY, |m, r| m.min(*r)) / mean_of(&self.rain).max(0.01);
        clamp((4.0 - half) / 2.5) * clamp((least - 0.3) / 0.3)
    }
    /// Its rain over what its air could dry up.
    pub fn moist(&self) -> f64 {
        mean_of(&self.rain) / 0.05f64.max(self.drying)
    }
    /// How much fire matters there: all where it is dry a part of the year.
    fn burnable(&self) -> f64 {
        let dry = self.rain.iter().zip(self.warmth).filter(|(r, t)| **r < 0.6 && *t > 5.0).count();
        clamp(1.35 - 0.6 * self.moist() + 0.5 * dry as f64 * 0.5)
    }
}

/// What a leaf makes of its air, against the Earth's: the less the warmer, for the oxygen it takes by mistake.
fn leaf_makes(w: &TreeWorld, mean: f64) -> f64 {
    let t = within(mean, 5.0, 35.0);
    let taken = 2600.0 * pow(0.57, (t - 25.0) / 10.0);
    let makes = |oxygen: f64, co2: f64| {
        let lost = (oxygen / (2.0 * taken)) * 1e6;
        let inside = 0.7 * co2;
        0.02f64.max((inside - lost) / (inside + 2.0 * lost))
    };
    makes(w.oxygen * w.pressure, w.co2) / makes(0.21, 420.0)
}
/// How long trees live between fires, against the Earth's.
fn between_fires(oxygen: f64) -> f64 {
    if oxygen < 0.185 {
        1.3
    } else if oxygen < 0.21 {
        lerp(1.3, 1.0, (oxygen - 0.185) / 0.025)
    } else {
        0.35f64.max(1.0 - (0.65 * (oxygen - 0.21)) / 0.09)
    }
}

/// What a world makes of its trees there, the Earth's 1: how high, how stout (its young more), how far their boughs reach; the tallest any could be, m; how much
/// fire shapes them, how mossy they grow old, 0 to 1; their bark, cm; how dim it is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Mark {
    pub height: f64,
    pub stout: f64,
    pub young: f64,
    pub reach: f64,
    pub ceiling: f64,
    pub burnt: f64,
    pub mossy: f64,
    pub bark: f64,
    pub dim: f64,
}
impl Mark {
    pub fn of(w: &TreeWorld, p: &TreePlace) -> Mark {
        let mean = p.mean();
        let fire = p.burnable();
        let blown = within(p.wind / 3.0, 0.6, 2.0);
        let push = w.density(mean) * blown;
        let load = 0.5 * w.gravity + 0.5 * push;
        let earths = 0.5 + 0.5 * blown * (288.0 / (273.0 + mean));
        let light = w.light();
        let lives = lerp(1.0, between_fires(w.oxygen), fire);
        let burnt = clamp((w.oxygen - 0.215) / 0.065) * fire;
        // (Twice our light is worth a fifth more.)
        let lit = (1.5 * light) / (light + 0.5);
        Mark {
            height: pow(leaf_makes(w, mean) * lit * lives * (earths / load), 0.25),
            stout: (load / earths).sqrt(),
            young: ((0.7 * w.gravity + 0.3 * push) / (0.7 + 0.3 * (2.0 * earths - 1.0)) / (load / earths)).sqrt(),
            reach: within(pow(w.gravity, -1.0 / 3.0), 0.7, 1.35),
            ceiling: 187.0 / (w.gravity + 0.5),
            burnt,
            mossy: clamp((0.19 - w.oxygen) / 0.02) * clamp(p.moist() - 0.7),
            bark: 1.2 + 3.6 * burnt + 0.6 * fire,
            dim: clamp(1.0 - light),
        }
    }
}
