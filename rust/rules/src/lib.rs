// (The same world for every player: no clock and no chance here, nor the order of a hash, another at each start: clippy.toml.)
#![cfg_attr(not(test), deny(clippy::disallowed_methods, clippy::disallowed_types, clippy::iter_over_hash_type))]
pub mod address;
pub mod bodies;
mod bodies_ahead;
pub mod calendar;
pub mod canon;
pub mod collapsed;
pub mod color;
pub mod dead;
pub mod environment;
pub mod ephemeris;
pub mod face;
pub mod galaxy;
pub mod gate;
pub mod geology;
pub mod giant;
pub mod glyphs;
pub mod ground;
pub mod heavens;
pub mod history;
pub mod light;
pub mod lightning;
pub mod limits;
pub mod moons;
pub mod names;
pub mod orbits;
pub mod origin;
pub mod oval;
pub mod palette;
pub mod ring;
pub mod sky;
pub mod solar;
pub mod solar_bodies;
pub mod showers;
pub mod spots;
pub mod stars;
pub mod system;
pub mod timings;
pub mod vec3;
pub mod weather;

use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{exp, log};
use serde::Serializer;

pub(crate) const RAD: f64 = PI / 180.0;
pub(crate) const TURN: f64 = 2.0 * PI;
pub(crate) const HOUR: f64 = 3_600_000.0;
pub(crate) const MINUTE: f64 = 60_000.0;

/// Between two numbers as often by their logarithms: `share` from 0 to 1.
pub(crate) fn log_at(share: f64, lo: f64, hi: f64) -> f64 {
    exp(log(lo) + share * (log(hi) - log(lo)))
}
pub(crate) fn log_pick(random: &mut Stream, lo: f64, hi: f64) -> f64 {
    log_at(random.share(), lo, hi)
}
/// Today's `Math.min(hi, Math.max(lo, v))`.
pub(crate) fn clamp(v: f64, lo: f64, hi: f64) -> f64 {
    hi.min(lo.max(v))
}
/// The whole number under a share of so many.
pub(crate) fn whole(random: &mut Stream, many: f64) -> u32 {
    (random.share() * many) as u32
}
/// The first whose weight takes the roll under 0, the roll a share of them all.
pub(crate) fn weighted<T: Copy>(list: &[(T, f64)], roll: f64) -> Option<T> {
    let mut left = roll * list.iter().fold(0.0, |sum, (_, w)| sum + w);
    for &(what, w) in list {
        left -= w;
        if left < 0.0 {
            return Some(what);
        }
    }
    None
}
/// A number that may have no end, which text has no number for: by its name, as today's answers tell it.
pub(crate) fn endless<S: Serializer>(v: &f64, to: S) -> Result<S::Ok, S::Error> {
    if v.is_finite() { to.serialize_f64(*v) } else { to.serialize_str(if *v > 0.0 { "Infinity" } else { "-Infinity" }) }
}
