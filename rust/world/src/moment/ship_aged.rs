//! The marks a ship keeps for good: its paint faded, its edges rubbed bare, the stains water left, the scratches of what it struck. They only ever grow, each more slowly the more of it there is.
//! The owner, 2026-12-29: "ships carry marks of their time", "start on marks that never fully go": docs/rust-plan/22-how-plants-look/12-the-ships-wear.md.
use base::sums::exp;

use super::gate_worn::Lain;
use super::ship_worn::Round;

/// How much of each, 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Aged {
    pub faded: f64,
    pub rubbed: f64,
    pub stained: f64,
    pub scratched: f64,
}
/// As a viewer shows one.
pub const AGES: [(&str, Aged); 4] = [
    ("As built", Aged { faded: 0.0, rubbed: 0.0, stained: 0.0, scratched: 0.0 }),
    ("Some years", Aged { faded: 0.35, rubbed: 0.35, stained: 0.35, scratched: 0.35 }),
    ("Many years", Aged { faded: 0.7, rubbed: 0.7, stained: 0.7, scratched: 0.7 }),
    ("A wreck's", Aged { faded: 1.0, rubbed: 1.0, stained: 1.0, scratched: 1.0 }),
];
/// In so long two thirds of what is left of it comes, s: faded and rubbed as it flies, at full speed in clean air; faded as it stands; rubbed where sand lies all over it, stained where it is
/// all green or in the hardest rain.
const HOUR: f64 = 3600.0;
const DAY: f64 = 24.0 * HOUR;
const FLIES: [f64; 2] = [80.0 * HOUR, 40.0 * HOUR];
const STANDS: f64 = 60.0 * DAY;
const SANDED: f64 = 30.0 * DAY;
const GREEN: f64 = 30.0 * DAY;
const RAINED: f64 = 10.0 * DAY;
/// Half as much as at full speed, at so many m/s; how many times faster with sand on it, and in a dust storm.
const HALF_AT: f64 = 150.0;
const GRITTY: f64 = 3.0;
const STORM: f64 = 9.0;
/// A blow slower than this leaves nothing, m/s; one so much faster leaves all, and none more than so much of what is left.
pub const SOFT: f64 = 3.0;
const HARD: f64 = 60.0;
const MOST: f64 = 0.35;

impl Aged {
    /// One seen for the first time has flown before: a little of each, its own by `seed`, more of what its place does.
    pub fn first(seed: u32, laid: &Lain) -> Aged {
        let share = |k: u32| {
            let mut h = seed.wrapping_add(k.wrapping_mul(0x9E37_79B9));
            for _ in 0..2 {
                h = (h ^ (h >> 16)).wrapping_mul(0x045D_9F3B);
            }
            f64::from((h ^ (h >> 16)) % 1000) / 1000.0
        };
        let green = laid.filmed.max(laid.mossy);
        let scratched = share(4);
        Aged {
            faded: 0.06 + 0.2 * share(1) + 0.14 * laid.dusty,
            rubbed: 0.05 + 0.2 * share(2) + 0.2 * laid.dusty,
            stained: 0.04 + 0.16 * share(3) + 0.25 * green + 0.08 * laid.snow,
            scratched: 0.03 + 0.3 * scratched * scratched,
        }
    }
    /// `s` seconds on, bearing `on`.
    pub fn goes_on(&self, on: &Lain, by: &Round, s: f64) -> Aged {
        let flies = by.speed / (by.speed + HALF_AT);
        let grit = 1.0 + GRITTY * on.dusty + STORM * by.storm;
        let more = |now: f64, rate: f64| 1.0 - (1.0 - now) * exp(-rate * s);
        Aged {
            faded: more(self.faded, flies / FLIES[0] + 1.0 / STANDS),
            rubbed: more(self.rubbed, flies * grit / FLIES[1] + on.dusty / SANDED),
            stained: more(self.stained, on.filmed.max(on.mossy) / GREEN + by.rain / RAINED),
            scratched: self.scratched,
        }
    }
    /// Struck so hard, all told, m/s over `SOFT`.
    pub fn struck(&self, by: f64) -> Aged {
        Aged { scratched: self.scratched + (1.0 - self.scratched) * (by / HARD).clamp(0.0, MOST), ..*self }
    }
    pub fn numbers(&self) -> [f64; 4] {
        [self.faded, self.rubbed, self.stained, self.scratched]
    }
}

#[cfg(test)]
mod tests {
    use super::super::ship_worn::shown;
    use super::*;

    /// Whatever it goes through none of it ever goes, nor is there more than all; the same by one step or by many.
    #[test]
    fn what_a_ship_keeps_only_grows() {
        let sand = shown(1, 1.0);
        let flight = Round { warmth: 10.0, rain: 0.2, storm: 0.1, speed: 300.0, sunk: false };
        let new = Aged::first(3000, &sand);
        let (mut slow, whole) = (new, new.goes_on(&sand, &flight, 10.0 * HOUR));
        for _ in 0..1000 {
            let next = slow.goes_on(&sand, &flight, 0.01 * HOUR);
            assert!(next.numbers().iter().zip(slow.numbers()).all(|(a, b)| *a >= b && *a <= 1.0));
            slow = next;
        }
        assert!(slow.numbers().iter().zip(whole.numbers()).all(|(a, b)| (a - b).abs() < 1e-9));
        assert!(whole.rubbed > new.rubbed + 0.15 && new.goes_on(&sand, &Round::default(), 3650.0 * DAY).rubbed <= 1.0);
        // (Clean, on the ground, an hour does next to nothing.)
        let rests = new.goes_on(&Lain::default(), &Round::default(), HOUR);
        assert!(rests.numbers().iter().zip(new.numbers()).all(|(a, b)| a - b < 1e-3));
        let hit = new.struck(20.0);
        assert!(hit.scratched > new.scratched + 0.1 && hit.struck(1e9).scratched < 1.0 && new.struck(0.0) == new);
    }
    /// No two begin alike; all begin with little.
    #[test]
    fn each_ship_begins_with_its_own_marks() {
        let bare = Lain::default();
        let all: Vec<[f64; 4]> = (0..200).map(|k| Aged::first(k, &bare).numbers()).collect();
        assert!(all.iter().flatten().all(|v| (0.03..0.35).contains(v)));
        assert!((0..4).all(|k| all.iter().any(|a| a[k] < 0.1) && all.iter().any(|a| a[k] > 0.18)));
        assert!((1..200).all(|k| all[k] != all[k - 1]));
        assert!(Aged::first(7, &shown(1, 1.0)).rubbed > Aged::first(7, &bare).rubbed + 0.15);
    }
}
