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
/// What the ear is used to comes out at so much (dBFS, mean power), what is louder up to `CEILING`, smoothly. (Some 60 dB of the world, from a
/// quiet room's to a kawoosh, into some 25 dB out: a chevron in a still valley 9 dB under the ceiling, the kawoosh near it. The ceiling leaves
/// the clips' peaks, some 13 dB over their mean, under the mixer's guard.)
pub const USED: f32 = -42.0;
pub const KNEE: f32 = -22.0;
pub const CEILING: f32 = -15.0;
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
        if x <= KNEE { x } else { CEILING - (CEILING - KNEE) * (-(x - KNEE) / (CEILING - KNEE)).exp() }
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
