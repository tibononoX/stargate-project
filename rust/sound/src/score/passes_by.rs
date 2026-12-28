//! A ship going by, heard: how its pitch glides (when it comes is told by who tells of it: `craft/travels.rs`), and how it swells as it nears and sinks as it goes.
use base::glam::Vec3;

use super::{Hearing, Slot, Ticket};
use crate::dsp::gain;
use crate::loudness::Ear;
use crate::mixer::Placing;
use crate::table::Family;

/// At so many m off a ship is as loud as anything else that loud; over it and under it, its loudness goes by its way so many times as much more, up to so many dB over.
const AT_ITS_OWN: f32 = 30.0;
const SWELLS: f32 = 0.8;
const AT_MOST: f32 = 4.0;
/// dB SPL: one going by fast is heard as if the ear were used to this at the most: it cuts through the wind, and through what the cabin one has just left was.
const CUTS: f32 = 42.0;
/// dB: it is so much over all else as loud till so many m off, and so many less each time it is ten times as far.
const POWER: (f32, f32, f32) = (7.5, 100.0, 4.5);
/// The same for who flies it.
const FLOWN: f32 = 4.0;

impl Slot {
    /// A ship heard through the air as it lasts.
    fn passes(&self) -> bool {
        self.how.looped && self.how.with.is_none() && self.row.family == Family::Jumper
    }
    /// What one faster than sound leaves behind it.
    fn broke(&self) -> bool {
        self.row.name == "breaks"
    }
    pub(super) fn goes_by(&self) -> bool {
        self.passes() && crate::craft::rush::is_fast(self.goes)
    }
}
impl Hearing {
    /// s, as it was last told; how fast sound goes there, m/s (none: nothing carries it).
    pub fn now(&self) -> f64 {
        self.now
    }
    pub fn sound_goes(&self) -> Option<f32> {
        self.air.carries().then(|| self.air.speed())
    }
    /// How fast what one hears goes, m/s, by the planet; how many times its own pitch it is heard at for that.
    pub fn goes(&mut self, t: Ticket, v: [f64; 3], pitch: f32) {
        let v = self.frame.map_or(Vec3::ZERO, |f| f.turn(v));
        if let Some(s) = self.slots.iter_mut().find(|s| s.ticket == t.0) {
            (s.goes, s.pitch) = (v, pitch);
        }
    }
    /// The ear that hears it: a ship going by, the faster the more, is not let down by what else lasts.
    pub(super) fn ear_for(&self, s: &Slot) -> Ear {
        let much = if s.broke() {
            1.0
        } else if s.passes() {
            crate::craft::rush::pace(s.goes)
        } else {
            0.0
        };
        Ear { used: self.ear.used - much * (self.ear.used - CUTS).max(0.0), ..self.ear }
    }
    /// A ship heard through the air: told of as it was when what is heard left it, so not late anew; how high it is heard, how it swells and sinks. (All else is brought closer together, `Ear`: a ship would hardly swell.)
    pub(super) fn passing(&self, s: &Slot, p: Placing) -> Placing {
        if s.broke() {
            let (most, near, less) = POWER;
            if s.how.with.is_some() {
                return Placing { gain: p.gain * gain(FLOWN), lfe: p.lfe * gain(FLOWN), ..p };
            }
            let more = gain((most - less * (s.way.late * self.air.speed() / near).max(1.0).log10()).max(0.0));
            return Placing { late: 0.0, gain: p.gain * more, send: p.send * more, lfe: p.lfe * more, ..p };
        }
        let Some(at) = s.at.filter(|_| s.passes()).map(|at| at - self.here) else { return p };
        let more = gain((SWELLS * self.ear.range.slope() * 20.0 * (AT_ITS_OWN / at.length().max(1.0)).log10()).min(AT_MOST));
        Placing { late: 0.0, pitch: s.pitch, gain: p.gain * more, lfe: p.lfe * more, ..p }
    }
}
