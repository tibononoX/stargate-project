//! The top: nothing that comes out goes over -1 dB, not even between two samples. What would is seen some 3 ms before it is heard, and all of it is brought
//! down by just as much, smoothly, then let up again: a blow is held, never cut flat. Where nothing is too loud, what goes in comes out as it was.
use crate::BLOCK;
use crate::meter::{LOOKS, REACH, TAPS, looks};

/// -1 dB, and a little for what the looks between two samples miss.
pub const TOP: f32 = 0.86;
/// Samples in a part, one gain to each of its ends; parts seen ahead.
const PART: usize = 32;
const AHEAD: usize = 4;
/// What is kept of a channel: the part that goes out, and those ahead.
const KEPT: usize = PART * (AHEAD + 1);
/// Under this no peak between two samples reaches the top.
const FAR: f32 = 0.47;
/// s it takes to let up most of the way.
const UP: f32 = 0.12;

pub struct Top {
    kept: [[f32; KEPT]; 8],
    /// The most each part seen may be heard at, the one before what goes out first.
    may: [f32; AHEAD + 2],
    /// What it is all heard at now.
    pub gain: f32,
    up: f32,
    between: [[f32; TAPS]; LOOKS - 1],
    /// Samples heard brought down.
    pub held: u64,
}
impl Top {
    pub fn new(rate: f32) -> Top {
        Top { kept: [[0.0; KEPT]; 8], may: [1.0; AHEAD + 2], gain: 1.0, up: 1.0 - (-(PART as f32) / (UP * rate)).exp(), between: looks(), held: 0 }
    }
    /// The highest a channel's last part stands, between its samples too (up to `REACH` samples before its end, for what comes after is not known yet), and
    /// first the end of the part before it, left over then.
    fn peak(&self, c: usize) -> [f32; 2] {
        let x = &self.kept[c];
        let most = |x: &[f32]| x.iter().fold(0.0f32, |a, v| a.max(v.abs()));
        let near = most(&x[KEPT - PART - TAPS..]);
        if near < FAR {
            return [near; 2];
        }
        let from = KEPT - PART - REACH;
        let highest = |all: std::ops::Range<usize>| {
            all.fold(0.0f32, |a, i| {
                let row = &x[i + 1 - REACH..i + 1 + REACH];
                self.between.iter().fold(a.max(x[i].abs()), |a, h| a.max(h.iter().zip(row).map(|(h, v)| h * v).sum::<f32>().abs()))
            })
        };
        [highest(from..from + REACH), highest(from + REACH..from + PART).max(most(&x[from + PART..]))]
    }
    /// A block of each of the first `ch` channels, held; what comes back is `AHEAD` parts late.
    pub fn hold(&mut self, out: &mut [[f32; BLOCK]; 8], ch: usize) {
        for p in 0..BLOCK / PART {
            let now = p * PART..(p + 1) * PART;
            for (kept, out) in self.kept.iter_mut().zip(out.iter()).take(ch) {
                kept.copy_within(PART.., 0);
                kept[KEPT - PART..].copy_from_slice(&out[now.clone()]);
            }
            let peaks = (0..ch).map(|c| self.peak(c)).fold([0.0f32; 2], |a, p| [a[0].max(p[0]), a[1].max(p[1])]);
            let [before, last] = peaks.map(|p| (TOP / p.max(TOP)).min(1.0));
            self.may.copy_within(1.., 0);
            self.may[AHEAD] = self.may[AHEAD].min(before);
            self.may[AHEAD + 1] = last;
            // (What goes out is under the first two; its end is also the next one's beginning.)
            let to = self.may[..3].iter().copied().fold(1.0, f32::min);
            let to = self.may[3..].iter().enumerate().fold(to, |a, (k, m)| a.min(m + (1.0 - m) * (k + 1) as f32 / AHEAD as f32));
            let (g0, g1) = (self.gain, to.min(self.gain + (1.0 - self.gain) * self.up));
            self.gain = if g1 > 0.9999 { 1.0 } else { g1 };
            if g0.min(g1) < 1.0 {
                self.held += PART as u64;
            }
            for (kept, out) in self.kept.iter().zip(out.iter_mut()).take(ch) {
                for (k, (o, x)) in out[now.clone()].iter_mut().zip(kept).enumerate() {
                    *o = x * (g0 + (g1 - g0) * (k + 1) as f32 / PART as f32);
                }
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RATE;

    fn held(x: &[f32]) -> (Vec<f32>, Top) {
        let mut t = Top::new(RATE);
        let mut y = Vec::new();
        for b in x.chunks_exact(BLOCK) {
            let mut out = [[0.0; BLOCK]; 8];
            out[0].copy_from_slice(b);
            t.hold(&mut out, 2);
            y.extend_from_slice(&out[0]);
        }
        (y, t)
    }
    /// The highest it stands, looked for at eight places between two samples.
    fn true_peak(x: &[f32]) -> f32 {
        let at = |t: f32| {
            let i = t.floor() as usize;
            (i - 15..i + 17)
                .map(|k| {
                    let d = std::f32::consts::PI * (t - k as f32);
                    if d.abs() < 1e-4 { x[k] } else { x[k] * d.sin() / d * (d / 32.0).cos().powi(2) }
                })
                .sum::<f32>()
        };
        (16 * 8..(x.len() - 32) * 8).map(|k| at(k as f32 / 8.0).abs()).fold(0.0, f32::max)
    }
    /// A blow that begins anywhere in a part, its end too: held all the same.
    #[test]
    fn a_sharp_blow_is_held_wherever_it_falls() {
        let mut worst = -99.0f32;
        for at in 0..PART {
            for over in [1.3f32, 2.0, 3.4, 8.0] {
                let mut x = vec![0.0; BLOCK * 12];
                for (k, v) in x[BLOCK * 6 + at..].iter_mut().take(3).enumerate() {
                    *v = over * [1.0, -0.7, 0.3][k];
                }
                let peak = 20.0 * true_peak(&held(&x).0).log10();
                worst = worst.max(peak);
            }
        }
        println!("the highest of them {worst:.2} dB");
        assert!(worst < -1.0, "{worst:.2} dB");
    }
    #[test]
    fn what_is_under_the_top_comes_out_as_it_went_in() {
        let x: Vec<f32> = (0..BLOCK * 40).map(|k| 0.8 * (k as f32 * 0.05).sin()).collect();
        let (y, t) = held(&x);
        assert_eq!((t.held, t.gain), (0, 1.0));
        assert!(y[AHEAD * PART..].iter().zip(&x).all(|(a, b)| a == b));
    }
    #[test]
    fn nothing_stands_over_a_decibel_under_the_most_and_it_is_let_up_again() {
        // (A blow out of nothing at 14 dB over, a high note whose peaks lie between its samples, then quiet.)
        let n = BLOCK * 800;
        let x: Vec<f32> = (0..n)
            .map(|k| {
                let t = k as f32 / RATE;
                let blow = if t > 0.1 { 5.0 * (-(t - 0.1) / 0.06).exp() * (t * std::f32::consts::TAU * 70.0).sin() } else { 0.0 };
                let high = if t > 0.5 && t < 0.6 { 1.6 * (k as f32 * std::f32::consts::FRAC_PI_2 + 0.785).sin() } else { 0.0 };
                blow + high + 0.1 * (t * std::f32::consts::TAU * 440.0).sin()
            })
            .collect();
        let (y, t) = held(&x);
        let peak = 20.0 * true_peak(&y).log10();
        println!("its true peak {peak:.2} dB, {} samples held", t.held);
        assert!(peak < -0.75 && peak > -3.0, "{peak}");
        assert_eq!(t.gain, 1.0);
        // (No step in it: held along a slope, not cut.)
        let step = |x: &[f32]| x.windows(2).map(|w| (w[1] - w[0]).abs()).fold(0.0, f32::max);
        let blow = (0.09 * RATE) as usize..(0.3 * RATE) as usize;
        assert!(step(&y[blow.clone()]) <= step(&x[blow]), "a click");
    }
}
