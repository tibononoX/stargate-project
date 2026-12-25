//! A dead star's own movement, as it is shown: a neutron star's two beams sweep round with it, a magnetar's field flashes now and then. Told the same to the star map and
//! to what is seen from close (docs/rust-plan/19-the-suns/06-from-close.md, step 5d; draw/shaders/dead.wgsl).
use base::stream::Stream;
use base::sums::{cos, exp, log, pow, sin, smooth};

use crate::TURN;
use crate::bodies::equator;
use crate::face::by_id;
use crate::stars::{Star, StellarKind};
use crate::vec3::{Vec3, add3, dot3, scale3};

/// How far its beams lean from what it turns round, radians.
pub const LEAN: f64 = 0.5;
/// The fastest and the slowest a pulsar truly turns, s; how long one turn is shown to take, s: slowed, for a true one is a blur, and shorter would tire the eye.
const TURNS: [f64; 2] = [0.0016, 0.03];
const SHOWN: [f64; 2] = [2.4, 9.0];
/// A magnetar flashes once at the most in so long, ms: how likely; how long it takes to rise, how fast it dims, how long it is seen at all, s.
const SLOT: f64 = 50_000.0;
const FLASHES: f64 = 0.7;
const RISES: f64 = 0.7;
const DIMS: f64 = 3.2;
pub const FLASH_SEEN: f64 = 16.0;
const STREAM: u32 = 2034;

/// How long one turn of it is shown to take, s: a pulsar's slowed, the fastest still the fastest; a magnetar's its own. None on a star that has no beams.
pub fn turns_in(star: &Star) -> Option<f64> {
    let spin = star.spin.filter(|_| matches!(star.kind, StellarKind::Pulsar | StellarKind::Magnetar))?;
    let shown = if star.kind == StellarKind::Pulsar { SHOWN[0] * pow(spin / TURNS[0], log(SHOWN[1] / SHOWN[0]) / log(TURNS[1] / TURNS[0])) } else { spin };
    Some(shown.clamp(SHOWN[0], SHOWN[1]))
}
/// The way one of its two beams goes, so many turns on, by what it turns round; the other goes the other way.
pub fn beam(axis: Vec3, turns: f64) -> Vec3 {
    let (p, q) = equator(axis);
    let a = TURN * (turns - turns.floor());
    add3(scale3(axis, cos(LEAN)), scale3(add3(scale3(p, cos(a)), scale3(q, sin(a))), sin(LEAN)))
}
/// How much a beam looks at an eye, 0 to 1, softly: `to`, the way from the star to it. Seen from over its waist it is some half of that as one goes by.
pub fn looks_at(beam: Vec3, to: Vec3) -> f64 {
    smooth(0.15, 1.0, dot3(beam, to).abs())
}

/// A magnetar's flash: how long since it began, s; how strong, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Flash {
    pub since: f64,
    pub strong: f64,
}
impl Flash {
    /// How bright it is now, its height 1 for the strongest: it rises softly and dims slowly.
    pub fn now(&self) -> f64 {
        self.strong * smooth(0.0, RISES, self.since) * exp(-(self.since - RISES).max(0.0) / DIMS) * smooth(FLASH_SEEN, 0.6 * FLASH_SEEN, self.since)
    }
}
/// The one it has at `now`, ms of life: once in a minute or so, by its own clock.
pub fn flash(star: &Star, seed: u32, now: f64) -> Option<Flash> {
    if star.kind != StellarKind::Magnetar {
        return None;
    }
    let slot = (now / SLOT).floor();
    let mut random = Stream::new(Stream::new(seed, STREAM).whole() ^ by_id(star) ^ (slot as i64 as u32).wrapping_mul(40503), STREAM);
    let (there, from, strong) = (random.share() < FLASHES, random.share(), 0.4 + 0.6 * random.share());
    // (Over before its slot is.)
    let since = (now - slot * SLOT) / 1000.0 - from * (SLOT / 1000.0 - FLASH_SEEN);
    (there && (0.0..FLASH_SEEN).contains(&since)).then_some(Flash { since, strong })
}
