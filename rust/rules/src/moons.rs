use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{cbrt, log, pow, power, precise, round};
use serde::Serialize;

use crate::color::{Rgb, rgb};
use crate::environment::{Atmosphere, Biome, Day, Environment, Gases, Light, Mount, NO_GAS, SkyFrom, VENUS, sky_traits, surface_temperature};
use crate::giant::{GiantKind, Rings, ring_system};
use crate::limits::{SurvivalProblem, survival};
use crate::sky::{BodyAir, SUN_RADIUS_AU, neighbour_look};
use crate::stars::Star;
use crate::system::{PlanetKind, SystemPlanet, density_of, years_to_lock};
use crate::{clamp, log_at, log_pick, whole};

pub const AU_KM: f64 = 149_597_871.0;
pub const EARTH_KM: f64 = 6371.0;
/// Earth's mass, suns; its pull, km³/s².
pub const EARTH_SUNS: f64 = 3.003e-6;
const EARTH_GM: f64 = 398_600.0;

/// One round so many km from one of so many Earths, days.
pub fn round_days(km: f64, mass: f64) -> f64 {
    (2.0 * PI * (power(km, 3.0) / (EARTH_GM * mass)).sqrt()) / 86_400.0
}
pub fn round_km(days: f64, mass: f64) -> f64 {
    cbrt(EARTH_GM * mass * pow((days * 86_400.0) / (2.0 * PI), 2.0))
}
/// How far its hold reaches, as `distance` is told; its mass and its host's alike.
pub fn hill_radius(distance: f64, mass: f64, host: f64) -> f64 {
    distance * cbrt(mass / (3.0 * host))
}
/// The share of it that a moon keeps within.
pub const HILL_SHARE: f64 = 0.42;
/// How near a planet of so many km and g/cm³ its tides tear a moon of so many apart.
pub fn roche_km(km: f64, density: f64, moon: f64) -> f64 {
    2.44 * km * cbrt(density / moon)
}

/// A planet or a moon.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct World {
    pub radius_km: f64,
    /// Earth's = 1, as its gravity and its light.
    pub mass: f64,
    pub gravity: f64,
    pub insolation: f64,
    /// g/cm³.
    pub density: f64,
    /// The mean at its ground, a giant's at its clouds' tops, °C.
    pub temperature: f64,
    pub air: BodyAir,
    /// None: it has none, or no ground under it.
    pub atmosphere: Option<Atmosphere>,
    /// One turn, hours; none: one face always to what it goes round.
    pub day: Option<f64>,
    pub tilt: f64,
    pub rings: Option<Rings>,
    pub color: Rgb,
    /// Why nobody could live there; none: there is no ground.
    pub people: Option<Vec<SurvivalProblem>>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum MoonSurface {
    Rock,
    Dark,
    Ice,
    Sulphur,
    Haze,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Moon {
    #[serde(flatten)]
    pub world: World,
    pub id: String,
    /// A real one's.
    pub name: Option<&'static str>,
    pub surface: MoonSurface,
    pub distance_km: f64,
    pub days: f64,
    pub retrograde: bool,
    /// From its planet's equator, degrees.
    pub inclination: f64,
    /// Where on its way it was at the epoch, 0 to 1.
    pub start: f64,
    /// One of the gate's world's, as its sky has it.
    pub sky: Option<MoonSky>,
}
/// From new to new, the gate's days; which of its sky's it is.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct MoonSky {
    pub period: f64,
    pub offset: f64,
    pub size: f64,
    pub index: usize,
}
/// The nearest first; how many more are too small.
#[derive(Clone, Debug, Default, PartialEq, Serialize)]
pub struct Moons {
    pub shown: Vec<Moon>,
    pub small: u32,
}

fn air_of(air: BodyAir, random: &mut Stream) -> Option<Atmosphere> {
    let (a, b) = (random.share(), random.share());
    let made = |pressure: f64, gases: Gases, dust: f64, haze: f64, clouds: f64| Some(Atmosphere { pressure: precise(pressure, 3), gases, dust, haze, clouds });
    match air {
        BodyAir::Thin => made(0.003 * pow(20.0, a), Gases { co2: 0.95, n2: 0.03, ar: 0.02, ..NO_GAS }, 0.3 + 0.3 * b, 0.0, 0.04),
        BodyAir::Earthlike if b < 0.25 => made(0.6 * pow(2.5, a), Gases { n2: 0.78, o2: 0.2, ar: 0.01, co2: 0.0006, h2o: 0.009, ..NO_GAS }, 0.03, 0.0, 0.45),
        BodyAir::Earthlike => made(0.4 * pow(6.0, a), Gases { n2: 0.88, co2: 0.1, ar: 0.015, h2o: 0.005, ..NO_GAS }, 0.05, 0.05, 0.4),
        BodyAir::Thick => made(15.0 * pow(6.0, a), VENUS.gases, 0.0, 0.2, 1.0),
        BodyAir::Hazy => made(1.0 + 1.5 * a, TITAN_AIR, 0.0, 0.8, 0.1),
        _ => None,
    }
}
const TITAN_AIR: Gases = Gases { n2: 0.95, ch4: 0.049, ar: 0.001, ..NO_GAS };
const AIRLESS: Atmosphere = Atmosphere { pressure: 0.0, gases: Gases { n2: 1.0, ..NO_GAS }, dust: 0.0, haze: 0.0, clouds: 0.0 };

/// Nothing but an air (none: airless) and a light: Earth's = 1, K.
pub fn bare_environment(atmosphere: Option<Atmosphere>, insolation: f64, star: f64) -> Environment {
    Environment {
        biome: Biome::Rocky,
        rock: None,
        variant: None,
        detail: 0.0,
        sky: SkyFrom::Atmosphere,
        atmosphere: atmosphere.unwrap_or(AIRLESS),
        star: Light { temperature: star, insolation },
        day: Day { minutes: 1440.0, offset: 0.0, latitude: 0.0, locked: None },
        moons: 0,
        mount: Mount::Ramp,
        world: None,
        giant: None,
        year: None,
        body: None,
        stars: None,
    }
}

/// °C, without an air.
fn bare_warmth(insolation: f64, albedo: f64) -> f64 {
    278.3 * pow(1e-6f64.max(insolation) * (1.0 - albedo), 0.25) - 273.15
}
/// Earths, by its radius (Earths).
pub fn giant_mass(kind: PlanetKind, radius: f64) -> f64 {
    if kind == PlanetKind::GasGiant { clamp(95.2 * pow(radius / 9.45, 7.07), 20.0, 4000.0) } else { 15.7 * pow(radius / 3.94, 2.2) }
}

/// One of the system's other planets; `host`: what it goes round, suns.
pub fn neighbour_world(p: &SystemPlanet, seed: u32, index: usize, star: &Star, host: f64) -> World {
    let mut random = Stream::new(seed, 800 + index as u32);
    let (look, color) = neighbour_look(p, seed, index);
    let r = p.radius;
    let iron = 0.15 + random.share() * 0.3;
    let ice = random.share();
    let air = air_of(look, &mut random);
    let [day_roll, tilt_roll, ring_roll] = std::array::from_fn(|_| random.share());
    let cold = p.insolation < 0.1;
    let giant = p.kind.giant();
    let dense = || if cold && r < 0.5 { 1.6 + 0.8 * ice } else { density_of(if cold { iron * 0.6 } else { iron }, r) };
    let mass = if giant { giant_mass(p.kind, r) } else { (dense() / 5.51) * pow(r, 3.0) };
    let gravity = mass / pow(r, 2.0);
    let env = bare_environment(air, p.insolation, star.temperature);
    let own: f64 = if p.kind == PlanetKind::GasGiant { 100.0 } else { 45.0 };
    let temperature = if giant {
        pow(pow(bare_warmth(p.insolation, 0.35) + 273.15, 4.0) + pow(own, 4.0), 0.25) - 273.15
    } else if air.is_some() {
        surface_temperature(&env)
    } else {
        bare_warmth(p.insolation, 0.12)
    };
    let years = years_to_lock(p.distance * AU_KM * 1000.0, r, host, mass);
    let orbit_days = 365.25 * (pow(p.distance, 3.0) / 1e-3f64.max(host)).sqrt();
    let locked = if giant { orbit_days < 6.0 } else { years < star.age * 1e9 };
    let day = match p.kind {
        _ if giant => 9.0 + 9.0 * day_roll,
        PlanetKind::Dwarf => 5.0 * pow(30.0, day_roll),
        _ => 12.0 * pow(5.0, day_roll),
    };
    let tilt = match p.kind {
        _ if locked => 0.0,
        PlanetKind::IceGiant => 10.0 + 88.0 * tilt_roll * tilt_roll,
        _ => 32.0 * tilt_roll,
    };
    let rings = match p.kind {
        PlanetKind::GasGiant if ring_roll < 0.2 => ring_system(GiantKind::Saturnian, Some(0.3), &mut random),
        PlanetKind::GasGiant if ring_roll < 0.45 => ring_system(GiantKind::Jovian, None, &mut random),
        PlanetKind::IceGiant if ring_roll < 0.35 => ring_system(GiantKind::Ice, Some(0.3), &mut random),
        _ => None,
    };
    World {
        radius_km: round(r * EARTH_KM),
        mass: precise(mass, 3),
        gravity: precise(gravity, 3),
        density: precise((5.51 * mass) / pow(r, 3.0), 3),
        insolation: p.insolation,
        temperature: round(temperature),
        air: look,
        atmosphere: air,
        day: (!locked).then(|| precise(day, 3)),
        tilt: round(tilt),
        rings,
        color,
        people: (!giant).then(|| survival(&env, gravity, None)),
    }
}

/// g/cm³, the share of light it sends back, its colours from and to.
const fn surfaces(surface: MoonSurface) -> (f64, f64, Rgb, Rgb) {
    match surface {
        MoonSurface::Rock => (3.2, 0.12, rgb(138.0, 134.0, 130.0), rgb(176.0, 164.0, 148.0)),
        MoonSurface::Dark => (2.1, 0.06, rgb(92.0, 86.0, 82.0), rgb(120.0, 104.0, 90.0)),
        MoonSurface::Ice => (1.8, 0.6, rgb(206.0, 210.0, 216.0), rgb(226.0, 218.0, 204.0)),
        MoonSurface::Sulphur => (3.5, 0.6, rgb(226.0, 204.0, 104.0), rgb(232.0, 186.0, 92.0)),
        MoonSurface::Haze => (1.9, 0.22, rgb(222.0, 158.0, 80.0), rgb(206.0, 136.0, 74.0)),
    }
}

pub fn moon_world(radius_km: f64, surface: MoonSurface, insolation: f64, tone: f64, star: f64) -> World {
    let (density, albedo, from, to) = surfaces(surface);
    let r = radius_km / EARTH_KM;
    let density = density * if radius_km < 100.0 { 0.7 } else { 1.0 };
    let mass = (density / 5.51) * pow(r, 3.0);
    let gravity = mass / pow(r, 2.0);
    let hazy = surface == MoonSurface::Haze;
    let atmosphere = hazy.then_some(Atmosphere { pressure: 1.5, gases: TITAN_AIR, dust: 0.0, haze: 0.8, clouds: 0.1 });
    let env = bare_environment(atmosphere, insolation, star);
    let mix = |a: f64, b: f64| round(a + (b - a) * tone);
    World {
        radius_km: precise(radius_km, 3),
        mass: precise(mass, 3),
        gravity: precise(gravity, 3),
        density: precise(density, 3),
        insolation,
        temperature: round(if hazy { surface_temperature(&env) } else { bare_warmth(insolation, albedo) }),
        air: if hazy { BodyAir::Hazy } else { BodyAir::None },
        atmosphere,
        day: None,
        tilt: 0.0,
        rings: None,
        color: rgb(mix(from.r, to.r), mix(from.g, to.g), mix(from.b, to.b)),
        people: Some(survival(&env, gravity, None)),
    }
}

/// A small body's: ice far out.
fn ground_at(insolation: f64, roll: f64) -> MoonSurface {
    match insolation < 0.15 {
        true if roll < 0.65 => MoonSurface::Ice,
        false if roll < 0.6 => MoonSurface::Rock,
        _ => MoonSurface::Dark,
    }
}

pub const MOONS_SHOWN: u32 = 5;

/// What a planet's moons are made by.
struct Round<'a> {
    p: &'a SystemPlanet,
    /// Its radius, km.
    r: f64,
    /// All its moons', Earths, over their weights.
    total: f64,
    sum: f64,
    want: u32,
}
impl Round<'_> {
    /// A moon's size (km), its ground, whether it was captured.
    fn moon(&self, k: u32, at: f64, weight: f64, roll: f64, size: f64) -> (f64, MoonSurface, bool) {
        let giant = self.p.kind.giant();
        let insolation = self.p.insolation;
        let captured = giant && k == self.want - 1 && self.want > 1 && roll > 0.82;
        let km = if captured {
            log_at(size, 60.0, 900.0)
        } else if giant {
            let heavy = (self.total * weight) / self.sum;
            clamp(EARTH_KM * cbrt((heavy * 5.51) / if insolation < 0.15 { 1.8 } else { 3.2 }), 120.0, 5200f64.min(0.2 * self.r))
        } else if self.p.kind == PlanetKind::Dwarf {
            self.r * if roll < 0.5 { 0.3 + 0.25 * size } else { 0.02 + 0.05 * size }
        } else if k == 0 && roll < 0.3 {
            self.r * (0.15 + 0.13 * size)
        } else {
            log_at(size, 6.0, 120.0)
        };
        let surface = if giant && k == 0 && km > 900.0 && at < 8.0 * self.r && roll < 0.35 {
            MoonSurface::Sulphur
        } else if km > 2000.0 && insolation < 0.05 && roll < 0.45 {
            MoonSurface::Haze
        } else {
            ground_at(insolation, roll)
        };
        (km, surface, captured)
    }
}

/// Of one of the system's other planets.
pub fn neighbour_moons(p: &SystemPlanet, world: &World, seed: u32, index: usize, star: &Star, host: f64) -> Moons {
    if p.moons == 0 {
        return Moons::default();
    }
    let mut random = Stream::new(seed, 840 + index as u32);
    let r = world.radius_km;
    let hold = HILL_SHARE * hill_radius(p.distance * AU_KM, world.mass * EARTH_SUNS, host);
    let nearest = 1.15 * roche_km(r, world.density, if p.insolation < 0.15 { 1.8 } else { 3.0 });
    if hold < nearest * 1.1 {
        return Moons::default();
    }
    let giant = p.kind.giant();
    let most = if giant { 1 + whole(&mut random, if p.kind == PlanetKind::GasGiant { f64::from(MOONS_SHOWN) } else { 4.0 }) } else { 2 };
    let want = p.moons.min(most);
    let total = 1e-4 * world.mass * log_pick(&mut random, 0.35, 2.2);
    let step = 1.35 + random.share() * 0.55;
    let first = random.share();
    let mut at = (hold * 0.95).min(nearest.max(r * if giant { 3.5 + 4.0 * first } else { 2.8 + 30.0 * first * first }));
    let weights: Vec<f64> = (0..want).map(|_| 0.05 + pow(random.share(), 2.0)).collect();
    let round_it = Round { p, r, total, sum: weights.iter().fold(0.0, |a, b| a + b), want };
    let mut shown = Vec::with_capacity(want as usize);
    for (k, weight) in (0..want).zip(weights) {
        let [roll, size, tone, start, lean, next] = std::array::from_fn(|_| random.share());
        if at > hold {
            break;
        }
        let (km, surface, captured) = round_it.moon(k, at, weight, roll, size);
        shown.push(Moon {
            world: moon_world(km, surface, p.insolation, tone, star.temperature),
            id: format!("{}-{}", p.id, k + 1),
            name: None,
            surface,
            distance_km: precise(at, 3),
            days: precise(round_days(at, world.mass), 3),
            retrograde: captured,
            inclination: if captured { round(10.0 + 25.0 * lean) } else { round(lean * 30.0) / 10.0 },
            start: precise(start, 4),
            sky: None,
        });
        at *= step * (0.9 + 0.35 * next);
    }
    Moons { small: p.moons.saturating_sub(shown.len() as u32), shown }
}

/// The gate's world's own, as its sky has them. `hold`: how far it keeps one, km; `insolation`: the light there (the environment's, or its way's).
pub fn gate_moons(env: &Environment, seed: u32, body: &World, hold: f64, id: &str, insolation: f64) -> Vec<Moon> {
    let mut random = Stream::new(seed, 880);
    let r = body.radius_km;
    let lo = clamp(round_km(2.0, body.mass), 1.5 * r, (1.6 * r).max(hold * 0.8));
    let hi = (lo * 1.02).max(round_km(12.0, body.mass).min(hold));
    let mut traits: Vec<_> = sky_traits(seed, env.moons)
        .into_iter()
        .enumerate()
        .map(|(index, t)| {
            random.share();
            (index, t, random.share())
        })
        .collect();
    traits.sort_by(|a, b| a.1.period.total_cmp(&b.1.period));
    let mut last = 0.0;
    let one = |(index, t, roll): (usize, crate::environment::MoonTraits, f64)| {
        let share = clamp(log(t.period / 2.0) / log(6.0), 0.0, 1.0);
        let km = (last * 1.08f64).max(lo * pow(hi / lo, share));
        last = km;
        let surface = match ground_at(insolation, roll) {
            MoonSurface::Dark => MoonSurface::Rock,
            other => other,
        };
        Moon {
            world: moon_world(km * SUN_RADIUS_AU * t.size, surface, insolation, t.tint, env.star.temperature),
            id: format!("{id}-moon-{}", index + 1),
            name: None,
            surface,
            distance_km: precise(km, 3),
            days: precise(round_days(km, body.mass), 3),
            retrograde: false,
            inclination: 0.0,
            start: t.offset,
            sky: Some(MoonSky { period: t.period, offset: t.offset, size: t.size, index }),
        }
    };
    traits.into_iter().map(one).collect()
}

/// Of the giant the gate's world goes round, its other ones, all small; `giant`: km, Earths; `gate_km`: how far the gate's world is.
pub fn sibling_moons(p: &SystemPlanet, giant: (f64, f64), gate_km: f64, hold: f64, seed: u32, star: &Star) -> Moons {
    let (radius_km, mass) = giant;
    let mut random = Stream::new(seed, 881);
    let others = p.moons.saturating_sub(1);
    let want = others.min(1 + whole(&mut random, 3.0));
    let mut shown = Vec::with_capacity(want as usize);
    let (mut out, mut inside) = (gate_km, gate_km);
    for k in 0..want {
        let [roll, size, tone, start, away, ground] = std::array::from_fn(|_| random.share());
        let at = if roll < 0.35 && inside * 0.72 > 1.6 * radius_km {
            inside *= 0.62 + 0.1 * away;
            inside
        } else {
            out *= 1.6 + 0.9 * away;
            out
        };
        if at > hold || at < 1.15 * radius_km {
            continue;
        }
        let surface = ground_at(p.insolation, ground);
        shown.push(Moon {
            world: moon_world(log_at(size, 8.0, 70.0), surface, p.insolation, tone, star.temperature),
            id: format!("{}-{}", p.id, k + 1),
            name: None,
            surface,
            distance_km: precise(at, 3),
            days: precise(round_days(at, mass), 3),
            retrograde: false,
            inclination: round(away * 30.0) / 10.0,
            start: precise(start, 4),
            sky: None,
        });
    }
    shown.sort_by(|a, b| a.distance_km.total_cmp(&b.distance_km));
    Moons { small: others - shown.len() as u32, shown }
}
