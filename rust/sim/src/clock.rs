//! The worlds' clock (today's `camera/dayClock.ts`): everything in a world's sky follows from one moment. Live it goes as life does (the owner,
//! 2026-12-17: "1day on earth = real day on earth, so that the rest follows"): a day on Earth lasts a real day, every other world's in proportion, and
//! the moment is every player's, worked out from the real date. The rules' own clock (the 2D game's) runs its worlds `EARTH_PACE` times as fast: a
//! moment here is one of that clock's, gone through so many times slower. Another pace, or a moment picked, is for who works on the game alone (the
//! owner, 2026-12-22): held, it stays where it was put; faster, a day never passes in under `DAY_LEAST`.
use rules::ephemeris::{EARTH_PACE, solar_time};

/// How a world's clock goes on.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Pace {
    /// The real moment, whatever was shown before.
    #[default]
    Live,
    /// From the moment it shows, so many times as fast as life (0: held).
    Times(f64),
}
/// As life goes, in the rules' clock's time: an Earth's day in a day.
pub const REAL: f64 = 1.0 / EARTH_PACE;
/// Those offered to who works on the game (60: the 2D game's).
pub const PACES: [Pace; 6] = [Pace::Live, Pace::Times(0.0), Pace::Times(1.0), Pace::Times(10.0), Pace::Times(60.0), Pace::Times(300.0)];
/// The shortest a day may look at a faster pace, ms: light and dark never swing faster, whatever the planet's day.
pub const DAY_LEAST: f64 = 4000.0;

/// A world's day on the rules' clock, ms, from its minutes there.
pub fn day_ms(minutes: f64) -> f64 {
    minutes * 60_000.0
}
/// A world's day in life, hours, from its minutes on the rules' clock.
pub fn day_hours(minutes: f64) -> f64 {
    minutes / 60.0 / REAL
}
/// The rules' clock's moment whose Solar System is as it really is when the real clock reads `real`, ms since 1970.
pub fn real_moment(real: f64) -> f64 {
    // (`solar_time` is the other way round, a straight line through the one moment the two agree at.)
    let agree = solar_time(0.0) / (1.0 - EARTH_PACE);
    agree + (real - agree) * REAL
}
impl Pace {
    /// How many ms of the rules' clock a ms, on a planet whose day lasts `day` ms of it: never faster than a day in `DAY_LEAST`, never slower than life
    /// but where less is asked.
    pub fn speed(self, day: f64) -> f64 {
        REAL * match self {
            Pace::Live => 1.0,
            Pace::Times(n) if n <= 1.0 => n.max(0.0),
            Pace::Times(n) => n.min(day / DAY_LEAST / REAL).max(1.0),
        }
    }
    /// The moment shown after `moment`, `ms` of ours later, the real clock then reading `real`.
    pub fn on(self, moment: f64, ms: f64, (day, real): (f64, f64)) -> f64 {
        match self {
            Pace::Live => real_moment(real),
            Pace::Times(_) => moment + ms * self.speed(day),
        }
    }
    /// Its name.
    pub fn name(self) -> String {
        match self {
            Pace::Live => "The real moment".into(),
            Pace::Times(0.0) => "Held".into(),
            Pace::Times(n) => format!("{n}x life"),
        }
    }
}
/// How long a day lasts at a clock's speed, in words: "24 min", "2 min 24 s", "7 s"; held: none.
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

#[cfg(test)]
mod tests {
    use super::*;
    const T0: f64 = 1.8e12;
    /// An Earth's day, ms of the rules' clock.
    const EARTH: f64 = 1440.0 / EARTH_PACE * 60_000.0;

    /// Whatever it showed before, on whatever world: the real moment, going on as life does; two players whose runs began otherwise see the same.
    #[test]
    fn live_it_shows_the_real_moment_whatever_was_shown_before() {
        let (here, there) = (day_ms(40.0), day_ms(17.0));
        assert_eq!(Pace::Live.on(5.0, 16.0, (here, T0)), Pace::Live.on(9.0e11, 250.0, (there, T0)));
        assert!((Pace::Live.on(0.0, 16.0, (here, T0 + 60_000.0)) - Pace::Live.on(0.0, 16.0, (here, T0)) - 1000.0).abs() < 0.005);
        // (The Solar System at its real date, whenever it is.)
        for real in [1_797_496_200_000.0, 1_798_761_600_000.0, 1_938_124_800_000.0] {
            assert!((solar_time(real_moment(real)) - real).abs() < 100.0);
        }
    }
    /// A day on Earth in 24 hours, any other its own real length; what the 2D game's clock took is 60 times life.
    #[test]
    fn a_day_on_earth_takes_a_day() {
        assert!((Pace::Times(1.0).on(0.0, 86_400_000.0, (EARTH, T0)) - EARTH).abs() < 1e-3);
        assert_eq!((day_hours(24.0), day_hours(40.0)), (24.0, 40.0));
        assert_eq!(day_words(Pace::Live.speed(EARTH), EARTH).as_deref(), Some("24 h"));
        assert_eq!(day_words(REAL, day_ms(40.0)).as_deref(), Some("40 h"));
        assert_eq!(Pace::Times(60.0).speed(day_ms(24.0)), 1.0);
    }
    #[test]
    fn held_is_held_and_a_day_never_passes_in_under_four_seconds() {
        let day = day_ms(12.0);
        assert_eq!(Pace::Times(0.0).on(5.0, 1e9, (day, T0)), 5.0);
        assert_eq!([Pace::Times(0.0), Pace::Times(-3.0), Pace::Times(0.5)].map(|p| p.speed(day)), [0.0, 0.0, 0.5 * REAL]);
        assert_eq!(Pace::Times(300.0).speed(day), 300.0 * REAL);
        assert_eq!(day_ms(0.2) / Pace::Times(300.0).speed(day_ms(0.2)), DAY_LEAST);
        assert_eq!(day_words(0.0, day), None);
        assert_eq!([day_words(1.0, 7000.0), day_words(1.0, 144_000.0), day_words(1.0, 1_440_000.0)].map(|w| w.unwrap_or_default()), ["7 s", "2 min 24 s", "24 min"]);
        assert_eq!(PACES.map(Pace::name), ["The real moment", "Held", "1x life", "10x life", "60x life", "300x life"]);
    }
}
