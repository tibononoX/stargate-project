use base::stream::Stream;
use base::sums::{exp, fixed, pow, precise, round};
use serde::{Deserialize, Serialize};

use crate::environment::{Biome, Biome::*, Environment, MOLAR_MASS, Rock, normalized_gases, surface_temperature};
use crate::giant::GiantOrbit;
use crate::system::{Core, PlanetBody};
use crate::{clamp, log_at};

/// How a world's crust moves: in plates, one lid, a lid flooded over now and then, lava everywhere, a crust of ice, not at all.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Regime {
    Plates,
    Stagnant,
    Episodic,
    Heatpipe,
    Ice,
    Dead,
}

/// W/m².
pub const EARTH_HEAT: f64 = 0.09;
/// Tides this strong make lava everywhere.
pub const IO_TIDES: f64 = 0.8;

/// W/m².
pub fn tidal_flux(tides: f64) -> f64 {
    if tides >= IO_TIDES { 2.5 * tides } else { 0.3 * tides }
}
/// W/m²: its rock's own, less as it ages (10^9 years), and its tides'.
pub fn inner_heat(gravity: f64, age: f64, tides: f64) -> f64 {
    EARTH_HEAT * gravity * exp(-0.25 * (0.05f64.max(age) - 4.5)) + tidal_flux(tides)
}
/// How long one of so large a radius (Earth's = 1) keeps its volcanoes, 10^9 years.
pub fn active_years(radius: f64) -> f64 {
    3.0 * pow(radius / 0.3, 2.0)
}

pub fn has_water(env: &Environment) -> bool {
    let air = &env.atmosphere;
    let warmth = surface_temperature(env);
    air.pressure >= 0.05 && air.gases.h2o >= 0.0005 && warmth > -50.0 && warmth < 80.0
}

/// What a regime hangs on of a body, Earth's = 1.
#[derive(Clone, Copy, Debug)]
pub struct Bulk {
    pub mass: f64,
    pub radius: f64,
    pub gravity: f64,
    pub core: Core,
}
pub fn regime_of(env: &Environment, body: Bulk, age: f64, tides: f64) -> Regime {
    let heat = inner_heat(body.gravity, age, tides) / EARTH_HEAT;
    let warmth = surface_temperature(env);
    if heat >= 20.0 {
        Regime::Heatpipe
    } else if warmth < -120.0 && (env.biome == Ice || env.atmosphere.gases.ch4 >= 0.01) {
        Regime::Ice
    } else if body.core == Core::Solid || (age > active_years(body.radius) && tides < 0.1) {
        Regime::Dead
    } else if has_water(env) && body.mass >= 0.3 && body.mass <= 6.0 && warmth < 120.0 && age > 0.3 {
        Regime::Plates
    } else if body.mass >= 0.5 {
        Regime::Episodic
    } else {
        Regime::Stagnant
    }
}

pub fn rock_possible(rock: Rock, regime: Regime, wet: bool, air: f64, biome: Biome) -> bool {
    match rock {
        Rock::Granite | Rock::Slate => regime == Regime::Plates,
        Rock::Limestone => wet,
        Rock::Sandstone => air >= 0.003,
        Rock::Quartz => matches!(biome, Crystal | Spires),
        Rock::Basalt => true,
    }
}

/// J/kg/K, in the order of `GASES`.
const HEAT_CAPACITY: [f64; 7] = [1040.0, 918.0, 520.0, 846.0, 2220.0, 1860.0, 640.0];

/// How fast the air cools with height, °C a km.
pub fn lapse_rate(env: &Environment, gravity: f64) -> f64 {
    if env.atmosphere.pressure < 0.003 {
        return 0.0;
    }
    let (mut mass, mut heat) = (0.0, 0.0);
    for ((x, molar), capacity) in normalized_gases(&env.atmosphere).list().into_iter().zip(MOLAR_MASS).zip(HEAT_CAPACITY) {
        mass += x * molar;
        heat += x * molar * capacity;
    }
    let cp = heat / 1e-9f64.max(mass);
    6.5 * gravity * (1005.0 / cp)
}

/// The highest a range can stand, km.
pub fn peak_height(gravity: f64) -> f64 {
    9.0 / 0.1f64.max(gravity)
}
/// The highest a shield volcano can, km.
pub fn shield_height(gravity: f64) -> f64 {
    9.5 / 0.1f64.max(gravity)
}

/// A world's own turn, not the game's day.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Spin {
    pub hours: f64,
    pub retrograde: bool,
}
/// How long a giant's moon would take round it, days, by how near it goes and by its seed.
pub fn moon_days(seed: u32, orbit: GiantOrbit) -> f64 {
    let mut random = Stream::new(seed, 2020);
    random.share();
    let (lo, hi) = match orbit {
        GiantOrbit::VeryClose => (1.5, 4.0),
        GiantOrbit::Close => (4.0, 10.0),
        GiantOrbit::Far => (10.0, 20.0),
    };
    lo + random.share() * (hi - lo)
}
/// `round`: the days a giant's moon takes round it (`giant::moon_round`), one face to it.
pub fn spin_of(seed: u32, locked: bool, year_days: f64, round: Option<f64>) -> Spin {
    let mut random = Stream::new(seed, 2020);
    let (slow, pace, backwards) = (random.share(), random.share(), random.share());
    let turn = |hours: f64, retrograde: bool| Spin { hours: precise(hours, 4), retrograde };
    if locked {
        return turn(year_days * 24.0, false);
    }
    if let Some(days) = round {
        return turn(24.0 * days, false);
    }
    if slow < 0.05 { turn(24.0 * (100.0 + pace * 150.0), backwards < 0.5) } else { turn(log_at(pace, 10.0, 60.0), backwards < 0.03) }
}

/// Its water as one layer over it all, km.
pub fn water_layer(env: &Environment, seed: u32, regime: Regime, gravity: f64) -> f64 {
    let draw = Stream::new(seed, 2001).share();
    if !has_water(env) {
        return 0.0;
    }
    let (lo, hi): (f64, f64) = match env.biome {
        Undersea => (4.0, 15.0),
        Desert | Savanna | Mediterranean | Plains | Saltflat | Rocky | Crystal | Spires => (0.4, 2.0),
        Tundra | Ice | Icecave => (1.0, 3.0),
        _ => (1.5, 4.0),
    };
    let layer = lo * pow(hi / lo, draw);
    fixed(if regime == Regime::Plates { layer / 0.3f64.max(gravity).sqrt() } else { layer }, 3)
}

/// The share of it that is sea; `water`: its layer, km (`water_layer`, or by hand).
pub fn sea_share(env: &Environment, seed: u32, regime: Regime, gravity: f64, age: f64, water: f64) -> f64 {
    if regime == Regime::Ice {
        return if env.atmosphere.gases.ch4 >= 0.01 { 0.015 } else { 0.0 };
    }
    // (Where lava is everywhere, its water is steam.)
    if regime == Regime::Heatpipe || water <= 0.0 {
        return 0.0;
    }
    if regime != Regime::Plates {
        return clamp(water / (water + 2.0 / 0.1f64.max(gravity).sqrt()), 0.0, 1.0);
    }
    let continents = continent_share(seed, age);
    let basins = (1.0 - continents) * 4.5;
    let fill = water / basins;
    if fill <= 1.0 {
        return clamp((1.0 - continents) * pow(fill, 0.3) + 0.25 * continents * pow(fill, 4.0), 0.0, 1.0);
    }
    clamp(1.0 - 0.75 * continents * exp(-(water - basins) / 1.2), 0.0, 1.0)
}

/// Of a crust in plates, the share that is continent.
pub fn continent_share(seed: u32, age: f64) -> f64 {
    let most = 0.25 + Stream::new(seed, 2004).share() * 0.25;
    most * (1.0 - exp(-0.05f64.max(age) / 1.5))
}

pub fn young_ranges(seed: u32, regime: Regime) -> bool {
    regime == Regime::Plates && Stream::new(seed, 2006).share() < 0.55
}

/// What a planet's map is made from.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct GlobeLand {
    pub salt: u32,
    /// The share of it that is sea.
    pub sea: f64,
    /// The highest of its ranges and of its shields, m.
    pub peak: f64,
    pub shield: f64,
    /// °C a km.
    pub lapse: f64,
    pub regime: Regime,
    pub young: bool,
}
/// `water`: by hand, km; none: its seed's.
pub fn globe_land(env: &Environment, seed: u32, body: &PlanetBody, age: f64, water: Option<f64>) -> GlobeLand {
    let (gravity, regime) = (body.gravity, body.regime);
    let young = young_ranges(seed, regime);
    // (A world of plates has young ranges and worn ones, each belt its own age: `world::map::belts`.)
    let high = match regime {
        Regime::Plates => 0.8,
        Regime::Dead => 0.3,
        _ => 0.45,
    };
    let water = water.unwrap_or_else(|| water_layer(env, seed, regime, gravity));
    GlobeLand {
        salt: (Stream::new(seed, 2002).share() * 1_000_000.0) as u32,
        sea: fixed(sea_share(env, seed, regime, gravity, age, water), 3),
        peak: round(peak_height(gravity) * 1000.0 * high),
        shield: round(shield_height(gravity) * 1000.0 * if regime == Regime::Dead { 0.6 } else { 1.0 }),
        lapse: fixed(lapse_rate(env, gravity), 2),
        regime,
        young,
    }
}
