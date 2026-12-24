//! Real loudness: every sound has its level at a metre as in the world (dB SPL); the ear gets used to what it hears, as the eye to light; a
//! setting says how wide it goes. What a level comes out as is the same for every sound: nothing is squeezed over all.

/// How wide the quiet and the huge stand apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Range {
    Night,
    Normal,
    Cinema,
}
impl Range {
    /// dB out for a dB heard.
    pub fn slope(self) -> f32 {
        match self {
            Range::Night => 0.3,
            Range::Normal => 0.4,
            Range::Cinema => 0.55,
        }
    }
}
/// What the ear is used to, dB SPL: never below a quiet room's.
pub const QUIET: f32 = 32.0;
/// What the ear is used to comes out at so much (dBFS, mean power), what is louder over it, by six tenths as much from `KNEE` up, never over `CEILING`. (Some 60 dB of the world, from a
/// quiet room's to a kawoosh, into some 20 dB out. Set so that half an hour of play is as loud as the owner chose, -23 LUFS; the peaks of the
/// loudest, some 13 dB over their mean, are held by `top`.)
pub const USED: f32 = -31.0;
pub const KNEE: f32 = -21.0;
pub const HUGE: f32 = 0.6;
pub const CEILING: f32 = -9.0;
/// dB SPL: a machine one works, or that goes off, is heard over whatever lasts round one, as if one were used to this at the most.
pub const MINDED: f32 = 58.0;
/// The made sounds and the clips are kept at so much (dBFS, mean power) for a gain of one.
pub const NOMINAL: f32 = -12.0;
/// s: the ear gets used to more fast, to less slowly.
pub const RISE: f32 = 1.2;
pub const FALL: f32 = 12.0;

#[derive(Clone, Copy, Debug)]
pub struct Ear {
    /// dB SPL.
    pub used: f32,
    pub range: Range,
}
impl Ear {
    pub fn new(range: Range) -> Ear {
        Ear { used: QUIET, range }
    }
    /// All that lasted round it over `dt` s, its power summed (dB SPL). (The ear gets used to what goes on, not to a bang.)
    pub fn hear(&mut self, heard: f32, dt: f32) {
        let to = heard.max(QUIET);
        let tau = if to > self.used { RISE } else { FALL };
        self.used += (to - self.used) * (1.0 - (-dt / tau).exp());
    }
    /// The dBFS a sound of `spl` at the ear comes out at.
    pub fn out(&self, spl: f32) -> f32 {
        let x = USED + self.range.slope() * (spl - self.used);
        if x <= KNEE { x } else { (KNEE + HUGE * (x - KNEE)).min(CEILING) }
    }
    /// This ear, as it minds a gate's clunk or a key under one's hand: the wind does not let them down so far.
    pub fn minding(self) -> Ear {
        Ear { used: self.used.min(MINDED), ..self }
    }
    /// The gain to give a sound kept at `NOMINAL` for it to come out as it is heard.
    pub fn gain(&self, spl: f32) -> f32 {
        if spl < -20.0 { 0.0 } else { crate::dsp::gain(self.out(spl) - NOMINAL) }
    }
}
/// Levels summed by their power.
pub fn sum(levels: impl Iterator<Item = f32>) -> f32 {
    10.0 * levels.map(|l| 10f32.powf(l / 10.0)).sum::<f32>().max(1e-12).log10()
}
