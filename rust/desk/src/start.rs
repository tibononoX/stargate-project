//! From where a world is come to, and when.
use std::path::PathBuf;

use rules::environment::{Day, time_at};
use rules::weather::WeatherKind;
use sim::clock::{Pace, real_moment};
use sim::person::holds::Figure;
use world::kept::Keeper;
use world::worlds::Stand;

/// Who keeps what takes a world's rules long, where that is no folder: a page's (`packed.rs`).
#[derive(Clone)]
pub struct By(pub Keeper);
impl PartialEq for By {
    fn eq(&self, o: &By) -> bool {
        std::sync::Arc::ptr_eq(&self.0, &o.0)
    }
}
impl std::fmt::Debug for By {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("By")
    }
}

/// From where one starts, and when.
#[derive(Clone, Debug, PartialEq)]
pub struct From {
    /// On the gate's chart: x and z, m; how high over the gate's ground; round and down, degrees.
    pub place: [f64; 5],
    /// The tangent of half the window's width; none: the game's own.
    pub wide: Option<f64>,
    /// The hour its clock shows; none: what it is.
    pub hour: Option<f64>,
    /// The rules' clock's ms, held there; none: the real moment's.
    pub now: Option<f64>,
    /// The moment a run told `--resume` goes on from, if it did not show the real one.
    pub kept: Option<f64>,
    /// How many times as fast as life its clock goes; none: as life does.
    pub pace: Option<f64>,
    pub clear: bool,
    /// Its weather as far as it is built, the clouds seen from high up (`clouded.rs`): on in the programs but for `--no-weather` (`Told::of`), off here, for the tests' own starts. Never with `clear`.
    pub weather: bool,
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
    /// Whom one plays, from the start.
    pub who: Figure,
    /// In the new body, not yet the game's own (`--new-body`: `personed.rs`).
    pub new_body: bool,
    /// Who keeps it in the folder's place.
    pub by: Option<By>,
}
impl Default for From {
    fn default() -> From {
        From { place: [0.0, 12.0, 60.0, 0.0, 5.0], wide: None, hour: None, now: None, kept: None, pace: None, clear: false, weather: false, at: None, on: None, gate: Stand::Drawn, who: Figure::Man, new_body: false, dialled: None, today_s_land: false, cache: None, by: None }
    }
}
impl From {
    /// One of its words that say but yes, taken; or not one of them.
    pub fn takes(&mut self, word: &str) -> bool {
        *match word {
            "--clear" => &mut self.clear,
            "--new-body" => &mut self.new_body,
            _ => return false,
        } = true;
        true
    }
    /// Who keeps what takes its worlds' rules long; none: made anew each time.
    pub fn keeper(&self) -> Option<Keeper> {
        self.by.as_ref().map(|b| b.0.clone()).or_else(|| crate::stood::keeper(self.cache.as_deref()?))
    }
    /// The moment its world shows first, on one whose day is so: the real one but for what is told, an hour told being today's there.
    pub fn time(&self, day: &Day) -> f64 {
        let now = self.now.or(self.kept).unwrap_or_else(|| real_moment(crate::clocked::now_ms()));
        self.hour.map_or(now, |h| time_at(day, h, 0.0, now))
    }
    /// How its clock goes on: the real moment's, unless another moment or a pace is told.
    pub fn pace(&self) -> Pace {
        let told = self.hour.or(self.now).or(self.kept).is_some();
        self.pace.or(told.then_some(1.0)).map_or(Pace::Live, Pace::Times)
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
