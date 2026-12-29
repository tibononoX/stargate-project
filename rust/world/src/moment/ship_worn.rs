//! What a ship bears of the places it stood in: the gate's own film, moss, dust, rime and snow (`gate_worn::lain`), but laid on it in time and gone from it in time,
//! each in its own. The owner, 2026-12-29: docs/rust-plan/22-how-plants-look/12-the-ships-wear.md.
use rules::light::V3;

use super::gate_worn::Lain;

/// Seconds from none to all of a thing laid on it; from all to none, where nothing hastens that: twelve hours at the most (the owner, 2026-12-29).
struct Pace {
    lays: f64,
    goes: f64,
}
const HOUR: f64 = 3600.0;
const FILM: Pace = Pace { lays: 6.0 * HOUR, goes: 9.0 * HOUR };
const MOSS: Pace = Pace { lays: 12.0 * HOUR, goes: 12.0 * HOUR };
const DUST: Pace = Pace { lays: 3.0 * HOUR, goes: 6.0 * HOUR };
const RIME: Pace = Pace { lays: HOUR, goes: 3.0 * HOUR };
const SNOW: Pace = Pace { lays: 0.75 * HOUR, goes: 4.0 * HOUR };
/// How many times sooner: ice, each °C over freezing; dust in the hardest rain; all but what grows, in the wind of its flight at the most, half of that at so many m/s; under water;
/// how many times faster a dust storm lays its own.
const MELTS: f64 = 1.5;
const WASHED: f64 = 11.0;
const BLOWN: f64 = 6.0;
const BLOWN_AT: f64 = 120.0;
const SUNK: f64 = 360.0;
const STORM: f64 = 9.0;

/// What there is round it, that hastens all this.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Round {
    /// °C.
    pub warmth: f64,
    /// Its rain and its blown dust, 0 to 1.
    pub rain: f64,
    pub storm: f64,
    /// How fast it goes through the air, m/s.
    pub speed: f64,
    pub sunk: bool,
}

/// What it bears `s` seconds on, where its place lays `laid` on it (nothing, as it flies).
pub fn goes_on(on: &Lain, laid: &Lain, by: &Round, s: f64) -> Lain {
    let wind = 1.0 + BLOWN * by.speed / (by.speed + BLOWN_AT);
    let melts = (1.0 + MELTS * by.warmth.max(0.0)) * wind * if by.sunk { SUNK } else { 1.0 };
    let washed = (1.0 + WASHED * by.rain) * wind * if by.sunk { SUNK } else { 1.0 };
    // (Nothing falls on it under water.)
    let to = |v: f64| if by.sunk { 0.0 } else { v };
    let one = |now: f64, to: f64, p: &Pace, [lays, goes]: [f64; 2]| if to > now { (now + s * lays / p.lays).min(to) } else { (now - s * goes / p.goes).max(to) };
    // (What is laid now is of the colour of what is there now, over what was.)
    let tint = |was: V3, new: V3, now: f64, to: f64, share: f64| match (to > 0.0, now > 0.0) {
        (false, _) => was,
        (true, false) => new,
        _ => core::array::from_fn(|k| was[k] + (new[k] - was[k]) * share.min(1.0)),
    };
    let storm = 1.0 + STORM * by.storm;
    let dusty = to(laid.dusty);
    Lain {
        film: tint(on.film, laid.film, on.filmed, laid.filmed, s / FILM.lays),
        filmed: one(on.filmed, laid.filmed, &FILM, [1.0; 2]),
        moss: tint(on.moss, laid.moss, on.mossy, laid.mossy, s / MOSS.lays),
        mossy: one(on.mossy, laid.mossy, &MOSS, [1.0; 2]),
        dust: tint(on.dust, laid.dust, on.dusty, dusty, s * storm / DUST.lays),
        dusty: one(on.dusty, dusty, &DUST, [storm, washed]),
        snow: one(on.snow, to(laid.snow), &SNOW, [1.0, melts]),
        rime: one(on.rime, to(laid.rime), &RIME, [1.0, melts]),
    }
}

const BARE: Lain = Lain { film: [0.0; 3], filmed: 0.0, moss: [0.0; 3], mossy: 0.0, dust: [0.0; 3], dusty: 0.0, snow: 0.0, rime: 0.0 };
/// As a viewer shows one: by these places, all they lay on it.
pub const SHOWN: [(&str, Lain); 6] = [
    ("Nothing", BARE),
    ("A sand sea", Lain { dust: [0.8, 0.64, 0.43], dusty: 1.0, ..BARE }),
    ("Red badlands", Lain { dust: [0.62, 0.36, 0.24], dusty: 0.75, ..BARE }),
    ("A jungle", Lain { film: [0.27, 0.35, 0.15], filmed: 0.5, moss: [0.25, 0.36, 0.13], mossy: 1.0, ..BARE }),
    ("An ice sheet", Lain { snow: 1.0, rime: 1.0, ..BARE }),
    ("A frosty night", Lain { rime: 0.7, ..BARE }),
];
/// So much of one of them, 0 to 1.
pub fn shown(which: usize, much: f64) -> Lain {
    let l = SHOWN[which.min(SHOWN.len() - 1)].1;
    Lain { filmed: l.filmed * much, mossy: l.mossy * much, dusty: l.dusty * much, snow: l.snow * much, rime: l.rime * much, ..l }
}

#[cfg(test)]
mod tests {
    use super::*;

    const SAND: Lain = SHOWN[1].1;
    const JUNGLE: Lain = SHOWN[3].1;
    const ICE: Lain = SHOWN[4].1;
    const COLD: Round = Round { warmth: -20.0, rain: 0.0, storm: 0.0, speed: 0.0, sunk: false };
    fn much(l: &Lain) -> f64 {
        [l.filmed, l.mossy, l.dusty, l.snow, l.rime].into_iter().fold(0.0, f64::max)
    }
    /// Nothing outlasts twelve hours away from what laid it, and none is gone in the first; ice melts in minutes where it is warm, and stays for hours where it is not.
    #[test]
    fn all_is_gone_in_twelve_hours() {
        for l in [SAND, JUNGLE, ICE] {
            assert_eq!(much(&goes_on(&l, &BARE, &COLD, 12.0 * HOUR)), 0.0);
            assert!(much(&goes_on(&l, &BARE, &COLD, HOUR)) > 0.7);
        }
        let warm = Round { warmth: 20.0, ..COLD };
        assert!(much(&goes_on(&ICE, &BARE, &warm, 600.0)) == 0.0 && goes_on(&ICE, &BARE, &COLD, 600.0).snow > 0.9);
        let (rain, flown) = (Round { rain: 1.0, ..COLD }, Round { speed: 400.0, ..COLD });
        let left = |by| goes_on(&SAND, &BARE, by, 0.25 * HOUR).dusty;
        assert!(left(&rain) < left(&flown) && left(&flown) < left(&COLD) && left(&Round { sunk: true, ..COLD }) == 0.0);
    }
    /// A sandy ship on an ice world: its sand still on it as the first snow lies, then snow alone; the same by one step or by many. Never more than its place lays.
    #[test]
    fn a_place_lays_its_own_over_what_was() {
        let half = goes_on(&SAND, &ICE, &COLD, 0.375 * HOUR);
        assert!(half.dusty > 0.85 && (half.snow - 0.5).abs() < 1e-9 && half.dust == SAND.dust, "{half:?}");
        let (mut slow, whole) = (SAND, goes_on(&SAND, &ICE, &COLD, 7.0 * HOUR));
        for _ in 0..7 * 360 {
            slow = goes_on(&slow, &ICE, &COLD, 10.0);
        }
        assert!(whole.dusty == 0.0 && whole.snow == 1.0 && whole.rime == 1.0 && slow.dusty == 0.0 && slow.snow == 1.0);
        // (Dust of another colour comes over the old, and is all of it in the end.)
        let red = goes_on(&SAND, &SHOWN[2].1, &COLD, HOUR);
        assert!(red.dust[1] < SAND.dust[1] && red.dust[1] > SHOWN[2].1.dust[1] && goes_on(&SAND, &SHOWN[2].1, &COLD, 6.0 * HOUR).dust == SHOWN[2].1.dust);
        // (Under water neither dust nor snow is laid; what is green stays.)
        let sunk = goes_on(&JUNGLE, &ICE, &Round { sunk: true, ..COLD }, 60.0);
        assert!(sunk.snow == 0.0 && sunk.mossy > 0.9);
    }
}
