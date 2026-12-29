//! The weather's moment, the same for all who are there then: the worlds' clock's, in the world's own time.
use base::sums::sin;
use rules::calendar::{Year, declination_at, year_of};
use rules::environment::Environment;
use rules::ephemeris::EARTH_PACE;

use super::table::LATE;
use crate::map::ways::RAD;

/// A moment as the weather counts it: whole hours of the world's own time since the epoch, and what is over of the next. (The rules' clock goes through an
/// Earth's day in 24 minutes: `sim::clock`.)
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Hours {
    pub whole: i64,
    pub over: f64,
}
impl Hours {
    /// Of a moment of the rules' clock, ms (`When::time`).
    pub fn of(time: f64) -> Hours {
        let h = time * EARTH_PACE / 3_600_000.0;
        Hours { whole: h.floor() as i64, over: h - h.floor() }
    }
    /// All of them as one number.
    pub fn told(&self) -> f64 {
        self.whole as f64 + self.over
    }
}
/// A world's year, as its weather reads it.
#[derive(Clone, Copy, Debug)]
pub struct Clock {
    year: Year,
}
impl Clock {
    pub fn new(env: &Environment, seed: u32) -> Clock {
        Clock { year: year_of(env, seed) }
    }
    /// Where in its year it is, 0 to 1 from the north's spring equinox; `time` as the rules' clock has it, ms.
    pub fn phase(&self, time: f64) -> f64 {
        self.year.phase(time)
    }
    /// How far north its sun leans for its belts, 1 its whole tilt: as its climate's moments have it, each its season's.
    pub fn lean(&self, time: f64) -> f64 {
        let tilt = self.year.tilt;
        if tilt < 0.01 { 0.0 } else { sin(declination_at(tilt, self.phase(time) - LATE) * RAD) / sin(tilt * RAD) }
    }
    /// The same by the weather's own hours since the epoch (`Hours::told`).
    pub fn lean_at(&self, hours: f64) -> f64 {
        self.lean(hours * 3_600_000.0 / EARTH_PACE)
    }
    /// The season its grounds are told of at those hours: the same all day long, so that all have one.
    pub fn season_at(&self, hours: f64) -> f64 {
        self.phase_at((hours / 24.0).floor() * 24.0)
    }
    pub fn phase_at(&self, hours: f64) -> f64 {
        self.phase(hours * 3_600_000.0 / EARTH_PACE)
    }
    /// Its year, hours of the world's own time; its axis's tilt, degrees.
    pub fn hours(&self) -> f64 {
        self.year.hours * EARTH_PACE
    }
    pub fn tilt(&self) -> f64 {
        self.year.tilt
    }
}
