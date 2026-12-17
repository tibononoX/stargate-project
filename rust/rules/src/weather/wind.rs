use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{cosh, exp, pow, sin};
use serde::Serialize;

use super::{Weather, smooth01};
use crate::environment::Environment;

/// m/s; `direction`: radians in the gate's view, 0 to its right, a quarter turn away from it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Wind {
    pub mean: f64,
    pub speed: f64,
    /// What its gusts make of the mean.
    pub gust: f64,
    pub direction: f64,
}

/// How much stronger a violent world's gales are.
pub fn gale_factor(wind: f64, power: f64) -> f64 {
    1.0 + (2.5f64.min(0.75f64.max(pow(power, 0.55))) - 1.0) * smooth01((wind - 0.25) / 0.6)
}
/// A weather's wind, 0 to 1, as a mean: m/s.
pub fn wind_speed(wind: f64, power: f64) -> f64 {
    0.6 + 21.4 * pow(0f64.max(wind), 1.3) * gale_factor(wind, power)
}

/// What one gust may begin in, ms.
const GUST_SLOT: f64 = 3000.0;
/// Their sum over time, measured.
const GUST_MEAN: f64 = 0.835;
const GUST_SPREAD: f64 = 0.59;
/// How far an ordinary world's swing the wind; where they are all squalls.
const GUSTY: f64 = 0.4;
const SQUALLY: f64 = 0.75;

/// A wind that strikes: ms, and how great it is (1: the wind twice as strong).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Squall {
    pub id: i64,
    pub at: f64,
    pub size: f64,
    pub rise: f64,
    pub hold: f64,
    pub decay: f64,
    pub great: bool,
}
const SQUALL_SLOT: f64 = 9000.0;
const SQUALL_MEAN: f64 = 0.46;
const SQUALL_RAISES: f64 = 1.35;

fn squall_of(seed: u32, slot: i64) -> Squall {
    let mut random = Stream::new(seed.wrapping_mul(2_246_822_519) ^ (slot as u32).wrapping_mul(0x2545_f491), 101);
    let q = Squall {
        id: slot,
        at: (slot as f64 + 0.75 * random.share()) * SQUALL_SLOT,
        size: 0.6 + 0.65 * pow(random.share(), 1.3),
        rise: 450.0 + 450.0 * random.share(),
        hold: 900.0 + 1700.0 * random.share(),
        decay: 700.0 + 900.0 * random.share(),
        great: false,
    };
    if (slot + i64::from(seed)).rem_euclid(7) != 0 {
        return q;
    }
    Squall {
        size: 1.5 + 0.35 * random.share(),
        rise: 800.0 + 400.0 * random.share(),
        hold: 4200.0 + 1600.0 * random.share(),
        decay: 900.0 + 500.0 * random.share(),
        great: true,
        ..q
    }
}
/// Those that strike from a moment to before another, ms.
pub fn squalls_between(seed: u32, from: f64, to: f64) -> Vec<Squall> {
    let first = (from / SQUALL_SLOT).floor() as i64 - 1;
    let slots = (first..).take_while(|slot| *slot as f64 * SQUALL_SLOT < to);
    slots.map(|slot| squall_of(seed, slot)).filter(|q| q.at >= from && q.at < to).collect()
}
fn squall_now(seed: u32, now: f64) -> f64 {
    let (mut most, mut breath) = (0f64, 0f64);
    let last = (now / SQUALL_SLOT).floor() as i64;
    for slot in last - 2..=last + 1 {
        let q = squall_of(seed, slot);
        let (deep, long) = if q.great { (1.7, 2600.0) } else { (1.0, 1300.0) };
        let t = now - q.at;
        if t < 0.0 {
            breath = breath.max(deep * smooth01(1.0 + t / long));
        } else {
            let gone = t - q.rise - q.hold;
            most = most.max(q.size * smooth01(t / q.rise) * if gone > 0.0 { 1.0 / cosh(gone / q.decay) } else { 1.0 });
            breath = breath.max(deep * (1.0 - smooth01(t / q.rise)));
        }
    }
    most - 0.12 * breath * (1.0 - 1f64.min(most))
}

/// What the gusts make of a mean wind; `intensity`: how far they swing it.
pub fn gust_factor(seed: u32, now: f64, intensity: f64) -> f64 {
    let last = (now / GUST_SLOT).floor() as i64;
    let mut sum = 0.0;
    for slot in last - 12..=last {
        let mut random = Stream::new(seed.wrapping_mul(2_246_822_519) ^ (slot as u32).wrapping_mul(0x1656_67b1), 97);
        if random.share() > 0.55 {
            continue;
        }
        let start = (slot as f64 + random.share()) * GUST_SLOT;
        let size = 0.4 + 1.6 * pow(random.share(), 2.0);
        let rise = 1200.0 + 2200.0 * random.share();
        let decay = 1500.0 + 4500.0 * random.share();
        let t = now - start;
        if t >= 0.0 {
            sum += size * if t < rise { pow(sin((PI / 2.0) * (t / rise)), 2.0) } else { exp(-(t - rise) / decay) };
        }
    }
    let swing = (sum - GUST_MEAN) / GUST_SPREAD;
    let squally = smooth01((intensity - GUSTY) / (SQUALLY - GUSTY));
    let gusts = 1.0 + GUSTY.min(intensity) * swing;
    if squally <= 0.0 {
        return 0.15f64.max(gusts);
    }
    let strikes = 1.0 + 0.1 * 2f64.min(swing) + SQUALL_RAISES * (squall_now(seed, now) - SQUALL_MEAN);
    0.15f64.max(gusts + (strikes - gusts) * squally)
}
/// How far a weather's gusts swing its wind.
pub fn gust_intensity(wind: f64, power: f64) -> f64 {
    0.22 + 0.15 * 1f64.min(0f64.max(wind)) + 0.45 * smooth01((wind_speed(wind, power) - 24.0) / 14.0)
}

/// m/s: a gust that blows standing water away; a mean it can stand in again.
pub const TEARING: f64 = 32.0;
pub const SETTLING: f64 = 11.0;
pub(crate) fn tears_water(wind: f64, power: f64) -> bool {
    // (Its strongest gusts over some minutes, as an ordinary world's.)
    wind_speed(wind, power) * (1.0 + 2.2 * gust_intensity(wind, 1.0)) >= TEARING
}
pub(crate) fn lets_water_stand(wind: f64, power: f64) -> bool {
    wind_speed(wind, power) <= SETTLING
}

/// At the gate at `now`, in its weather then.
pub fn wind_at(env: &Environment, seed: u32, now: f64, weather: &Weather) -> Wind {
    let prevailing = Stream::new(seed, 90).share() * PI * 2.0;
    let mut own = Stream::new(seed, 98);
    let direction = prevailing + 0.25 * sin(now / (20_000.0 + 20_000.0 * own.share()) + 6.0 * own.share());
    if env.atmosphere.pressure <= 0.0 {
        return Wind { mean: 0.0, speed: 0.0, gust: 1.0, direction };
    }
    let swell = 1.0 + 0.15 * sin((2.0 * PI * now) / (90_000.0 + 110_000.0 * own.share()) + 6.0 * own.share());
    let mean = wind_speed(weather.wind, weather.power) * swell;
    let gust = gust_factor(seed, now, gust_intensity(weather.wind, weather.power));
    Wind { mean, speed: mean * gust, gust, direction }
}
