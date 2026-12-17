use base::stream::Stream;
use base::sums::{acos, cos, exp, log, pow, precise, round, sin};

use super::air::{NO_GAS, Warmth};
use super::kinds::{Range, buried, worlds};
use super::{Biome::*, *};
use crate::calendar::{giant_tides, is_seasonal, year_of};
use crate::geology::IO_TIDES;
use crate::giant::gas_giant;
use crate::stars::seeded_stars;
use crate::system::tidal_lock;
use crate::{RAD, log_at, weighted, whole};

fn step(n: f64, step: f64) -> f64 {
    round(n / step) * step
}

/// How often a biome's world is hostile by its own seed; the others never are.
const fn hostile_share(biome: Biome) -> f64 {
    match biome {
        Desert | Saltflat | Icecave => 0.3,
        Ice => 0.1,
        Cavern => 0.5,
        Rocky | Volcanic | Crystal => 1.0,
        _ => 0.0,
    }
}
const fn living(biome: Biome) -> bool {
    !matches!(biome, Desert | Saltflat | Ice | Volcanic | Rocky | Crystal | Cavern | Icecave)
}

/// What a seed alone says of a world, its biome known.
pub struct SeededWorld {
    pub atmosphere: Atmosphere,
    pub star: Light,
    pub day: Day,
    pub moons: u32,
}

/// An air as it is drawn.
struct Drawn {
    random: Stream,
    humidity: Range,
    /// °C.
    temperature: Range,
    pressure: f64,
    gases: Gases,
    dust: f64,
    haze: f64,
    clouds: f64,
}

impl Drawn {
    fn pick(&mut self, lo: f64, hi: f64) -> f64 {
        self.random.between(lo, hi)
    }
    fn log(&mut self, lo: f64, hi: f64) -> f64 {
        log_at(self.random.share(), lo, hi)
    }
    fn sky(&mut self, dust: Range, haze: Range, clouds: Range) {
        self.dust = self.pick(dust.0, dust.1);
        self.haze = self.pick(haze.0, haze.1);
        self.clouds = self.pick(clouds.0, clouds.1);
    }
    fn breathable(&mut self, o2: Range, co2: Range, extra: Gases) {
        let o2 = self.pick(o2.0, o2.1);
        let co2 = self.log(co2.0, co2.1);
        let ar = self.pick(0.005, 0.02) + extra.ar;
        let h2o = self.pick(self.humidity.0, self.humidity.1);
        self.gases = Gases { o2, co2, ar, h2o, n2: 1.0 - o2 - co2 - ar - h2o - extra.so2, ..extra };
    }
    fn martian(&mut self) {
        self.pressure = self.log(0.004, 0.08);
        let ar = self.pick(0.01, 0.03);
        let co2 = self.pick(0.9, 0.97);
        self.gases = Gases { co2, ar, n2: 1.0 - co2 - ar, h2o: self.pick(0.0001, 0.0005), ..NO_GAS };
        self.dust = self.pick(0.3, 0.6);
        self.haze = 0.0;
        self.clouds = self.pick(0.02, 0.08);
        self.temperature = (-70.0, -30.0);
    }
    fn earthlike(&mut self, biome: Biome) {
        self.pressure = self.log(0.6, 1.8);
        let o2 = self.pick(0.16, 0.28);
        let ar = self.pick(0.005, 0.02);
        let co2 = if biome == Fungal { self.log(0.002, 0.012) } else { self.log(0.0002, 0.004) };
        let ch4 = if matches!(biome, Swamp | Lantern) { self.log(1e-5, 1e-4) } else { self.log(1e-6, 4e-6) };
        let h2o = self.pick(self.humidity.0, self.humidity.1);
        self.gases = Gases { o2, ar, co2, ch4, h2o, n2: 1.0 - o2 - ar - co2 - ch4 - h2o, so2: 0.0 };
    }
    fn bearable(&mut self, biome: Biome) {
        match biome {
            Rocky => {
                self.pressure = self.log(0.5, 1.2);
                self.breathable((0.16, 0.24), (0.0003, 0.005), NO_GAS);
                self.sky((0.08, 0.2), (0.0, 0.08), (0.05, 0.2));
            }
            Volcanic => {
                self.pressure = self.log(0.8, 1.6);
                let so2 = self.pick(2e-6, 1.2e-5);
                self.breathable((0.16, 0.22), (0.005, 0.015), Gases { so2, ..NO_GAS });
                self.sky((0.15, 0.3), (0.1, 0.25), (0.3, 0.6));
                self.temperature = (32.0, 48.0);
            }
            _ => {
                self.pressure = self.log(0.7, 1.5);
                let ar = self.pick(0.05, 0.15);
                self.breathable((0.16, 0.24), (0.0003, 0.004), Gases { ar, ..NO_GAS });
                self.sky((0.01, 0.04), (0.05, 0.2), (0.1, 0.25));
            }
        }
    }
    fn titan(&mut self) {
        self.pressure = self.pick(1.0, 1.6);
        let ch4 = self.pick(0.02, 0.06);
        self.gases = Gases { ch4, ar: 0.001, n2: 1.0 - ch4 - 0.001, ..NO_GAS };
        self.haze = self.pick(0.5, 0.85);
        self.clouds = self.pick(0.1, 0.3);
        self.dust = 0.0;
        self.temperature = (-185.0, -170.0);
    }
    fn burning(&mut self) {
        self.pressure = self.log(1.0, 6.0);
        let co2 = self.pick(0.4, 0.9);
        let so2 = self.pick(0.005, 0.03);
        let h2o = self.pick(self.humidity.0, self.humidity.1);
        let o2 = self.pick(0.001, 0.01);
        self.gases = Gases { co2, so2, h2o, o2, n2: 1.0 - co2 - so2 - h2o - o2, ..NO_GAS };
        self.sky((0.2, 0.4), (0.1, 0.3), (0.35, 0.7));
    }
    fn barren(&mut self, variant: f64) {
        if variant < 0.35 {
            (self.pressure, self.dust, self.haze, self.clouds) = (0.0, 0.0, 0.0, 0.0);
            self.gases = Gases { n2: 1.0, ..NO_GAS };
        } else if variant < 0.65 {
            self.martian();
        } else {
            self.pressure = self.log(0.05, 0.5);
            let ar = self.pick(0.03, 0.1);
            let co2 = self.pick(0.001, 0.03);
            self.gases = Gases { ar, co2, n2: 1.0 - ar - co2, ..NO_GAS };
            self.dust = self.pick(0.1, 0.25);
            self.clouds = self.pick(0.05, 0.15);
        }
    }
    fn argon(&mut self) {
        self.pressure = self.log(0.7, 1.6);
        let ar = self.pick(0.15, 0.35);
        let o2 = self.pick(0.02, 0.08);
        let h2o = self.pick(self.humidity.0, self.humidity.1);
        self.gases = Gases { ar, o2, h2o, n2: 1.0 - ar - o2 - h2o, ..NO_GAS };
        self.sky((0.01, 0.04), (0.05, 0.2), (0.1, 0.25));
    }
}

/// The light (Earth's = 1) that brings an air to `target`, °C.
fn solve_insolation(atmosphere: &Atmosphere, target: f64) -> f64 {
    let warmth = Warmth::of(atmosphere);
    let (mut lo, mut hi) = (log(0.01), log(5.0));
    for _ in 0..36 {
        let mid = (lo + hi) / 2.0;
        if warmth.at(exp(mid)) < target { lo = mid } else { hi = mid }
    }
    5f64.min(0.01f64.max(step(exp((lo + hi) / 2.0), 0.001)))
}

/// A world's air, star, day and moons: by its own draws but for the star's light, K, and whether it is hostile, where they are told.
pub fn seeded_world(seed: u32, biome: Biome, star: Option<f64>, hostile: Option<bool>) -> SeededWorld {
    let (suits, base) = (worlds(biome), biome_air(biome));
    let mut random = Stream::new(seed, 70);
    let dust = base.dust * random.between(0.6, 1.4);
    let haze = 0.3f64.min(base.haze * random.between(0.5, 1.5));
    let clouds = 1f64.min(base.clouds * random.between(0.7, 1.3));
    let variant = random.share();
    let hostile = hostile.unwrap_or(variant < hostile_share(biome));
    let mut d = Drawn { random, humidity: suits.humidity, temperature: suits.temperature, pressure: 0.0, gases: NO_GAS, dust, haze, clouds };
    match biome {
        Rocky | Volcanic | Crystal if !hostile => d.bearable(biome),
        _ if living(biome) => d.earthlike(biome),
        Desert | Saltflat | Ice if !hostile => d.earthlike(biome),
        Desert | Saltflat => d.martian(),
        Ice => d.titan(),
        Volcanic => d.burning(),
        Rocky => d.barren(variant),
        _ => d.argon(),
    }
    let gases = Gases::from_list(d.gases.list().map(|v| precise(0f64.max(v), 3)));
    let atmosphere = Atmosphere { pressure: precise(d.pressure, 3), gases, dust: step(d.dust, 0.01), haze: step(d.haze, 0.01), clouds: step(d.clouds, 0.01) };
    let drawn = step(d.pick(suits.star.0, suits.star.1), 10.0);
    let temperature = star.unwrap_or(drawn);
    let target = d.pick(d.temperature.0, d.temperature.1);
    let mut random = d.random;
    let sign = if random.share() < 0.5 { -1.0 } else { 1.0 };
    let minutes = step(12.0 + random.share() * 48.0, 1.0);
    let offset = step(random.share(), 0.001);
    let day = Day { minutes, offset, latitude: step(sign * random.between(suits.latitude.0, suits.latitude.1), 0.1), locked: None };
    let moons = [0, 1, 1, 1, 2, 2, 3][whole(&mut random, 7.0) as usize];
    SeededWorld { atmosphere, star: Light { temperature, insolation: solve_insolation(&atmosphere, target) }, day, moons }
}

const ALIEN_ODDS: f64 = 0.16;
/// How often each biome is a gate's world.
const GATE_BIOMES: [(Biome, f64); 17] = [
    (Plains, 1.0),
    (Forest, 1.0),
    (Mediterranean, 1.0),
    (Savanna, 1.0),
    (Beach, 1.0),
    (Jungle, 0.8),
    (Taiga, 0.8),
    (Desert, 0.8),
    (Swamp, 0.6),
    (Tundra, 0.6),
    (Heath, 0.6),
    (Rocky, 0.5),
    (Ice, 0.5),
    (Volcanic, 0.35),
    (Saltflat, 0.35),
    (Geothermal, 0.35),
    (Crystal, 0.3),
];
const GATE_ALIENS: [(Biome, f64); 5] = [(Fungal, 1.0), (Frond, 1.0), (Lantern, 1.0), (Floaters, 0.7), (Spires, 0.7)];
const HOSTILE_BIOMES: [(Biome, f64); 6] = [(Rocky, 1.5), (Desert, 1.0), (Volcanic, 0.8), (Ice, 0.6), (Saltflat, 0.5), (Crystal, 0.5)];

/// One its star's light (K) suits, the less likely the farther that light is from its own.
fn biome_under(light: f64, list: &[(Biome, f64)], roll: f64) -> Biome {
    let off = |b: Biome| 0f64.max(worlds(b).star.0 - light).max(light - worlds(b).star.1);
    let mut suited = [(Plains, 0.0); GATE_BIOMES.len()];
    let mut many = 0;
    for &(b, w) in list.iter().filter(|(b, _)| *b != Ice || off(*b) <= 150.0) {
        let w = w * exp(-pow(off(b) / 1300.0, 2.0));
        if w > 1e-3 {
            suited[many] = (b, w);
            many += 1;
        }
    }
    if many > 0 {
        return weighted(&suited[..many], roll).unwrap_or(suited[0].0);
    }
    list.iter().map(|(b, _)| *b).min_by(|a, b| off(*a).total_cmp(&off(*b))).unwrap_or(Plains)
}

pub const UNDERSEA_ODDS: f64 = 0.002;
pub const CAVERN_ODDS: f64 = 0.002;

/// A gate's world, wholly its seed's.
pub fn seeded_planet(seed: u32) -> Environment {
    let stars = seeded_stars(seed);
    let mut random = Stream::new(seed, 125);
    let light = stars.light.temperature;
    let io = giant_tides(gas_giant(seed).map(|g| g.orbit), seed) >= IO_TIDES;
    let hostile = random.share() < stars.hostile || io;
    let alien = random.share() < ALIEN_ODDS;
    let roll = random.share();
    let surface = if io {
        Volcanic
    } else {
        biome_under(
            light,
            if hostile {
                &HOSTILE_BIOMES
            } else if alien {
                &GATE_ALIENS
            } else {
                &GATE_BIOMES
            },
            roll,
        )
    };
    let realm = Stream::new(seed, 160).share();
    let biome = if !hostile && realm < UNDERSEA_ODDS {
        Undersea
    } else if (UNDERSEA_ODDS..UNDERSEA_ODDS + CAVERN_ODDS).contains(&realm) {
        Cavern
    } else {
        surface
    };
    let world = seeded_world(seed, if biome == Cavern { surface } else { biome }, Some(light), Some(hostile));
    let mut env = Environment {
        biome,
        rock: None,
        variant: (biome == Cavern).then(|| cave_light(seed, surface, hostile)),
        detail: 0.6,
        sky: SkyFrom::Atmosphere,
        atmosphere: world.atmosphere,
        star: world.star,
        day: world.day,
        moons: world.moons,
        mount: if Stream::new(seed, 4).share() < buried(biome) { Mount::Buried } else { Mount::Ramp },
        world: None,
        giant: None,
        year: None,
        body: None,
        stars: None,
    };
    if tidal_lock(&env, seed).locked {
        env.day.locked = Some(locked_place(seed, biome, env.day.latitude));
    }
    if biome == Cavern && ice_bound(&env, surface, seed) {
        (env.biome, env.variant) = (Icecave, Some(ice_cave_light(seed, surface, hostile)));
    }
    // (No wind nor water carved pillars on a world without air.)
    if env.biome == Rocky && env.atmosphere.pressure < 0.003 && variant_of(&env, seed) == Variant::Pillars {
        env.variant = Some(Variant::Barren);
    }
    env
}

/// Whether a cave is frozen through where its gate stands, with water to freeze.
fn ice_bound(env: &Environment, surface: Biome, seed: u32) -> bool {
    let water = matches!(surface, Ice | Tundra | Taiga) || env.atmosphere.gases.h2o > 0.0005;
    water && gate_temperature(env, Some(year_of(env, seed).tilt)) < -3.0
}

fn ice_cave_light(seed: u32, surface: Biome, hostile: bool) -> Variant {
    let hot = matches!(surface, Volcanic | Geothermal) || hostile;
    let weights = [(Variant::Blue, 2.5), (Variant::Moulin, 1.0), (Variant::Fumarole, if hot { 1.5 } else { 0.3 }), (Variant::Gloom, 0.6)];
    weighted(&weights, Stream::new(seed, 161).share()).unwrap_or(Variant::Gloom)
}

fn cave_light(seed: u32, surface: Biome, hostile: bool) -> Variant {
    let fungi = if !hostile && living(surface) { 1.4 } else { 0.0 };
    let magma = if matches!(surface, Volcanic | Geothermal) { 2.0 } else { 0.4 };
    let weights = [(Variant::Crystals, 1.0), (Variant::Fungi, fungi), (Variant::Magma, magma), (Variant::Shaft, 1.0), (Variant::Dark, 0.6)];
    weighted(&weights, Stream::new(seed, 161).share()).unwrap_or(Variant::Dark)
}

/// Where the gate stands on a world with one face to its star: its longitude from under it, degrees. Plants keep out of the deep night.
pub fn locked_place(seed: u32, biome: Biome, latitude: f64) -> f64 {
    let mut random = Stream::new(seed, 140);
    let roll = random.share();
    let sunlit = matches!(biome, Forest | Jungle | Plains | Beach | Swamp | Savanna | Taiga | Tundra | Mediterranean | Heath | Geothermal | Frond | Floaters | Spires);
    let (lo, hi) = match sunlit {
        true if roll < 0.7 => (-6.0, 18.0),
        true => (18.0, 70.0),
        false if roll < 0.6 => (-10.0, 15.0),
        false if roll < 0.8 => (15.0, 70.0),
        false => (-75.0, -10.0),
    };
    let altitude = random.between(lo, hi);
    let c = sin(altitude * RAD) / 1e-6f64.max(cos(latitude * RAD));
    let side = if random.share() < 0.5 { -1.0 } else { 1.0 };
    step((acos((-1f64).max(1f64.min(c))) / RAD) * side, 0.1)
}

/// A world made by hand, or Earth, as it is told; any other its seed's.
pub fn resolve_environment(environment: &Environment, seed: u32) -> Environment {
    if !matches!(environment.world, Some(Made::Chosen | Made::Earth)) {
        return seeded_planet(seed);
    }
    // (A biome whose looks are its seasons keeps none of its own.)
    let variant = environment.variant.filter(|_| !is_seasonal(environment.biome));
    Environment { variant, ..environment.clone() }
}
/// Its seed's again, what a hand told of it dropped.
pub fn seeded_environment(environment: &Environment, seed: u32) -> Environment {
    resolve_environment(&Environment { world: None, giant: None, year: None, body: None, stars: None, ..environment.clone() }, seed)
}
/// Of a planet that has none kept.
pub fn derive_environment(seed: u32) -> Environment {
    seeded_planet(seed)
}
