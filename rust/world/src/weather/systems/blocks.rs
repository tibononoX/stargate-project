//! Its blocks: highs that stand under a storm track for days or weeks, and turn the lows round them on their pole's side.
use std::f64::consts::PI;

use base::stream::{Stream, cell};
use base::sums::{log, sin, smooth};

use super::tracks::{Ring, Tracks, way};
use crate::map::ways::{RAD, V3};

/// One of so many stretches of a ring; one drawn a step, h; how likely, in winter and in summer.
const STRETCHES: i32 = 4;
const STEP: f64 = 144.0;
const ODDS: [f64; 2] = [0.2, 0.09];
/// Days: the shortest, the mean, the longest (docs/rust-weather-plan/04).
const LASTS: [f64; 3] = [5.0, 9.0, 30.0];
/// Its high, hPa; h it takes to rise and to go; how far on its pole's side of the track it stands, degrees.
const HIGH: f64 = 24.0;
const RISES: f64 = 36.0;
const PAST: f64 = 9.0;

#[derive(Clone, Copy, Debug)]
pub struct Block {
    pub at: V3,
    pub down: V3,
    pub hand: f64,
    pub radius: f64,
    /// 0 to 1.
    pub shown: f64,
    pub high: f64,
    pub ring: usize,
    latitude: f64,
    longitude: f64,
}
/// Every block standing at a moment, a ring's after another's.
pub fn at(of: &Tracks, t: f64, mut each: impl FnMut(Block)) {
    for (k, r) in of.rings.iter().enumerate() {
        let step = STEP * r.slow;
        let now = (t / step).floor() as i32;
        let back = (LASTS[2] * 24.0 / STEP).ceil() as i32 + 1;
        for s in 0..STRETCHES {
            let mut held = f64::NEG_INFINITY;
            for g in now - 2 * back..=now {
                let mut own = Stream::new(cell(s, g, 1, r.salt(of.seed).cast_signed()), 2);
                let [odds, late, long, at, high, wide, drift] = core::array::from_fn(|_| own.share());
                let born = (f64::from(g) + late) * step;
                let mid = 2.0 * PI * (f64::from(s) + 0.5) / f64::from(STRETCHES);
                // (Some of a ring's stretches have more of them than others, for as long as the world lives.)
                let own_share = 0.5 + Stream::new(r.salt(of.seed), 40 + s.cast_unsigned()).share();
                let winter = of.winter(r.half, born);
                if odds > (ODDS[1] + (ODDS[0] - ODDS[1]) * winter) * own_share {
                    continue;
                }
                let days = (LASTS[0] - (LASTS[1] - LASTS[0]) * log(1.0 - 0.999 * long)).min(LASTS[2]);
                let (age, life) = (t - born, days * 24.0 * r.slow);
                // (One at a time in a stretch: none where one drawn before it still stands, whether that one was let stand or not.)
                let free = born >= held;
                held = held.max(born + life);
                if !free || age < 0.0 || age >= life {
                    continue;
                }
                let rises = RISES * r.slow;
                let shown = smooth(0.0, rises, age) * smooth(0.0, rises, life - age);
                let longitude = mid + (at - 0.5) * PI / f64::from(STRETCHES) + (drift - 0.6) * 0.25 * age / life;
                let latitude = r.steep(of, t) + r.half * (PAST + 3.0 * sin(6.0 * at)) * RAD * r.large.min(1.3);
                each(Block {
                    at: way(latitude, longitude),
                    down: [of.turns * base::sums::cos(longitude), 0.0, -of.turns * sin(longitude)],
                    hand: r.half * of.turns,
                    radius: (1000.0 + 500.0 * wide) * r.large,
                    shown,
                    high: HIGH * (0.6 + 0.6 * high),
                    ring: k,
                    latitude,
                    longitude,
                });
            }
        }
    }
}
impl Block {
    /// How far poleward it turns what passes a longitude under it, radians.
    pub fn turns(&self, longitude: f64) -> f64 {
        let far = base::sums::atan2(sin(longitude - self.longitude), base::sums::cos(longitude - self.longitude)) / (22.0 * RAD);
        self.shown * 11.0 * RAD * base::sums::exp(-far * far)
    }
    pub fn latitude(&self) -> f64 {
        self.latitude
    }
}
