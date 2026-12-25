//! The small rains of a sun, that no flare begins: over its restless ground gas gathers high in its loops, cools and falls back, here and there, hour after hour. As many as
//! it is active, all round it, each by a clock of its own; drawn from close alone (draw/shaders/close.wgsl). The great one after a storm's flare is `Flares::rained`.
use base::stream::Stream;
use base::sums::{cos, log, mix, sin};

use crate::ephemeris::EARTH_PACE;
use crate::face::by_id;
use crate::stars::{Star, StellarKind};
use crate::{HOUR, TURN, clamp};

/// How many places of a sun may have one, at once.
pub const SHOWERS: usize = 8;
/// How long one lasts, hours of life: it gathers for the first of them and thins over the last ones.
pub const SHOWER_LASTS: f64 = 6.0;
/// How long a place is about one, the wait after it with it, hours of life: between these.
const ROUND: [f64; 2] = [6.5, 10.0];
/// The warmest star that boils, whose gas its ground twists: over it there are none.
const UNDER: f64 = 6700.0;
/// How high they stand, in the star's radii: the least, and the greatest on the most active.
const HIGH: [f64; 2] = [0.045, 0.19];
/// Their numbers: a stream of their own.
const NUMBERS: u32 = 2033;

/// One of them.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shower {
    /// The way to where it stands, by its star's own axes, as `Spot::way`.
    pub way: [f64; 3],
    /// Which way its loops lie there, radians.
    pub lies: f64,
    /// How high they are, in the star's radii.
    pub high: f64,
    /// Since it began, hours of life: up to `SHOWER_LASTS`.
    pub hours: f64,
}

/// Those a star has at `now`, ms, and how many. None on a star too hot to boil, on a swollen one, on a dead one.
pub fn showers_on(star: &Star, seed: u32, now: f64, out: &mut [Shower; SHOWERS]) -> usize {
    if star.kind != StellarKind::Main || star.temperature >= UNDER {
        return 0;
    }
    let active = clamp(log(1.0 + star.activity) / log(20.0), 0.0, 1.0);
    let own = Stream::new(seed, NUMBERS).whole() ^ by_id(star).wrapping_mul(2_654_435_761);
    let mut n = 0;
    for place in 0..SHOWERS as u32 {
        let mut clock = Stream::new(own.wrapping_add(place.wrapping_mul(40_503)), NUMBERS);
        let round = clock.between(ROUND[0], ROUND[1]);
        let turns = now * EARTH_PACE / (HOUR * round) + clock.share();
        let hours = (turns - turns.floor()) * round;
        let mut its = Stream::new(clock.whole() ^ (turns.floor() as i64 as u32).wrapping_mul(668_265_263), NUMBERS + 1);
        if hours >= SHOWER_LASTS || its.share() > mix(0.5, 1.0, active) {
            continue;
        }
        let (about, north) = (its.between(0.0, TURN), its.between(0.08, 0.62) * if its.share() < 0.5 { -1.0 } else { 1.0 });
        let flat = (1.0 - north * north).sqrt();
        let great = its.share() * its.share();
        out[n] = Shower { way: [flat * cos(about), flat * sin(about), north], lies: its.between(-1.5, 1.5), high: mix(HIGH[0], HIGH[1] * mix(0.6, 1.0, active), great), hours };
        n += 1;
    }
    n
}
