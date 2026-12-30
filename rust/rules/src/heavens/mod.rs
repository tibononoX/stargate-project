//! The sky's bodies where they really are at a moment, seen from a body of a system: its sun, its moons, its giant, its other suns and planets. In the land's
//! frame there (x right, y up, z back), from that body's middle, m.
mod giant_face;
mod now;
mod reflects;
mod shine;

pub use giant_face::{FaceBand, FaceRings, GAS_TAKES, GiantAir, GiantFace, HAZE_TAKES, Storm, giant_albedo, giant_face};
pub use now::{GiantNow, Heavens, MoonNow, PlanetNow, Round, SunNow, WayRound, gate_basis};
pub use reflects::*;
pub use shine::{Shine, ShineTold};

use base::stream::Stream;
use base::sums::{acos, atan2, cbrt, cos, pow, sin};
use core::ops::Range;

use crate::bodies::{Role, SystemBodies, SystemBody};
use crate::environment::sky_traits;
use crate::giant::giant_atmosphere;
use crate::moons::{AU_KM, EARTH_SUNS, MoonSurface};
use crate::sky::{SUN_RADIUS_AU, system_sky};
use crate::stars::StellarKind;
use crate::stars::StarLayout;
use crate::vec3::{Vec3, add3, cross3, dot3, scale3, unit3};
use crate::{RAD, TURN, clamp};

pub const AU_M: f64 = AU_KM * 1000.0;
/// How flat a world is by its turning, as Earth: its pull on a near moon's way.
const J2: f64 = 1.08e-3;
/// How far a moon's way leans off its own plane at most, degrees.
const FREE_TILT: f64 = 6.0;

/// How far a body's pull holds against what it goes round, `distance` from it; masses in one unit.
pub fn hill_of(distance: f64, mass: f64, host: f64) -> f64 {
    distance * cbrt(mass / (3.0 * host.max(1e-30)))
}
/// The axis of the plane a moon's way stays about: near its world the equator's, far off its world's own orbit's. Distances km; `share`: its world's mass over
/// what that goes round.
pub fn laplace_axis(axis: Vec3, orbit: Vec3, distance: f64, radius_km: f64, far: f64, share: f64) -> Vec3 {
    let lean = acos(clamp(dot3(axis, orbit), -1.0, 1.0));
    if lean < 1e-6 {
        return axis;
    }
    let r5 = J2 * pow(radius_km, 2.0) * pow(far, 3.0) * share;
    let phi = 0.5 * atan2(sin(2.0 * lean), cos(2.0 * lean) + (2.0 * r5) / pow(distance, 5.0));
    let towards = unit3(add3(orbit, scale3(axis, -cos(lean))));
    unit3(add3(scale3(axis, cos(phi)), scale3(towards, sin(phi))))
}

/// Which body of a system the sky is seen from; a moon by its name on the system's map.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Seat<'a> {
    Gate,
    Planet(usize),
    Moon(&'a str),
}
/// A moon of the gate's world, where its sky has it. Lengths in m, its period in that world's days.
#[derive(Clone, Copy, Debug)]
struct SkyMoon {
    body: usize,
    axis: Vec3,
    distance: f64,
    radius: f64,
    mass: f64,
    period: f64,
    offset: f64,
    tint: f64,
    surface: MoonSurface,
}
/// A moon where the system's map has it.
#[derive(Clone, Copy, Debug)]
struct MapMoon {
    body: usize,
    radius: f64,
    mass: f64,
    surface: MoonSurface,
}
/// `light`: what it gets beside the seat; `sphere`: how far its pull holds, m; `moons`: its own, in `map_moons`.
#[derive(Clone, Debug)]
struct PlanetOrbit {
    body: usize,
    index: usize,
    radius: f64,
    light: f64,
    mass: f64,
    sphere: f64,
    moons: Range<usize>,
}
/// The giant the seat goes round.
#[derive(Clone, Debug)]
pub struct GiantRound {
    pub body: usize,
    pub radius: f64,
    pub face: GiantFace,
    pub mass: f64,
    pub sphere: f64,
    moons: Range<usize>,
}
/// A system as its sky is made from it, from one of its bodies: each is told by its place in `map.bodies`.
#[derive(Clone, Debug)]
pub struct SkySystem {
    pub map: SystemBodies,
    /// The seat.
    pub me: usize,
    /// The planet or the giant a moon goes round.
    round: Option<usize>,
    gate: usize,
    from_gate: bool,
    /// The gate's world's.
    moons: Vec<SkyMoon>,
    /// The seat's, where that is not the gate's world; with their ways' axes.
    placed: Vec<(MapMoon, Vec3)>,
    sun_radius: f64,
    star: usize,
    others: Vec<usize>,
    pub giant: Option<GiantRound>,
    planets: Vec<PlanetOrbit>,
    map_moons: Vec<MapMoon>,
    /// The seat's own (Earth's 1), and how far its pull holds, m.
    pub mass: f64,
    pub sphere: f64,
}
impl SkySystem {
    /// How the ground of a star that shines lies at `time`, in its world's land's ways: its axis, where its zero meridian looks. None of a dead one, which turns too fast to be told so.
    pub fn star_lies(&self, body: usize, h: &Heavens, time: f64) -> Option<[Vec3; 2]> {
        let b = self.map.bodies.get(body)?;
        let shines = b.star.as_ref().is_some_and(|s| !matches!(s.kind, StellarKind::NeutronStar | StellarKind::Pulsar | StellarKind::Magnetar | StellarKind::BlackHole));
        shines.then(|| [b.axis, b.facing(time)].map(|v| h.axes.map(|a| v[0] * a[0] + v[1] * a[1] + v[2] * a[2])))
    }
    /// Which of its bodies its sun is, and its other suns in the order the sky tells them (`Heavens::suns`).
    pub fn stars(&self) -> (usize, &[usize]) {
        (self.star, &self.others)
    }
}
fn axis_of(b: &SystemBody) -> Vec3 {
    b.orbit.as_ref().map_or([0.0, 0.0, 1.0], |o| unit3(cross3(o.p, o.q)))
}
fn distance_of(b: &SystemBody) -> f64 {
    b.orbit.as_ref().map_or(1.0, |o| o.distance)
}
fn map_moon((body, b): (usize, &SystemBody)) -> Option<MapMoon> {
    let world = b.world().filter(|_| b.role == Role::Moon)?;
    Some(MapMoon { body, radius: world.radius_km * 1000.0, mass: world.mass, surface: b.surface.unwrap_or(MoonSurface::Rock) })
}
/// A body's moons, but one, added to a list: their places in it.
fn moons_of(map: &SystemBodies, id: &str, but: usize, list: &mut Vec<MapMoon>) -> Range<usize> {
    let from = list.len();
    list.extend(map.bodies.iter().enumerate().filter(|(k, b)| *k != but && b.parent.as_deref() == Some(id)).filter_map(map_moon));
    from..list.len()
}
impl SkySystem {
    /// The star it goes round, its place in `map.bodies`.
    pub fn sun(&self) -> usize {
        self.star
    }
    /// A planet of its sky's place in `map.bodies`, by its place among the system's planets.
    pub fn body_of(&self, index: usize) -> Option<usize> {
        self.planets.iter().find(|p| p.index == index).map(|p| p.body)
    }
    /// None: the system has no such body, or it is none to stand on.
    pub fn of(map: SystemBodies, seat: Seat) -> Option<SkySystem> {
        let stars = &map.system;
        let at = |b: &SystemBody| map.bodies.iter().position(|o| o.id == b.id);
        let gate = at(map.gate())?;
        let me = match seat {
            Seat::Gate => gate,
            Seat::Planet(index) => {
                let id = &stars.planets.get(index)?.id;
                map.bodies.iter().position(|b| b.role == Role::Planet && b.planet.as_ref().is_some_and(|p| p.id == *id))?
            }
            Seat::Moon(id) => map.bodies.iter().position(|b| b.id == id)?,
        };
        let (own, host) = (&map.bodies[me], map.parent(&map.bodies[me]));
        let round = host.filter(|_| own.role == Role::Moon);
        let stars_mass = stars_mass(&map);
        let host_mass = host.and_then(|h| h.world()).map_or(stars_mass, |w| w.mass);
        let mass = own.world()?.mass;
        let sun_far = round.unwrap_or(own).orbit.as_ref().map_or(stars.orbit.distance, |o| o.distance);
        let nearer = if seat == Seat::Gate { 1.0 } else { stars.orbit.distance / sun_far.max(1e-6) };
        let sun_radius = 2e-4f64.max(system_sky(stars, &map.env, map.seed, 0.0).sun_size * SUN_RADIUS_AU * nearer);
        let mut map_moons = Vec::new();
        let giant = giant_round(&map, host, me, stars_mass, &mut map_moons);
        let light = round.and_then(|r| r.planet.as_ref()).map(|p| p.insolation).or(if let Seat::Planet(k) = seat { Some(stars.planets[k].insolation) } else { None });
        let light = light.unwrap_or_else(|| stars.planets.iter().find(|p| p.gate).map_or(stars.orbit.starlight, |p| p.insolation));
        let mut planets = Vec::new();
        for (k, b) in map.bodies.iter().enumerate() {
            let (Some(p), Some(world)) = (b.planet.as_ref().filter(|_| b.role == Role::Planet), b.world()) else { continue };
            if (if seat == Seat::Gate { p.gate } else { k == me }) || giant.as_ref().is_some_and(|g| g.body == k) {
                continue;
            }
            planets.push(PlanetOrbit {
                body: k,
                index: stars.planets.iter().position(|o| o.id == p.id)?,
                radius: world.radius_km * 1000.0,
                light: p.insolation / light.max(1e-12),
                mass: world.mass,
                sphere: hill_of(distance_of(b) * AU_M, world.mass, stars_mass),
                moons: if k == gate { 0..0 } else { moons_of(&map, &b.id, me, &mut map_moons) },
            });
        }
        let its = |(k, b): (usize, &SystemBody)| Some((map_moon((k, b)).filter(|_| b.parent.as_ref() == Some(&own.id))?, axis_of(if b.orbit.is_some() { b } else { own })));
        Some(SkySystem {
            me,
            round: round.and_then(at),
            gate,
            from_gate: seat == Seat::Gate,
            moons: sky_moons(&map, stars_mass),
            placed: if seat == Seat::Gate { Vec::new() } else { map.bodies.iter().enumerate().filter_map(its).collect() },
            sun_radius,
            star: map.bodies.iter().position(|b| b.id == stars.star.id)?,
            others: map.bodies.iter().enumerate().filter(|(_, b)| b.role == Role::Star && b.id != stars.star.id && b.star.is_some()).map(|(k, _)| k).collect(),
            giant,
            planets,
            map_moons,
            mass,
            sphere: hill_of(distance_of(own) * AU_M, mass, host_mass),
            map,
        })
    }
}
/// What its planets go round, Earths: a close pair together.
fn stars_mass(map: &SystemBodies) -> f64 {
    let many = if matches!(map.system.layout, StarLayout::ClosePair | StarLayout::Triple) { 2 } else { 1 };
    map.system.stars.iter().take(many).fold(0.0, |s, st| s + st.mass) / EARTH_SUNS
}
fn giant_round(map: &SystemBodies, host: Option<&SystemBody>, me: usize, stars_mass: f64, moons: &mut Vec<MapMoon>) -> Option<GiantRound> {
    let (host, stars) = (host?, &map.system);
    let (look, world) = (host.giant.as_ref()?, host.world()?);
    Some(GiantRound {
        body: map.bodies.iter().position(|b| b.id == host.id)?,
        radius: world.radius_km * 1000.0,
        face: giant_face(look, &giant_atmosphere(look, map.seed, stars.star.temperature, stars.orbit.starlight)),
        mass: world.mass,
        sphere: hill_of(distance_of(host) * AU_M, world.mass, stars_mass),
        moons: moons_of(map, &host.id, me, moons),
    })
}
/// The gate's world's moons, each on a plane of its own.
fn sky_moons(map: &SystemBodies, stars_mass: f64) -> Vec<SkyMoon> {
    let own = map.gate();
    let Some(world) = own.world() else { return Vec::new() };
    let host = map.parent(own).and_then(|h| h.world()).map_or(stars_mass, |w| w.mass);
    let (axis, far) = (axis_of(own), distance_of(own) * AU_KM);
    let traits = sky_traits(map.seed, map.env.moons);
    let mut random = Stream::new(map.seed, 2050);
    let mut moons: Vec<(usize, SkyMoon)> = Vec::new();
    for (body, b) in map.bodies.iter().enumerate() {
        let (Some(n), Some(orbit), Some(its)) = (b.sky_moon, &b.orbit, b.world()) else { continue };
        let Some(t) = traits.get(n).filter(|_| b.parent.as_ref() == Some(&own.id)) else { continue };
        let km = orbit.distance * AU_KM;
        let plane = laplace_axis(own.axis, axis, km, world.radius_km, far, world.mass / host.max(1e-9));
        // A few degrees off it, about a line of its own.
        let (tilt, node) = (random.share() * FREE_TILT * RAD, random.share() * TURN);
        let u = unit3(cross3(plane, if plane[2].abs() < 0.9 { [0.0, 0.0, 1.0] } else { [1.0, 0.0, 0.0] }));
        let line = add3(scale3(u, cos(node)), scale3(cross3(plane, u), sin(node)));
        let axis = unit3(add3(scale3(plane, cos(tilt)), scale3(cross3(line, plane), sin(tilt))));
        let (period, offset, tint, surface) = (t.period, t.offset, t.tint, b.surface.unwrap_or(MoonSurface::Rock));
        moons.push((n, SkyMoon { body, axis, distance: km * 1000.0, radius: its.radius_km * 1000.0, mass: its.mass, period, offset, tint, surface }));
    }
    moons.sort_by_key(|m| m.0);
    moons.into_iter().map(|m| m.1).collect()
}
