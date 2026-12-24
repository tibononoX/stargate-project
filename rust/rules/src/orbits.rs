//! How oval and how tilted a seed's orbits are, and which way each lies: its planets' and its close pair's, by one rule
//! (docs/planet-plan/03-orbits.md). The Sun's planets keep their real ones (`ephemeris`).
//!
//! Drawn round the system's own plane (its invariable plane), then all turned so that the gate's world's orbit (or its giant's) is the plane
//! the map is laid in: x and y in it, z its north, as the Earth's orbit is the ecliptic.

use base::stream::Stream;
use base::sums::{atan2, cos, exp, log, sin, sqrt};

use crate::sky::SystemMotion;
use crate::system::{StarSystem, around_both, around_one};
use crate::vec3::{Vec3, add3, cross3, dot3, length3, scale3, unit3};
use crate::{RAD, TURN};

/// Limbach & Turner 2015: the median eccentricity of a system of n planets, 0.584 n^-1.20 (n of 2 and more); a lone planet's, He et al. 2020's
/// σ 0.25 half-Gaussian, its median.
const E_MEDIAN: (f64, f64) = (0.584, -1.20);
const E_ALONE: f64 = 0.17;
/// Of the gap to a neighbour (the share their distances differ by of their sum): an orbit never comes nearer than this to crossing its
/// neighbour's (the Sun's planets: Mercury 0.68 of its gap to Venus, Mars 0.45 of its to the Earth, the rest under 0.25).
const GAP_KEPT: f64 = 0.75;
const E_MOST: f64 = 0.9;
/// From the system's plane, radians: softly under 20°, so that no two lie more than 39° apart, past which one would swing the other's eccentricity
/// (Kozai-Lidov).
const TILT_MOST: f64 = 20.0 * RAD;
/// A close pair's: round below some 12 days (their tides), else as likely anywhere from 0 to 0.6 (Raghavan et al. 2010).
const PAIR_ROUND_DAYS: f64 = 12.0;
const PAIR_E_MOST: f64 = 0.6;
/// Their orbit within a degree or two of their planets' (Kepler-16, 34, 35: within 2°): its median tilt, degrees.
const PAIR_TILT: f64 = 1.0;

/// One orbit: how oval, and its way: to its nearest point, and a quarter of a round on.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lie {
    pub e: f64,
    pub p: Vec3,
    pub q: Vec3,
}
impl Lie {
    pub const FLAT: Lie = Lie { e: 0.0, p: [1.0, 0.0, 0.0], q: [0.0, 1.0, 0.0] };
    /// Its north: square to its plane.
    pub fn north(&self) -> Vec3 {
        unit3(cross3(self.p, self.q))
    }
    /// From the gate's world's plane, degrees.
    pub fn tilt(&self) -> f64 {
        crate::bodies::between(self.north(), [0.0, 0.0, 1.0])
    }
    /// Its nearest point's angle round the plane's north from x, radians: what a body's angle round the plane, as the system's motion tells it
    /// (`PlanetMotion`), takes off to be round its own orbit from its nearest point.
    pub fn nearest(&self) -> f64 {
        atan2(self.p[1], self.p[0])
    }
}

/// A seed's orbits: its planets', in the system's order, and its close pair's (the second sun round the first).
#[derive(Clone, Debug, PartialEq)]
pub struct Orbits {
    pub planets: Vec<Lie>,
    pub pair: Option<Lie>,
}

/// A Rayleigh draw with this median.
fn rayleigh(median: f64, u: f64) -> f64 {
    (median / sqrt(2.0 * log(2.0))) * sqrt(-2.0 * log(1.0 - u.min(1.0 - 1e-12)))
}
/// Its eccentricity drawn `e`, kept softly under `most`: near it as it was drawn when small.
fn kept(e: f64, most: f64) -> f64 {
    if most <= 0.0 { 0.0 } else { most * (1.0 - exp(-e / most)) }
}
/// Its way round the system's plane: its tilt (radians), the way its node lies, and how far on from there its nearest point is.
fn laid(e: f64, tilt: f64, node: f64, from_node: f64) -> Lie {
    let (n, i, w) = ([cos(node), sin(node), 0.0], tilt, from_node);
    let up = [-sin(node) * cos(i), cos(node) * cos(i), sin(i)];
    let at = |a: f64| add3(scale3(n, cos(a)), scale3(up, sin(a)));
    Lie { e, p: at(w), q: at(w + TURN / 4.0) }
}
/// Turns `v` as the turn that takes `from` to `to` (both of length 1).
fn turned(from: Vec3, to: Vec3, v: Vec3) -> Vec3 {
    let k = cross3(from, to);
    let (s, c) = (length3(k), dot3(from, to));
    if s < 1e-12 {
        return v;
    }
    let k = scale3(k, 1.0 / s);
    add3(add3(scale3(v, c), scale3(cross3(k, v), s)), scale3(k, dot3(k, v) * (1.0 - c)))
}
/// Its pole: one that leans so many degrees to an angle of its own orbit's plane (as `axis_of` is to the gate's).
pub fn axis_round(lie: &Lie, axis: Vec3) -> Vec3 {
    turned([0.0, 0.0, 1.0], lie.north(), axis)
}

/// The nearest a planet may go round both of a close pair, in their separation, their orbit this oval (Holman & Wiegert 1999).
pub fn around_both_oval(share: f64, e: f64) -> f64 {
    let m = share.min(1.0 - share);
    around_both(share) + 5.10 * e - 2.22 * e * e - 4.27 * e * m + 4.61 * e * e * m * m
}

/// The seed's orbits by the rule, its system and its motion as drawn (its close pair, its far star).
pub fn orbits_of(system: &StarSystem, motion: &SystemMotion, seed: u32) -> Orbits {
    let mut random = Stream::new(seed, 2014);
    let planets = &system.planets;
    let n = planets.len();
    let median = if n < 2 { E_ALONE } else { E_MEDIAN.0 * base::sums::pow(n as f64, E_MEDIAN.1) };
    // (What the planets go round, suns: one, or both of a close pair.)
    let host = system.star.mass + motion.pair.as_ref().map_or(0.0, |p| p.second.mass);
    let pair = motion.pair.as_ref().map(|p| (p.second.mass / host.max(1e-9), system.separation));
    let far = motion.far.as_ref().map(|f| (f.star.mass / (host + f.star.mass).max(1e-9), f.distance));
    let gap = |a: f64, b: f64| (b - a).abs() / (a + b).max(1e-12);
    let draws: Vec<[f64; 4]> = (0..=n).map(|_| [random.share(), random.share(), random.share(), random.share()]).collect();
    // (The pair first: as oval as keeps its nearest planet, then that planet kept clear of what it reaches.)
    let pair = pair.map(|(share, apart)| {
        let [u, v, w, x] = draws[n];
        let days = 365.25 * sqrt(apart * apart * apart / host.max(1e-3));
        let inner = planets.first().map_or(f64::INFINITY, |p| p.distance);
        let most = if days < PAIR_ROUND_DAYS { 0.0 } else { most_oval(share, inner / apart.max(1e-12)) };
        (around_both_oval(share, u * most) * apart, laid(u * most, rayleigh(PAIR_TILT * RAD, v), w * TURN, x * TURN))
    });
    let mut drawn: Vec<Lie> = Vec::with_capacity(n);
    for (i, planet) in planets.iter().enumerate() {
        let [u, v, w, x] = draws[i];
        let d = planet.distance;
        let mut most = E_MOST;
        if let Some(inner) = i.checked_sub(1).map(|k| planets[k].distance) {
            most = most.min(GAP_KEPT * gap(inner, d));
        } else if let Some((reach, _)) = pair {
            most = most.min(GAP_KEPT * (1.0 - reach / d).max(0.0));
        }
        if let Some(outer) = planets.get(i + 1).map(|p| p.distance) {
            most = most.min(GAP_KEPT * gap(d, outer));
        } else if let Some((share, apart)) = far {
            most = most.min(GAP_KEPT * (around_one(share) * apart / d - 1.0).max(0.0));
        }
        let e = kept(rayleigh(median, u), most);
        // (As much of its swing out of the plane as of its oval: i ≈ e / 2, radians.)
        let tilt = kept(rayleigh(median / 2.0, v), TILT_MOST);
        drawn.push(laid(e, tilt, w * TURN, x * TURN));
    }
    let pair = pair.map(|(_, lie)| lie);
    let Some(gate) = planets.iter().position(|p| p.gate).map(|k| drawn[k].north()) else {
        return Orbits { planets: drawn.iter().map(|l| Lie { e: l.e, ..Lie::FLAT }).collect(), pair: pair.map(|l| Lie { e: l.e, ..Lie::FLAT }) };
    };
    let flat = |l: Lie| Lie { e: l.e, p: turned(gate, [0.0, 0.0, 1.0], l.p), q: turned(gate, [0.0, 0.0, 1.0], l.q) };
    Orbits { planets: drawn.into_iter().map(flat).collect(), pair: pair.map(flat) }
}
/// Today's: every orbit round and in the gate's world's plane, as the TypeScript laid them.
pub fn flat_orbits(system: &StarSystem) -> Orbits {
    Orbits { planets: vec![Lie::FLAT; system.planets.len()], pair: None }
}
/// The most oval a close pair's orbit may be with its nearest planet so many of their separations out.
fn most_oval(share: f64, out: f64) -> f64 {
    if around_both_oval(share, 0.0) >= out {
        return 0.0;
    }
    let (mut lo, mut hi) = (0.0, PAIR_E_MOST);
    if around_both_oval(share, hi) <= out {
        return hi;
    }
    for _ in 0..40 {
        let mid = (lo + hi) / 2.0;
        if around_both_oval(share, mid) <= out { lo = mid } else { hi = mid }
    }
    lo
}

/// How far ahead of an even pace a body on an orbit this oval is (its true anomaly less its mean, radians), so far round from its nearest point at an
/// even pace (`mean`, radians): Kepler's equation, the body faster near its sun. Exactly 0 on a round one.
pub fn ahead_of_even(mean: f64, e: f64) -> f64 {
    if e <= 0.0 {
        return 0.0;
    }
    let m = mean - TURN * (mean / TURN + 0.5).floor();
    // (Newton's way to its eccentric anomaly, from the far point where it is very oval.)
    let mut big = if e > 0.8 { core::f64::consts::PI.copysign(m) } else { m + e * sin(m) };
    for _ in 0..50 {
        let step = (big - e * sin(big) - m) / (1.0 - e * cos(big));
        big -= step;
        if step.abs() < 1e-15 {
            break;
        }
    }
    let half = big / 2.0;
    2.0 * atan2(sqrt(1.0 + e) * sin(half), sqrt(1.0 - e) * cos(half)) - m
}

/// When along its year a world is nearest its sun, radians of its year from its northern summer's solstice, as it goes round on `lie`'s way
/// with this pole; the climate's, and its calendar's (`Year::round`).
pub fn nearest_season(lie: &Lie, axis: Vec3) -> f64 {
    // (Its summer's solstice: where its sun is most to the north, it then on the far side of it from its pole.)
    let n = lie.north();
    let flat = add3(axis, scale3(n, -dot3(axis, n)));
    if length3(flat) < 1e-12 {
        return 0.0;
    }
    let solstice = atan2(dot3(flat, lie.q), dot3(flat, lie.p)) + TURN / 2.0;
    (-solstice).rem_euclid(TURN)
}
