use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{acos, atan2, cos, length, pow, power, precise, round, sin, sin_cos};
use serde::{Serialize, Serializer};

use crate::calendar::year_of;
use crate::collapsed::{BEHIND, collapsed};
use crate::color::rgb;
use crate::environment::{Day, Environment, day_phase, surface_temperature};
use crate::ephemeris::{gate_time, of_sky, solar_time};
use crate::giant::{GasGiant, GiantKind, GiantMotion, giant_angular_radius, giant_atmosphere, giant_color, giant_now, giant_place};
use crate::limits::{RadiationCover, SurvivalProblem, gate_survival, unshielded};
use crate::moons::{AU_KM, EARTH_KM, EARTH_SUNS, HILL_SHARE, Moon, MoonSky, MoonSurface, Moons, World};
use crate::moons::{gate_moons, hill_radius, neighbour_moons, neighbour_world, round_days, sibling_moons};
use crate::sky::{BodyAir, PlanetMotion, SystemMotion, gate_angle, pair_angle, planet_angle, system_motion};
use crate::orbits::{Lie, Orbits, ahead_of_even, axis_round, flat_orbits, orbits_of};
use crate::solar::SOLAR_ID;
use crate::solar_bodies::{RealWay, solar_bodies};
use crate::stars::Star;
use crate::system::{StarSystem, SystemPlanet};
use crate::vec3::{Vec3, add3, cross3, dot3, length3, orbit_at, scale3, sub3, unit3};
use crate::{HOUR, RAD, TURN};

pub use crate::bodies_ahead::*;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Role {
    Star,
    Planet,
    Moon,
}

#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct BodyOrbit {
    /// Half its length, AU; how oval.
    pub distance: f64,
    pub e: f64,
    /// One round: physics', days; the game's, real hours (without end: it holds still).
    pub days: f64,
    #[serde(serialize_with = "endless")]
    pub hours: f64,
    /// To its nearest point and a quarter of a round on.
    pub p: Vec3,
    pub q: Vec3,
    #[serde(skip)]
    pub way: Way,
}
fn endless<S: Serializer>(v: &f64, to: S) -> Result<S::Ok, S::Error> {
    crate::endless(v, to)
}
impl BodyOrbit {
    /// How far round from its nearest point at `now` (ms), radians.
    pub fn at(&self, now: f64) -> f64 {
        self.way.at(now)
    }
    /// From what it goes round, AU.
    pub fn place(&self, now: f64) -> Vec3 {
        orbit_at(self.distance, self.e, self.p, self.q, self.at(now))
    }
}

/// The gate's clocks: its year (real hours), its day (ms), where on its way it was at the epoch (radians).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Pace {
    year: f64,
    day_ms: f64,
    gate: f64,
}
impl Pace {
    fn gate_at(&self, now: f64) -> f64 {
        gate_angle(now / (self.year * HOUR), self.gate)
    }
}

/// How a body goes round.
#[derive(Clone, Debug, PartialEq)]
pub enum Way {
    Still,
    /// One of a pair: its second sun's round as the gate sees it; `nearest`, the way to its orbit's nearest point (`Lie::nearest`); `e`, how oval it is,
    /// which it goes round at Kepler's pace.
    Pair {
        pace: Pace,
        period: f64,
        start: f64,
        nearest: f64,
        e: f64,
    },
    Planet {
        pace: Pace,
        rounds: f64,
        start: f64,
        nearest: f64,
        e: f64,
    },
    /// One of the gate's sky's moons: its period, the gate's days, and where it and its day were at the epoch.
    SkyMoon {
        pace: Pace,
        day: f64,
        period: f64,
        offset: f64,
    },
    /// ms a round.
    Round {
        ms: f64,
        start: f64,
    },
    /// The gate's world round its giant: where that one stands in its sky.
    OfGiant {
        sun: Sunward,
        giant: Box<GasGiant>,
        p: Vec3,
        q: Vec3,
    },
    Real(RealWay),
}

fn wrap(a: f64) -> f64 {
    a - TURN * (a / TURN).floor()
}
/// So far round from its nearest point at an even pace, where it is at Kepler's (`orbits::ahead_of_even`).
fn kepler(mean: f64, e: f64) -> f64 {
    wrap(mean + ahead_of_even(mean, e))
}
fn part(turns: f64) -> f64 {
    turns - turns.floor()
}

impl Way {
    fn at(&self, now: f64) -> f64 {
        match self {
            Way::Still => 0.0,
            Way::Pair { pace, period, start, nearest, e } => kepler(pair_angle(now, pace.day_ms, *period, *start) + pace.gate_at(now) + PI / 2.0 - nearest, *e),
            Way::Planet { pace, rounds, start, nearest, e } => kepler(planet_angle(now / (pace.year * HOUR), *rounds, *start) - nearest, *e),
            Way::SkyMoon { pace, day, period, offset } => wrap(pace.gate_at(now) + PI + TURN * ((now / pace.day_ms + day) / period + offset)),
            Way::Round { ms, start } => TURN * part(now / ms + start),
            Way::OfGiant { sun, giant, p, q } => {
                let (e1, e2) = sun.ward(now);
                let e = sun.hour(now) - giant_place(giant, &giant_now(giant, &sun.day, now), &sun.day, now).0;
                let m = add3(scale3(e1, -cos(e)), scale3(e2, -sin(e)));
                wrap(atan2(dot3(m, *q), dot3(m, *p)))
            }
            Way::Real(way) => way.at(now),
        }
    }
}

/// Where the gate's world has its sun.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Sunward {
    pace: Pace,
    day: Day,
    axis: Vec3,
    /// What it takes where its sun stands over its pole.
    else_to: Vec3,
    /// Its way round its sun (or its giant's): how oval, its nearest point's way (`Lie::nearest`); its sun where Kepler's pace has it.
    e: f64,
    nearest: f64,
}
impl Sunward {
    /// Round its axis: to its sun, and a quarter turn on.
    fn ward(&self, now: f64) -> (Vec3, Vec3) {
        let even = self.pace.gate_at(now);
        let a = even + ahead_of_even(even - self.nearest, self.e);
        let s = [-cos(a), -sin(a), 0.0];
        let flat = sub3(s, scale3(self.axis, dot3(s, self.axis)));
        let e1 = if length3(flat) < 1e-6 { self.else_to } else { unit3(flat) };
        (e1, cross3(self.axis, e1))
    }
    /// The sun's, radians.
    fn hour(&self, now: f64) -> f64 {
        (day_phase(&self.day, now) - 0.5) * TURN
    }
    /// The gate's meridian.
    fn meridian(&self, now: f64) -> Vec3 {
        let (e1, e2) = self.ward(now);
        let h = self.hour(now);
        add3(scale3(e1, cos(h)), scale3(e2, sin(h)))
    }
}

/// How a body turns.
#[derive(Clone, Debug, PartialEq)]
pub enum Facing {
    Still(Vec3),
    /// One face always to what it goes round.
    Locked,
    Spin {
        p: Vec3,
        q: Vec3,
        ms: f64,
        start: f64,
    },
    /// As its gate's hour says.
    Gate(Sunward),
    EarthsGate,
    /// By its date, from its frame's zero.
    Real {
        n: Vec3,
        y: Vec3,
        hours: f64,
    },
}

/// What a body is, its stars apart.
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(untagged)]
pub enum BodyWorld {
    World(World),
    Moon(Moon),
}
impl BodyWorld {
    pub fn world(&self) -> &World {
        match self {
            BodyWorld::World(w) => w,
            BodyWorld::Moon(m) => &m.world,
        }
    }
    fn people(&mut self) -> Option<&mut Vec<SurvivalProblem>> {
        match self {
            BodyWorld::World(w) => w.people.as_mut(),
            BodyWorld::Moon(m) => m.world.people.as_mut(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SystemBody {
    pub id: String,
    pub role: Role,
    /// What it goes round; none: the system's middle.
    pub parent: Option<String>,
    /// The gate stands on it.
    pub gate: bool,
    /// A real one's.
    pub name: Option<&'static str>,
    /// From its star, or from its planet, the nearest 1.
    pub order: usize,
    pub star: Option<Star>,
    pub world: Option<BodyWorld>,
    pub planet: Option<SystemPlanet>,
    pub surface: Option<MoonSurface>,
    /// The gate's world's, as its sky has it.
    pub giant: Option<GasGiant>,
    /// How many more moons it has, too small to show.
    pub small: u32,
    /// Which of the gate's sky's moons it is.
    pub sky_moon: Option<usize>,
    pub orbit: Option<BodyOrbit>,
    /// To its north pole.
    pub axis: Vec3,
    #[serde(skip)]
    pub facing: Facing,
}
impl SystemBody {
    pub(crate) fn bare(id: String, role: Role, order: usize, axis: Vec3) -> SystemBody {
        SystemBody {
            id,
            role,
            parent: None,
            gate: false,
            name: None,
            order,
            star: None,
            world: None,
            planet: None,
            surface: None,
            giant: None,
            small: 0,
            sky_moon: None,
            orbit: None,
            axis,
            facing: Facing::Still([1.0, 0.0, 0.0]),
        }
    }
    pub fn world(&self) -> Option<&World> {
        self.world.as_ref().map(BodyWorld::world)
    }
    /// Where its zero meridian looks at `now`, ms.
    pub fn facing(&self, now: f64) -> Vec3 {
        let turned = |p: Vec3, q: Vec3, turns: f64| {
            let a = TURN * part(turns);
            add3(scale3(p, cos(a)), scale3(q, sin(a)))
        };
        match &self.facing {
            Facing::Still(to) => *to,
            Facing::Locked => self.orbit.as_ref().map_or([1.0, 0.0, 0.0], |o| scale3(unit3(o.place(now)), -1.0)),
            Facing::Spin { p, q, ms, start } => turned(*p, *q, now / ms + start),
            Facing::Gate(sun) => sun.meridian(now),
            Facing::EarthsGate => of_sky(gate_time(solar_time(now)), 0.0),
            Facing::Real { n, y, hours } => turned(*n, *y, solar_time(now) / (hours * HOUR)),
        }
    }
}

/// A pole that leans so many degrees towards an angle (radians) of the planets' plane.
pub fn axis_of(tilt: f64, angle: f64) -> Vec3 {
    [sin(tilt * RAD) * cos(angle), sin(tilt * RAD) * sin(angle), cos(tilt * RAD)]
}
/// Square to it: where that crosses the planets' plane, and a quarter turn on.
pub fn equator(axis: Vec3) -> (Vec3, Vec3) {
    let flat = length([axis[0], axis[1]]);
    let p = if flat < 1e-6 { [1.0, 0.0, 0.0] } else { [-axis[1] / flat, axis[0] / flat, 0.0] };
    (p, cross3(axis, p))
}
const FLAT: (Vec3, Vec3) = ([1.0, 0.0, 0.0], [0.0, 1.0, 0.0]);
const NORTH: Vec3 = [0.0, 0.0, 1.0];

/// A lone star's, as a black hole's disc or a pulsar's beams show it.
fn hole_axis(seed: u32) -> Vec3 {
    let mut random = Stream::new(seed, 889);
    let tilt = 6.0 + 8.0 * random.share();
    axis_of(tilt, random.share() * TURN)
}

/// All of a system's, each after what it goes round: the stars, then each planet and its moons.
#[derive(Clone, Debug)]
pub struct SystemBodies {
    pub system: StarSystem,
    pub env: Environment,
    pub seed: u32,
    pub bodies: Vec<SystemBody>,
    gate: usize,
    /// Laid as today's were, round and flat (`system_bodies_as_today`): its gate's sky told as today's told it (`GateSky`).
    pub today_s: bool,
}
impl SystemBodies {
    pub fn by_id(&self, id: &str) -> Option<&SystemBody> {
        self.bodies.iter().find(|b| b.id == id)
    }
    /// The gate's world.
    pub fn gate(&self) -> &SystemBody {
        &self.bodies[self.gate]
    }
    pub fn parent(&self, body: &SystemBody) -> Option<&SystemBody> {
        self.by_id(body.parent.as_deref()?)
    }
    /// A world's year as its climate reads it: how oval its way round its sun is (a moon's: its planet's), and when along it it is nearest,
    /// radians of its year from its northern summer's solstice (`orbits::nearest_season`).
    pub fn round_of(&self, body: &SystemBody) -> (f64, f64) {
        let mut round = body;
        while let Some(p) = self.parent(round).filter(|p| p.role != Role::Star) {
            round = p;
        }
        let Some(o) = &round.orbit else { return (0.0, 0.0) };
        (o.e, crate::orbits::nearest_season(&Lie { e: o.e, p: o.p, q: o.q }, body.axis))
    }
    /// From the system's middle, AU.
    pub fn place(&self, body: &SystemBody, now: f64) -> Vec3 {
        let own = body.orbit.as_ref().map_or([0.0; 3], |o| o.place(now));
        self.parent(body).map_or(own, |p| add3(self.place(p, now), own))
    }
    /// All of them, in their order.
    pub fn places(&self, now: f64) -> Vec<Vec3> {
        let mut out = Vec::with_capacity(self.bodies.len());
        self.places_in(now, &mut out);
        out
    }
    /// The same, in a list kept from one time to the next.
    pub fn places_in(&self, now: f64, out: &mut Vec<Vec3>) {
        out.clear();
        for b in &self.bodies {
            let own = b.orbit.as_ref().map_or([0.0; 3], |o| o.place(now));
            let round = b.parent.as_ref().and_then(|p| self.bodies[..out.len()].iter().position(|b| b.id == *p));
            out.push(round.map_or(own, |k| add3(out[k], own)));
        }
    }
}

/// Bodies as they are added.
struct Making<'a> {
    system: &'a StarSystem,
    env: &'a Environment,
    seed: u32,
    motion: SystemMotion,
    pace: Pace,
    sun: Sunward,
    orbits: Orbits,
    /// What the planets go round, suns.
    host: f64,
    bodies: Vec<SystemBody>,
}

/// A gas giant of a hand's: put it in `system.giant`.
pub fn system_bodies(system: &StarSystem, env: &Environment, seed: u32) -> SystemBodies {
    bodies_by(system, env, seed, orbits_of)
}
/// Laid as today's were, every orbit round and in one plane (`orbits::flat_orbits`): only to hold what reads them to today's answers.
pub fn system_bodies_as_today(system: &StarSystem, env: &Environment, seed: u32) -> SystemBodies {
    SystemBodies { today_s: true, ..bodies_by(system, env, seed, |s, _, _| flat_orbits(s)) }
}
fn bodies_by(system: &StarSystem, env: &Environment, seed: u32, ways: impl Fn(&StarSystem, &SystemMotion, u32) -> Orbits) -> SystemBodies {
    if system.id == SOLAR_ID {
        return assemble(system, env, seed, solar_bodies());
    }
    let motion = system_motion(system, env, seed);
    let year = year_of(env, seed);
    let pace = Pace { year: motion.year, day_ms: motion.day_ms, gate: motion.gate };
    let axis = axis_of(year.tilt, wrap(motion.gate - TURN * year.offset - PI / 2.0));
    let near = if motion.pair.is_some() { &system.stars[..2] } else { std::slice::from_ref(&system.star) };
    let host = near.iter().fold(0.0, |sum, s| sum + s.mass);
    let mut orbits = ways(system, &motion, seed);
    let gate = system.planets.iter().position(|p| p.gate);
    // (A world with one face for ever to its sun: the tides that held it have made its way round.)
    if let Some(lie) = gate.filter(|_| env.day.locked.is_some() && system.giant.is_none()).and_then(|k| orbits.planets.get_mut(k)) {
        lie.e = 0.0;
    }
    let home = gate.and_then(|k| orbits.planets.get(k)).copied().unwrap_or(Lie::FLAT);
    let sun = Sunward { pace, day: env.day, axis, else_to: equator(axis).0, e: home.e, nearest: home.nearest() };
    let mut making = Making { system, env, seed, motion, pace, sun, orbits, host, bodies: Vec::with_capacity(48) };
    making.stars();
    for (i, planet) in system.planets.iter().enumerate() {
        match &system.giant {
            _ if !planet.gate => making.neighbour(planet, i),
            None => making.gates_world(planet, i),
            Some(giant) => making.giants_moon(planet, i, giant, year.tilt),
        }
    }
    assemble(system, env, seed, making.bodies)
}

impl Making<'_> {
    fn stars(&mut self) {
        let (system, seed) = (self.system, self.seed);
        let star = |star: &Star, order: usize, axis: Vec3| SystemBody { star: Some(star.clone()), ..SystemBody::bare(star.id.clone(), Role::Star, order, axis) };
        if let Some(pair) = &self.motion.pair {
            let days = 365.25 * (power(system.separation, 3.0) / 1e-3f64.max(self.host)).sqrt();
            let hours = (pair.period * self.motion.day_ms) / HOUR;
            let suns = [(&system.star, pair.second.mass), (&pair.second, system.star.mass)];
            let lie = self.orbits.pair.unwrap_or(Lie::FLAT);
            for (i, (one, other)) in suns.into_iter().enumerate() {
                // (The first on the far side of their middle from the second: on the same way turned round; today's, half a round on.)
                let (p, q, nearest) = match (i, self.orbits.pair) {
                    (0, None) => (lie.p, lie.q, -PI),
                    (0, Some(_)) => (scale3(lie.p, -1.0), scale3(lie.q, -1.0), lie.nearest()),
                    _ => (lie.p, lie.q, lie.nearest()),
                };
                let way = Way::Pair { pace: self.pace, period: pair.period, start: pair.start, nearest, e: lie.e };
                let orbit = BodyOrbit { distance: (system.separation * other) / 1e-9f64.max(self.host), e: lie.e, days, hours, p, q, way };
                self.bodies.push(SystemBody { orbit: Some(orbit), ..star(one, i + 1, NORTH) });
            }
        } else {
            self.bodies.push(star(&system.star, 1, hole_axis(seed)));
        }
        if let Some(far) = &self.motion.far {
            let a = wrap(self.motion.gate + PI + far.ra);
            let dec = far.dec * RAD;
            let orbit = BodyOrbit {
                distance: far.distance,
                e: 0.0,
                days: 365.25 * (power(far.distance, 3.0) / 1e-3f64.max(self.host + far.star.mass)).sqrt(),
                hours: f64::INFINITY,
                p: [cos(dec) * cos(a), cos(dec) * sin(a), sin(dec)],
                q: [-sin(a), cos(a), 0.0],
                way: Way::Still,
            };
            let gate = system.planets.iter().position(|p| p.gate).filter(|_| collapsed(seed));
            let orbit = gate.map_or(orbit, |k| {
                // (Round with the gate's world, on its own way turned so far back.)
                let its = self.planets_way(&system.planets[k], k);
                let (s, c) = sin_cos(BEHIND * RAD);
                let turned = |a: f64, b: f64| add3(scale3(its.p, a), scale3(its.q, b));
                BodyOrbit { distance: far.distance, p: turned(c, -s), q: turned(s, c), ..its }
            });
            let order = self.bodies.len() + 1;
            self.bodies.push(SystemBody { orbit: Some(orbit), ..star(&far.star, order, hole_axis(seed.wrapping_add(1))) });
        }
    }

    fn planets_way(&self, planet: &SystemPlanet, i: usize) -> BodyOrbit {
        let PlanetMotion { start, rounds, .. } = self.motion.planets[i];
        let (distance, days) = if planet.gate {
            (self.system.orbit.distance, self.system.orbit.period_days)
        } else {
            (planet.distance, 365.25 * (power(planet.distance, 3.0) / 1e-3f64.max(self.host)).sqrt())
        };
        let lie = self.orbits.planets[i];
        let way = Way::Planet { pace: self.pace, rounds, start, nearest: lie.nearest(), e: lie.e };
        BodyOrbit { distance, e: lie.e, days, hours: self.motion.year / rounds, p: lie.p, q: lie.q, way }
    }

    fn neighbour(&mut self, planet: &SystemPlanet, i: usize) {
        let (seed, day_ms) = (self.seed, self.motion.day_ms);
        let world = neighbour_world(planet, seed, i, &self.system.star, self.host);
        // (One with one face for ever to its sun: its way made round by the same tides.)
        if world.day.is_none() {
            self.orbits.planets[i].e = 0.0;
        }
        let mut random = Stream::new(seed, 890 + i as u32);
        // (Its tilt from its own orbit's plane.)
        let axis = axis_round(&self.orbits.planets[i], axis_of(world.tilt, random.share() * TURN));
        let turn = random.share();
        let moons = neighbour_moons(planet, &world, seed, i, &self.system.star, self.host);
        let body = SystemBody {
            facing: world.day.map_or(Facing::Locked, |day| spin(axis, (day / 24.0) * day_ms, turn)),
            world: Some(BodyWorld::World(world)),
            planet: Some(planet.clone()),
            small: moons.small,
            orbit: Some(self.planets_way(planet, i)),
            ..SystemBody::bare(planet.id.clone(), Role::Planet, i + 1, axis)
        };
        let round = moons_round(&body, &moons, day_ms);
        self.bodies.push(body);
        self.bodies.extend(round);
    }

    fn gates_world(&mut self, planet: &SystemPlanet, i: usize) {
        let own = gate_world(self.system, self.env);
        let orbit = self.planets_way(planet, i);
        let hold = HILL_SHARE * hill_radius(orbit.distance * AU_KM, own.mass * EARTH_SUNS, self.host);
        let moons = self.sky_moons(&planet.id, &own, hold);
        self.bodies.push(SystemBody {
            gate: true,
            world: Some(BodyWorld::World(own)),
            planet: Some(planet.clone()),
            orbit: Some(orbit),
            facing: Facing::Gate(self.sun),
            ..SystemBody::bare(planet.id.clone(), Role::Planet, i + 1, self.sun.axis)
        });
        self.bodies.extend(moons);
    }

    /// The giant on the planet's way, the gate's world round it where its real width in the sky puts it, as far past it as its sun is.
    fn giants_moon(&mut self, planet: &SystemPlanet, i: usize, giant: &GasGiant, tilt: f64) {
        let (system, env, day_ms) = (self.system, self.env, self.motion.day_ms);
        let axis = self.sun.axis;
        let (world, mass) = giant_world(system, giant, self.seed, tilt);
        let radius_km = world.radius_km;
        let orbit = self.planets_way(planet, i);
        let gate_km = radius_km / sin(giant_angular_radius(giant));
        let hours = match giant.motion {
            GiantMotion::Locked { .. } if env.day.locked.is_some() => f64::INFINITY,
            GiantMotion::Locked { .. } => day_ms / HOUR,
            GiantMotion::Free { orbit, .. } => (orbit * day_ms) / HOUR,
        };
        let days = round_days(gate_km, mass);
        let (p, q) = equator(axis);
        let way = Way::OfGiant { sun: self.sun, giant: Box::new(giant.clone()), p, q };
        let round = BodyOrbit { distance: gate_km / AU_KM, e: 0.0, days: precise(days, 3), hours, p, q, way };
        let reach = HILL_SHARE * hill_radius(orbit.distance * AU_KM, mass * EARTH_SUNS, self.host);
        let siblings = sibling_moons(planet, (radius_km, mass), gate_km, reach, self.seed, &system.star);
        let own = gate_world(system, env);
        let gate_id = format!("{}-gate", planet.id);
        let moons = self.sky_moons(&gate_id, &own, HILL_SHARE * hill_radius(gate_km, own.mass, mass));
        let gate = SystemBody {
            parent: Some(planet.id.clone()),
            gate: true,
            world: Some(BodyWorld::World(own)),
            orbit: Some(round),
            facing: Facing::Gate(self.sun),
            ..SystemBody::bare(gate_id, Role::Moon, 0, axis)
        };
        let body = SystemBody {
            facing: spin(axis, (world.day.unwrap_or(10.0) / 24.0) * day_ms, 0.0),
            world: Some(BodyWorld::World(world)),
            planet: Some(planet.clone()),
            giant: Some(giant.clone()),
            small: siblings.small,
            orbit: Some(orbit),
            ..SystemBody::bare(planet.id.clone(), Role::Planet, i + 1, axis)
        };
        let mut family = vec![gate];
        family.extend(moons_round(&body, &siblings, if hours.is_finite() { (hours * HOUR) / days } else { day_ms }));
        let far = |b: &SystemBody| b.orbit.as_ref().map_or(0.0, |o| o.distance);
        family.sort_by(|a, b| far(a).total_cmp(&far(b)));
        self.bodies.push(body);
        let mut moons = Some(moons);
        for (k, mut m) in family.into_iter().enumerate() {
            m.order = k + 1;
            let own = if m.gate { moons.take() } else { None };
            self.bodies.push(m);
            self.bodies.extend(own.into_iter().flatten());
        }
    }

    /// The gate's world's own, as far east of its sun as their phase says.
    fn sky_moons(&self, id: &str, own: &World, hold: f64) -> Vec<SystemBody> {
        let day_ms = self.motion.day_ms;
        let one = |(k, (m, sky)): (usize, (Moon, MoonSky))| {
            let way = Way::SkyMoon { pace: self.pace, day: self.env.day.offset, period: sky.period, offset: sky.offset };
            let orbit = BodyOrbit { distance: m.distance_km / AU_KM, e: 0.0, days: m.days, hours: (sky.period * day_ms) / HOUR, p: FLAT.0, q: FLAT.1, way };
            SystemBody {
                parent: Some(id.into()),
                surface: Some(m.surface),
                sky_moon: Some(sky.index),
                orbit: Some(orbit),
                facing: Facing::Locked,
                world: Some(BodyWorld::Moon(m.clone())),
                ..SystemBody::bare(m.id, Role::Moon, k + 1, NORTH)
            }
        };
        let moons = gate_moons(self.env, self.seed, own, hold, id, self.system.orbit.starlight);
        moons.into_iter().filter_map(|m| m.sky.map(|s| (m, s))).enumerate().map(one).collect()
    }
}

fn spin(axis: Vec3, ms: f64, start: f64) -> Facing {
    let (p, q) = equator(axis);
    Facing::Spin { p, q, ms, start }
}

fn moons_round(planet: &SystemBody, moons: &Moons, day_ms: f64) -> Vec<SystemBody> {
    moons.shown.iter().enumerate().map(|(k, m)| moon_body(planet, m, k + 1, day_ms)).collect()
}
/// On its way round its planet; `day_ms`: what a day of it lasts.
pub fn moon_body(planet: &SystemBody, m: &Moon, order: usize, day_ms: f64) -> SystemBody {
    let (p, flat) = equator(planet.axis);
    let i = m.inclination * RAD;
    let q = add3(scale3(flat, cos(i)), scale3(planet.axis, sin(i)));
    let way = Way::Round { ms: m.days * day_ms, start: m.start };
    let orbit = BodyOrbit { distance: m.distance_km / AU_KM, e: 0.0, days: m.days, hours: (m.days * day_ms) / HOUR, p, q: if m.retrograde { scale3(q, -1.0) } else { q }, way };
    SystemBody {
        parent: Some(planet.id.clone()),
        name: m.name,
        world: Some(BodyWorld::Moon(m.clone())),
        surface: Some(m.surface),
        orbit: Some(orbit),
        facing: Facing::Locked,
        ..SystemBody::bare(m.id.clone(), Role::Moon, order, planet.axis)
    }
}

fn gate_world(system: &StarSystem, env: &Environment) -> World {
    let b = &system.planet;
    let p = env.atmosphere.pressure;
    let air = if p < 0.003 {
        BodyAir::None
    } else if env.atmosphere.haze > 0.45 {
        BodyAir::Hazy
    } else if p < 0.1 {
        BodyAir::Thin
    } else if p > 8.0 {
        BodyAir::Thick
    } else {
        BodyAir::Earthlike
    };
    World {
        radius_km: b.radius_km,
        mass: b.mass,
        gravity: b.gravity,
        density: b.density,
        insolation: system.orbit.starlight,
        temperature: round(surface_temperature(env)),
        air,
        atmosphere: (p >= 0.003).then_some(env.atmosphere),
        day: None,
        tilt: 0.0,
        rings: None,
        color: rgb(120.0, 150.0, 110.0),
        people: Some(gate_survival(env, system)),
    }
}
/// And its mass as it is, Earths.
fn giant_world(system: &StarSystem, giant: &GasGiant, seed: u32, tilt: f64) -> (World, f64) {
    let air = giant_atmosphere(giant, seed, system.star.temperature, system.orbit.starlight);
    let radius_km = round(air.radius * 71_492.0);
    let mass = air.mass * 317.8;
    let c = giant_color(giant);
    let world = World {
        radius_km,
        mass: precise(mass, 3),
        gravity: precise(air.gravity / 9.81, 3),
        density: precise((5.51 * mass) / pow(radius_km / EARTH_KM, 3.0), 3),
        insolation: system.orbit.starlight,
        temperature: round(air.temperature - 273.15),
        air: if matches!(giant.kind, GiantKind::Ice | GiantKind::Neptunian) { BodyAir::IceGiant } else { BodyAir::Giant },
        atmosphere: None,
        day: Some(f64::from(10 + seed % 7)),
        tilt: round(tilt),
        rings: giant.rings.clone(),
        color: rgb(round(c.r), round(c.g), round(c.b)),
        people: None,
    };
    (world, mass)
}

/// With its stars' dangers told of every ground but the gate's, which has them.
fn assemble(system: &StarSystem, env: &Environment, seed: u32, mut bodies: Vec<SystemBody>) -> SystemBodies {
    for b in bodies.iter_mut().filter(|b| !b.gate) {
        let Some(world) = &mut b.world else { continue };
        let air = world.world().atmosphere.map_or(0.0, |a| a.pressure) / world.world().gravity;
        if let Some(people) = world.people() {
            let deadly = unshielded(&system.stars, system.layout, &RadiationCover { field: 0.0, air, hidden: None });
            people.splice(0..0, deadly);
        }
    }
    let gate = bodies.iter().position(|b| b.gate).unwrap_or(0);
    SystemBodies { system: system.clone(), env: env.clone(), seed, bodies, gate, today_s: false }
}

/// The angle between two ways, degrees.
pub(crate) fn between(a: Vec3, b: Vec3) -> f64 {
    acos((-1f64).max(1f64.min(dot3(a, b)))) / RAD
}
