use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{atan2, cos, exp, fixed, length, log, log10, pow, power, round, sin};
use serde::Serialize;

use crate::calendar::{sun_declination, year_of};
use crate::collapsed::{BEHIND, collapsed, out_there};
use crate::color::{Rgb, rgb};
use crate::environment::{Body, Environment, body_at, sky_clock};
use crate::ephemeris::{EarthSky, over_earth, solar_time};
use crate::solar::{SOLAR_ID, solar_look, solar_system};
use crate::stars::{Star, StarLayout, StellarKind};
use crate::system::{PlanetKind, STABLE_MARGIN, StarSystem, SystemPlanet, around_one, far_apart};
use crate::{HOUR, MINUTE, RAD, TURN};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum SkyRole {
    Sun,
    Companion,
    Planet,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum SkyKind {
    Star(StellarKind),
    Planet(PlanetKind),
}

/// A light of the gate's sky that is neither its sun nor its moon.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct SkyObject {
    #[serde(flatten)]
    pub body: Body,
    pub id: String,
    pub role: SkyRole,
    pub kind: SkyKind,
    /// A star's, K.
    pub temperature: f64,
    /// Its radius in the sky, the Sun's from Earth = 1; 0: a point.
    pub size: f64,
    /// Earth's sunlight = 1; as a magnitude.
    pub flux: f64,
    pub magnitude: f64,
    pub disc: Option<bool>,
    pub spin: Option<f64>,
    /// A pair's second sun: before the first.
    pub front: Option<bool>,
    /// A planet's: the share of its disc, its air, its colour.
    pub lit: Option<f64>,
    pub air: Option<BodyAir>,
    pub color: Option<Rgb>,
}

/// An air, as it is seen from afar.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
pub enum BodyAir {
    #[serde(rename = "none")]
    None,
    #[serde(rename = "thin")]
    Thin,
    #[serde(rename = "earthlike")]
    Earthlike,
    #[serde(rename = "thick")]
    Thick,
    #[serde(rename = "hazy")]
    Hazy,
    #[serde(rename = "giant")]
    Giant,
    #[serde(rename = "ice giant")]
    IceGiant,
}

/// What a planet looks like from its neighbours; `index`: its place among them.
pub fn neighbour_look(p: &SystemPlanet, seed: u32, index: usize) -> (BodyAir, Rgb) {
    let mut random = Stream::new(seed, 170 + index as u32);
    let roll = random.share();
    let shade = 0.85 + 0.3 * random.share();
    let tone = |c: Rgb| rgb(255f64.min(round(c.r * shade)), 255f64.min(round(c.g * shade)), 255f64.min(round(c.b * shade)));
    let bare = if p.insolation < 0.1 {
        rgb(205.0, 205.0, 212.0)
    } else if roll < 0.5 {
        rgb(150.0, 144.0, 136.0)
    } else {
        rgb(176.0, 158.0, 140.0)
    };
    let air = match p.kind {
        PlanetKind::GasGiant => BodyAir::Giant,
        PlanetKind::IceGiant => BodyAir::IceGiant,
        PlanetKind::Dwarf => BodyAir::None,
        _ if p.radius < 0.35 => BodyAir::None,
        _ if p.insolation > 1.8 && p.radius > 0.7 && roll < 0.6 => BodyAir::Thick,
        _ if p.insolation > 1.8 => BodyAir::None,
        _ if p.insolation > 0.3 && p.radius > 0.6 && roll < 0.55 => BodyAir::Earthlike,
        _ if p.insolation > 0.3 && p.radius > 0.6 && roll < 0.8 => BodyAir::Thin,
        _ if p.insolation > 0.3 && p.radius > 0.6 => BodyAir::None,
        _ if p.insolation > 0.3 => [BodyAir::None, BodyAir::Thin][usize::from(roll < 0.5)],
        _ if p.radius > 0.8 && roll < 0.4 => BodyAir::Hazy,
        _ => [BodyAir::None, BodyAir::Thin][usize::from(roll < 0.65)],
    };
    let color = match air {
        BodyAir::Giant => rgb(214.0, 184.0, 142.0),
        BodyAir::IceGiant => rgb(160.0, 212.0, 226.0),
        BodyAir::Thick => rgb(236.0, 222.0, 178.0),
        BodyAir::Hazy => rgb(214.0, 150.0, 74.0),
        BodyAir::Earthlike => rgb(140.0, 168.0, 205.0),
        BodyAir::Thin => rgb(190.0, 122.0, 82.0),
        BodyAir::None => bare,
    };
    (air, tone(color))
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemSky {
    /// Its sun's radius in the sky, the Sun's from Earth = 1.
    pub sun_size: f64,
    pub sun: Star,
    pub others: Vec<SkyObject>,
}

/// The Sun's and Earth's, AU.
pub const SUN_RADIUS_AU: f64 = 0.00465;
pub const EARTH_RADIUS_AU: f64 = 4.26e-5;

pub(crate) fn magnitude_of(flux: f64) -> f64 {
    if flux > 0.0 { -26.74 - 2.5 * log10(flux) } else { 99.0 }
}
fn star_size(star: &Star, distance: f64) -> f64 {
    match star.kind {
        StellarKind::NeutronStar | StellarKind::Pulsar | StellarKind::Magnetar => 0.0,
        StellarKind::BlackHole if star.disc == Some(true) => 1.6,
        StellarKind::BlackHole => 0.0,
        _ => star.radius / 1e-6f64.max(distance),
    }
}

/// How a system's bodies go round: what the sky and the map are both worked out from.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemMotion {
    /// Real hours; real ms.
    pub year: f64,
    pub day_ms: f64,
    pub pair: Option<PairMotion>,
    pub far: Option<FarStar>,
    /// The gate's world (or its giant) at the epoch, radians, against the clock from the north.
    pub gate: f64,
    /// In the system's order.
    pub planets: Vec<PlanetMotion>,
}
/// A close pair's second sun: its round, the gate's days; where in it at the epoch, radians.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct PairMotion {
    pub second: Star,
    pub period: f64,
    pub start: f64,
}
/// Among the stars: AU; radians from its sun's place at a year's start; degrees.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct FarStar {
    pub star: Star,
    pub distance: f64,
    pub ra: f64,
    pub dec: f64,
}
/// How far from its sun's path it passes, degrees; where it was at the epoch; its rounds in the gate's year.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct PlanetMotion {
    pub tilt: f64,
    pub start: f64,
    pub rounds: f64,
}

pub fn system_motion(system: &StarSystem, env: &Environment, seed: u32) -> SystemMotion {
    let mut random = Stream::new(seed, 160);
    let year = year_of(env, seed).hours;
    let year_days = (year * 60.0) / env.day.minutes;
    let lit: &[Star] = if system.layout.paired() { &system.stars[..2] } else { &[] };
    let pair = lit.iter().find(|s| s.id != system.star.id).map(|second| {
        let mass = lit.iter().fold(0.0, |sum, s| sum + s.mass);
        let real = 365.25 * (power(system.separation, 3.0) / 1e-3f64.max(mass)).sqrt();
        let period = 60f64.min(0.5f64.max((real / 1e-3f64.max(system.orbit.period_days)) * year_days));
        PairMotion { second: second.clone(), period, start: random.share() * 2.0 * PI }
    });
    let star = match system.layout {
        StarLayout::WidePair => system.stars.get(1),
        StarLayout::Triple => system.stars.get(2),
        _ => None,
    };
    let far = star.map(|star| {
        if collapsed(seed) {
            return FarStar { star: star.clone(), distance: out_there(system.orbit.distance), ra: PI - BEHIND * RAD, dec: 0.0 };
        }
        let distance = if system.layout == StarLayout::WidePair {
            system.separation
        } else {
            let widest = system.planets.iter().fold(f64::NEG_INFINITY, |most, p| most.max(p.distance));
            let mass = system.stars.iter().fold(0.0, |sum, s| sum + s.mass);
            far_apart(50.0 * exp(random.share() * log(10.0)), (widest * STABLE_MARGIN) / around_one(star.mass / mass), false)
        };
        let ra = random.share() * 2.0 * PI;
        FarStar { star: star.clone(), distance, ra, dec: (random.share() - 0.5) * 70.0 }
    });
    let mass = system.stars[..lit.len().max(1)].iter().fold(0.0, |sum, s| sum + s.mass);
    let gate = random.share() * 2.0 * PI;
    let mut round = |p: &SystemPlanet| {
        let (tilt, start) = ((random.share() - 0.5) * 6.0, random.share() * 2.0 * PI);
        if p.gate {
            return PlanetMotion { tilt: 0.0, start: gate, rounds: 1.0 };
        }
        let real = 365.25 * (power(p.distance, 3.0) / 1e-3f64.max(mass)).sqrt();
        PlanetMotion { tilt, start, rounds: system.orbit.period_days / 1e-3f64.max(real) }
    };
    let planets = system.planets.iter().map(&mut round).collect();
    SystemMotion { year, day_ms: env.day.minutes * MINUTE, pair, far, gate, planets }
}

/// Where they are at `now`, radians.
impl SystemMotion {
    /// The gate's, since the epoch.
    pub fn years(&self, now: f64) -> f64 {
        now / (self.year * HOUR)
    }
    /// Its second sun as the gate's world sees it: west of the first at 0, behind it a quarter on.
    pub fn pair_at(&self, now: f64) -> Option<f64> {
        self.pair.as_ref().map(|p| pair_angle(now, self.day_ms, p.period, p.start))
    }
    pub fn gate_at(&self, now: f64) -> f64 {
        gate_angle(self.years(now), self.gate)
    }
    pub fn planet_at(&self, index: usize, now: f64) -> f64 {
        self.planets.get(index).map_or(0.0, |p| planet_angle(self.years(now), p.rounds, p.start))
    }
}
pub(crate) fn pair_angle(now: f64, day_ms: f64, period: f64, start: f64) -> f64 {
    (TURN * (now / day_ms)) / period + start
}
pub(crate) fn gate_angle(years: f64, gate: f64) -> f64 {
    TURN * years + gate
}
pub(crate) fn planet_angle(years: f64, rounds: f64, start: f64) -> f64 {
    TURN * years * rounds + start
}

/// What a real body sends Earth, its sunlight = 1; `radius`: AU.
pub fn solar_flux(id: &str, radius: f64, its: &EarthSky) -> f64 {
    let albedo = solar_look(id).map_or(0.3, |l| l.albedo);
    (albedo / pow(its.from_sun, 2.0)) * pow(radius / its.distance, 2.0) * 1e-5f64.max(pow(its.lit, if id == "moon" { 2.6 } else { 1.4 }))
}

fn solar_system_sky(env: &Environment, now: f64) -> SystemSky {
    let date = solar_time(now);
    let system = solar_system();
    let one = |p: &SystemPlanet| {
        let its = over_earth(&p.id, date);
        let radius = p.radius * EARTH_RADIUS_AU;
        let flux = solar_flux(&p.id, radius, &its);
        let look = solar_look(&p.id);
        SkyObject {
            body: body_at(its.hour, its.declination, env.day.latitude),
            id: p.id.clone(),
            role: SkyRole::Planet,
            kind: SkyKind::Planet(p.kind),
            temperature: 0.0,
            size: radius / its.distance / SUN_RADIUS_AU,
            flux,
            magnitude: magnitude_of(flux),
            disc: None,
            spin: None,
            front: None,
            lit: Some(fixed(its.lit, 4)),
            air: look.map(|l| l.air),
            color: look.map(|l| l.color.rgb()),
        }
    };
    let others = system.planets.iter().filter(|p| !p.gate).map(one).collect();
    SystemSky { sun_size: 1.0 / over_earth("sun", date).distance, sun: system.star, others }
}

/// A star of the sky that is not the gate's own.
fn star_object(star: &Star, role: SkyRole, distance: f64, body: Body, front: Option<bool>) -> SkyObject {
    let flux = star.luminosity / (distance * distance);
    SkyObject {
        body,
        id: star.id.clone(),
        role,
        kind: SkyKind::Star(star.kind),
        temperature: star.temperature,
        size: star_size(star, distance),
        flux,
        magnitude: magnitude_of(flux),
        disc: star.disc,
        spin: star.spin,
        front,
        lit: None,
        air: None,
        color: None,
    }
}

/// A neighbour from the gate's world: how far east of its sun (radians), how far off (AU), how its phase stands (-1 new, 1 full).
fn neighbour_seen(d: f64, gate: f64, planet: f64, angle: f64) -> (f64, f64, f64) {
    let g = [d * cos(gate), d * sin(gate)];
    let p = [planet * cos(angle), planet * sin(angle)];
    let to_star = [-g[0], -g[1]];
    let to_planet = [p[0] - g[0], p[1] - g[1]];
    let distance = length(to_planet);
    let east = atan2(to_star[0] * to_planet[1] - to_star[1] * to_planet[0], to_star[0] * to_planet[0] + to_star[1] * to_planet[1]);
    let from_star = length(p);
    let phase = (-p[0] * (g[0] - p[0]) + -p[1] * (g[1] - p[1])) / 1e-9f64.max(from_star * distance);
    (east, distance, phase)
}

/// What of its system the gate's sky shows at `now`, ms.
pub fn system_sky(system: &StarSystem, env: &Environment, seed: u32, now: f64) -> SystemSky {
    if system.id == SOLAR_ID {
        return solar_system_sky(env, now);
    }
    let latitude = env.day.latitude;
    let sun_hour = (sky_clock(env, seed, now).phase - 0.5) * 2.0 * PI;
    let sun_dec = sun_declination(env, seed, now);
    let d = system.orbit.distance;
    let motion = system_motion(system, env, seed);
    let mut others = Vec::with_capacity(system.planets.len() + 1);
    if let (Some(pair), Some(angle)) = (&motion.pair, motion.pair_at(now)) {
        let separation = system.separation / 1e-6f64.max(d);
        let body = body_at(sun_hour + separation * cos(angle), sun_dec + (separation * 0.3 * sin(angle)) / RAD, latitude);
        others.push(star_object(&pair.second, SkyRole::Sun, d, body, Some(sin(angle) < 0.0)));
    }
    if let Some(far) = &motion.far {
        let body = body_at(sun_hour + TURN * motion.years(now) - far.ra, far.dec, latitude);
        others.push(star_object(&far.star, SkyRole::Companion, far.distance, body, None));
    }
    for (i, p) in system.planets.iter().enumerate().filter(|(_, p)| !p.gate) {
        let (east, distance, phase) = neighbour_seen(d, motion.gate_at(now), p.distance, motion.planet_at(i, now));
        let albedo = if p.kind.giant() { 0.5 } else { 0.3 };
        let radius = p.radius * EARTH_RADIUS_AU;
        let flux = (albedo * p.insolation * radius * radius * (1.0 + phase)) / 2.0 / 1e-9f64.max(distance * distance);
        let (air, color) = neighbour_look(p, seed, i);
        others.push(SkyObject {
            body: body_at(sun_hour - east, sun_dec + motion.planets[i].tilt, latitude),
            id: p.id.clone(),
            role: SkyRole::Planet,
            kind: SkyKind::Planet(p.kind),
            temperature: 0.0,
            size: radius / 1e-9f64.max(distance) / SUN_RADIUS_AU,
            flux,
            magnitude: magnitude_of(flux),
            disc: None,
            spin: None,
            front: None,
            lit: Some(fixed((1.0 + phase) / 2.0, 4)),
            air: Some(air),
            color: Some(color),
        });
    }
    SystemSky { sun_size: star_size(&system.star, d), sun: system.star.clone(), others }
}
