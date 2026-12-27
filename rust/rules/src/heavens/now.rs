//! Where they are at a moment.
use base::sums::{asin, atan2, cos, length, sin};
use core::ops::Range;

use super::{AU_M, MapMoon, SkyMoon, SkySystem, apart, covered};
use crate::environment::{day_phase, west_is_right};
use crate::light::V3;
use crate::moons::{EARTH_SUNS, MoonSurface};
use crate::sky::SUN_RADIUS_AU;
use crate::vec3::{Vec3, add3, cross3, dot3, length3, orbit_at, scale3, sub3, unit3};
use crate::{MINUTE, RAD, TURN};

/// What a moon goes round: the seat, one of `Heavens::planets`, the seat's giant.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Round {
    Home,
    Planet(usize),
    Giant,
}
/// `body`, as everywhere here: its place in the system's map. `elongation`: how far round from its sun, 0 new; `tint`: 0 grey to 1 ochre.
#[derive(Clone, Copy, Debug)]
pub struct MoonNow {
    pub body: usize,
    pub of: Round,
    pub at: V3,
    pub axis: V3,
    pub radius: f64,
    pub mass: f64,
    pub elongation: f64,
    pub tint: f64,
    pub surface: MoonSurface,
}
/// Another sun: its radius, radians; its light at the seat beside the sun's; whether it is farther than the sun; how much of it is hidden, how much of the sun
/// it hides.
#[derive(Clone, Copy, Debug)]
pub struct SunNow {
    pub body: usize,
    pub way: V3,
    pub radius: f64,
    pub share: f64,
    pub temperature: f64,
    pub behind: bool,
    pub hidden: f64,
    pub hides: f64,
    pub far: f64,
    pub mass: f64,
}
/// `index`: its place among the system's planets; `sun`: the way there from it; `light`: what it gets beside the seat; `before`: nearer than its sun.
#[derive(Clone, Copy, Debug)]
pub struct PlanetNow {
    pub body: usize,
    pub index: usize,
    pub way: V3,
    pub far: f64,
    pub radius: f64,
    pub sun: V3,
    pub light: f64,
    pub before: bool,
    pub axis: V3,
    pub meridian: V3,
    pub mass: f64,
    pub sphere: f64,
}
#[derive(Clone, Copy, Debug)]
pub struct GiantNow {
    pub at: V3,
    pub axis: V3,
    pub meridian: V3,
}
/// Kept from one moment to the next, so that the next asks for no memory.
#[derive(Clone, Debug, Default)]
pub struct Heavens {
    /// The land's ways in the system's frame: right, up, back.
    pub axes: [V3; 3],
    pub sun: V3,
    /// Radians; m; Earth's 1.
    pub sun_radius: f64,
    pub sun_far: f64,
    pub sun_mass: f64,
    /// Its own first, then each planet's, then its giant's.
    pub moons: Vec<MoonNow>,
    pub suns: Vec<SunNow>,
    pub giant: Option<GiantNow>,
    pub planets: Vec<PlanetNow>,
    /// The seat's, 0 to 24, and its share of its day.
    pub hour: f64,
    pub phase: f64,
    places: Vec<Vec3>,
}
impl Heavens {
    pub fn moons_of(&self, of: Round) -> impl Iterator<Item = &MoonNow> + Clone {
        self.moons.iter().filter(move |m| m.of == of)
    }
}

/// How the land lies on its turning world: its meridian (at the equator), its east, its north pole. `facing`: how far its view is turned from facing the
/// equator, to its right, radians.
pub fn gate_basis(latitude: f64, facing: f64) -> [V3; 3] {
    let (phi, w) = (latitude * RAD, west_is_right(latitude));
    let sigma = if latitude >= 0.0 { -1.0 } else { 1.0 };
    let (c, s) = (cos(facing), sin(facing));
    let north = [-sigma * s, 0.0, -sigma * c];
    let meridian = [-north[0] * sin(phi), cos(phi), -north[2] * sin(phi)];
    [meridian, [-w * c, 0.0, w * s], [north[0] * cos(phi), sin(phi), north[2] * cos(phi)]]
}

/// The seat at a moment, in the system's frame.
struct There<'a> {
    home: Vec3,
    to_sun: Vec3,
    star_at: Vec3,
    places: &'a [Vec3],
    days: f64,
    axes: [V3; 3],
}
impl There<'_> {
    fn seen(&self, v: Vec3) -> V3 {
        self.axes.map(|a| dot3(v, a))
    }
}

/// A body's way round what it goes round, in the ways of the land it is seen from, m: its middle, from that world's; to its nearest point and a quarter of a round
/// on; half its length; how oval.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct WayRound {
    pub mid: V3,
    pub p: V3,
    pub q: V3,
    pub long: f64,
    pub e: f64,
}
impl WayRound {
    /// So far round from its nearest point.
    pub fn at(&self, angle: f64) -> V3 {
        add3(self.mid, orbit_at(self.long, self.e, self.p, self.q, angle))
    }
}
impl SkySystem {
    /// The way a body goes, which is `at` there at `time` (`h`: the sky then): laid through where it is, by what moves it, the gate's world's moons by its sky. None of
    /// one that goes round nothing.
    pub fn way_round(&self, body: usize, at: V3, h: &Heavens, time: f64) -> Option<WayRound> {
        let land = |v: Vec3| h.axes.map(|a| dot3(v, a));
        // (Its sky's own from the gate and from any other body; from its world sat on as a planet, the map's, as `own_moons` has them.)
        if let Some(m) = self.moons.iter().find(|m| m.body == body && (self.from_gate || self.me != self.gate)) {
            let days = time / (self.map.env.day.minutes * MINUTE) + self.map.env.day.offset;
            let sun = unit3(sub3(*h.places.get(self.star)?, *h.places.get(self.gate)?));
            let way = self.sky_moon_at(m, days, sun).1;
            let p = land(way);
            return Some(WayRound { mid: sub3(at, scale3(p, m.distance)), p, q: land(cross3(m.axis, way)), long: m.distance, e: 0.0 });
        }
        let o = self.map.bodies.get(body)?.orbit.as_ref()?;
        Some(WayRound { mid: sub3(at, scale3(land(o.place(time)), AU_M)), p: land(o.p), q: land(o.q), long: o.distance * AU_M, e: o.e })
    }
    /// As far round from the sun, in its own plane, as the gate's sky has it: that, and the way there.
    fn sky_moon_at(&self, m: &SkyMoon, days: f64, sun: Vec3) -> (f64, Vec3) {
        let turned = days / m.period + m.offset;
        let elongation = (turned - turned.floor()) * TURN;
        let sunward = unit3(add3(sun, scale3(m.axis, -dot3(sun, m.axis))));
        (elongation, add3(scale3(sunward, cos(elongation)), scale3(cross3(m.axis, sunward), sin(elongation))))
    }
    /// Seen from a latitude (degrees) of the seat, its view turned by `facing`, so far east (radians) of its prime meridian. At the gate: 0.
    pub fn at(&self, now: f64, latitude: f64, facing: f64, longitude: f64, out: &mut Heavens) {
        let map = &self.map;
        let mut places = core::mem::take(&mut out.places);
        map.places_in(now, &mut places);
        let days = now / (map.env.day.minutes * MINUTE) + map.env.day.offset;
        let (me, star_at, gate_at) = (&map.bodies[self.me], places[self.star], places[self.gate]);
        // (From a moon of the gate's world: where that one's sky has it, not the map.)
        let sky_moon = self.moons.iter().find(|m| self.round == Some(self.gate) && m.body == self.me);
        let home = sky_moon.map_or(places[self.me], |m| add3(gate_at, scale3(self.sky_moon_at(m, days, unit3(sub3(star_at, gate_at))).1, m.distance / AU_M)));
        let to_sun = unit3(sub3(star_at, home));
        // A moon's prime meridian faces what it goes round.
        let (axis, prime) = self.round.map_or_else(
            || (me.axis, me.facing(now)),
            |r| {
                let (to, axis) = (sub3(places[r], home), sky_moon.map_or(map.bodies[r].axis, |m| m.axis));
                (axis, unit3(add3(to, scale3(axis, -dot3(to, axis)))))
            },
        );
        let meridian = if self.from_gate { prime } else { add3(scale3(prime, cos(longitude)), scale3(unit3(cross3(axis, prime)), sin(longitude))) };
        let east = unit3(cross3(axis, meridian));
        let there = There { home, to_sun, star_at, places: &places, days, axes: land_axes(axis, meridian, east, latitude, facing) };
        (out.hour, out.phase) = if self.from_gate {
            let phase = day_phase(&map.env.day, now);
            (phase * 24.0, phase)
        } else {
            let west = atan2(-dot3(to_sun, east), dot3(to_sun, meridian));
            let hour = ((12.0 + (west / TURN) * 24.0) % 24.0 + 24.0) % 24.0;
            (hour, hour / 24.0)
        };
        let sun_far = length3(sub3(star_at, home));
        (out.axes, out.sun, out.sun_radius) = (there.axes, there.seen(to_sun), self.sun_radius);
        (out.sun_far, out.sun_mass) = (sun_far * AU_M, map.bodies[self.star].star.as_ref().map_or(0.0, |s| s.mass) / EARTH_SUNS);
        self.own_moons(&there, &mut out.moons);
        out.giant = self.giant.as_ref().map(|g| {
            let b = &map.bodies[g.body];
            GiantNow { at: there.seen(scale3(sub3(places[g.body], home), AU_M)), axis: there.seen(b.axis), meridian: there.seen(b.facing(now)) }
        });
        self.suns(&there, sun_far, out);
        self.planets(&there, now, sun_far, out);
        if let Some(g) = &self.giant {
            self.their_moons(&there, g.body, &g.moons, Round::Giant, &mut out.moons);
        }
        out.places = places;
    }
    fn own_moons(&self, at: &There, out: &mut Vec<MoonNow>) {
        out.clear();
        if self.from_gate {
            for m in &self.moons {
                let (elongation, way) = self.sky_moon_at(m, at.days, at.to_sun);
                let SkyMoon { body, radius, mass, tint, surface, .. } = *m;
                out.push(MoonNow { body, of: Round::Home, at: at.seen(scale3(way, m.distance)), axis: at.seen(m.axis), radius, mass, elongation, tint, surface });
            }
            return;
        }
        for (m, axis) in &self.placed {
            let to = sub3(at.places[m.body], at.home);
            let way = unit3(to);
            let e = atan2(dot3(cross3(at.to_sun, way), *axis), dot3(at.to_sun, way));
            let elongation = if e < 0.0 { e + TURN } else { e };
            out.push(MoonNow { elongation, ..m.now(Round::Home, at.seen(scale3(to, AU_M)), at.seen(*axis)) });
        }
    }
    /// Another planet's, or the giant's: where the map has them; the gate's world's, where its sky has them. Never the seat.
    fn their_moons(&self, at: &There, body: usize, moons: &Range<usize>, of: Round, out: &mut Vec<MoonNow>) {
        let (its, axis) = (at.places[body], at.seen(self.map.bodies[body].axis));
        if body == self.gate {
            let (to, sun) = (sub3(its, at.home), unit3(sub3(at.star_at, its)));
            for m in self.moons.iter().filter(|m| m.body != self.me) {
                let place = at.seen(add3(scale3(to, AU_M), scale3(self.sky_moon_at(m, at.days, sun).1, m.distance)));
                let SkyMoon { body, radius, mass, surface, .. } = *m;
                out.push(MoonNow { body, of, at: place, axis: at.seen(m.axis), radius, mass, elongation: 0.0, tint: 0.0, surface });
            }
            return;
        }
        for m in &self.map_moons[moons.clone()] {
            out.push(m.now(of, at.seen(scale3(sub3(at.places[m.body], at.home), AU_M)), axis));
        }
    }
    fn suns(&self, at: &There, sun_far: f64, out: &mut Heavens) {
        out.suns.clear();
        let star = &self.map.system.star;
        let (sun, sun_radius) = (out.sun, out.sun_radius);
        let giant = out.giant.zip(self.giant.as_ref()).map(|(g, of)| {
            let far = length(g.at);
            (scale3(g.at, 1.0 / far), asin((of.radius / far).min(0.9999)))
        });
        for body in &self.others {
            let Some(s) = &self.map.bodies[*body].star else { continue };
            let to = sub3(at.places[*body], at.home);
            let far = length3(to);
            let (way, behind) = (at.seen(unit3(to)), far > sun_far);
            let radius = ((s.radius * SUN_RADIUS_AU) / far).max(1e-7);
            let by_giant = giant.map_or(0.0, |(g, wide)| covered(radius, wide, apart(way, g)));
            out.suns.push(SunNow {
                body: *body,
                way,
                radius,
                share: s.luminosity / (far * far) / (star.luminosity / (sun_far * sun_far)).max(1e-30),
                temperature: s.temperature,
                behind,
                hidden: (if behind { covered(radius, sun_radius, apart(way, sun)) } else { 0.0 }).max(by_giant),
                hides: if behind { 0.0 } else { covered(sun_radius, radius, apart(way, sun)) },
                far: far * AU_M,
                mass: s.mass / EARTH_SUNS,
            });
        }
    }
    fn planets(&self, at: &There, now: f64, sun_far: f64, out: &mut Heavens) {
        out.planets.clear();
        for p in &self.planets {
            let (place, body) = (at.places[p.body], &self.map.bodies[p.body]);
            let to = sub3(place, at.home);
            let far = length3(to);
            out.planets.push(PlanetNow {
                body: p.body,
                index: p.index,
                way: at.seen(unit3(to)),
                far: far * AU_M,
                radius: p.radius,
                sun: at.seen(unit3(sub3(at.star_at, place))),
                light: p.light,
                before: far < sun_far,
                axis: at.seen(body.axis),
                meridian: at.seen(body.facing(now)),
                mass: p.mass,
                sphere: p.sphere,
            });
            self.their_moons(at, p.body, &p.moons, Round::Planet(out.planets.len() - 1), &mut out.moons);
        }
    }
}
impl MapMoon {
    fn now(&self, of: Round, at: V3, axis: V3) -> MoonNow {
        MoonNow { body: self.body, of, at, axis, radius: self.radius, mass: self.mass, elongation: 0.0, tint: 0.0, surface: self.surface }
    }
}
/// The land's right, up and back, in the system's frame: facing the equator, then turned.
fn land_axes(axis: Vec3, meridian: Vec3, east: Vec3, latitude: f64, facing: f64) -> [V3; 3] {
    let phi = latitude * RAD;
    let up = add3(scale3(meridian, cos(phi)), scale3(axis, sin(phi)));
    let north = add3(scale3(meridian, -sin(phi)), scale3(axis, cos(phi)));
    let right = scale3(east, -west_is_right(latitude));
    let ahead = if latitude >= 0.0 { scale3(north, -1.0) } else { north };
    let (c, s) = (cos(facing), sin(facing));
    [add3(scale3(right, c), scale3(ahead, -s)), up, scale3(add3(scale3(ahead, c), scale3(right, s)), -1.0)]
}
