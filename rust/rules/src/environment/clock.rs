use base::stream::Stream;
use base::sums::{asin, cos, sin};
use serde::Serialize;

use super::{Day, Environment, Made};
use crate::calendar::{sun_declination, year_phase};
use crate::ephemeris::{gate_time, over_earth, solar_time};
use crate::{MINUTE, RAD, TURN};

/// Where something stands in the gate's sky.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Body {
    /// Degrees over the horizon.
    pub altitude: f64,
    /// The parts of its direction to the right of the gate's view and ahead of it; the view faces the equator.
    pub across: f64,
    pub ahead: f64,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct MoonView {
    #[serde(flatten)]
    pub body: Body,
    /// The lit share of its disc.
    pub illumination: f64,
    pub waxing: bool,
    /// The Sun's seen from Earth = 1.
    pub size: f64,
    /// From grey, 0, to ochre, 1.
    pub tint: f64,
}
#[derive(Clone, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct SkyClock {
    /// Of the day: 0 midnight, 0.5 noon.
    pub phase: f64,
    /// From 0 to 24.
    pub hour: f64,
    pub sun: Body,
    pub moons: Vec<MoonView>,
    /// Degrees, clockwise in the north.
    pub star_rotation: f64,
}

/// 1 where the view's right is west: in the north, which faces south.
pub fn west_is_right(latitude: f64) -> f64 {
    if latitude >= 0.0 { 1.0 } else { -1.0 }
}

/// From its hour angle (radians, growing westwards), its declination and the gate's latitude (degrees).
pub fn body_at(hour_angle: f64, declination: f64, latitude: f64) -> Body {
    let (phi, delta) = (latitude * RAD, declination * RAD);
    let sin_alt = sin(phi) * sin(delta) + cos(phi) * cos(delta) * cos(hour_angle);
    let west = cos(delta) * sin(hour_angle);
    let north = cos(phi) * sin(delta) - sin(phi) * cos(delta) * cos(hour_angle);
    Body { altitude: asin((-1f64).max(1f64.min(sin_alt))) / RAD, across: west * west_is_right(latitude), ahead: if latitude >= 0.0 { -north } else { north } }
}

/// A moon of the gate's sky.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct MoonTraits {
    /// From new to new, the planet's days.
    pub period: f64,
    pub offset: f64,
    pub declination: f64,
    pub size: f64,
    pub tint: f64,
}
pub fn sky_traits(seed: u32, moons: u32) -> Vec<MoonTraits> {
    let mut random = Stream::new(seed, 3);
    random.share();
    let mut moon = || MoonTraits {
        period: 2.0 + random.share() * 10.0,
        offset: random.share(),
        declination: random.share() * 50.0 - 25.0,
        size: 0.5 + random.share() * 1.6,
        tint: random.share(),
    };
    (0..moons).map(|_| moon()).collect()
}

/// The planet's days since the epoch.
pub(crate) fn days_at(day: &Day, now: f64) -> f64 {
    now / (day.minutes * MINUTE) + day.offset
}
/// Where in its day the gate is, 0.5 noon: it stands still on a world with one face to its star.
pub(crate) fn day_phase(day: &Day, now: f64) -> f64 {
    match day.locked {
        Some(locked) => 0.5 + locked / 360.0,
        None => {
            let days = days_at(day, now);
            days - days.floor()
        }
    }
}

/// The moment a world's clock shows an hour (0 to 24), so many days from the one it is at `now`.
pub fn time_at(day: &Day, hour: f64, days: f64, now: f64) -> f64 {
    let ms = day.minutes * MINUTE;
    ((now / ms + day.offset).floor() + days + hour / 24.0 - day.offset) * ms
}

/// Where in its day the gate is (0.5 noon), and its sun alone.
pub fn sun_clock(environment: &Environment, seed: u32, now: f64) -> (f64, Body) {
    let day = &environment.day;
    if environment.world == Some(Made::Earth) {
        let (sun, days) = (over_earth("sun", solar_time(now)), days_at(day, now));
        return (days - days.floor(), body_at(sun.hour, sun.declination, day.latitude));
    }
    let phase = day_phase(day, now);
    let declination = if day.locked.is_some() { 0.0 } else { sun_declination(environment, seed, now) };
    (phase, body_at((phase - 0.5) * 2.0 * std::f64::consts::PI, declination, day.latitude))
}
/// `now`: the server's time, ms.
pub fn sky_clock(environment: &Environment, seed: u32, now: f64) -> SkyClock {
    let day = &environment.day;
    if environment.world == Some(Made::Earth) {
        return earth_clock(day, now);
    }
    let days = days_at(day, now);
    let (phase, sun) = sun_clock(environment, seed, now);
    let latitude = day.latitude;
    let sun_hour = (phase - 0.5) * 2.0 * std::f64::consts::PI;
    let moon = |m: MoonTraits| {
        let orbit = days / m.period + m.offset;
        let elongation = (orbit - orbit.floor()) * 2.0 * std::f64::consts::PI;
        MoonView {
            body: body_at(sun_hour - elongation, m.declination, latitude),
            illumination: (1.0 - cos(elongation)) / 2.0,
            waxing: elongation < TURN / 2.0,
            size: m.size,
            tint: m.tint,
        }
    };
    let moons = sky_traits(seed, environment.moons).into_iter().map(moon).collect();
    let turned = if day.locked.is_some() { year_phase(environment, seed, now) } else { phase };
    SkyClock { phase, hour: phase * 24.0, sun, moons, star_rotation: turned * 360.0 * west_is_right(latitude) }
}

fn earth_clock(day: &Day, now: f64) -> SkyClock {
    let date = solar_time(now);
    let (sun, moon) = (over_earth("sun", date), over_earth("moon", date));
    let days = days_at(day, now);
    let phase = days - days.floor();
    let seen = MoonView {
        body: body_at(moon.hour, moon.declination, day.latitude),
        illumination: moon.lit,
        waxing: moon.east > 0.0,
        size: 1737.4 / (moon.distance * 149_597_870.7) / 0.00465,
        tint: 0.05,
    };
    SkyClock {
        phase,
        hour: phase * 24.0,
        sun: body_at(sun.hour, sun.declination, day.latitude),
        moons: vec![seen],
        star_rotation: (((gate_time(date) % 360.0) + 360.0) % 360.0) * west_is_right(day.latitude),
    }
}
