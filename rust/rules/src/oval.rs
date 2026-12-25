//! Hot stars that spin fast are oval, their poles the hotter and the brighter: how much, by the star's warmth and a share of its own. The rule, the measured
//! stars it is held to, what a player meets of it: docs/rust-plan/19-the-suns/05-flares-and-ovals.md; the science: docs/render-tricks/09-what-a-sun-looks-like.md, 17.9.
use base::stream::Stream;
use base::sums::{exp, log, mix, pow, sqrt};

use crate::clamp;
use crate::face::by_id;
use crate::light::star_light::surface;
use crate::stars::{Star, StellarKind};
use crate::system::StarSystem;

/// A star's oval: its radii, its waist's and its pole's, its own round one = 1; how warm each, K.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Oval {
    pub waist: f64,
    pub pole: f64,
    pub waist_k: f64,
    pub pole_k: f64,
    /// How its warmth goes from one to the other (`Oval::warmth`).
    power: f64,
}

/// Its waist's speed over the one that would tear it, by the star's warmth and its share: straight lines between the shares (`SHARES`), by the logarithm of
/// the warmth between the rows; the last row's held.
const SPEEDS: [(f64, [f64; 8]); 9] = [
    (6450.0, [0.02; 8]),
    (6650.0, [0.03, 0.10, 0.15, 0.23, 0.32, 0.41, 0.55, 0.62]),
    (7200.0, [0.03, 0.16, 0.30, 0.43, 0.54, 0.65, 0.82, 0.90]),
    (7800.0, [0.06, 0.28, 0.39, 0.50, 0.61, 0.72, 0.88, 0.95]),
    (9700.0, [0.03, 0.12, 0.25, 0.48, 0.65, 0.79, 0.93, 0.95]),
    (12_300.0, [0.04, 0.17, 0.39, 0.57, 0.73, 0.85, 0.94, 0.96]),
    (17_000.0, [0.03, 0.11, 0.26, 0.47, 0.64, 0.78, 0.91, 0.95]),
    (24_000.0, [0.02, 0.08, 0.17, 0.32, 0.48, 0.68, 0.86, 0.92]),
    (33_000.0, [0.02, 0.07, 0.13, 0.21, 0.33, 0.50, 0.80, 0.90]),
];
const SHARES: [f64; 8] = [0.0, 0.1, 0.25, 0.5, 0.75, 0.9, 0.99, 1.0];
/// Two suns that go round each other in less, days, are held round by their tides.
const HELD_ROUND: f64 = 10.0;
/// Under so much wider than tall, it is round.
const ROUND: f64 = 0.01;
/// The numbers of the ovals: a stream of their own.
const SPINS: u32 = 2033;

fn speed(kelvin: f64, share: f64) -> f64 {
    let k = SHARES.iter().position(|s| share < *s).unwrap_or(SHARES.len() - 1).max(1);
    let across = clamp((share - SHARES[k - 1]) / (SHARES[k] - SHARES[k - 1]), 0.0, 1.0);
    let of = |row: &[f64; 8]| mix(row[k - 1], row[k], across);
    let last = SPEEDS.len() - 1;
    let r = SPEEDS.iter().position(|(t, _)| kelvin < *t).unwrap_or(last).clamp(1, last);
    let ((from, a), (to, b)) = (&SPEEDS[r - 1], &SPEEDS[r]);
    mix(of(a), of(b), clamp(log(kelvin / from) / log(to / from), 0.0, 1.0))
}

impl Oval {
    /// Of a star so warm, by its share `u`. None: it is round.
    pub fn of_share(kelvin: f64, u: f64) -> Option<Oval> {
        if kelvin <= SPEEDS[0].0 {
            return None;
        }
        let x = speed(kelvin, u);
        let e = x * x / (3.0 - x * x);
        if e < ROUND {
            return None;
        }
        let waist = 1.0 + e / 3.0 + 0.18 * e * e * e;
        let pole = waist / (1.0 + e);
        Some(Oval {
            waist,
            pole,
            pole_k: kelvin / sqrt(pole) * exp(e / (3.0 * (1.0 + e) * (1.0 + e) * (1.0 + e))),
            waist_k: kelvin / sqrt(waist) * pow(1.0 - 2.0 * e, 1.0 / 12.0),
            power: 1.0 - 1.8 * e + e * e,
        })
    }
    /// How much wider than tall.
    pub fn wider(&self) -> f64 {
        self.waist / self.pole - 1.0
    }
    /// How far from its waist to its pole its warmth is, 0 to 1, where the way out of its middle has this cosine to its pole; and the warmth, K.
    pub fn warmth(&self, z: f64) -> f64 {
        mix(self.waist_k, self.pole_k, pow(z * z, self.power))
    }
    /// The same to draw by: the power of z that takes it from one to the other.
    pub fn power(&self) -> f64 {
        2.0 * self.power
    }
    /// How bright its waist and its pole are to an eye, a round star's of its warmth = 1.
    pub fn bright(&self, kelvin: f64) -> [f64; 2] {
        [self.waist_k, self.pole_k].map(|k| surface(k) / surface(kelvin))
    }
}

/// How long two stars so far apart take to go round each other, days: AU, Suns.
fn round_in(separation: f64, masses: f64) -> f64 {
    365.25 * sqrt(separation * separation * separation / masses.max(1e-9))
}
/// A star's oval, by its id: none on a star that is round, by its kind, its warmth, or held so by a mate near it.
pub fn oval_of(system: &StarSystem, star: &Star, seed: u32) -> Option<Oval> {
    if star.kind != StellarKind::Main {
        return None;
    }
    let pair = system.stars.get(..2).filter(|p| system.layout.paired() && p.iter().any(|s| s.id == star.id));
    if pair.is_some_and(|p| round_in(system.separation, p[0].mass + p[1].mass) < HELD_ROUND) {
        return None;
    }
    // (Mixed twice, as the small flares' own: or the stars of one system would have each other's.)
    let u = Stream::new(Stream::new(seed, SPINS).whole() ^ by_id(star), SPINS).share();
    Oval::of_share(star.temperature, u)
}
