//! The weather where an eye is: what its sky, its light and what stands out in it are told of it. Worked out on a thread, now and then; eased between by who asks.
use base::bytemuck::Zeroable;

use super::Grounds;
use super::systems::{Lows, Made, Systems, Systems_, over_and_aloft};
use crate::map::ways::V3;
use crate::worlds::Placed;

/// How much of its sun its clouds hide, and how much of the sky overhead, 0 to 1; what falls, mm/h, and how much of it is snow, 0 to 1; how thick its fog lies, 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct AtEye {
    pub sun: f64,
    pub over: f64,
    pub falls: f64,
    pub snow: f64,
    pub fog: f64,
    /// What its storms and its hour bring to the wind at its ground, over what always blows (`wind_at`): m/s, in its map's frame.
    pub wind: V3,
    /// How its clouds go aloft over it, km/h, in the same frame.
    pub aloft: V3,
}
impl AtEye {
    /// None at all: held so for tests, for pictures and where one asks for it.
    pub const CLEAR: AtEye = AtEye { sun: 0.0, over: 0.0, falls: 0.0, snow: 0.0, fog: 0.0, wind: [0.0; 3], aloft: [0.0; 3] };
    fn each(&self, to: &AtEye, f: impl Fn(f64, f64) -> f64) -> AtEye {
        AtEye { sun: f(self.sun, to.sun), over: f(self.over, to.over), falls: f(self.falls, to.falls), snow: f(self.snow, to.snow), fog: f(self.fog, to.fog), wind: core::array::from_fn(|k| f(self.wind[k], to.wind[k])), aloft: core::array::from_fn(|k| f(self.aloft[k], to.aloft[k])) }
    }
    /// So far on its way to another.
    pub fn towards(&self, to: &AtEye, k: f64) -> AtEye {
        self.each(to, |a, b| a + (b - a) * k)
    }
    /// So much of it there, its clouds showing so far (none to an eye over them).
    pub fn shown(&self, all: f64, clouds: f64) -> AtEye {
        AtEye { sun: clouds * self.sun, over: clouds * self.over, falls: all * self.falls, fog: all * self.fog, wind: self.wind.map(|w| all * w), ..*self }
    }
    /// In a word, as the panel tells it.
    pub fn word(&self) -> &'static str {
        match self {
            w if w.falls > 0.1 => match (w.snow > 0.5, w.falls > 10.0) {
                (true, _) => "snow",
                (_, true) => "heavy rain",
                _ => "rain",
            },
            w if w.fog > 0.5 => "fog",
            w if w.over > 0.9 => "overcast",
            w if w.over > 0.5 => "cloudy",
            w if w.over > 0.1 => "some clouds",
            _ => "clear",
        }
    }
    /// At an hour of a world's weather: the ways (its map's frame) to where the sun's light comes through its clouds and up from the eye, beside each how much of its sky the showers
    /// that stand there cover; how hard those rain on the eye, mm/h; how far they, one by one, take the place of its towers.
    pub fn of(p: &Placed, made: &Made, hours: f64, [sun, up]: [(V3, f64); 2], (rains, singly): (f64, f64)) -> AtEye {
        let table = &p.mapped.plan.weather;
        let (mut room, mut all, mut told) = (Lows::new(), Systems::new(), Box::new(<Systems_ as Zeroable>::zeroed()));
        made.at(table, hours, &mut room, &mut all);
        all.give(made, &mut told);
        let grounds = Grounds::new(table, made.tracks.clock.season_at(hours));
        let eye = up.0;
        let [(sun, _), (over, (here, goes))] = [sun, up].map(|(d, showers)| {
            let (o, aloft) = over_and_aloft(&p.numbers, &told, d, &grounds.at(d));
            let [low, middle, high, tower] = [o.low, o.middle, o.high, o.tower].map(f64::from);
            let tower = tower + (showers - tower) * singly;
            (1.0 - (1.0 - 0.95 * low) * (1.0 - 0.95 * middle) * (1.0 - 0.4 * high) * (1.0 - tower), (o, aloft))
        });
        let always = super::wind_at(&p.numbers, table, eye, made.tracks.clock.lean_at(hours));
        let wind = core::array::from_fn(|k| f64::from(here.wind[k]) - always.to[k] * always.speed);
        let [rain, steady, fog, warmth] = [here.rain, here.steady, here.fog, here.warmth].map(f64::from);
        let l = base::sums::far(eye[0], eye[2]).max(1e-9);
        let east = [eye[2] / l, 0.0, -eye[0] / l];
        let north = crate::map::ways::cross(eye, east);
        let aloft = core::array::from_fn(|k| east[k] * goes[0] + north[k] * goes[1]);
        // (A whole deck hides the sun, not all but a twentieth of it: its glare shone through a cyclone.)
        let sun = (sun / 0.95).min(1.0);
        AtEye { sun, over, falls: rain + (steady + rains - rain) * singly, snow: 1.0 - base::sums::smooth(1.0, 3.0, warmth), fog, wind, aloft }
    }
}
