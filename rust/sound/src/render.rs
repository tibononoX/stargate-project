//! Scenes rendered to memory or to a file, and what is measured of them: loudness, a band's, one channel against another, gaps and clicks.
use std::path::Path;
use std::sync::Arc;

use crate::BLOCK;
use crate::clips::Clips;
use crate::dsp::{Biquad, Kind, db};
use crate::ears::Ears;
use crate::loudness::Range;
use crate::mixer::{Mixer, Order};
use crate::score::Hearing;

/// `seconds` of the mixer, the channels one after another per sample; `each` is called before each block with the time (s).
pub fn render(m: &mut Mixer, seconds: f32, mut each: impl FnMut(&mut Mixer, f32)) -> Vec<f32> {
    let ch = m.channels();
    let blocks = (seconds * m.rate / BLOCK as f32).ceil() as usize;
    let mut out = vec![0.0; blocks * BLOCK * ch];
    for b in 0..blocks {
        each(m, (b * BLOCK) as f32 / m.rate);
        m.block(&mut out[b * BLOCK * ch..(b + 1) * BLOCK * ch]);
    }
    out
}
/// One channel of what was rendered.
pub fn channel(pcm: &[f32], ch: usize, c: usize) -> Vec<f32> {
    pcm.iter().skip(c).step_by(ch).copied().collect()
}
/// A hearing and its mixer with no device between them, for what is worked out without being played.
pub struct Between {
    pub hearing: Hearing,
    pub mixer: Mixer,
    pub orders: rtrb::Consumer<Order>,
    /// s from one beat to the next.
    pub every: f64,
}
impl Between {
    pub fn new(ears: Ears, range: Range, clips: Arc<Clips>, rate: f32) -> Between {
        let (tx, orders) = rtrb::RingBuffer::new(4096);
        Between { hearing: Hearing::new(tx, ears, range, clips.clone()), mixer: Mixer::new(ears, rate, clips), orders, every: 0.1 }
    }
    /// So many seconds of it, `beat` told the time each tenth of a second (`every`) before what it orders is taken.
    pub fn render(&mut self, seconds: f32, mut beat: impl FnMut(&mut Hearing, f64)) -> Vec<f32> {
        let Between { hearing, mixer, orders, every } = self;
        let mut next = 0.0;
        render(mixer, seconds, |m, t| {
            if t >= next {
                next += *every as f32;
                beat(hearing, f64::from(t));
                while let Ok(o) = orders.pop() {
                    m.order(o);
                }
            }
        })
    }
}
/// dBFS, by mean power.
pub fn level(x: &[f32]) -> f32 {
    db((x.iter().map(|v| f64::from(v * v)).sum::<f64>() / x.len().max(1) as f64).sqrt() as f32)
}
/// dBFS of what is between `lo` and `hi` Hz.
pub fn band(x: &[f32], lo: f32, hi: f32, rate: f32) -> f32 {
    let mut a = Biquad::new(Kind::High, lo, 0.7, rate);
    let mut b = Biquad::new(Kind::Low, hi, 0.7, rate);
    let y: Vec<f32> = x.iter().map(|v| b.run(a.run(*v))).collect();
    level(&y)
}
/// The longest run of silence (samples under -90 dBFS), s.
pub fn longest_gap(x: &[f32], rate: f32) -> f32 {
    let (mut run, mut most) = (0usize, 0usize);
    for v in x {
        if v.abs() < 3e-5 {
            run += 1;
            most = most.max(run);
        } else {
            run = 0;
        }
    }
    most as f32 / rate
}
/// The biggest jump from one sample to the next, against the signal's own (dB over its mean step): a click stands out.
pub fn worst_click(x: &[f32]) -> f32 {
    let steps: Vec<f32> = x.windows(2).map(|w| (w[1] - w[0]).abs()).collect();
    let mean = steps.iter().sum::<f32>() / steps.len().max(1) as f32;
    db(steps.iter().fold(0.0f32, |a, b| a.max(*b)) / mean.max(1e-9))
}
/// A WAVE file of 32-bit floats.
pub fn write_wav(path: &Path, pcm: &[f32], ch: usize, rate: f32) -> std::io::Result<()> {
    let data = (pcm.len() * 4) as u32;
    let mut b = Vec::with_capacity(pcm.len() * 4 + 44);
    b.extend_from_slice(b"RIFF");
    b.extend_from_slice(&(36 + data).to_le_bytes());
    b.extend_from_slice(b"WAVEfmt ");
    b.extend_from_slice(&16u32.to_le_bytes());
    b.extend_from_slice(&3u16.to_le_bytes());
    b.extend_from_slice(&(ch as u16).to_le_bytes());
    b.extend_from_slice(&(rate as u32).to_le_bytes());
    b.extend_from_slice(&(rate as u32 * ch as u32 * 4).to_le_bytes());
    b.extend_from_slice(&(ch as u16 * 4).to_le_bytes());
    b.extend_from_slice(&32u16.to_le_bytes());
    b.extend_from_slice(b"data");
    b.extend_from_slice(&data.to_le_bytes());
    for v in pcm {
        b.extend_from_slice(&v.to_le_bytes());
    }
    std::fs::write(path, b)
}
