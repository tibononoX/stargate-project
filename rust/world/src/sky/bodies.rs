//! The system's other planets in a world's sky, their moons, its giant's, and from far out the world itself: each a ball lit by its sun and by what it is near.
use base::sums::{acos, asin, length};
use rules::heavens::{Heavens, MoonNow, PlanetNow, Round, covered, gate_basis, law_of, planetshine};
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
/// The sky's places for grounds: its system's other planets' first, by their place among its neighbours, the world itself from far out in the last of
/// them, then its moons' (today's glSky360.ts PLANET_SLOTS, HOME_SLOT, MOON_SLOT).
pub const PLANET_SLOTS: usize = 11;
const HOME_SLOT: usize = PLANET_SLOTS - 1;
/// A turn (x, y, z, w): what takes a way of the land's frame onto a body's map.
pub type Turn = [f64; 4];

/// The grounds baked on the card, as the sky is told them (desk's afar.rs): each by its body's place on its system's map (none: the world itself), and
/// how it lies on its ball (its ground frame, `Placed::ground_frame`, by columns); the one baked finer, for the body drawn widest, and its highest
/// land over its sea, m, that its heights are a share of.
#[derive(Clone, Debug, Default)]
pub struct Grounds {
    pub kept: Vec<(Option<usize>, [f64; 9])>,
    pub fine: Option<(Option<usize>, [f64; 9], f64)>,
    /// What each kept reflects on the mean over its whole face (linear, by colour), once read back.
    pub means: Vec<(Option<usize>, V3)>,
}
/// Out past so many of its radii a world is drawn as the others are.
const HOME_DISC: f64 = 200.0;
/// Within so many of a planet's radii its moons are drawn round it, though its pull does not hold the eye.
const MOONS_FROM: f64 = 3000.0;
/// How much of its light a moon wholly in its planet's shadow keeps, by the colour of that one's sunsets.
pub(super) const UMBRA_SHARE: f64 = 1e-3;

/// `index`: its place among the planets; `moon`: its place in the system's map, `own`: which of the sky's moons it is. `at`, `sun`: the way to it and from it to
/// its sun, the land's frame; `wide`: its radius, radians; `light`: at the eye, a share of the star's at home; `shine`: on its dark side; `before`: nearer than
/// the sun. How its light lies: its air, or a plain ball (`lambert`); what its ground reflects; its whole by its phase; how far out it is drawn, its radii.
#[derive(Clone, Copy, Debug)]
pub struct SkyPlanet {
    /// Its place on its system's map (a planet's, a moon's); none: the world itself, or a giant's moon.
    pub body: Option<usize>,
    /// Its ground on its disc, once baked: its place among the sky's grounds and its turn now; the finer one's turn, if it is the one drawn so.
    pub ground: Option<(usize, Turn)>,
    pub near: Option<Turn>,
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
    /// The way from it to what lights its dark side so.
    pub shone: V3,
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
/// The planet whose pull holds the eye: its relief (its finer ground's highest land, its radii: none without it), its sun's radius from it, radians;
/// its moons; its air's glow.
#[derive(Clone, Copy, Debug)]
pub struct Close {
    pub relief: f64,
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
    /// `eye`: from out in space; else from the world's middle. `(up, y)`: the eye's up and its height, for its horizon.
    pub(super) fn planets(&self, eye: Option<V3>, (up, y): (V3, f64), out: &mut Hour) {
        let Hour { heavens: h, planets: list, .. } = out;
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
        let mut first = list.len();
        if eye.is_some() {
            let home = Parent { at: [0.0; 3], radius: self.radius, sun: h.sun, light: 1.0, reflects: self.reflects, umbra: [0.0; 3] };
            for (i, m) in h.moons_of(Round::Home).enumerate() {
                let home = Parent { umbra: self.shadow_there(h, length(m.at)), ..home };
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
        // (Those wholly under the horizon left out, before the moons kept are chosen.)
        if self.culls {
            let dip = horizon_dip(self.radius, y);
            let planets = list[..first].iter().filter(|p| !under(p, up, dip)).count();
            list.retain(|p| !under(p, up, dip));
            first = planets;
        }
        list[first..].sort_unstable_by(|a, b| b.wide.total_cmp(&a.wide));
        list.truncate(first + NEAR_MOONS);
        for (k, m) in list[first..].iter_mut().enumerate() {
            if let Some(g) = &mut m.ground {
                g.0 = PLANET_SLOTS + k;
            }
        }
        let far = length(at);
        if far > HOME_DISC * self.radius {
            let (way, wide) = (at.map(|c| -c / far), self.radius / far);
            let alpha = phase_angle(h.sun, way);
            let light = self.home.light(alpha, 1.0, wide);
            let its = shown(&self.home, alpha);
            // (Its ground turned by its prime meridian: the gate's, or so far west of the place on another planet.)
            let [meridian, east, axis] = gate_basis(self.latitude, self.facing);
            let lon = self.longitude;
            let prime = each(|i| meridian[i] * lon.cos() - east[i] * lon.sin());
            let (ground, near) = self.grounded(None, axis, prime, Some(HOME_SLOT));
            list.push(SkyPlanet { home: true, at: way, wide: asin(wide), sun: h.sun, light, before: far < from.sun_far, far, ground, near, ..its });
        }
        // (One finer ground is drawn, the widest-looking body's that has one.)
        let widest = list.iter().enumerate().filter(|(_, p)| p.near.is_some()).max_by(|a, b| a.1.wide.total_cmp(&b.1.wide)).map(|(k, _)| k);
        for (k, p) in list.iter_mut().enumerate() {
            if Some(k) != widest {
                p.near = None;
                if let Some(c) = &mut p.close {
                    c.relief = 0.0;
                }
            }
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
        let slot = self.neighbours.iter().position(|n| n.index == p.index).filter(|k| *k < HOME_SLOT);
        let (ground, near) = self.grounded(Some(p.body), p.axis, p.meridian, slot);
        seen.then(|| SkyPlanet {
            body: Some(p.body),
            ground,
            near,
            index: Some(p.index),
            at: way,
            wide: asin(wide),
            sun: p.sun,
            light,
            before: far < from.sun_far,
            shine: self.reflects.map(|c| c * k),
            shone: p.way.map(|c| -c),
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
            let relief = self.grounds.fine.filter(|g| it.near.is_some() && g.0 == it.body).map_or(0.0, |g| g.2 / p.radius);
            it.close = Some(Close { relief, sun, moons, many, glow: n.glow.light, glow_at: n.glow.at });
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
        // (Its own ground, turned as it turns, its face to its planet; its place among the moons' told once they are chosen.)
        let (ground, near) = self.grounded(Some(m.body), m.axis, moon_face(m.axis, to_planet), Some(PLANET_SLOTS));
        let its = shown(drawn, alpha);
        let mean = self.grounds.means.iter().find(|g| g.0 == Some(m.body)).map_or(its.mean, |g| g.1);
        let seen = SkyPlanet { body: Some(m.body), ground, near, moon: Some(m.body), at: way, wide: asin(wide), sun: of.sun, light, before: far < from.sun_far, shine, shone: to_planet.map(|c| c / planet_far), far, mean, ..its };
        (on_planet, Some(seen))
    }
}
impl Sky {
    /// A body's ground, if the card has it (`grounds`): in its `slot`, turned by its axis and its prime meridian (`meridian`) now; the finer one's turn.
    fn grounded(&self, body: Option<usize>, axis: V3, meridian: V3, slot: Option<usize>) -> (Option<(usize, Turn)>, Option<Turn>) {
        let kept = slot.and_then(|k| self.grounds.kept.iter().find(|g| g.0 == body).map(|g| (k, ground_turn(axis, meridian, &g.1))));
        let fine = self.grounds.fine.filter(|g| g.0 == body).map(|g| ground_turn(axis, meridian, &g.1));
        (kept, fine)
    }
}

/// How far under the flat the horizon is, radians, from so high over a ball so wide (none under it): the ball between the eye and what lies farther down.
pub fn horizon_dip(radius: f64, y: f64) -> f64 {
    acos(radius / (radius + y.max(0.0)))
}
/// Whether a body is wholly under the horizon, its top edge too (`dip`: as `horizon_dip`). The world itself from far out never is.
pub fn under(p: &SkyPlanet, up: V3, dip: f64) -> bool {
    !p.home && asin(each(|i| p.at[i] * up[i]).iter().sum::<f64>().clamp(-1.0, 1.0)) < -(dip + p.wide)
}
/// A moon's prime meridian, locked to its planet: the way to its planet (`to_planet`), square to its axis (today's neighbours.ts moonFace).
pub fn moon_face(axis: V3, to_planet: V3) -> V3 {
    let k = (0..3).map(|i| axis[i] * to_planet[i]).sum::<f64>();
    let m = each(|i| to_planet[i] - axis[i] * k);
    let l = length(m);
    if l > 0.0 { m.map(|c| c / l) } else { m }
}
/// What takes a way of the land's frame onto a body's map, as a turn (today's neighbours.ts groundTurn): `axis` and `meridian` its north pole's way and
/// where its prime meridian faces in that frame (its meridian square to its axis), `frame` its ground's on its map by columns (its meridian, its east, its
/// north).
pub fn ground_turn(axis: V3, meridian: V3, frame: &[f64; 9]) -> Turn {
    let a = unit(axis);
    let d = (0..3).map(|i| meridian[i] * a[i]).sum::<f64>();
    let flat = each(|i| meridian[i] - a[i] * d);
    let n = length(flat).max(1e-12);
    let m = flat.map(|c| c / n);
    let e = [a[1] * m[2] - a[2] * m[1], a[2] * m[0] - a[0] * m[2], a[0] * m[1] - a[1] * m[0]];
    let rows = [m, e, a];
    let r = |i: usize, j: usize| frame[i] * rows[0][j] + frame[3 + i] * rows[1][j] + frame[6 + i] * rows[2][j];
    let trace = r(0, 0) + r(1, 1) + r(2, 2);
    if trace > 0.0 {
        let k = 2.0 * (1.0 + trace).sqrt();
        return [(r(2, 1) - r(1, 2)) / k, (r(0, 2) - r(2, 0)) / k, (r(1, 0) - r(0, 1)) / k, k / 4.0];
    }
    if r(0, 0) > r(1, 1) && r(0, 0) > r(2, 2) {
        let k = 2.0 * (1.0 + r(0, 0) - r(1, 1) - r(2, 2)).sqrt();
        return [k / 4.0, (r(0, 1) + r(1, 0)) / k, (r(0, 2) + r(2, 0)) / k, (r(2, 1) - r(1, 2)) / k];
    }
    if r(1, 1) > r(2, 2) {
        let k = 2.0 * (1.0 + r(1, 1) - r(0, 0) - r(2, 2)).sqrt();
        return [(r(0, 1) + r(1, 0)) / k, k / 4.0, (r(1, 2) + r(2, 1)) / k, (r(0, 2) - r(2, 0)) / k];
    }
    let k = 2.0 * (1.0 + r(2, 2) - r(0, 0) - r(1, 1)).sqrt();
    [(r(0, 2) + r(2, 0)) / k, (r(1, 2) + r(2, 1)) / k, k / 4.0, (r(1, 0) - r(0, 1)) / k]
}
/// A way turned (the sky's `planetTurned`): v + 2 q x (q x v + w v).
pub fn turned(q: Turn, v: V3) -> V3 {
    let [x, y, z, w] = q;
    let c1 = [y * v[2] - z * v[1] + w * v[0], z * v[0] - x * v[2] + w * v[1], x * v[1] - y * v[0] + w * v[2]];
    [v[0] + 2.0 * (y * c1[2] - z * c1[1]), v[1] + 2.0 * (z * c1[0] - x * c1[2]), v[2] + 2.0 * (x * c1[1] - y * c1[0])]
}

/// What a body is by itself, at a phase.
fn shown(d: &Drawn, alpha: f64) -> SkyPlanet {
    SkyPlanet {
        body: None,
        ground: None,
        near: None,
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
        shone: [0.0; 3],
        far: 0.0,
        close: None,
    }
}
fn unit(v: V3) -> V3 {
    let n = length(v);
    v.map(|c| c / n)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A body's ground turned as today's groundTurn: its frame being where some turn puts its meridian, east and north, the way of the land's frame is
    /// turned onto its map by that very turn, whatever its latitude and facing.
    #[test]
    fn a_ground_is_turned_onto_its_map() {
        let (c, s) = (0.83f64.cos(), 0.83f64.sin());
        let (c2, s2) = (0.31f64.cos(), 0.31f64.sin());
        // (Some turn: about y, then about x.)
        let to_map = |v: V3| {
            let a = [c * v[0] + s * v[2], v[1], -s * v[0] + c * v[2]];
            [a[0], c2 * a[1] - s2 * a[2], s2 * a[1] + c2 * a[2]]
        };
        for (lat, facing) in [(23.0, 0.4), (-61.0, 2.9), (0.0, -1.2)] {
            let b = gate_basis(lat, facing);
            let mapped = b.map(to_map);
            let frame: [f64; 9] = core::array::from_fn(|k| mapped[k / 3][k % 3]);
            let q = ground_turn(b[2], b[0], &frame);
            for v in [[1.0, 0.0, 0.0], [0.3, -0.8, 0.52], [0.0, 0.0, -1.0]] {
                let (got, want) = (turned(q, v), to_map(v));
                assert!((0..3).all(|i| (got[i] - want[i]).abs() < 1e-9), "{lat} {facing}: {got:?} {want:?}");
            }
        }
    }
}
