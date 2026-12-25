//! Real sounds in takes (`sound/recordings`, docs/systems/real-sounds.md): a recording that holds one thing's again and again, a boot's steps on gravel, a bird's
//! notes, a tenth of a second of nothing between two. Each take is found as the recording is read, and played alone, once, never at quite the pitch it was.
use crate::clips::Clips;
use crate::made::ClipPlay;

/// The names under which such recordings are read.
pub const TAKES: &str = "takes/";
/// Under this is nothing; so long of it, s, is between two takes.
const NOTHING: f32 = 2e-4;
const BETWEEN: f32 = 0.06;
/// How loud its takes are brought to be, by `weighed`, dBFS: as a boot made by rule is (`treads.rs`).
pub const EVEN: f32 = -20.0;

/// A recording's takes: from which sample to which, each; dB that bring them to `EVEN`, in the mean.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Takes {
    pub parts: Vec<[usize; 2]>,
    pub db: f32,
}
impl Takes {
    pub fn of(pcm: &[f32], rate: f32) -> Takes {
        let gap = (BETWEEN * rate) as usize;
        let mut parts: Vec<[usize; 2]> = Vec::new();
        for (k, _) in pcm.iter().enumerate().filter(|(_, v)| v.abs() > NOTHING) {
            match parts.last_mut() {
                Some(p) if k - p[1] < gap => p[1] = k + 1,
                _ => parts.push([k, k + 1]),
            }
        }
        // (What an mp3 leaves of a click where there was none.)
        parts.retain(|[a, z]| (z - a) as f32 > 0.02 * rate);
        let power = parts.iter().map(|[a, z]| 10f32.powf(weighed(&pcm[*a..*z], rate) / 10.0)).sum::<f32>() / parts.len().max(1) as f32;
        Takes { parts, db: EVEN - 10.0 * power.max(1e-12).log10() }
    }
}
/// Its loudest twentieth of a second, about as the ear weighs it (26 dB off at 63 Hz, 16 at 125, 7 at 250), dBFS.
pub fn weighed(x: &[f32], rate: f32) -> f32 {
    let k = 1.0 - (-std::f32::consts::TAU * 280.0 / rate).exp();
    let (mut a, mut b) = (0.0, 0.0);
    let y: Vec<f32> = x
        .iter()
        .map(|x| {
            a += k * (x - a);
            let once = x - a;
            b += k * (once - b);
            once - b
        })
        .collect();
    let n = (0.05 * rate) as usize;
    let sum = |w: &[f32]| w.iter().map(|v| v * v).sum::<f32>();
    let most = if y.len() < n { sum(&y) } else { y.windows(n).step_by((n / 5).max(1)).map(sum).fold(0.0, f32::max) };
    crate::dsp::db((most / n.max(1) as f32).sqrt().max(1e-9))
}

/// One take, played once.
#[derive(Clone, Copy, Debug)]
pub struct Cut {
    play: ClipPlay,
    /// Over at so many of its samples; how many a second it has.
    to: f64,
    rate: f32,
    level: f32,
    /// Its highs above so many Hz lost.
    top: f32,
    low: f32,
    /// To its beginning, s.
    later: f32,
}
impl Cut {
    /// A recording's `n`th take, `pitch` times as high and as fast; none: it has none.
    pub fn new(clips: &Clips, clip: usize, n: usize, pitch: f32) -> Option<Cut> {
        let takes = clips.takes.get(clip)?;
        let [at, to] = *takes.parts.get(n)?;
        let play = ClipPlay { clip, at: at as f64, pitch, looped: false };
        Some(Cut { play, to: to as f64, rate: clips.rates[clip], level: crate::dsp::gain(takes.db), top: 20_000.0, low: 0.0, later: 0.0 })
    }
    /// So much louder; its highs above `hz` lost; begun `later` s.
    pub fn heard(self, level: f32, hz: f32, later: f32) -> Cut {
        Cut { level: self.level * level, top: hz, later, ..self }
    }
    /// How long it is, s, from now.
    pub fn length(&self) -> f32 {
        self.later + ((self.to - self.play.at) as f32 / (self.rate * self.play.pitch)).max(0.0)
    }
    pub fn fill(&mut self, out: &mut [f32], clips: &Clips, rate: f32) -> bool {
        let wait = ((self.later * rate).round() as usize).min(out.len());
        self.later = (self.later - wait as f32 / rate).max(0.0);
        out[..wait].fill(0.0);
        if wait == out.len() {
            return true;
        }
        // (It ends in the nothing that is between two: a block that goes a little over it says nothing more.)
        let live = self.play.fill(&mut out[wait..], clips, rate) && self.play.at < self.to;
        let soft = if self.top > 15_000.0 { 1.0 } else { 1.0 - (-std::f32::consts::TAU * self.top / rate).exp() };
        for o in &mut out[wait..] {
            self.low += soft * (*o * self.level - self.low);
            *o = self.low;
        }
        live
    }
}
