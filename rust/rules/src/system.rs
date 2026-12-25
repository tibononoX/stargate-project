use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{asin, cbrt, exp, fixed, log, pow, power, precise, round, sin};
use serde::{Serialize, Serializer};

use crate::calendar::{Year, tidal_heat, year_of};
use crate::environment::{ALIEN_BIOMES, Biome, Biome::*, Environment, Made, Variant, mean_molar_mass, normalized_gases, surface_temperature, variant_of};
use crate::geology::{Bulk, Regime, regime_of, spin_of};
use crate::giant::{GasGiant, GiantKind, moon_round, planet_giant};
use crate::solar::solar_system;
use crate::stars::{Star, StarLayout, Stars, chosen_stars, detached, main_star, seeded_stars};
use crate::{HOUR, clamp, log_at, log_pick, whole};

#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct Orbit {
    /// AU: a giant's moon has its giant's.
    pub distance: f64,
    /// As physics has it.
    pub period_days: f64,
    /// What its suns give it, Earth's = 1; the share of its warmth their tides do.
    pub starlight: f64,
    pub tides: f64,
    /// The game's, real hours; degrees.
    pub year_hours: f64,
    pub tilt: f64,
    /// One face always to its star.
    pub locked: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Core {
    Molten,
    Solid,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Life {
    None,
    Microbial,
    Complex,
}
/// Where its auroras are when all is quiet, degrees of latitude.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Oval {
    pub equatorward: f64,
    pub poleward: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct PlanetBody {
    pub id: String,
    /// Earth's = 1, as its mass and its gravity; km; g/cm³; km/s.
    pub radius: f64,
    pub radius_km: f64,
    pub mass: f64,
    pub density: f64,
    pub gravity: f64,
    pub escape: f64,
    /// The share of its mass.
    pub iron: f64,
    pub core: Core,
    pub regime: Regime,
    /// Its field at the ground, Earth's = 1.
    pub magnetic: f64,
    pub tectonics: bool,
    /// Its own turn, not the game's day.
    pub day_hours: f64,
    pub retrograde: bool,
    /// km to be e times thinner.
    pub scale_height: f64,
    pub habitability: f64,
    pub life: Life,
    pub oval: Option<Oval>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum PlanetKind {
    #[serde(rename = "rocky")]
    Rocky,
    #[serde(rename = "dwarf")]
    Dwarf,
    #[serde(rename = "gas giant")]
    GasGiant,
    #[serde(rename = "ice giant")]
    IceGiant,
}
impl PlanetKind {
    pub fn giant(self) -> bool {
        matches!(self, PlanetKind::GasGiant | PlanetKind::IceGiant)
    }
}
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SystemPlanet {
    pub id: String,
    pub kind: PlanetKind,
    /// AU.
    pub distance: f64,
    /// Earth's = 1, as its radius.
    pub insolation: f64,
    pub radius: f64,
    pub moons: u32,
    /// The gate's world, or the giant it goes round.
    pub gate: bool,
    /// A real one's.
    pub name: Option<&'static str>,
    pub ringed: Option<bool>,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct StarSystem {
    pub id: String,
    /// The planet's own first.
    pub stars: Vec<Star>,
    pub layout: StarLayout,
    /// A close pair's, or how far the other is, AU.
    pub separation: f64,
    /// The one the planet goes round; of a pair, the brighter.
    pub star: Star,
    pub orbit: Orbit,
    pub giant: Option<GasGiant>,
    /// The nearest first.
    pub planets: Vec<SystemPlanet>,
    pub planet: PlanetBody,
}

/// km/s, of a gas of so many g/mol.
fn thermal_speed(kelvin: f64, mu: f64) -> f64 {
    0.129 * (kelvin / mu).sqrt()
}
/// g/cm³, by its iron's share and its radius (Earth's = 1).
pub fn density_of(iron: f64, radius: f64) -> f64 {
    (3.3 + 4.0 * iron) * (1.0 + 0.27 * pow(radius, 1.5))
}
/// Nearer stars of so many suns, their tides tear one of so many g/cm³ apart: AU.
pub fn roche_limit(suns: f64, density: f64) -> f64 {
    (2.44 * cbrt((3.0 * suns * 1.989e33) / (4.0 * PI * density))) / 1.496e13
}
pub const ROCHE_MARGIN: f64 = 1.25;

/// The nearest a planet can go round two suns, in their separations; `share`: the other's of their mass.
pub fn around_both(share: f64) -> f64 {
    let light = share.min(1.0 - share);
    1.6 + 4.12 * light - 5.09 * light * light
}
/// The farthest it can go round one of them, in their separation.
pub fn around_one(share: f64) -> f64 {
    0.464 - 0.38 * share
}
pub const STABLE_MARGIN: f64 = 1.15;
/// The widest close pair a seed draws and the nearest far one, AU.
const WIDEST_PAIR: f64 = 0.5;
const NEAREST_FAR: f64 = 30.0;

/// How far apart its suns are, AU, so that a planet at `distance` keeps its way.
fn apart_for(sky: &Stars, distance: f64, by_hand: bool) -> f64 {
    let [a, b, ..] = &sky.stars[..] else { return sky.separation };
    if sky.layout == StarLayout::Single {
        return sky.separation;
    }
    let share = b.mass / (a.mass + b.mass);
    if sky.layout == StarLayout::WidePair {
        return far_apart(sky.separation, (distance * STABLE_MARGIN) / around_one(share), by_hand);
    }
    let most = distance / (STABLE_MARGIN * around_both(share));
    if sky.separation <= most {
        return sky.separation;
    }
    let least = detached(a.radius, b.radius);
    if by_hand {
        return precise(least.max(most), 3);
    }
    let over = 1f64.min(log(sky.separation / most) / log(WIDEST_PAIR.max(sky.separation) / most));
    precise(most * pow((least / most).max(1.0 / 6.0), over), 3)
}
/// Drawn so far, AU, or past the least that leaves the planets their ways.
pub fn far_apart(drawn: f64, least: f64, by_hand: bool) -> f64 {
    if drawn >= least {
        return drawn;
    }
    let under = if by_hand { 0.0 } else { 1f64.min(log(least / drawn) / log(least / NEAREST_FAR.min(drawn))) };
    precise(least * pow(6.0, under), 4)
}
/// g/cm³.
const GIANT_DENSITY: f64 = 1.33;
const ROCKY_DENSITY: f64 = 5.5;

/// The latitude where the field's lines from so many radii out come down.
fn foot_latitude(l: f64) -> f64 {
    90.0 - (asin((1.0 / 1.02f64.max(l)).sqrt()) * 180.0) / PI
}
/// km/s.
fn escape_of(iron: f64, radius: f64) -> f64 {
    11.19 * (density_of(iron, radius) / 5.51).sqrt() * radius
}
/// The largest a hand can make, Earth's = 1.
pub const RADIUS_MAX: f64 = 2.5;

/// What it takes to hold an air: km/s; 0 for none.
fn hold_need(env: &Environment) -> f64 {
    let air = &env.atmosphere;
    if air.pressure < 0.003 {
        return 0.0;
    }
    let kelvin = surface_temperature(env) + 273.15;
    let x = normalized_gases(air);
    let main = x.list().into_iter().zip(crate::environment::MOLAR_MASS).filter(|(share, _)| *share >= 0.05);
    let lightest = main.fold(28.0, |least: f64, (_, mass)| least.min(mass));
    let upper = clamp(kelvin * if x.o2 + x.co2 > 0.05 { 3.0 } else { 1.2 }, 110.0, 1500.0);
    6.0 * thermal_speed(upper, lightest)
}
/// The smallest radius that holds it.
fn radius_for(need: f64, iron: f64) -> f64 {
    if need <= 0.0 {
        return 0.0;
    }
    let (mut lo, mut hi) = (0.01, 4.0);
    for _ in 0..40 {
        let mid = (lo + hi) / 2.0;
        if escape_of(iron, mid) >= need { hi = mid } else { lo = mid }
    }
    hi
}

/// As its seed has it, whatever a hand says.
struct Rolled {
    random: Stream,
    radius: f64,
    iron: f64,
}
fn rolled(env: &Environment, seed: u32, giant: bool) -> Rolled {
    let mut random = Stream::new(seed, 101);
    let p = env.atmosphere.pressure;
    let (lo, hi): (f64, f64) = if p < 0.003 {
        (0.15, 0.6)
    } else if p < 0.05 {
        (0.3, 0.75)
    } else if p < 0.5 {
        (0.45, 1.1)
    } else if p < 3.0 {
        (0.7, 1.6)
    } else {
        (0.85, 1.9)
    };
    let radius = log_at(random.share(), lo, if giant { hi.min(0.9) } else { hi });
    let iron = 0.15 + random.share() * 0.3;
    Rolled { random, radius, iron }
}

/// The least radius that holds its air, Earth's = 1.
pub fn hold_radius(env: &Environment, seed: u32) -> f64 {
    radius_for(hold_need(env), rolled(env, seed, false).iron)
}

struct Sized {
    random: Stream,
    iron: f64,
    radius: f64,
    density: f64,
    mass: f64,
}
fn body_size(env: &Environment, seed: u32, giant: bool) -> Sized {
    let r = rolled(env, seed, giant);
    let radius = env.body.map_or_else(|| 2.2f64.min(r.radius.max(radius_for(hold_need(env), r.iron))), |b| b.radius);
    let density = density_of(r.iron, radius);
    Sized { random: r.random, iron: r.iron, radius, density, mass: (density / 5.51) * pow(radius, 3.0) }
}

/// A star's wind on the planet, the Sun's on Earth about 1.
#[derive(Clone, Copy, Debug)]
pub struct StarWind<'a> {
    pub star: &'a Star,
    pub wind: f64,
}
/// The strongest first.
pub fn star_winds(system: &StarSystem) -> Vec<StarWind<'_>> {
    winds_of(&system.stars, system.layout, system.separation, &system.star, system.orbit.distance)
}
fn winds_of<'a>(stars: &'a [Star], layout: StarLayout, separation: f64, star: &'a Star, distance: f64) -> Vec<StarWind<'a>> {
    let d = 1e-4f64.max(distance);
    let near = if layout.paired() { &stars[..2] } else { std::slice::from_ref(star) };
    let mut winds: Vec<StarWind> = near.iter().map(|star| StarWind { star, wind: star.activity / (d * d) }).collect();
    if layout == StarLayout::WidePair {
        let far = stars.iter().find(|s| s.id != star.id);
        winds.extend(far.map(|star| StarWind { star, wind: star.activity / pow(1e-4f64.max(separation), 2.0) }));
    }
    winds.sort_by(|a, b| b.wind.total_cmp(&a.wind));
    winds
}

/// The oval its stars' winds leave a field.
fn oval_of(magnetic: f64, winds: f64) -> Option<Oval> {
    if magnetic < 0.05 {
        return None;
    }
    let k = cbrt(magnetic) * pow(winds, -1.0 / 6.0);
    Some(Oval { equatorward: fixed(foot_latitude(5.2 * k), 2), poleward: fixed(foot_latitude(13.0 * k), 2) })
}
/// What its plants and its beasts are, and how well one could live there, 0 to 1.
fn life_of(env: &Environment, seed: u32, celsius: f64, magnetic: f64, gravity: f64) -> (Life, f64) {
    let p = env.atmosphere.pressure;
    let water = if celsius > -18.0 && celsius < 60.0 { 1.0 - (celsius - 22.0).abs() / 40.0 } else { 0.0 };
    let thick = clamp((p - 0.05) / 0.5, 0.0, 1.0);
    let shield = clamp(magnetic / 0.3 + p / 5.0, 0.0, 1.0);
    let bearable = if gravity > 0.15 && gravity < 3.0 { 1.0 - log(gravity).abs() / 2.0 } else { 0.0 };
    let habitability = fixed(clamp(water * thick * (0.4 + 0.6 * shield) * bearable, 0.0, 1.0), 3);
    const LIVING: [Biome; 12] = [Forest, Jungle, Plains, Beach, Swamp, Savanna, Taiga, Tundra, Mediterranean, Heath, Geothermal, Undersea];
    let cave = matches!(env.biome, Cavern | Icecave);
    let life = if LIVING.contains(&env.biome) || ALIEN_BIOMES.contains(&env.biome) || (cave && variant_of(env, seed) == Variant::Fungi) {
        Life::Complex
    } else if matches!(env.biome, Crystal | Saltflat) || (cave && water > 0.0) {
        Life::Microbial
    } else {
        Life::None
    };
    (life, habitability)
}

fn body_of(env: &Environment, seed: u32, age: f64, giant: Option<&GasGiant>, winds: f64, orbit: &Orbit) -> PlanetBody {
    let Sized { mut random, iron, radius, density, mass } = body_size(env, seed, giant.is_some());
    let kelvin = surface_temperature(env) + 273.15;
    let gravity = mass / pow(radius, 2.0);
    let heat = tidal_heat(env, seed);
    let molten = mass > 0.5 || (mass > 0.2 && age < 3.0) || heat > 0.3 || env.biome == Volcanic;
    let spin = log_pick(&mut random, 0.4, 2.2);
    let magnetic = if molten { clamp((iron / 0.32) * mass.sqrt() * spin, 0.02, 6.0) } else { 0.005 + random.share() * 0.01 };
    let mu = mean_molar_mass(&env.atmosphere);
    let scale_height = if env.atmosphere.pressure < 0.003 { 0.0 } else { (8.5 * (kelvin / 288.0)) / (mu / 29.0) / gravity };
    let (life, habitability) = life_of(env, seed, kelvin - 273.15, magnetic, gravity);
    let core = if molten { Core::Molten } else { Core::Solid };
    let regime = regime_of(env, Bulk { mass, radius, gravity, core }, age, heat);
    let turning = spin_of(seed, orbit.locked, orbit.period_days, giant.map(|g| moon_round(g, seed, orbit.period_days).1));
    PlanetBody {
        id: format!("body-{seed}"),
        radius: fixed(radius, 3),
        radius_km: round(radius * 6371.0),
        mass: fixed(mass, 3),
        density: fixed(density, 2),
        gravity: fixed(gravity, 3),
        escape: fixed(escape_of(iron, radius), 2),
        iron: fixed(iron, 3),
        core,
        regime,
        magnetic: fixed(magnetic, 3),
        tectonics: regime == Regime::Plates,
        day_hours: turning.hours,
        retrograde: turning.retrograde,
        scale_height: fixed(scale_height, 2),
        habitability,
        life,
        oval: oval_of(magnetic, winds),
    }
}

/// The gate's world as its neighbours are laid out round it.
struct Gate<'a> {
    distance: f64,
    radius: f64,
    giant: Option<&'a GasGiant>,
    moons: u32,
}
/// Neighbours as they are added.
struct Laid {
    random: Stream,
    seed: u32,
    light: f64,
    list: Vec<SystemPlanet>,
}
impl Laid {
    fn add(&mut self, distance: f64, gate: Option<&Gate>) {
        let insolation = self.light / (distance * distance);
        let (kind, radius, moons) = match gate {
            Some(gate) => self.gates(gate),
            None => self.neighbour(insolation),
        };
        self.list.push(SystemPlanet {
            id: format!("planet-{}-{}", self.seed, self.list.len()),
            kind,
            distance: precise(distance, 4),
            insolation: precise(insolation, 3),
            radius: fixed(radius, 2),
            moons,
            gate: gate.is_some(),
            name: None,
            ringed: None,
        });
    }
    fn gates(&mut self, gate: &Gate) -> (PlanetKind, f64, u32) {
        let draw = whole(&mut self.random, 40.0);
        match gate.giant.map(|g| g.kind) {
            Some(GiantKind::Jovian | GiantKind::Saturnian) => (PlanetKind::GasGiant, 11.0, 3 + draw),
            Some(_) => (PlanetKind::IceGiant, 4.0, 3 + draw),
            None => (PlanetKind::Rocky, gate.radius, gate.moons),
        }
    }
    fn neighbour(&mut self, insolation: f64) -> (PlanetKind, f64, u32) {
        let random = &mut self.random;
        let r = random.share();
        let kind = if insolation < 0.12 {
            match r {
                r if r < 0.45 => PlanetKind::GasGiant,
                r if r < 0.8 => PlanetKind::IceGiant,
                r if r < 0.92 => PlanetKind::Rocky,
                _ => PlanetKind::Dwarf,
            }
        } else {
            match r {
                r if r < 0.85 => PlanetKind::Rocky,
                r if r < 0.93 => PlanetKind::GasGiant,
                _ => PlanetKind::Dwarf,
            }
        };
        match kind {
            PlanetKind::GasGiant => (kind, 8.0 + random.share() * 5.0, round(log_pick(random, 2.0, 80.0)) as u32),
            PlanetKind::IceGiant => (kind, 3.5 + random.share(), round(log_pick(random, 1.0, 30.0)) as u32),
            PlanetKind::Rocky => (kind, log_pick(random, 0.3, 1.6), whole(random, 3.0)),
            PlanetKind::Dwarf => (kind, log_pick(random, 0.05, 0.3), whole(random, 2.0)),
        }
    }
}
/// Round the gate's way, each some times farther than the last, from `inner` to `outer`, AU.
fn planets_of(seed: u32, gate: &Gate, light: f64, inner: f64, outer: f64) -> Vec<SystemPlanet> {
    let mut random = Stream::new(seed, 130);
    let ratio = 1.45 + random.share() * 0.65;
    let (inner_count, outer_count) = (whole(&mut random, 5.0), 1 + whole(&mut random, 6.0));
    let mut inside = Vec::new();
    let mut d = gate.distance / ratio;
    while inside.len() < inner_count as usize && d > inner {
        inside.push(d);
        d /= ratio * (0.85 + random.share() * 0.3);
    }
    let mut laid = Laid { random, seed, light, list: Vec::new() };
    for d in inside.into_iter().rev() {
        laid.add(d, None);
    }
    laid.add(gate.distance, Some(gate));
    let (mut d, mut many) = (gate.distance * ratio, 0);
    while many < outer_count && d < outer {
        laid.add(d, None);
        d *= ratio * (0.85 + laid.random.share() * 0.3);
        many += 1;
    }
    laid.list
}

/// What a planet lives by.
struct Lit {
    stars: Vec<Star>,
    layout: StarLayout,
    lit: usize,
    /// The Sun's = 1: as it places the planet; the stars' own.
    light: f64,
    shine: f64,
    /// Suns, of those that light it.
    mass: f64,
    /// AU.
    distance: f64,
    separation: f64,
}
fn lit_by(env: &Environment, seed: u32, giant: bool) -> Lit {
    let sky = env.stars.as_ref().map_or_else(|| seeded_stars(seed), |c| chosen_stars(c, seed));
    // (A light set by hand is no star of the seed's.)
    let own = env.stars.is_some() || (env.star.temperature - sky.light.temperature).abs() < 1.0;
    let alone = (!own).then(|| vec![main_star(format!("star-{seed}-a"), env.star.temperature, &mut Stream::new(seed, 100))]);
    let stars = alone.as_ref().unwrap_or(&sky.stars);
    let lit = if own { sky.lit } else { 1 };
    let light = if own { sky.light.luminosity } else { stars[0].luminosity };
    let mass = stars[..lit].iter().fold(0.0, |sum, s| sum + s.mass);
    let shine = stars[..lit].iter().fold(0.0, |sum, s| sum + s.luminosity);
    let density = if giant { GIANT_DENSITY } else { body_size(env, seed, false).density };
    let clear = if lit > 1 { STABLE_MARGIN * around_both(stars[1].mass / mass) * detached(stars[0].radius, stars[1].radius) } else { 0.0 };
    let distance = (light / 1e-4f64.max(env.star.insolation)).sqrt().max(ROCHE_MARGIN * roche_limit(mass, density)).max(clear);
    let separation = if own { apart_for(&sky, distance, env.stars.is_some()) } else { 0.0 };
    let layout = if own { sky.layout } else { StarLayout::Single };
    Lit { layout, lit, light, shine, mass, distance, separation, stars: alone.unwrap_or(sky.stars) }
}

/// How long the giant a world goes round takes round its star, days.
pub(crate) fn giant_year(env: &Environment, seed: u32) -> f64 {
    let by = lit_by(env, seed, true);
    precise(365.25 * (power(by.distance, 3.0) / 1e-3f64.max(by.mass)).sqrt(), 4)
}

/// Whether one face is always to its star, and how long its star took to stop it, years.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct TidalLock {
    pub locked: bool,
    #[serde(serialize_with = "endless")]
    pub years: f64,
}
fn endless<S: Serializer>(v: &f64, to: S) -> Result<S::Ok, S::Error> {
    crate::endless(v, to)
}
pub fn tidal_lock(env: &Environment, seed: u32) -> TidalLock {
    const NEVER: TidalLock = TidalLock { locked: false, years: f64::INFINITY };
    if planet_giant(seed, env).is_some() {
        return NEVER;
    }
    let by = lit_by(env, seed, false);
    if by.lit > 1 {
        return NEVER;
    }
    let star = &by.stars[0];
    let Sized { radius, mass, .. } = body_size(env, seed, false);
    let years = years_to_lock(by.distance * 1.496e11, radius, star.mass, mass);
    TidalLock { locked: years < star.age * 1e9, years }
}
/// `a`: m from its star.
pub(crate) fn years_to_lock(a: f64, radius: f64, suns: f64, mass: f64) -> f64 {
    ((6.0 * pow(a, 6.0) * radius * 6.371e6 * 3e10) / (suns * 1.989e30 * pow(mass * 5.972e24, 2.0))) * 1e10
}

pub fn star_system(env: &Environment, seed: u32) -> StarSystem {
    if env.world == Some(Made::Earth) {
        return solar_system();
    }
    let giant = planet_giant(seed, env);
    let by = lit_by(env, seed, giant.is_some());
    let Lit { lit, light, mass, distance, separation, .. } = by;
    let lighting = &by.stars[..lit];
    let star = lighting[1..].iter().fold(&lighting[0], |a, b| if b.luminosity > a.luminosity { b } else { a }).clone();
    let starlight = by.shine / pow(distance, 2.0);
    let warmth = 1e-4f64.max(env.star.insolation);
    let Year { hours, tilt, .. } = year_of(env, seed);
    let orbit = Orbit {
        distance: precise(distance, 4),
        period_days: precise(365.25 * (power(distance, 3.0) / 1e-3f64.max(mass)).sqrt(), 4),
        starlight: precise(starlight, 3),
        tides: if starlight < warmth * 0.995 { fixed(1.0 - starlight / warmth, 3) } else { 0.0 },
        year_hours: hours,
        tilt,
        locked: env.day.locked.is_some(),
    };
    let winds = winds_of(&by.stars, by.layout, separation, &star, distance).iter().fold(0.0, |sum, w| sum + w.wind);
    let planet = body_of(env, seed, star.age, giant.as_ref(), winds, &orbit);
    let widest = lighting.iter().fold(f64::NEG_INFINITY, |most, s| most.max(s.radius));
    let paired = if lit > 1 { STABLE_MARGIN * around_both(by.stars[1].mass / mass) * separation } else { 0.0 };
    let inner = (0.01 * mass.sqrt()).max(3.0 * 0.00465 * widest).max(paired);
    let outer = match by.layout {
        StarLayout::WidePair => (separation * around_one(by.stars[1].mass / (by.stars[0].mass + by.stars[1].mass))) / STABLE_MARGIN,
        StarLayout::Triple => (distance * 1.2).max(200.0 / 3.0),
        _ => 80.0 * 1f64.max(light).sqrt(),
    };
    let gate = Gate { distance, radius: planet.radius, giant: giant.as_ref(), moons: env.moons };
    let planets = planets_of(seed, &gate, light, roche_limit(mass, ROCKY_DENSITY).max(inner.min(distance / 1.3)), outer);
    StarSystem { id: format!("system-{seed}"), layout: by.layout, stars: by.stars, separation, star, orbit, giant, planets, planet }
}

pub fn planet_body(env: &Environment, seed: u32) -> PlanetBody {
    star_system(env, seed).planet
}

/// What a storm may begin in, ms.
const SLOT: f64 = 3.0 * HOUR;

/// How stirred a planet's field is by its stars' winds: what is worked out once of it.
#[derive(Clone, Copy, Debug)]
pub struct SpaceWeather {
    seed: u32,
    giant: bool,
    activity: f64,
    violence: f64,
    cycle_hours: f64,
    cycle_offset: f64,
}
/// One storm of a planet's field: when it is at its height, ms; how long it takes to come and to go, ms; how strong, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Storm {
    pub peak: f64,
    pub width: f64,
    pub strength: f64,
}
impl Storm {
    /// When it comes over the quiet field's least, ms: what its star sent has just come.
    pub fn begins(&self) -> f64 {
        self.peak - 1.4 * self.width
    }
}
impl SpaceWeather {
    /// By the strongest wind there.
    pub fn of(system: &StarSystem, seed: u32) -> SpaceWeather {
        let winds = star_winds(system);
        let star = winds[0].star;
        let activity = if star.id == system.star.id { star.activity } else { winds[0].wind * pow(1e-4f64.max(system.orbit.distance), 2.0) };
        SpaceWeather { seed, giant: system.giant.is_some(), activity, violence: star.violence, cycle_hours: star.cycle_hours, cycle_offset: star.cycle_offset }
    }
    fn cycle(&self, now: f64) -> f64 {
        0.5 + 0.5 * sin((2.0 * PI * now) / (self.cycle_hours * HOUR) + 2.0 * PI * self.cycle_offset)
    }
    /// How likely a storm is to begin in a slot, `more` as often for a giant's own field about it, `always` some.
    fn chance(&self, now: f64, (more, always): (f64, f64)) -> f64 {
        clamp(0.07 * self.activity * (0.35 + 1.3 * self.cycle(now)) * more + always, 0.0, 0.7)
    }
    /// What a moment's storm may begin in.
    pub fn slot(now: f64) -> i64 {
        (now / SLOT).floor() as i64
    }
    /// The storm a slot draws, if its roll is under the chance `under` gives for the moment it is at its height.
    fn storm(&self, slot: i64, under: impl FnOnce(f64) -> f64) -> Option<Storm> {
        let mut random = Stream::new(self.seed.wrapping_mul(2_654_435_761) ^ (slot as u32).wrapping_mul(40503), 93);
        let roll = random.share();
        let peak = (slot as f64 + 0.2 + random.share() * 0.6) * SLOT;
        if roll > under(peak) {
            return None;
        }
        let width = SLOT * (0.25 + random.share() * 0.3);
        let tail = clamp(4.0 / (self.activity.sqrt() * self.violence), 1.2, 10.0);
        Some(Storm { peak, width, strength: 0.35 + 0.65 * pow(random.share(), tail) })
    }
    /// The storm of a slot that its star sent, none of a giant's own field: the one its flare brings (`face::Flares`). (Whether it comes is asked at its height,
    /// where `at` asks at each moment: near a short cycle's quiet end the aurora may have the skirt of one that is not told here.)
    pub fn from_its_star(&self, slot: i64) -> Option<Storm> {
        self.storm(slot, |peak| self.chance(peak, (1.0, 0.0)))
    }
    /// At `now`, ms: 0 to 1.
    pub fn at(&self, now: f64) -> f64 {
        let chance = self.chance(now, if self.giant { (1.8, 0.08) } else { (1.0, 0.0) });
        let slot = Self::slot(now);
        let storms = (slot - 1..=slot + 1).filter_map(|s| self.storm(s, |_| chance));
        let storm = storms.fold(0f64, |most, s| most.max(s.strength * exp(-pow((now - s.peak) / s.width, 2.0))));
        let quiet = if self.giant { 0.32 } else { 0.18 } + 0.05 * self.cycle(now) + 0.04 * sin(now / 1_700_000.0 + f64::from(self.seed));
        clamp(quiet.max(storm), 0.0, 1.0)
    }
}
/// The same, worked out anew.
pub fn space_weather(system: &StarSystem, seed: u32, now: f64) -> f64 {
    SpaceWeather::of(system, seed).at(now)
}
