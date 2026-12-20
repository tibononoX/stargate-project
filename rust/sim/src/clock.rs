//! The worlds' clock (today's `camera/dayClock.ts`): the moment a world shows runs on by itself, and everything in its sky follows from that one
//! moment. Live it goes as life does (the owner, 2026-12-17: 1x is real life, a day on Earth a real day, every other world's in proportion): every
//! player's same moment, worked out from the real date. The rules' own clock (the 2D game's) runs its worlds `EARTH_PACE` times as fast: a moment
//! here is one of that clock's, gone through so many times slower. Held, it stays where it was put; faster, a day never passes in under `DAY_LEAST`.
use rules::ephemeris::{EARTH_PACE, solar_time};

/// The moment shown: `from` (the rules' clock, ms) when the real clock read `start`, going on `speed` ms of the rules' clock a ms (0: held; `REAL`:
/// as life does); `asked`: the pace picked, times real life.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct DayClock {
    pub from: f64,
    pub start: f64,
    pub speed: f64,
    pub asked: f64,
}
/// As life goes, in the rules' clock's time: an Earth's day in a day.
pub const REAL: f64 = 1.0 / EARTH_PACE;
/// The paces offered, times real life: held, real, faster (60: the 2D game's).
pub const PACES: [f64; 5] = [0.0, 1.0, 10.0, 60.0, 300.0];
/// The shortest a day may look at a faster pace, ms: light and dark never swing faster, whatever the planet's day.
pub const DAY_LEAST: f64 = 4000.0;

/// A world's day on the rules' clock, ms, from its minutes there.
pub fn day_ms(minutes: f64) -> f64 {
    minutes * 60_000.0
}
/// The speed a pace picked gives on a planet whose day lasts `day` ms: never faster than a day in `DAY_LEAST`, never slower than life.
pub fn pace_of(asked: f64, day: f64) -> f64 {
    REAL * if asked <= 1.0 { asked.max(0.0) } else { asked.min(day / DAY_LEAST / REAL).max(1.0) }
}
/// The rules' clock's moment whose Solar System is as it really is when the real clock reads `real`.
pub fn real_moment(real: f64) -> f64 {
    // (`solar_time` is the other way round, a straight line through the one moment the two agree at.)
    let agree = solar_time(0.0) / (1.0 - EARTH_PACE);
    agree + (real - agree) * REAL
}
impl DayClock {
    /// The real moment, going on as life does: what every player sees.
    pub fn live(real: f64) -> DayClock {
        DayClock { from: real_moment(real), start: real, speed: REAL, asked: 1.0 }
    }
    /// Held at a moment.
    pub fn held(moment: f64, real: f64) -> DayClock {
        DayClock { from: moment, start: real, speed: 0.0, asked: 0.0 }
    }
    /// The moment shown when the real clock reads `real`.
    pub fn moment(&self, real: f64) -> f64 {
        self.from + (real - self.start) * self.speed
    }
    /// Whether it shows the real moment, as it goes (to a second).
    pub fn is_live(&self) -> bool {
        self.speed == REAL && (self.from - real_moment(self.start)).abs() < 1000.0 * REAL
    }
    /// Going on at another pace from the moment it shows.
    pub fn paced(&self, asked: f64, day: f64, real: f64) -> DayClock {
        DayClock { from: self.moment(real), start: real, speed: pace_of(asked, day), asked }
    }
    /// Showing another moment, at the same pace.
    pub fn moved_to(&self, moment: f64, real: f64) -> DayClock {
        DayClock { from: moment, start: real, ..*self }
    }
    /// Through the gate: the same moment, going on at the pace picked as the world arrived at allows it (its days may be shorter).
    pub fn arrived(&self, day: f64, real: f64) -> DayClock {
        self.paced(self.asked, day, real)
    }
}
/// How long a day lasts at a clock's pace, in words: "24 min", "2 min 24 s", "7 s"; held: none.
pub fn day_words(speed: f64, day: f64) -> Option<String> {
    if speed <= 0.0 {
        return None;
    }
    let s = base::sums::round(day / speed / 1000.0) as u64;
    let m = s / 60;
    Some(match (s, m) {
        (..60, _) => format!("{s} s"),
        (_, ..10) if !s.is_multiple_of(60) => format!("{m} min {} s", s % 60),
        (_, ..120) => format!("{m} min"),
        _ => format!("{} h", base::sums::round(m as f64 / 60.0 * 10.0) / 10.0),
    })
}
/// How often the sky's weather and colours are worked out again as the clock goes, real ms: each time it has moved a twelve-thousandth of a day.
pub fn sky_every(speed: f64, day: f64) -> f64 {
    if speed <= 0.0 { f64::INFINITY } else { day / 12_000.0 / speed }
}

#[cfg(test)]
mod tests {
    use super::*;
    const T0: f64 = 1.8e12;

    /// Today's `dayClock.test.ts`, what of it is the clock's own.
    #[test]
    fn live_it_shows_the_real_moment_and_stays_live_through_the_gate() {
        let c = DayClock::live(T0);
        assert!(c.is_live());
        assert!((c.moment(T0 + 60_000.0) - c.moment(T0) - 1000.0).abs() < 0.005);
        assert!((DayClock::live(T0 + 3.6e6).moment(T0 + 3.6e6) - c.moment(T0 + 3.6e6)).abs() < 0.005);
        assert!(c.paced(1.0, day_ms(40.0), T0 + 7000.0).is_live());
        let there = c.arrived(day_ms(17.0), T0 + 9000.0);
        assert!(there.is_live() && (there.moment(T0 + 12_000.0) - real_moment(T0 + 12_000.0)).abs() < 0.005);
    }
    #[test]
    fn one_is_real_life_and_a_day_never_passes_in_under_four_seconds() {
        // (The Solar System at its real date, whenever it is.)
        for real in [1_797_496_200_000.0, 1_798_761_600_000.0, 1_938_124_800_000.0] {
            assert!((solar_time(DayClock::live(real).moment(real)) - real).abs() < 100.0);
        }
        assert_eq!(REAL, 1.0 / 60.0);
        assert_eq!(pace_of(1.0, 1440.0 / EARTH_PACE * 60_000.0), REAL);
        assert_eq!(day_words(REAL, 1440.0 / EARTH_PACE * 60_000.0).as_deref(), Some("24 h"));
        assert_eq!(day_words(REAL, 40.0 * 60_000.0).as_deref(), Some("40 h"));
        // (60x: as the 2D game's clock goes, a minute a minute.)
        assert_eq!(pace_of(60.0, 24.0 * 60_000.0), 1.0);
        // (Faster than a day in four seconds is not given; held is held; under 1x, as asked.)
        let day = day_ms(12.0);
        assert_eq!(day / pace_of(300.0, day), day / (300.0 * REAL));
        assert_eq!(day_ms(0.2) / pace_of(300.0, day_ms(0.2)), DAY_LEAST);
        assert_eq!([pace_of(0.0, day), pace_of(-3.0, day), pace_of(0.5, day)], [0.0, 0.0, 0.5 * REAL]);
        assert_eq!(day_words(0.0, day), None);
        assert_eq!([day_words(1.0, 7000.0), day_words(1.0, 144_000.0), day_words(1.0, 1_440_000.0)].map(|w| w.unwrap_or_default()), ["7 s", "2 min 24 s", "24 min"]);
        assert_eq!(sky_every(0.0, day), f64::INFINITY);
        assert!(DayClock::held(5.0, T0).moment(T0 + 1e9) == 5.0);
    }
}
