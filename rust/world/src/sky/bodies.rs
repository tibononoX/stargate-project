//! The system's other planets in a world's sky, their moons, its giant's, and from far out the world itself: each a ball lit by its sun and by what it is near.
use base::sums::{acos, asin, length};
use rules::heavens::{Heavens, MoonNow, PlanetNow, Round, covered, law_of, planetshine};
use rules::light::planet_air::{PlanetAir, reach_of};
use rules::light::{V3, each, lum};
use rules::vec3::{scale3, sub3};

use super::hour::{Hour, phase_angle};
use super::neighbours::Drawn;
use super::{Sky, star_light};
use base::sums::pow;

/// So many moons drawn as balls, so many bodies in all.
pub const NEAR_MOONS: usize = 6;
pub const PLANETS: usize = 17;
/// Out past so many of its radii a world is drawn as the others are.
const HOME_DISC: f64 = 200.0;
/// Within so many of a planet's radii its moons are drawn round it, though its pull does not hold the eye.
const MOONS_FROM: f64 = 3000.0;
/// How much of its light a moon wholly in its planet's shadow keeps, by the colour of that one's sunsets.
const UMBRA_SHARE: f64 = 1e-3;

/// `index`: its place among the planets; `moon`: its place in the system's map, `own`: which of the sky's moons it is. `at`, `sun`: the way to it and from it to
/// its sun, the land's frame; `wide`: its radius, radians; `light`: at the eye, a share of the star's at home; `shine`: on its dark side; `before`: nearer than
/// the sun. How its light lies: its air, or a plain ball (`lambert`); what its ground reflects; its whole by its phase; how far out it is drawn, its radii.
#[derive(Clone, Copy, Debug)]
pub struct SkyPlanet {
    pub index: Option<usize>,
    pub moon: Option<usize>,
    pub own: Option<usize>,
    pub home: bool,
    pub at: V3,
    pub wide: f64,
    pub sun: V3,
    pub light: V3,
    pub before: bool,
    pub air: Option<PlanetAir>,
    pub lambert: bool,
    pub mean: V3,
    pub spread: V3,
    pub reach: f64,
    pub shine: V3,
    pub far: f64,
    pub close: Option<Close>,
}
/// One of a near planet's moons, from its middle, its radii; its light on it, a share of the star's.
#[derive(Clone, Copy, Debug, Default)]
pub struct CloseMoon {
    pub at: V3,
    pub radius: f64,
    pub light: V3,
}
/// The planet whose pull holds the eye: its sun's radius from it, radians; its moons; its air's glow.
#[derive(Clone, Copy, Debug)]
pub struct Close {
    pub sun: f64,
    pub moons: [CloseMoon; NEAR_MOONS],
    pub many: usize,
    pub glow: V3,
    pub glow_at: [f64; 2],
}
/// What a moon goes round: where, how big, the way to its sun, the light there, what it reflects, what its sunsets leave in its shadow.
#[derive(Clone, Copy)]
struct Parent {
    at: V3,
    radius: f64,
    sun: V3,
    light: f64,
    reflects: V3,
    umbra: V3,
}
/// An eye, and the sun there: where they are from the world's middle, the sun's radius, how far off it is; what is left of a light too faint to see.
struct From {
    eye: V3,
    sun_at: V3,
    sun_radius: f64,
    sun_far: f64,
    faintest: f64,
}

impl Sky {
    /// `eye`: from out in space; else from the world's middle.
    pub(super) fn planets(&self, eye: Option<V3>, out: &mut Hour) {
        let Hour { heavens: h, planets: list, umbra, .. } = out;
        list.clear();
        if self.earth() {
            return;
        }
        let at = eye.unwrap_or([0.0; 3]);
        let sun_at = scale3(h.sun, h.sun_far);
        let from = From { eye: at, sun_at, sun_radius: h.sun_radius * h.sun_far, sun_far: length(sub3(sun_at, at)), faintest: star_light() * pow(10.0, -0.4 * 7.5) };
        for p in &h.planets {
            list.extend(self.planet(h, p, &from));
        }
        // The moons, after them all: only the widest are kept.
        let first = list.len();
        if eye.is_some() {
            let home = Parent { at: [0.0; 3], radius: self.radius, sun: h.sun, light: 1.0, reflects: self.reflects, umbra: *umbra };
            for (i, m) in h.moons_of(Round::Home).enumerate() {
                list.extend(self.moon(m, &home, &from).1.map(|p| SkyPlanet { own: Some(i), ..p }));
            }
        }
        let off = |p: &PlanetNow| length(sub3(scale3(p.way, p.far), at));
        let held = h.planets.iter().enumerate().filter(|(_, p)| off(p) < p.sphere).min_by(|a, b| a.1.sphere.total_cmp(&b.1.sphere));
        let near = || h.planets.iter().enumerate().filter(|(_, p)| off(p) / p.radius < MOONS_FROM).min_by(|a, b| (off(a.1) / a.1.radius).total_cmp(&(off(b.1) / b.1.radius)));
        let held = held.or_else(near).map(|(k, _)| k);
        for k in held.into_iter().chain((0..h.planets.len()).filter(|k| Some(*k) != held)) {
            self.their_moons(h, k, held == Some(k), &from, list);
        }
        if let Some((g, of)) = h.giant.zip(self.system.giant.as_ref()) {
            let sun = unit(sub3(from.sun_at, g.at));
            let giant = Parent { at: g.at, radius: of.radius, sun, light: 1.0, reflects: of.face.mean, umbra: [0.0; 3] };
            for m in h.moons_of(Round::Giant) {
                list.extend(self.moon(m, &giant, &from).1);
            }
        }
        list[first..].sort_unstable_by(|a, b| b.wide.total_cmp(&a.wide));
        list.truncate(first + NEAR_MOONS);
        let far = length(at);
        if far > HOME_DISC * self.radius {
            let (way, wide) = (at.map(|c| -c / far), self.radius / far);
            let alpha = phase_angle(h.sun, way);
            let light = self.home.light(alpha, 1.0, wide);
            let its = shown(&self.home, alpha);
            list.push(SkyPlanet { home: true, at: way, wide: asin(wide), sun: h.sun, light, before: far < from.sun_far, far, ..its });
        }
        // The farthest first, the nearer drawn over it.
        list.sort_unstable_by(|a, b| b.far.total_cmp(&a.far));
    }
    fn planet(&self, h: &Heavens, p: &PlanetNow, from: &From) -> Option<SkyPlanet> {
        let n = self.neighbours.iter().find(|n| n.index == p.index)?;
        let at = scale3(p.way, p.far);
        let to = sub3(at, from.eye);
        let far = length(to);
        let (way, wide) = (to.map(|c| c / far), (p.radius / far).min(0.9999));
        let alpha = phase_angle(p.sun, way);
        let light = n.drawn.light(alpha, p.light, wide);
        let k = planetshine(at, h.sun, self.radius);
        let seen = lum(each(|i| light[i] * self.star[i])) >= from.faintest;
        seen.then(|| SkyPlanet {
            index: Some(p.index),
            at: way,
            wide: asin(wide),
            sun: p.sun,
            light,
            before: far < from.sun_far,
            shine: self.reflects.map(|c| c * k),
            far,
            ..shown(&n.drawn, alpha)
        })
    }
    /// One of `h.planets`' moons; its own nearness told of it, where it holds the eye.
    fn their_moons(&self, h: &Heavens, k: usize, held: bool, from: &From, list: &mut Vec<SkyPlanet>) {
        let p = &h.planets[k];
        let Some(n) = self.neighbours.iter().find(|n| n.index == p.index) else { return };
        let umbra = if n.airy { [0.11, 0.035, 0.012] } else { [0.0; 3] };
        let parent = Parent { at: scale3(p.way, p.far), radius: p.radius, sun: p.sun, light: p.light, reflects: n.reflects, umbra };
        let (mut moons, mut many) = ([CloseMoon::default(); NEAR_MOONS], 0);
        for m in h.moons_of(Round::Planet(k)) {
            let (on_planet, seen) = self.moon(m, &parent, from);
            if many < NEAR_MOONS {
                moons[many] = on_planet;
                many += 1;
            }
            list.extend(seen);
        }
        if let Some(it) = list.iter_mut().find(|s| held && n.solid() && s.index == Some(p.index)) {
            let sun = asin((from.sun_radius / length(sub3(from.sun_at, parent.at))).min(0.9999));
            it.close = Some(Close { sun, moons, many, glow: n.glow.light, glow_at: n.glow.at });
        }
    }
    /// A moon from its planet, and from the eye, if it is bright enough to see: as lit as its planet lets it be.
    fn moon(&self, m: &MoonNow, of: &Parent, from: &From) -> (CloseMoon, Option<SkyPlanet>) {
        let (to_planet, to_sun) = (sub3(of.at, m.at), sub3(from.sun_at, m.at));
        let (sun_far, planet_far) = (length(to_sun), length(to_planet));
        let between = (0..3).fold(0.0, |sum, i| sum + to_sun[i] * to_planet[i]) / (sun_far * planet_far);
        let apart = acos(between.min(1.0).max(-1.0));
        let lit = 1.0 - covered(asin((from.sun_radius / sun_far).min(0.9999)), asin((of.radius / planet_far).min(0.9999)), apart);
        let shadowed = |light: V3| each(|i| light[i] * (lit + (1.0 - lit) * of.umbra[i] * UMBRA_SHARE));
        let drawn = self.moon_drawn(m.surface);
        debug_assert!(drawn.law == Some(law_of(m.surface)));
        let light = shadowed(drawn.light(apart, of.light, (m.radius / planet_far).min(0.9999)));
        let on_planet = CloseMoon { at: to_planet.map(|c| -c / of.radius), radius: m.radius / of.radius, light };
        let to = sub3(m.at, from.eye);
        let far = length(to);
        if far <= m.radius {
            return (on_planet, None);
        }
        let (way, wide) = (to.map(|c| c / far), (m.radius / far).min(0.9999));
        let alpha = phase_angle(of.sun, way);
        let light = shadowed(drawn.light(alpha, of.light, wide));
        if lum(each(|i| light[i] * self.star[i])) < from.faintest {
            return (on_planet, None);
        }
        let k = planetshine(sub3(m.at, of.at), of.sun, of.radius);
        let shine = of.reflects.map(|c| c * k);
        let seen = SkyPlanet { moon: Some(m.body), at: way, wide: asin(wide), sun: of.sun, light, before: far < from.sun_far, shine, far, ..shown(drawn, alpha) };
        (on_planet, Some(seen))
    }
}
/// What a body is by itself, at a phase.
fn shown(d: &Drawn, alpha: f64) -> SkyPlanet {
    SkyPlanet {
        index: None,
        moon: None,
        own: None,
        home: false,
        at: [0.0; 3],
        wide: 0.0,
        sun: [0.0; 3],
        light: [0.0; 3],
        before: false,
        air: d.air,
        lambert: d.lambert,
        mean: d.mean,
        spread: d.spread_at(alpha),
        reach: reach_of(d.air.as_ref()),
        shine: [0.0; 3],
        far: 0.0,
        close: None,
    }
}
fn unit(v: V3) -> V3 {
    let n = length(v);
    v.map(|c| c / n)
}
