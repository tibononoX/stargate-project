mod decks;
mod sky_at;
mod wind;

use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{cos, exp, log, pow, sin};
use serde::ser::SerializeMap;
use serde::{Deserialize, Serialize, Serializer};

use crate::calendar::{season_turn, seasonal_temperature, tidal_heat};
use crate::environment::{Biome, Biome::*, Environment, Season, normalized_gases, sun_clock, surface_temperature};
use crate::system::planet_body;
use crate::{HOUR, MINUTE};
pub use decks::decks_of;
pub use sky_at::{Round, Skies};
pub use wind::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum WeatherKind {
    Clear,
    Few,
    Scattered,
    Cloudy,
    Rain,
    Storm,
    Fog,
    Mist,
    Snow,
    Blizzard,
    Dust,
    Ash,
}
use WeatherKind::*;
pub const WEATHERS: [WeatherKind; 12] = [Clear, Few, Scattered, Cloudy, Rain, Storm, Fog, Mist, Snow, Blizzard, Dust, Ash];

/// What falls as rain.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Liquid {
    Water,
    Methane,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Front {
    /// A low comes.
    Warm,
    /// Showers, then it clears.
    Cold,
}

/// From 0 to 1 each, but the warmth and the power.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Weather {
    pub kind: WeatherKind,
    /// Of clouds.
    pub cover: f64,
    pub rain: f64,
    pub snow: f64,
    pub fog: f64,
    pub dust: f64,
    pub ash: f64,
    pub wind: f64,
    /// Its storm clouds.
    pub dark: f64,
    pub lightning: f64,
    pub liquid: Liquid,
    /// Rain and snow together: a part of both.
    pub sleet: f64,
    pub hail: f64,
    /// At the gate, °C.
    pub temperature: f64,
    /// The share of its sun its giant hides.
    pub eclipse: f64,
    pub front: Option<Front>,
    pub layers: Layers,
    /// A storm's, as it moves off overhead.
    pub anvil: f64,
    /// How violent this world's weather is (`storm_power`).
    pub power: f64,
}
/// How much of the sky each sort of cloud covers.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
pub struct Layers {
    pub high: f64,
    pub mid: f64,
    pub low: f64,
    pub convective: f64,
}

/// How often a biome has each weather, before its air has its say. (Their order is that of a sum.)
pub const fn climates(biome: Biome) -> &'static [(WeatherKind, f64)] {
    match biome {
        Biome::Forest => &[(Clear, 0.42), (Cloudy, 0.22), (Rain, 0.2), (Fog, 0.1), (Storm, 0.06)],
        Jungle => &[(Clear, 0.22), (Cloudy, 0.15), (Rain, 0.35), (Fog, 0.12), (Storm, 0.16)],
        Plains => &[(Clear, 0.5), (Cloudy, 0.2), (Rain, 0.14), (Storm, 0.1), (Fog, 0.06)],
        Swamp => &[(Clear, 0.15), (Cloudy, 0.2), (Rain, 0.25), (Fog, 0.35), (Storm, 0.05)],
        Desert => &[(Clear, 0.75), (Cloudy, 0.06), (Dust, 0.16), (Storm, 0.03)],
        Beach => &[(Clear, 0.5), (Cloudy, 0.16), (Rain, 0.14), (Fog, 0.1), (Storm, 0.1)],
        Ice => &[(Clear, 0.4), (Cloudy, 0.2), (Snow, 0.25), (Blizzard, 0.1), (Fog, 0.05)],
        Tundra => &[(Clear, 0.35), (Cloudy, 0.25), (Snow, 0.2), (Fog, 0.1), (Blizzard, 0.1)],
        Taiga => &[(Clear, 0.35), (Cloudy, 0.25), (Rain, 0.13), (Snow, 0.12), (Fog, 0.15)],
        Savanna => &[(Clear, 0.6), (Cloudy, 0.1), (Storm, 0.15), (Rain, 0.05), (Dust, 0.1)],
        Mediterranean => &[(Clear, 0.7), (Cloudy, 0.1), (Rain, 0.1), (Storm, 0.05), (Fog, 0.05)],
        Volcanic => &[(Clear, 0.4), (Cloudy, 0.2), (Ash, 0.3), (Storm, 0.1)],
        Rocky => &[(Clear, 0.6), (Cloudy, 0.15), (Dust, 0.25)],
        Crystal => &[(Clear, 0.5), (Cloudy, 0.2), (Mist, 0.3)],
        Fungal => &[(Clear, 0.18), (Cloudy, 0.22), (Rain, 0.2), (Fog, 0.25), (Mist, 0.15)],
        Frond => &[(Clear, 0.36), (Cloudy, 0.18), (Rain, 0.24), (Fog, 0.08), (Mist, 0.04), (Storm, 0.1)],
        Lantern => &[(Clear, 0.16), (Cloudy, 0.18), (Rain, 0.2), (Fog, 0.28), (Mist, 0.14), (Storm, 0.04)],
        Heath => &[(Clear, 0.25), (Cloudy, 0.25), (Rain, 0.25), (Fog, 0.17), (Storm, 0.08)],
        Saltflat => &[(Clear, 0.8), (Cloudy, 0.05), (Dust, 0.13), (Storm, 0.02)],
        Geothermal => &[(Clear, 0.32), (Cloudy, 0.2), (Fog, 0.2), (Mist, 0.12), (Rain, 0.1), (Snow, 0.06)],
        Floaters => &[(Clear, 0.38), (Cloudy, 0.16), (Mist, 0.2), (Rain, 0.18), (Fog, 0.08)],
        Spires => &[(Clear, 0.62), (Cloudy, 0.12), (Dust, 0.12), (Rain, 0.08), (Storm, 0.06)],
        Undersea => &[(Clear, 0.42), (Cloudy, 0.2), (Rain, 0.16), (Fog, 0.08), (Storm, 0.14)],
        Cavern => &[(Clear, 0.55), (Cloudy, 0.25), (Rain, 0.12), (Fog, 0.08)],
        Icecave => &[(Clear, 0.5), (Cloudy, 0.3), (Snow, 0.2)],
    }
}

/// A share for each weather.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Odds([f64; 12]);
impl Odds {
    pub fn of(&self, kind: WeatherKind) -> f64 {
        self.0[kind as usize]
    }
}
impl Serialize for Odds {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        let mut map = to.serialize_map(None)?;
        for kind in WEATHERS.into_iter().filter(|k| self.of(*k) > 0.0) {
            map.serialize_entry(&kind, &self.of(kind))?;
        }
        map.end()
    }
}

/// The mildest and the most violent, against an ordinary world's.
pub const STORM_POWER: (f64, f64) = (0.4, 5.0);

pub(crate) fn clamp01(v: f64) -> f64 {
    1f64.min(0f64.max(v))
}
pub(crate) fn smooth01(v: f64) -> f64 {
    let x = clamp01(v);
    x * x * (3.0 - 2.0 * x)
}

/// How violent a world's weather is, an ordinary one's = 1.
pub fn storm_power(env: &Environment, seed: u32) -> f64 {
    storm_power_under(env, seed, planet_body(env, seed).gravity)
}
/// The same, its gravity known (Earth's = 1).
pub fn storm_power_under(env: &Environment, seed: u32, gravity: f64) -> f64 {
    let x = normalized_gases(&env.atmosphere);
    let celsius = surface_temperature(env);
    let methane = celsius < -150.0;
    let (share, gas) = if methane { (x.ch4, 518.0) } else { (x.h2o, 461.5) };
    let vapour = (env.atmosphere.pressure * 1e5 * share) / (gas * 40f64.max(celsius + 273.15));
    let column = (vapour * 2200.0) / 0.1f64.max(gravity);
    let mut random = Stream::new(seed, 99);
    let mut bell = || (-2.0 * log(1.0 - random.share())).sqrt() * cos(2.0 * PI * random.share());
    let own = exp(0.42 * bell());
    let blows = climates(env.biome).iter().any(|(k, _)| matches!(k, Dust | Blizzard));
    let gales = if blows { 0.9 * exp(0.42 * bell()) } else { 0.0 };
    let warm = if methane { 0.6 } else { smooth01((celsius + 10.0) / 40.0) };
    let wet = (column / 20.0).sqrt() * (0.5 + 0.8 * warm) * own;
    STORM_POWER.1.min(STORM_POWER.0.max(wet.max(gales)))
}

/// What falls, mm an hour of water.
pub fn rain_rate(rain: f64, snow: f64, lightning: f64, power: f64) -> f64 {
    let falls = clamp01(rain + snow);
    if falls <= 0.0 {
        return 0.0;
    }
    14.0 * pow(falls, 2.0) * pow(power, 0.6) + 60.0 * lightning * pow(power, 0.85) * 1f64.min(falls * 1.5)
}

/// What an air makes of a weather, or forbids.
fn allowed(kind: WeatherKind, env: &Environment, temperature: f64, heat: f64) -> WeatherKind {
    let air = &env.atmosphere;
    let x = normalized_gases(air);
    let p = air.pressure;
    if p < 0.003 {
        return Clear;
    }
    if kind == Dust {
        return if air.dust > 0.01 || matches!(env.biome, Desert | Rocky | Saltflat) { Dust } else { Clear };
    }
    if p < 0.05 {
        return if matches!(kind, Cloudy | Few | Scattered) && air.clouds > 0.05 { Few } else { Clear };
    }
    let methane = x.ch4 > 0.01 && temperature < -150.0;
    let water = x.h2o > 0.001 && temperature > -1.0 && temperature < 100.0;
    let ice = x.h2o > 0.0003 && temperature <= -1.0 && temperature > -120.0;
    let falls = |wet: WeatherKind, white: WeatherKind| match () {
        _ if water || methane => wet,
        _ if ice => white,
        _ => Cloudy,
    };
    let freezes = |wet: WeatherKind, white: WeatherKind| match () {
        _ if ice => white,
        _ if water => wet,
        _ => Cloudy,
    };
    match kind {
        Rain => falls(Rain, Snow),
        Storm => falls(Storm, Blizzard),
        Snow => freezes(Rain, Snow),
        Blizzard => freezes(Storm, Blizzard),
        Fog if water || ice || methane || air.haze > 0.2 => Fog,
        Fog => Clear,
        Ash if env.biome == Volcanic || x.so2 > 0.005 || heat > 0.3 => Ash,
        Ash => Cloudy,
        other => other,
    }
}

/// How often each weather comes, its air's say had: in its season at `now`; without it, the year through.
pub fn climate(env: &Environment, seed: Option<u32>, now: Option<f64>) -> Odds {
    climate_of(env, seed, now, seed.map_or(0.0, |seed| tidal_heat(env, seed)))
}
/// `heat`: its tides'.
fn climate_of(env: &Environment, seed: Option<u32>, now: Option<f64>, heat: f64) -> Odds {
    let temperature = seed.map_or_else(|| surface_temperature(env), |seed| seasonal_temperature(env, seed, now));
    let wetness = 1.6f64.min(env.atmosphere.clouds / 0.45);
    let dustiness = 1.0 + env.atmosphere.dust * 4.0;
    let turn = seed.zip(now).map(|(seed, now)| season_turn(env, seed, now));
    let fair = if matches!(env.biome, Desert | Rocky | Ice | Mediterranean) { [0.6, 0.25, 0.15] } else { [0.34, 0.33, 0.33] };
    let mut odds = Odds::default();
    let mut total = 0.0;
    let mut add = |kind: WeatherKind, share: f64| {
        let scaled = share
            * match kind {
                Dust => dustiness,
                Clear | Ash => 1.0,
                _ => wetness,
            };
        if scaled > 0.0 {
            odds.0[allowed(kind, env, temperature, heat) as usize] += scaled;
            total += scaled;
        }
    };
    for &(kind, share) in climates(env.biome) {
        let season = |t: crate::calendar::SeasonTurn| (1.0 - t.share) * season_share(env.biome, t.from, kind) + t.share * season_share(env.biome, t.to, kind);
        let share = share * turn.map_or(1.0, season);
        if kind == Clear {
            [Clear, Few, Scattered].into_iter().zip(fair).for_each(|(kind, part)| add(kind, share * part));
        } else {
            add(kind, share);
        }
    }
    if heat > 0.3 {
        add(Ash, 0.07 * heat);
        if matches!(env.biome, Geothermal | Volcanic) {
            add(Mist, 0.05 * heat);
        }
    }
    if total <= 0.0 {
        odds.0[Clear as usize] = 1.0;
        return odds;
    }
    Odds(odds.0.map(|v| v / total))
}

/// How a season changes a weather's share.
fn season_share(biome: Biome, season: Option<Season>, kind: WeatherKind) -> f64 {
    let Some(season) = season else { return 1.0 };
    let wet = matches!(kind, Rain | Storm | Snow | Blizzard);
    let one = |wets: f64, what: WeatherKind, whats: f64, rest: f64| match () {
        _ if wet => wets,
        _ if kind == what => whats,
        _ => rest,
    };
    match (biome, season) {
        (Savanna, Season::Wet) => one(2.4, Dust, 0.15, 0.8),
        (Savanna, _) => one(0.2, Dust, 1.7, 1.1),
        (Mediterranean, Season::Summer) => one(0.25, Clear, 1.25, 1.0),
        (Mediterranean, Season::Winter | Season::Autumn) => one(1.8, Clear, 0.85, 1.0),
        (Desert | Saltflat, Season::Winter) => one(1.8, Dust, 1.0, 1.0),
        (Desert | Saltflat, Season::Summer) => one(0.6, Dust, 1.4, 1.0),
        (Jungle | Frond, Season::Summer) => one(1.35, Dust, 0.9, 0.9),
        (Jungle | Frond, Season::Winter) => one(0.75, Dust, 1.1, 1.1),
        (Mediterranean | Desert | Saltflat | Jungle | Frond, _) => 1.0,
        (_, Season::Summer) if kind == Storm => 1.8,
        (_, Season::Winter) if kind == Storm => 0.25,
        (_, Season::Autumn | Season::Winter) if kind == Fog => 1.35,
        (_, Season::Summer) if kind == Fog => 0.7,
        _ => 1.0,
    }
}

/// How long the weather takes to change by much, ms.
pub fn spell_ms(env: &Environment) -> f64 {
    20f64.min(4f64.max(env.day.minutes * 0.33)) * MINUTE
}
/// The slowest of what passes over, ms a round.
pub fn system_ms(env: &Environment) -> f64 {
    (8.0 * HOUR).min(HOUR.max(4.0 * env.day.minutes * MINUTE))
}

/// A weather's parts, `i` of its full strength.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize)]
pub struct Parts {
    pub cover: f64,
    pub rain: f64,
    pub snow: f64,
    pub fog: f64,
    pub dust: f64,
    pub ash: f64,
    pub wind: f64,
    pub dark: f64,
    pub lightning: f64,
}
pub fn parts_of(kind: WeatherKind, i: f64) -> Parts {
    let none = Parts { wind: 0.1, ..Parts::default() };
    match kind {
        Clear => none,
        Few => Parts { cover: 0.15 + 0.1 * i, wind: 0.15, ..none },
        Scattered => Parts { cover: 0.35 + 0.15 * i, wind: 0.2, ..none },
        Cloudy => Parts { cover: 0.75 + 0.2 * i, wind: 0.2, ..none },
        Rain => Parts { cover: 0.8 + 0.2 * i, rain: 0.35 + 0.55 * i, fog: 0.12 * i, wind: 0.25 + 0.2 * i, dark: 0.25 * i, ..none },
        Storm => Parts { cover: 1.0, rain: 0.75 + 0.25 * i, fog: 0.1, wind: 0.6 + 0.4 * i, dark: 0.55 + 0.35 * i, lightning: 0.5 + 0.5 * i, ..none },
        Fog => Parts { cover: 0.35, fog: 0.5 + 0.45 * i, wind: 0.05, ..none },
        Mist => Parts { cover: 0.2, fog: 0.4 + 0.4 * i, wind: 0.05, ..none },
        Snow => Parts { cover: 0.85, snow: 0.35 + 0.55 * i, fog: 0.1 + 0.15 * i, wind: 0.15 + 0.2 * i, dark: 0.1, ..none },
        Blizzard => Parts { cover: 1.0, snow: 0.9 + 0.1 * i, fog: 0.45 + 0.35 * i, wind: 0.8 + 0.2 * i, dark: 0.25, ..none },
        Dust => Parts { dust: 0.5 + 0.5 * i, wind: 0.6 + 0.4 * i, ..none },
        Ash => Parts { cover: 0.55 + 0.3 * i, ash: 0.4 + 0.6 * i, fog: 0.15 * i, dark: 0.35 * i, ..none },
    }
}

/// The weather at `now` (the server's, ms), everything worked out anew: who asks again and again keeps a `Skies`. `forced`: one to be shown.
pub fn weather_at(env: &Environment, seed: u32, now: f64, forced: Option<WeatherKind>) -> Weather {
    let skies = Skies::of(env, seed, planet_body(env, seed).gravity);
    forced.map_or_else(|| skies.at(now), |kind| skies.shown(kind, now))
}
/// The weather round a moment, its season's climate worked out once.
pub fn weather_round(env: &Environment, seed: u32, now: f64) -> Round {
    Skies::of(env, seed, planet_body(env, seed).gravity).round(now)
}

/// At the gate, °C; `mean`: its season's (none: worked out).
pub fn local_temperature(env: &Environment, seed: u32, now: f64, mean: Option<f64>) -> f64 {
    let mean = mean.unwrap_or_else(|| seasonal_temperature(env, seed, Some(now)));
    warmth_by_day(env, mean, sun_clock(env, seed, now).1.altitude)
}
fn warmth_by_day(env: &Environment, mean: f64, altitude: f64) -> f64 {
    let air = &env.atmosphere;
    let dry = if normalized_gases(air).h2o < 0.005 { 4.0 } else { 0.0 };
    let swing = 25f64.min(4.0 + 10.0 * 0f64.max(1.0 - air.pressure) + dry);
    mean + swing * (-1f64).max(1f64.min(altitude / 35.0))
}

/// Gusts' sines; kept here for `wind` and `sky_at` alike.
fn swayed(now: f64, seed: u32) -> f64 {
    0.9 + 0.1 * sin(now / 37_000.0 + f64::from(seed)) * sin(now / 13_000.0 + f64::from(seed) * 0.5)
}
