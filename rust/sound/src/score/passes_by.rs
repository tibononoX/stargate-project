//! A ship going by, heard: how late it comes, so how its pitch glides, and how it swells as it nears and sinks as it goes.
use base::glam::Vec3;

use super::{Hearing, Slot, Ticket};
use crate::dsp::gain;
use crate::loudness::Ear;
use crate::mixer::{LONGEST, Placing};
use crate::table::Family;

/// At so many m off a ship is as loud as anything else that loud; over it and under it, its loudness goes by its way so many times as much more, up to so many dB over.
const AT_ITS_OWN: f32 = 30.0;
const SWELLS: f32 = 0.8;
const AT_MOST: f32 = 4.0;
/// dB SPL: one going by fast is heard as if the ear were used to this at the most: it cuts through the wind, and through what the cabin one has just left was.
const CUTS: f32 = 42.0;
/// s: its glide is taken from so long before to so long after.
const SOON: f32 = 0.01;

/// s: how late a sound comes from what is at `at` (m, from the ear) and goes so fast (m/s): it left where the thing was then. So its pitch is higher as it comes and lower as
/// it goes, gliding from one to the other as it passes. Heard as in a film, not as a jet is: the sound goes as much faster as the thing does, so that none, however fast, is
/// silent till it has gone, and none stops or goes backwards after.
pub fn comes_after(at: Vec3, goes: Vec3, speed: f32) -> f32 {
    let along = at.dot(goes);
    let s = goes.length();
    let left = speed * (speed + 2.0 * s);
    ((along * along + left * at.length_squared()).sqrt() - along) / left
}
/// The same, kept to what a voice holds: near, as it is; farther, less and less more, so that no pitch jumps where it holds no more.
pub fn held(late: f32) -> f32 {
    LONGEST * (late / LONGEST).tanh()
}
impl Slot {
    /// A ship heard through the air as it lasts.
    fn passes(&self) -> bool {
        self.how.looped && self.how.with.is_none() && self.row.family == Family::Jumper
    }
    pub(super) fn goes_by(&self) -> bool {
        self.passes() && crate::craft::rush::is_fast(self.goes)
    }
}
impl Hearing {
    /// How fast what one hears goes, m/s, by the planet.
    pub fn goes(&mut self, t: Ticket, v: [f64; 3]) {
        let v = self.frame.map_or(Vec3::ZERO, |f| f.turn(v));
        if let Some(s) = self.slots.iter_mut().find(|s| s.ticket == t.0) {
            s.goes = v;
        }
    }
    /// The ear that hears it: a ship going by, the faster the more, is not let down by what else lasts.
    pub(super) fn ear_for(&self, s: &Slot) -> Ear {
        let much = if s.passes() { crate::craft::rush::pace(s.goes) } else { 0.0 };
        Ear { used: self.ear.used - much * (self.ear.used - CUTS).max(0.0), ..self.ear }
    }
    /// A ship heard through the air: how late it comes and how that goes on, how it swells and sinks. (All else is brought closer together, `Ear`: a ship would hardly swell.)
    pub(super) fn passing(&self, s: &Slot, p: Placing) -> Placing {
        let Some(at) = s.at.filter(|_| s.passes()).map(|at| at - self.here) else { return p };
        let on = |t: f32| held(comes_after(at + s.goes * t, s.goes, self.air.speed()));
        let more = gain((SWELLS * self.ear.range.slope() * 20.0 * (AT_ITS_OWN / at.length().max(1.0)).log10()).min(AT_MOST));
        Placing { late: on(0.0), glides: (on(SOON) - on(-SOON)) / (2.0 * SOON), gain: p.gain * more, lfe: p.lfe * more, ..p }
    }
}
