//! From where a world is come to, and when.
use std::path::PathBuf;

use web_time::{SystemTime, UNIX_EPOCH};

use rules::environment::{Day, time_at};
use rules::weather::WeatherKind;
use world::worlds::Stand;

/// From where one starts, and when.
#[derive(Clone, Debug, PartialEq)]
pub struct From {
    /// On the gate's chart: x and z, m; how high over the gate's ground; round and down, degrees.
    pub place: [f64; 5],
    /// The tangent of half the window's width; none: the game's own.
    pub wide: Option<f64>,
    /// The hour its clock shows; none: what it is.
    pub hour: Option<f64>,
    /// The server's ms; none: now.
    pub now: Option<f64>,
    /// So far ahead of now, ms, where none is said (`--resume`).
    pub ahead: f64,
    /// How many times as fast as it is time goes by.
    pub pace: f64,
    pub clear: bool,
    /// The eye itself, where a report says a run was: the way to it from its world's middle, how high, m, round and down, radians. In the place of `place`.
    pub at: Option<[f64; 6]>,
    /// Where on its world, its latitude and its longitude, degrees, as the developer's panel tells them (`--at`): in the place of `place`'s x and z.
    pub on: Option<[f64; 2]>,
    /// Where its gate is said to stand, a view of today's game compared with: today's own.
    pub gate: Stand,
    /// The first world of the book dialled so long ago, ms.
    pub dialled: Option<f64>,
    /// Its land as today's game had it, without its mountains' ranges (`--old-look`, and the views of today compared with).
    pub today_s_land: bool,
    /// The folder what takes its worlds' rules long is kept in from one start to the next (`stood.rs`); none: made anew each time.
    pub cache: Option<PathBuf>,
}
impl Default for From {
    fn default() -> From {
        From { place: [0.0, 12.0, 60.0, 0.0, 5.0], wide: None, hour: None, now: None, ahead: 0.0, pace: 1.0, clear: false, at: None, on: None, gate: Stand::Drawn, dialled: None, today_s_land: false, cache: None }
    }
}
impl From {
    /// The server's ms, on a world whose day is so.
    pub fn time(&self, day: &Day) -> f64 {
        let now = self.now.unwrap_or_else(|| SystemTime::now().duration_since(UNIX_EPOCH).map_or(0.0, |d| d.as_secs_f64() * 1000.0) + self.ahead);
        self.hour.map_or(now, |h| time_at(day, h, 0.0, now))
    }
    /// Where `--at` puts the eye on a world of this seed: the way to it on the world's map, how high, round and down, radians.
    pub fn on_map(&self, seed: u32) -> Option<([f64; 3], [f64; 3])> {
        let [_, _, high, yaw, pitch] = self.place;
        self.on.map(|[latitude, longitude]| (world::other_world::way_on_planet(seed, latitude, longitude), [high, yaw.to_radians(), pitch.to_radians()]))
    }
    pub fn weather(&self) -> Option<WeatherKind> {
        self.clear.then_some(WeatherKind::Clear)
    }
}
