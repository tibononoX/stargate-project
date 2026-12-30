//! The small rains of a sun, that no flare begins: over its restless ground gas gathers high in its loops, cools and falls back, here and there, hour after hour. As many as
//! it is active, all round it, each by a clock of its own, by life's hours, a minute of play each, and of a kind of its own (`KINDS`), as they are on the Sun: arches, long rows, wide ones that go far round it, a few tall
//! strands, dense knots. Drawn from close alone (draw/shaders/close.wgsl). The great one after a storm's flare is `Flares::rained`.
use base::stream::Stream;
use base::sums::{cos, log, mix, sin};

use crate::face::by_id;
use crate::stars::{Star, StellarKind};
use crate::ephemeris::EARTH_PACE;
use crate::face::QUICKER;
use crate::{HOUR, TURN, clamp, weighted};

/// How many places of a sun may have one, at once.
pub const SHOWERS: usize = 10;
/// How long one lasts, hours of life: it gathers for the first of them and thins over the last ones.
pub const SHOWER_LASTS: f64 = 6.0;
/// How long a place is about one, the wait after it with it, hours of life: between these.
const ROUND: [f64; 2] = [6.5, 10.0];
/// The warmest star that boils, whose gas its ground twists: over it there are none.
const UNDER: f64 = 6700.0;
/// Their numbers: a stream of their own.
const NUMBERS: u32 = 2033;

/// A kind of them: how often it is met; between which two each of its numbers is, those of `Shower`.
struct Kind {
    often: f64,
    high: [f64; 2],
    shape: [[f64; 2]; 4],
    made: [[f64; 2]; 4],
}
const KINDS: [Kind; 5] = [
    // Arches, one behind another, as a small flare's.
    Kind { often: 0.27, high: [0.06, 0.19], shape: [[0.9, 1.3], [0.7, 1.5], [12.0, 20.0], [1.3, 2.2]], made: [[1.3, 1.7], [0.7, 1.0], [0.6, 1.2], [0.8, 1.4]] },
    // A long row of them, like a gallery.
    Kind { often: 0.17, high: [0.06, 0.13], shape: [[0.8, 1.4], [3.0, 5.5], [18.0, 24.0], [1.4, 2.4]], made: [[1.2, 1.6], [0.6, 1.0], [0.3, 0.7], [0.7, 1.2]] },
    // Wide and low, their feet far apart round the star.
    Kind { often: 0.26, high: [0.06, 0.16], shape: [[4.0, 7.5], [0.8, 1.8], [9.0, 16.0], [1.8, 3.0]], made: [[1.2, 1.7], [0.8, 1.0], [0.15, 0.35], [0.9, 1.5]] },
    // A few strands, tall and thin.
    Kind { often: 0.15, high: [0.14, 0.26], shape: [[1.4, 3.0], [0.4, 0.9], [4.0, 8.0], [0.9, 1.7]], made: [[0.8, 1.2], [0.8, 1.0], [0.3, 0.8], [0.5, 1.0]] },
    // A knot, thick with gas.
    Kind { often: 0.15, high: [0.05, 0.11], shape: [[0.9, 1.5], [0.5, 1.0], [18.0, 24.0], [2.4, 3.6]], made: [[1.8, 2.4], [0.8, 1.0], [1.0, 1.6], [1.5, 2.0]] },
];
/// How far apart the feet of the widest are, in the star's radii.
const WIDEST: f64 = 0.85;
/// One in so many rains low down alone, near its feet: how much of it is lit then.
const LOW: (f64, [f64; 2]) = (0.22, [0.3, 0.5]);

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
    /// How wide its loops are and how long their row is, beside their height; how many there are; how thick each, a great flare's 1.
    pub shape: [f64; 4],
    /// How bright, a great flare's 1; how much of each is lit, from its feet up; how askew they stand to one another; how much falls gathered.
    pub made: [f64; 4],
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
        let turns = now * EARTH_PACE * QUICKER / (HOUR * round) + clock.share();
        let hours = (turns - turns.floor()) * round;
        let mut its = Stream::new(clock.whole() ^ (turns.floor() as i64 as u32).wrapping_mul(668_265_263), NUMBERS + 1);
        if hours >= SHOWER_LASTS || its.share() > mix(0.5, 1.0, active) {
            continue;
        }
        let (about, north) = (its.between(0.0, TURN), its.between(0.08, 0.62) * if its.share() < 0.5 { -1.0 } else { 1.0 });
        let flat = (1.0 - north * north).sqrt();
        let lies = its.between(-1.5, 1.5);
        let Some(kind) = weighted(&KINDS.each_ref().map(|k| (k, k.often)), its.share()) else { continue };
        let high = its.between(kind.high[0], kind.high[1]) * mix(0.75, 1.0, active);
        let mut shape = kind.shape.map(|[from, to]| its.between(from, to));
        let mut made = kind.made.map(|[from, to]| its.between(from, to));
        (shape[0], shape[2]) = (shape[0].min(WIDEST / high), shape[2].round());
        if its.share() < LOW.0 {
            made[1] = its.between(LOW.1[0], LOW.1[1]);
        }
        out[n] = Shower { way: [flat * cos(about), flat * sin(about), north], lies, high, hours, shape, made };
        n += 1;
    }
    n
}
