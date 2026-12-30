//! The bodies of a star system as play meets them (today's `camera/space.ts`): where each is from the planet's middle in its land's frame, its
//! radius, its mass (the Earth's 1), how far its pull holds; the body whose pull holds a place; and going fast between them: at each place a most
//! one may go, by how far every body is, how heavy it is and whether one heads towards it. Pure.
use base::sums::{cbrt, exp, length, log, power};

use crate::ship::V3;

/// Light's speed, m/s.
pub const LIGHT: f64 = 299_792_458.0;
/// Out past so many of the planet's radii from its middle one keeps still among the stars; back in under `FAR_TO`.
pub const FAR_FROM: f64 = 30.0;
pub const FAR_TO: f64 = 29.0;

/// Which body: the page's world, its sun, another sun, the giant it goes round, another planet, one of its own moons, another planet's moon (the
/// planet's place among the planets, then the moon's), one of the giant's other moons.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Which {
    Home,
    Sun,
    Star(u8),
    Giant,
    Planet(u8),
    Moon(u8),
    PlanetMoon(u8, u8),
    GiantMoon(u8),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    Home,
    Sun,
    Star,
    Planet,
    Giant,
    Moon,
}
impl Which {
    pub fn kind(self) -> Kind {
        match self {
            Which::Home => Kind::Home,
            Which::Sun => Kind::Sun,
            Which::Star(_) => Kind::Star,
            Which::Giant => Kind::Giant,
            Which::Planet(_) => Kind::Planet,
            Which::Moon(_) | Which::PlanetMoon(..) | Which::GiantMoon(_) => Kind::Moon,
        }
    }
    /// What a moon goes round.
    pub fn round(self) -> Option<Which> {
        match self {
            Which::Moon(_) => Some(Which::Home),
            Which::PlanetMoon(p, _) => Some(Which::Planet(p)),
            Which::GiantMoon(_) => Some(Which::Giant),
            _ => None,
        }
    }
}
/// A body: where it is (m, from the planet's middle, in its land's frame), its radius (m), its mass (the Earth's 1), how far its pull holds (m:
/// 0 never a frame, infinite the sun's, round all); its place in the system's map, the same whichever world one is by (none: a body that is
/// no world of it).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Body {
    pub key: Which,
    pub id: Option<u32>,
    pub at: V3,
    pub radius: f64,
    pub mass: f64,
    pub sphere: f64,
}
fn minus(a: V3, b: V3) -> V3 {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn sun(bodies: &[Body]) -> Option<&Body> {
    bodies.iter().find(|b| b.key == Which::Sun)
}

/// A moon's own sphere (m): within it its pull holds a ship more than its planet's, Hill's.
pub fn moon_sphere(moon: &Body, bodies: &[Body]) -> f64 {
    let Some(round) = moon.key.round().and_then(|r| bodies.iter().find(|b| b.key == r)) else { return 0.0 };
    length(minus(moon.at, round.at)) * cbrt(moon.mass / (3.0 * round.mass))
}
/// The body whose pull holds a place: the one of the smallest sphere it is in, else the sun.
pub fn frame_of(bodies: &[Body], at: V3) -> Option<&Body> {
    let mut best = sun(bodies)?;
    for b in bodies {
        if b.sphere > 0.0 && b.sphere < best.sphere && length(minus(at, b.at)) < b.sphere {
            best = b;
        }
    }
    Some(best)
}
/// Whether one is out in space (keeping still among the stars): past `FAR_FROM` radii, or past `FAR_TO` if it was already.
pub fn is_far(at: V3, radius: f64, was: bool) -> bool {
    length(at) > (if was { FAR_TO } else { FAR_FROM }) * radius
}
/// How far out one goes: as far again from the sun as the farthest of its bodies, at least an astronomical unit (m).
pub fn reach_of(bodies: &[Body]) -> f64 {
    let Some(sun) = sun(bodies) else { return 1.495_978_707e11 };
    (2.0 * bodies.iter().map(|b| length(minus(b.at, sun.at))).fold(f64::NEG_INFINITY, f64::max)).max(1.495_978_707e11)
}
/// A place kept within its reach of the sun.
pub fn within_reach(bodies: &[Body], at: V3) -> V3 {
    let Some(sun) = sun(bodies) else { return at };
    let off = minus(at, sun.at);
    let (far, reach) = (length(off), reach_of(bodies));
    if far <= reach { at } else { [0, 1, 2].map(|k| sun.at[k] + off[k] * (reach / far)) }
}

// Going fast.
/// At most so fast, out of reach of every body.
pub const CRUISE_TOP: f64 = 2001.0 * LIGHT;
/// Going in, at least so fast (m/s).
pub const CRUISE_LEAST: f64 = 30_000.0;
/// Heading straight at a body, the most it allows takes one to its surface's own distance in so long, s (`ship::Flight::nears`). The web game's is 7:
/// three quarters of the throttle is as calm here as all of it is there (the owner's plan, docs/rust-plan/16-flying-better/05).
pub const WELL_TIME: f64 = 5.0;
/// A heavier body holds one longer, a lighter one less long: its time by its mass over the Earth's to this power, lighter than it, heavier.
/// A star by its mass not at all (the owner, 2026-12-26: "going to a star gets very slow very early"; Elite's, as Canonn measured it: docs/rust-plan/16-flying-better/01).
pub const MASS_HOLD: [f64; 2] = [1.0 / 6.0, 1.0 / 12.0];
/// Farther from a star than some 76 light-seconds the most grows less and less than how far it is, as Elite's: c, then light-seconds.
const OPEN: [f64; 3] = [351.5, 16_826.0, 1.04];
/// Heading away from a body it allows so many times what it does heading at it.
pub const AWAY: f64 = 5.0;
/// A body's edge, so many of its radii from its middle; a star's.
pub const EDGE: f64 = 3.0;
pub const STAR_EDGE: f64 = 2.0;
/// Its speed grows by so much of itself a second; above the most, it falls to it in about `FALL` s.
pub const GROW: f64 = 2.0;
/// The same by a body's ground, s (`drive::grows_in`).
pub const GROW_NEAR: f64 = 4.5;
pub const FALL: f64 = 1.0;
/// Growing, it comes to what is asked in about so long at the last, s; asked for less, it sheds so much of itself a second at the most.
pub const COMES: f64 = 0.7;
pub const SHEDS: f64 = 0.5;

/// How far out from its middle a body's edge is (m); the body whose edge a place is within, if any.
pub fn edge_of(b: &Body) -> f64 {
    b.radius * if is_star(b) { STAR_EDGE } else { EDGE }
}
pub fn within_edge(bodies: &[Body], at: V3) -> Option<&Body> {
    bodies.iter().find(|b| length(minus(at, b.at)) < edge_of(b))
}
/// A body's time by its mass over the Earth's: heavier, longer.
pub fn held_for(b: &Body) -> f64 {
    if is_star(b) { 1.0 } else { power(b.mass.max(1e-6), MASS_HOLD[usize::from(b.mass > 1.0)]) }
}
fn is_star(b: &Body) -> bool {
    matches!(b.key.kind(), Kind::Sun | Kind::Star)
}
/// How far a body counts as being, so far over its surface, m.
fn counts(b: &Body, over: f64) -> f64 {
    if is_star(b) { over.min(WELL_TIME * LIGHT * OPEN[0] * log(over / LIGHT / OPEN[1] + OPEN[2])) } else { over }
}
/// What one body allows at a place, heading `ahead` (a unit long), m/s; `nears`: how long straight at it takes, s (`WELL_TIME`).
pub fn allowed_by(b: &Body, at: V3, ahead: V3, nears: f64) -> f64 {
    allowed_in(b, at, ahead, nears * held_for(b))
}
/// The same, its mass counted already (`time`: how long straight at it takes, s).
pub fn allowed_in(b: &Body, at: V3, ahead: V3, time: f64) -> f64 {
    let to = minus(b.at, at);
    let far = length(to);
    let heading = if far > 0.0 { dot(to, ahead) / far } else { 1.0 };
    ((1.0 + ((AWAY - 1.0) * (1.0 - heading)) / 2.0) * counts(b, (far - b.radius).max(0.0))) / time
}
/// The most one may go at a place, heading `ahead`, m/s, and the body that holds it there (none: open space).
pub fn most_at(bodies: &[Body], at: V3, ahead: V3, nears: f64) -> (f64, Option<&Body>) {
    let (mut most, mut by) = (CRUISE_TOP, None);
    for b in bodies {
        let allows = allowed_by(b, at, ahead, nears);
        if allows < most {
            (most, by) = (allows, Some(b));
        }
    }
    (most, by)
}
/// A speed a beat later (`dt` s): growing towards `to`, at least `CRUISE_LEAST` a second's worth; falling to it if over it.
pub fn cruised(speed: f64, to: f64, dt: f64) -> f64 {
    if speed <= to { to.min(speed + CRUISE_LEAST.max(speed / GROW) * dt) } else { to + (speed - to) * exp(-dt / FALL) }
}
