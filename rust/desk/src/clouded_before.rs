//! How much of the sun the clouds hide from the eye, its glare and its rays with it (the sky's `Sky::clouds`): asked of the weather on a thread, now and then (`clouded.rs`).
use base::bytemuck::Zeroable;
use base::jobs::{Asked, Need, Pool, State};
use world::weather::Grounds;
use world::weather::cells::{Shower, under};
use world::weather::systems::{Lows, Systems, Systems_, over};

use crate::clouded::Weather;

/// How often what hides the sun is asked again, h of the weather's, and how fast it is taken, s.
const ASKED_EACH: f64 = 0.02;
const TAKEN: f64 = 1.0;
/// How much of the sun they hide from the eye, and of the sky overhead: as it is taken, as it was last worked out, when, and the next on its way.
#[derive(Default)]
pub(crate) struct Before {
    now: [f64; 2],
    to: [f64; 2],
    hour: Option<f64>,
    asked: Option<Asked<[f64; 2]>>,
}
/// How much of each place's sky is covered by what hides the sun, at an hour of its weather; beside each, how much of it the showers cover that stand there, so far (`singly`) in the
/// place of its towers.
fn hides(of: &Weather, hours: f64, places: [([f64; 3], f64); 2], singly: f64) -> [f64; 2] {
    let (p, made) = &**of;
    let table = &p.mapped.plan.weather;
    let (mut room, mut all, mut told) = (Lows::new(), Systems::new(), Box::new(<Systems_ as Zeroable>::zeroed()));
    made.at(table, hours, &mut room, &mut all);
    all.give(made, &mut told);
    let grounds = Grounds::new(table, made.tracks.clock.season_at(hours));
    places.map(|(d, showers)| {
        let o = over(&p.numbers, &told, d, &grounds.at(d));
        let [low, middle, high, tower] = [o.low, o.middle, o.high, o.tower].map(f64::from);
        let tower = tower + (showers - tower) * singly;
        1.0 - (1.0 - 0.95 * low) * (1.0 - 0.95 * middle) * (1.0 - 0.4 * high) * (1.0 - tower)
    })
}
/// Where the way to the sun goes through their sheet, `rise` radii over the eye.
fn towards(eye: [f64; 3], sun: [f64; 3], rise: f64) -> [f64; 3] {
    let mu: f64 = (0..3).map(|k| eye[k] * sun[k]).sum();
    let v: [f64; 3] = core::array::from_fn(|k| eye[k] + (sun[k] - eye[k] * mu) / mu.max(0.1) * rise);
    v.map(|c| c / base::sums::length(v))
}
impl Before {
    /// This frame's, `s` seconds on, at an hour of the weather: the ways up and to the sun on the gate's frame, their sheet so many radii over the eye.
    /// (By how much of the sky there is covered, not by the very cloud before it: the sheet's shapes are the card's.)
    pub(crate) fn beat(&mut self, pool: &Pool, (of, showers, singly): (&Weather, &[Shower], f64), (hours, up, sun, rise): (f64, [f64; 3], [f64; 3], f64), s: f64) -> [f64; 2] {
        match self.asked.as_mut().map(Asked::take) {
            Some(State::Done(v)) => (self.to, self.asked) = (v, None),
            Some(State::Failed) => self.asked = None,
            _ => {}
        }
        if self.asked.is_none() && self.hour.is_none_or(|h| (hours - h).abs() >= ASKED_EACH) {
            self.hour = Some(hours);
            let globe = &of.0.globe;
            let (up, of) = (globe.to_map(up), of.clone());
            let km = of.0.mapped.map.radius_km;
            let places = [towards(up, globe.to_map(sun), rise), up].map(|d| (d, under(showers, km, hours, d)[0]));
            self.asked = Some(pool.ask(Need::Ahead, move |_| hides(&of, hours, places, singly)));
        }
        self.now = core::array::from_fn(|k| self.now[k] + (self.to[k] - self.now[k]) * (s / TAKEN).min(1.0));
        self.now
    }
}
