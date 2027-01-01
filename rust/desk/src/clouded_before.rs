//! The weather where the eye is (`world::weather::AtEye`: the sky's glare, its light and what stands out in it go by it): asked on a thread, now and then (`clouded.rs`).
use base::jobs::{Asked, Need, Pool, State};
use world::weather::AtEye;
use world::weather::cells::{Shower, under};

use crate::clouded::Weather;

/// How often what hides the sun is asked again, h of the weather's, and how fast it is taken, s.
const ASKED_EACH: f64 = 0.02;
const TAKEN: f64 = 1.0;
/// And as soon as the eye has gone so far, km: it was still the last place's after a jump.
const GONE: f64 = 20.0;
/// As it is taken, as it was last worked out, when, and the next on its way.
#[derive(Default)]
pub(crate) struct Before {
    now: AtEye,
    to: AtEye,
    /// When it was asked, and over where on the map.
    hour: Option<(f64, [f64; 3])>,
    asked: Option<Asked<AtEye>>,
}
/// Where the way to the sun goes through their sheet, `rise` radii over the eye.
fn towards(eye: [f64; 3], sun: [f64; 3], rise: f64) -> [f64; 3] {
    let mu: f64 = (0..3).map(|k| eye[k] * sun[k]).sum();
    let v: [f64; 3] = core::array::from_fn(|k| eye[k] + (sun[k] - eye[k] * mu) / mu.max(0.1) * rise);
    v.map(|c| c / base::sums::length(v))
}
impl Before {
    /// How the clouds over the eye go aloft, km/h, in its world's map's frame.
    pub(crate) fn aloft(&self) -> [f64; 3] {
        self.now.aloft
    }
    /// This frame's, `s` seconds on, at an hour of the weather: the ways up and to the sun on the gate's frame, their sheet so many radii over the eye.
    /// (By how much of the sky there is covered, not by the very cloud before it: the sheet's shapes are the card's.)
    pub(crate) fn beat(&mut self, pool: &Pool, (of, showers, singly): (&Weather, &[Shower], f64), (hours, up, sun, rise): (f64, [f64; 3], [f64; 3], f64), s: f64) -> AtEye {
        match self.asked.as_mut().map(Asked::take) {
            Some(State::Done(v)) => (self.to, self.asked) = (v, None),
            Some(State::Failed) => self.asked = None,
            _ => {}
        }
        let globe = &of.0.globe;
        let (up, km) = (globe.to_map(up), of.0.mapped.map.radius_km);
        let far = |at: [f64; 3]| base::sums::length::<3>(core::array::from_fn(|k| up[k] - at[k])) * km;
        if self.asked.is_none() && self.hour.is_none_or(|(h, at)| (hours - h).abs() >= ASKED_EACH || far(at) > GONE) {
            self.hour = Some((hours, up));
            let of = of.clone();
            let [(sun, _), (up, rains)] = [towards(up, globe.to_map(sun), rise), up].map(|d| {
                let [covered, rains] = under(showers, km, hours, d);
                ((d, covered), rains)
            });
            self.asked = Some(pool.ask(Need::Ahead, move |_| AtEye::of(&of.0, &of.1, hours, [sun, up], (rains, singly))));
        }
        self.now = self.now.towards(&self.to, (s / TAKEN).min(1.0));
        self.now
    }
}
