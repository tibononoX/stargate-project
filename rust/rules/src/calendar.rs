use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{acos, atan2, cos, fixed, pow, round, sin, tan};
use serde::{Deserialize, Serialize};

use crate::environment::{Biome, Biome::*, Environment, Season, Variant, surface_temperature, variant_season, variants};
use crate::giant::{GiantKind, GiantOrbit, planet_giant};
use crate::orbits::ahead_of_even;
use crate::{HOUR, MINUTE, RAD, log_at};

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Year {
    /// Real ones.
    pub hours: f64,
    /// Its axis's, degrees.
    pub tilt: f64,
    /// Where in its year it was at the epoch, 0 to 1, at an even pace.
    pub offset: f64,
    /// How oval its way round its sun is, and when along it it is nearest, radians of its year from the north's summer solstice (its system's,
    /// `SystemBodies::round_of`): its seasons go at Kepler's pace, quicker near its sun (docs/planet-plan/03-orbits.md). (0, 0) where none was told:
    /// evenly, as today's.
    #[serde(skip)]
    pub round: (f64, f64),
}

pub const YEAR_HOURS: (f64, f64) = (8.0, 840.0);

/// The year chooses their look.
pub const SEASONAL_BIOMES: [Biome; 4] = [Forest, Taiga, Tundra, Savanna];
pub fn is_seasonal(biome: Biome) -> bool {
    SEASONAL_BIOMES.contains(&biome)
}

/// °C for what the sunlight swings between solstices.
const fn swing(biome: Biome) -> f64 {
    match biome {
        Cavern | Icecave => 2.0,
        Undersea => 4.0,
        Jungle => 6.0,
        Beach => 8.0,
        Savanna | Frond => 9.0,
        Volcanic | Swamp | Fungal | Lantern | Heath | Floaters => 12.0,
        Crystal | Mediterranean | Geothermal => 15.0,
        Spires => 16.0,
        Forest | Ice => 20.0,
        Rocky | Desert | Saltflat => 22.0,
        Plains => 24.0,
        Tundra => 26.0,
        Taiga => 28.0,
    }
}

/// The share of a year the warmth is behind the sunlight.
pub const LAG: f64 = 0.12;

fn step(v: f64, step: f64) -> f64 {
    fixed(round(v / step) * step, 6)
}

fn rolled_year(env: &Environment, seed: u32) -> Year {
    let mut random = Stream::new(seed, 76);
    let hours = log_at(random.share(), YEAR_HOURS.0, YEAR_HOURS.1);
    let roll = random.share();
    let mut tilt = if roll < 0.12 {
        random.share() * 8.0
    } else if roll < 0.85 {
        10.0 + random.share() * 25.0
    } else {
        35.0 + random.share() * 35.0
    };
    // (Four of its days at least; seasons where its biome is made of them.)
    let hours = hours.max((4.0 * env.day.minutes) / 60.0);
    if is_seasonal(env.biome) {
        tilt = tilt.max(12.0);
    }
    if env.day.locked.is_some() {
        tilt = 0.0;
    }
    Year { hours: step(hours, 0.01), tilt: step(tilt, 0.1), offset: step(random.share(), 0.001), round: (0.0, 0.0) }
}

/// The one told by hand, else its giant's, else its own.
pub fn year_of(env: &Environment, seed: u32) -> Year {
    if let Some(year) = env.year {
        return year;
    }
    let Some(giant) = planet_giant(seed, Some(env)) else { return rolled_year(env, seed) };
    let mut random = Stream::new(seed, 77);
    let hours = log_at(random.share(), 48.0, YEAR_HOURS.1).max((4.0 * env.day.minutes) / 60.0);
    let tilt = 90f64.min(giant.tilt.abs() * if giant.kind == GiantKind::Ice { 1.5 } else { 1.0 });
    Year { hours: step(YEAR_HOURS.0.max(hours), 0.01), tilt: step(tilt, 0.1), offset: step(random.share(), 0.001), round: (0.0, 0.0) }
}

impl Year {
    /// 0 the north's spring equinox, 0.25 its summer solstice: where its sun is along its year, at Kepler's pace (`round`).
    pub fn phase(&self, now: f64) -> f64 {
        let t = now / (self.hours * HOUR) + self.offset;
        let even = t - t.floor();
        let (e, nearest) = self.round;
        if e <= 0.0 {
            return even;
        }
        let p = even + ahead_of_even(2.0 * PI * (even - 0.25) - nearest, e) / (2.0 * PI);
        p - p.floor()
    }
    /// The sun's, degrees.
    pub fn declination(&self, now: f64) -> f64 {
        declination_at(self.tilt, self.phase(now))
    }
}

pub fn year_phase(env: &Environment, seed: u32, now: f64) -> f64 {
    year_of(env, seed).phase(now)
}
pub fn declination_at(tilt: f64, phase: f64) -> f64 {
    tilt * sin(2.0 * PI * phase)
}
pub fn sun_declination(env: &Environment, seed: u32, now: f64) -> f64 {
    year_of(env, seed).declination(now)
}

/// A day's mean, as a share of the light of a sun straight overhead.
pub fn daily_sunlight(latitude: f64, declination: f64) -> f64 {
    let (phi, delta) = (latitude * RAD, declination * RAD);
    let x = -tan(phi) * tan(delta);
    let h0 = if x >= 1.0 {
        0.0
    } else if x <= -1.0 {
        PI
    } else {
        acos(x)
    };
    0f64.max((h0 * sin(phi) * sin(delta) + cos(phi) * cos(delta) * sin(h0)) / PI)
}
fn mean_sunlight(latitude: f64, tilt: f64) -> f64 {
    (0..48).fold(0.0, |sum, i| sum + daily_sunlight(latitude, declination_at(tilt, (f64::from(i) + 0.5) / 48.0))) / 48.0
}

/// How much an air holds the seasons back.
fn damping(env: &Environment) -> f64 {
    let p = env.atmosphere.pressure;
    if p < 0.05 { 1.3 } else { 1.0 / (1.0 + 0f64.max(p - 1.0) / 2.0) }
}

/// How much warmer than its year's mean the gate is at a phase of it, °C.
pub fn seasonal_anomaly(env: &Environment, seed: u32, phase: f64) -> f64 {
    let tilt = year_of(env, seed).tilt;
    let latitude = env.day.latitude;
    let mean = mean_sunlight(latitude, tilt);
    let now = daily_sunlight(latitude, declination_at(tilt, phase - LAG));
    let anomaly = (swing(env.biome) * damping(env) * (now - mean)) / 0.08f64.max(mean);
    (-35f64).max(35f64.min(anomaly))
}

/// °C; without `now`, the year's mean.
pub fn seasonal_temperature(env: &Environment, seed: u32, now: Option<f64>) -> f64 {
    let mean = surface_temperature(env);
    now.map_or(mean, |now| mean + seasonal_anomaly(env, seed, year_phase(env, seed, now)))
}

/// A tilt that makes none, degrees.
const NO_SEASONS: f64 = 3.0;

/// None on a planet without seasons.
pub fn season_at(env: &Environment, seed: u32, phase: f64) -> Option<Season> {
    season_in(env, &year_of(env, seed), phase)
}
fn season_in(env: &Environment, year: &Year, phase: f64) -> Option<Season> {
    let (tilt, latitude) = (year.tilt, env.day.latitude);
    if tilt < NO_SEASONS {
        return None;
    }
    if env.biome == Savanna {
        let high = daily_sunlight(latitude, declination_at(tilt, phase - 0.04)) >= mean_sunlight(latitude, tilt);
        return Some(if high { Season::Wet } else { Season::Dry });
    }
    let u = 2.0 * PI * (phase - LAG) + if latitude < 0.0 { PI } else { 0.0 };
    let a = atan2(sin(u), cos(u));
    Some(if (-PI / 4.0..PI / 4.0).contains(&a) {
        Season::Spring
    } else if (PI / 4.0..(3.0 * PI) / 4.0).contains(&a) {
        Season::Summer
    } else if (-(3.0 * PI) / 4.0..-PI / 4.0).contains(&a) {
        Season::Winter
    } else {
        Season::Autumn
    })
}
pub fn season_now(env: &Environment, seed: u32, now: f64) -> Option<Season> {
    let year = year_of(env, seed);
    season_in(env, &year, year.phase(now))
}

/// How long a season takes to become the next, ms.
pub fn turn_ms(env: &Environment, seed: u32) -> f64 {
    let season = (year_of(env, seed).hours * HOUR) / if env.biome == Savanna { 2.0 } else { 4.0 };
    (3.0 * env.day.minutes * MINUTE).min(season / 5.0)
}

/// Two seasons as one becomes the other, and how much of it has, 0 to 1; outside a turn the same twice, and 0.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct SeasonTurn {
    pub from: Option<Season>,
    pub to: Option<Season>,
    pub share: f64,
}
pub fn season_turn(env: &Environment, seed: u32, now: f64) -> SeasonTurn {
    let year = year_of(env, seed);
    let at = |t: f64| season_in(env, &year, year.phase(t));
    let half = turn_ms(env, seed) / 2.0;
    let (from, to) = (at(now - half), at(now + half));
    if from == to {
        return SeasonTurn { from, to, share: 0.0 };
    }
    let (mut before, mut after) = (now - half, now + half);
    for _ in 0..24 {
        let m = (before + after) / 2.0;
        if at(m) == from { before = m } else { after = m }
    }
    let x = 1f64.min(0f64.max((now - after) / (2.0 * half) + 0.5));
    SeasonTurn { from, to, share: x * x * (3.0 - 2.0 * x) }
}

/// A biome's look in a season; its classic one without.
pub fn season_variant(biome: Biome, season: Option<Season>) -> Variant {
    let list = variants(biome);
    list.iter().copied().find(|v| season.is_some() && variant_season(*v) == season).unwrap_or(list[0])
}
/// As it looks at `now`.
pub fn with_season(env: &Environment, seed: u32, now: f64) -> Environment {
    if !is_seasonal(env.biome) {
        return env.clone();
    }
    Environment { variant: Some(season_variant(env.biome, season_now(env, seed, now))), ..env.clone() }
}

/// What the land is drawn for, °C: its season's middle, so that it holds still through it.
pub fn season_temperature(env: &Environment, seed: u32, now: f64) -> f64 {
    let south = if env.day.latitude < 0.0 { PI } else { 0.0 };
    let u = 2.0 * PI * (year_phase(env, seed, now) - LAG) + south;
    let middle = round(u / (PI / 2.0)) * (PI / 2.0);
    surface_temperature(env) + seasonal_anomaly(env, seed, (middle - south) / (2.0 * PI) + LAG)
}

/// How much its giant kneads a moon, 0 to 1.
pub fn tidal_heat(env: &Environment, seed: u32) -> f64 {
    giant_tides(planet_giant(seed, Some(env)).map(|g| g.orbit), seed)
}
pub fn giant_tides(orbit: Option<GiantOrbit>, seed: u32) -> f64 {
    let Some(orbit) = orbit else { return 0.0 };
    let eccentric = Stream::new(seed, 2041).share();
    let heat = match orbit {
        GiantOrbit::VeryClose => 0.3 + 0.7 * pow(eccentric, 2.0),
        GiantOrbit::Close => 0.1 + 0.35 * eccentric,
        GiantOrbit::Far => 0.02 + 0.08 * eccentric,
    };
    round(heat * 1000.0) / 1000.0
}
