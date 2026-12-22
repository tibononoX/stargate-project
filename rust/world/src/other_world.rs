//! A star system's other planets and its moons as worlds of their own: each its seed, its environment, its body and what its map reads of its system, true to
//! what the system says of it.
use base::stream::Stream;
use base::sums::{asin, atan2, cos, exp, fixed, length, log, power, sin};
use rules::bodies::{BodyWorld, Role, SystemBodies, SystemBody, system_bodies};
use rules::calendar::Year;
use rules::environment::{
    Atmosphere, Biome, BodyChoice, Day, Environment, Gases, Light, Made, Mount, No, OrNone, SkyFrom, Variant, mean_molar_mass, surface_temperature, variant_of,
};
use rules::geology::{Bulk, Regime, regime_of};
use rules::history::{BIG_MOON, TideRaiser};
use rules::moons::{AU_KM, EARTH_KM, MoonSurface, World, neighbour_moons, neighbour_world};
use rules::sky::{BodyAir, SystemMotion, system_motion};
use rules::stars::Star;
use rules::system::{Core, Life, PlanetBody, StarSystem, SystemPlanet};

use crate::map::MapOrbit;
use crate::map::climate::{real_orbit, sunward_of};
use crate::map::ways::V3;

const TURN: f64 = 2.0 * std::f64::consts::PI;
const RAD: f64 = std::f64::consts::PI / 180.0;

/// A moon of a system: which of its planets it goes round, from 0; one of the gate's own sky, or of those its planet has beside; its number there, from 1.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct MoonId {
    pub planet: u8,
    pub own: bool,
    pub nth: u8,
}
/// A world of a star system: its gate's, another planet (its place among them, from 0 nearest its star), a moon.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub enum Body {
    Gate,
    Planet(u8),
    Moon(MoonId),
}
/// Which world: of the star system of a gate's seed.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, PartialOrd, Ord)]
pub struct Which {
    pub seed: u32,
    pub body: Body,
}
impl Which {
    pub const fn gate(seed: u32) -> Which {
        Which { seed, body: Body::Gate }
    }
    /// By its name on the system's map, as today's address has it: `3` for a planet, `planet-3000-3-moon-3` for a moon.
    pub fn named(seed: u32, name: &str) -> Option<Which> {
        if let Ok(k) = name.parse() {
            return Some(Which { seed, body: Body::Planet(k) });
        }
        let rest = name.strip_prefix(&format!("planet-{seed}-"))?;
        let (planet, rest) = rest.split_once('-')?;
        // (A moon of the gate's world is told by that one's name, which is its own where it goes round a giant.)
        let rest = rest.strip_prefix("gate-").unwrap_or(rest);
        let (own, nth) = rest.strip_prefix("moon-").map_or((false, rest), |nth| (true, nth));
        Some(Which { seed, body: Body::Moon(MoonId { planet: planet.parse().ok()?, own, nth: nth.parse().ok()? }) })
    }
}
impl Which {
    /// The world a body of the system's map is (its place there): none where it is no planet or moon of it.
    pub fn of_map(seed: u32, map: &SystemBodies, body: usize) -> Option<Which> {
        let b = map.bodies.get(body)?;
        if b.gate && b.role != Role::Star {
            return Some(Which::gate(seed));
        }
        match b.role {
            Role::Planet => {
                let id = &b.planet.as_ref()?.id;
                Some(Which { seed, body: Body::Planet(map.system.planets.iter().position(|p| p.id == *id)? as u8) })
            }
            Role::Moon => Which::named(seed, &b.id),
            _ => None,
        }
    }
}
impl MoonId {
    /// None: the system has no such moon.
    pub fn of(self, map: &SystemBodies) -> Option<&SystemBody> {
        let planet = map.system.planets.get(usize::from(self.planet))?;
        if self.own {
            return map.bodies.iter().filter(|_| planet.gate).find(|b| b.sky_moon == Some(usize::from(self.nth).wrapping_sub(1)));
        }
        let id = format!("{}-{}", planet.id, self.nth);
        map.by_id(&id).filter(|b| b.role == Role::Moon)
    }
}

/// A world by itself: the seed its own land, colours and weather are drawn from, its environment, its body, what its map reads of its system.
#[derive(Clone, Debug)]
pub struct OwnWorld {
    pub seed: u32,
    pub env: Environment,
    pub body: PlanetBody,
    pub orbit: MapOrbit,
}

/// Under so much air, bar, a world has none.
pub const NO_AIR: f64 = 0.003;
/// Oxygen enough to say that life made it.
const LIFE_O2: f64 = 0.1;
const AIRLESS: Atmosphere = Atmosphere { pressure: 0.0, gases: Gases { n2: 1.0, o2: 0.0, ar: 0.0, co2: 0.0, ch4: 0.0, h2o: 0.0, so2: 0.0 }, dust: 0.0, haze: 0.0, clouds: 0.0 };
/// Earths in a Sun.
const SUN_EARTHS: f64 = 332_946.0;

/// The living biomes by how warm their worlds are, °C, and how often each is one.
const LIVING: [(Biome, f64, f64, f64); 10] = [
    (Biome::Jungle, 24.0, 30.0, 0.8),
    (Biome::Savanna, 22.0, 30.0, 1.0),
    (Biome::Beach, 20.0, 28.0, 1.0),
    (Biome::Swamp, 16.0, 26.0, 0.6),
    (Biome::Mediterranean, 15.0, 21.0, 1.0),
    (Biome::Plains, 10.0, 18.0, 1.0),
    (Biome::Forest, 8.0, 15.0, 1.0),
    (Biome::Heath, 5.0, 12.0, 0.6),
    (Biome::Taiga, -4.0, 3.0, 0.8),
    (Biome::Tundra, -12.0, -5.0, 0.6),
];

/// By its air and its warmth, °C.
fn biome_of(world: &World, warmth: f64, roll: f64) -> Biome {
    let Some(air) = world.atmosphere.filter(|a| a.pressure >= NO_AIR && world.air != BodyAir::None) else {
        return if world.insolation < 0.1 { Biome::Ice } else { Biome::Rocky };
    };
    match world.air {
        BodyAir::Thin if roll < 0.6 => return Biome::Desert,
        BodyAir::Thin => return Biome::Rocky,
        BodyAir::Thick => return Biome::Volcanic,
        BodyAir::Hazy => return Biome::Ice,
        _ => {}
    }
    match () {
        () if warmth < -14.0 => return Biome::Ice,
        () if warmth > 30.0 => return Biome::Desert,
        () if air.gases.o2 < LIFE_O2 => return Biome::Rocky,
        () => {}
    }
    let fits = || LIVING.iter().filter(|(_, lo, hi, _)| warmth >= lo - 2.0 && warmth <= hi + 2.0);
    let mut left = roll * fits().fold(0.0, |sum, f| sum + f.3);
    let drawn = fits().find(|f| {
        left -= f.3;
        left < 0.0
    });
    let off = |f: &(Biome, f64, f64, f64)| (warmth - f.1).abs().min((warmth - f.2).abs());
    drawn.or(fits().next_back()).or(LIVING.iter().min_by(|a, b| off(a).total_cmp(&off(b)))).map_or(Biome::Rocky, |f| f.0)
}

/// What the planets go round, suns: a close pair's both.
pub fn host_of(system: &StarSystem, pair: bool) -> f64 {
    let near = if pair { &system.stars[..2] } else { std::slice::from_ref(&system.star) };
    near.iter().fold(0.0, |sum, s| sum + s.mass)
}

/// What a planet or a moon is made from: its gate's environment, seed and system, and all that goes round there.
#[derive(Clone, Copy)]
pub struct Among<'a> {
    pub seed: u32,
    pub gate: &'a Environment,
    pub system: &'a StarSystem,
    pub bodies: &'a SystemBodies,
}

/// The world a body of a system is: none for its gate's own, for a giant, for one that is not there.
pub fn world_of(body: Body, gate: &Environment, system: &StarSystem, seed: u32) -> Option<OwnWorld> {
    let bodies = system_bodies(system, gate, seed);
    let among = Among { seed, gate, system, bodies: &bodies };
    match body {
        Body::Gate => None,
        Body::Planet(index) => world_of_planet(&among, usize::from(index)),
        Body::Moon(id) => id.of(&bodies).and_then(|moon| own_moon(&among, moon)),
    }
}
pub fn world_of_planet(among: &Among, index: usize) -> Option<OwnWorld> {
    let Among { seed, gate, system, .. } = *among;
    let planet = system.planets.get(index).filter(|p| !p.gate && !p.kind.giant())?;
    let motion = system_motion(system, gate, seed);
    let host = host_of(system, motion.pair.is_some());
    Some(own_world(among, index, &neighbour_world(planet, seed, index, &system.star, host), &motion, host))
}
/// A moon the system's map has; not the gate's world, though it goes round a giant.
pub fn own_moon(among: &Among, moon: &SystemBody) -> Option<OwnWorld> {
    (moon.role == Role::Moon && !moon.gate).then(|| moon_world(among, moon)).flatten()
}

/// A planet's own seed, by its place in its system.
pub fn neighbour_seed(seed: u32, index: usize) -> u32 {
    (Stream::new(seed, 3100 + index as u32).share() * 2_147_483_648.0) as u32
}
/// A moon's, by its name.
pub fn moon_seed(seed: u32, id: &str) -> u32 {
    (Stream::new(seed, 3200 + name_hash(id) % 600).share() * 2_147_483_648.0) as u32
}
fn name_hash(id: &str) -> u32 {
    id.bytes().fold(2_166_136_261, |h, c| (h ^ u32::from(c)).wrapping_mul(16_777_619))
}

/// What both are told alike.
fn plain(atmosphere: Option<Atmosphere>, star: &Star, insolation: f64, day: Day, year: Year, radius: f64) -> Environment {
    Environment {
        biome: Biome::Rocky,
        rock: None,
        variant: None,
        detail: 0.6,
        sky: SkyFrom::Atmosphere,
        atmosphere: atmosphere.filter(|a| a.pressure >= NO_AIR).unwrap_or(AIRLESS),
        star: Light { temperature: star.temperature, insolation },
        day,
        moons: 0,
        mount: Mount::Ramp,
        world: Some(Made::Chosen),
        // (It goes round its star: its own seed would roll it a giant.)
        giant: Some(OrNone::No(No::None)),
        year: Some(year),
        body: Some(BodyChoice { radius }),
        stars: None,
    }
}

/// A rocky or a dwarf planet, from what the system's map says of it (`map`).
pub fn own_world(among: &Among, index: usize, map: &World, motion: &SystemMotion, host: f64) -> OwnWorld {
    let Among { seed, gate, system, bodies } = *among;
    let planet = &system.planets[index];
    let own = neighbour_seed(seed, index);
    let roll = Stream::new(own, 3130).share();
    // (Its turn as the system's map starts it: its axis's way is drawn first.)
    let mut spin = Stream::new(seed, 890 + index as u32);
    spin.share();
    let offset = spin.share();
    let hours = motion.year / 1e-9f64.max(motion.planets[index].rounds);
    let orbit_days = 365.25 * (power(planet.distance, 3.0) / 1e-3f64.max(host)).sqrt();
    let minutes = map.day.map_or(hours * 60.0, |day| (day / 24.0) * gate.day.minutes);
    let day = Day { minutes, offset, latitude: 0.0, locked: map.day.is_none().then_some(0.0) };
    // (Its seasons at its orbit's pace, Kepler's.)
    let round = bodies.by_id(&planet.id).map_or((0.0, 0.0), |b| bodies.round_of(b));
    let year = Year { hours, tilt: map.tilt, offset: ((motion.planets[index].start / TURN) % 1.0 + 1.0) % 1.0, round };
    let mut env = plain(map.atmosphere, &system.star, planet.insolation, day, year, planet.radius);
    env.moons = neighbour_moons(planet, map, seed, index, &system.star, host).shown.len().min(3) as u32;
    env.biome = biome_of(map, surface_temperature(&env), roll);
    // (No wind nor water carved pillars on a world without air.)
    if env.biome == Biome::Rocky && env.atmosphere.pressure < NO_AIR && variant_of(&env, own) == Variant::Pillars {
        env.variant = Some(Variant::Barren);
    }
    let iron = Stream::new(seed, 800 + index as u32).share();
    let body = body_of(&env, own, &planet.id, planet.radius, map, iron, (system.star.age, orbit_days));
    let orbit = map_orbit_of(bodies, planet, system.star.mass, orbit_days, env.day.locked.is_some(), body.mass);
    OwnWorld { seed: own, env, body, orbit }
}

/// What its map reads of its system: its year, days; its moons and its sun (none it always faces), which raise its tides; whether one steadies its axis.
/// Its orbit the Sun's planet's real one, else as its system's bodies go round.
fn map_orbit_of(bodies: &SystemBodies, planet: &SystemPlanet, star_mass: f64, year_days: f64, locked: bool, mass: f64) -> MapOrbit {
    let own = bodies.bodies.iter().filter(|b| b.role == Role::Moon && b.parent.as_ref() == Some(&planet.id));
    let mut raisers: Vec<TideRaiser> = own.filter_map(|b| b.world().zip(b.orbit.as_ref())).map(|(w, o)| TideRaiser { mass: w.mass, distance_km: o.distance * AU_KM }).collect();
    let steadied = raisers.iter().any(|m| m.mass >= BIG_MOON * mass);
    if !locked {
        raisers.push(TideRaiser { mass: star_mass * SUN_EARTHS, distance_km: planet.distance * AU_KM });
    }
    let round = real_orbit(&planet.id).unwrap_or_else(|| bodies.by_id(&planet.id).map_or((0.0, 0.0), |b| bodies.round_of(b)));
    MapOrbit { year_days, raisers, steadied, round }
}

/// Its body, its size, its mass and its gravity the map's; `iron`: its draw of it; its star's age (10^9 years) and one round of it (days).
fn body_of(env: &Environment, own: u32, id: &str, radius: f64, map: &World, iron: f64, (age, orbit_days): (f64, f64)) -> PlanetBody {
    let within = |v: f64, lo: f64, hi: f64| hi.min(lo.max(v));
    let iron = 0.15 + iron * 0.3;
    let World { mass, gravity, density, .. } = *map;
    let molten = mass > 0.5 || (mass > 0.2 && age < 3.0) || env.biome == Biome::Volcanic;
    let core = if molten { Core::Molten } else { Core::Solid };
    let regime = regime_of(env, Bulk { mass, radius, gravity, core }, age, 0.0);
    let mut random = Stream::new(own, 101);
    let spin = exp(log(0.4) + random.share() * log(2.2 / 0.4));
    let magnetic = if molten { within((iron / 0.32) * mass.sqrt() * spin, 0.02, 6.0) } else { 0.005 + random.share() * 0.01 };
    let p = env.atmosphere.pressure;
    let kelvin = surface_temperature(env) + 273.15;
    let scale_height = if p < NO_AIR { 0.0 } else { (8.5 * (kelvin / 288.0)) / (mean_molar_mass(&env.atmosphere) / 29.0) / gravity };
    let c = kelvin - 273.15;
    let water = if c > -18.0 && c < 60.0 { 1.0 - (c - 22.0).abs() / 40.0 } else { 0.0 };
    let thick = within((p - 0.05) / 0.5, 0.0, 1.0);
    let shield = within(magnetic / 0.3 + p / 5.0, 0.0, 1.0);
    let bearable = if gravity > 0.15 && gravity < 3.0 { 1.0 - log(gravity).abs() / 2.0 } else { 0.0 };
    PlanetBody {
        id: format!("body-{id}"),
        radius,
        radius_km: map.radius_km,
        mass,
        density,
        gravity,
        escape: fixed(11.19 * (density / 5.51).sqrt() * radius, 2),
        iron: fixed(iron, 3),
        core,
        regime,
        magnetic: fixed(magnetic, 3),
        tectonics: regime == Regime::Plates,
        day_hours: map.day.unwrap_or(orbit_days * 24.0),
        retrograde: false,
        scale_height: fixed(scale_height, 2),
        habitability: fixed(within(water * thick * (0.4 + 0.6 * shield) * bearable, 0.0, 1.0), 3),
        life: life_of(env.biome),
        oval: None,
    }
}
fn life_of(biome: Biome) -> Life {
    use Biome::*;
    match biome {
        Forest | Jungle | Plains | Beach | Swamp | Savanna | Taiga | Tundra | Mediterranean | Heath | Geothermal | Undersea => Life::Complex,
        Crystal | Saltflat => Life::Microbial,
        _ => Life::None,
    }
}

/// By its ground: rock, grey and cratered; a basalt's ash; a glacier's ice, under a haze too; a volcanic world's lava.
fn moon_ground(surface: MoonSurface) -> (Biome, Variant) {
    match surface {
        MoonSurface::Rock => (Biome::Rocky, Variant::Barren),
        MoonSurface::Dark => (Biome::Volcanic, Variant::Ash),
        MoonSurface::Ice | MoonSurface::Haze => (Biome::Ice, Variant::Glacier),
        MoonSurface::Sulphur => (Biome::Volcanic, Variant::Lava),
    }
}
/// A moon: its day one of its rounds, its face to its planet; its year its planet's.
fn moon_world(among: &Among, moon: &SystemBody) -> Option<OwnWorld> {
    let Among { seed, gate, system, bodies } = *among;
    let map = moon.world()?;
    let own = moon_seed(seed, &moon.id);
    let days = if let Some(BodyWorld::Moon(m)) = &moon.world { m.days } else { 1.0 };
    let round = 0.05f64.max(days);
    let there = bodies.parent(moon).and_then(|p| p.planet.as_ref());
    let host = host_of(system, false);
    let orbit_days = there.map_or(365.25, |p| 365.25 * (power(p.distance, 3.0) / 1e-3f64.max(host)).sqrt());
    let day = Day { minutes: (map.day.unwrap_or(round * 24.0) / 24.0) * gate.day.minutes, offset: 0.0, latitude: 0.0, locked: None };
    let year = Year { hours: orbit_days * 24.0, tilt: map.tilt, offset: 0.0, round: bodies.round_of(moon) };
    let radius = map.radius_km / EARTH_KM;
    let mut env = plain(map.atmosphere, &system.star, map.insolation, day, year, radius);
    let (biome, variant) = moon_ground(moon.surface.unwrap_or(MoonSurface::Rock));
    (env.biome, env.variant) = (biome, Some(variant));
    let iron = Stream::new(seed, 4800 + name_hash(&moon.id) % 500).share();
    let body = body_of(&env, own, &moon.id, radius, map, iron, (system.star.age, round));
    Some(OwnWorld { seed: own, env, body, orbit: MapOrbit { year_days: orbit_days, raisers: Vec::new(), steadied: false, round: bodies.round_of(moon) } })
}

/// What its sky does to whoever stands there: its gate's stars, its own body and tilt, no giant.
pub fn system_of_planet(system: &StarSystem, body: &PlanetBody, env: &Environment) -> StarSystem {
    let mut out = StarSystem { planet: body.clone(), giant: None, ..system.clone() };
    out.orbit.tilt = env.year.map_or(0.0, |y| y.tilt);
    out
}

/// A way on a world's map from its latitude and its longitude, degrees, east of its prime meridian: where its sun stands at noon for good, if it always faces it.
pub fn way_on_planet(seed: u32, latitude: f64, longitude: f64) -> V3 {
    let (m, lat, lon) = (sunward_of(seed), latitude * RAD, longitude * RAD);
    let e = [m[2], 0.0, -m[0]];
    let c = cos(lat);
    [c * (cos(lon) * m[0] + sin(lon) * e[0]), sin(lat), c * (cos(lon) * m[2] + sin(lon) * e[2])]
}
/// And back, radians.
pub fn lat_lon_on_planet(seed: u32, way: V3) -> [f64; 2] {
    let m = sunward_of(seed);
    let l = length(way);
    [asin((-1f64).max(1f64.min(way[1] / l))), atan2(way[0] * m[2] - way[2] * m[0], way[0] * m[0] + way[2] * m[2])]
}
