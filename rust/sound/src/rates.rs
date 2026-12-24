//! From the rate all is made and mixed at (`RATE`) to the device's own: a device at 44.1 kHz else heard everything 8 % low and slow.
use std::f64::consts::PI;

use crate::RATE;

/// Samples to each side of where it is read; places between two samples told apart (read between those too).
const REACH: usize = 12;
const TAPS: usize = 2 * REACH;
const PLACES: usize = 64;
const CHANNELS: usize = 8;

pub struct Rates {
    /// Samples made for one that goes out; how far past the middle of what is kept it reads.
    by: f64,
    at: f64,
    /// A sine over its angle under a window, at each place.
    looks: Vec<[f32; TAPS]>,
    /// The last samples of each channel, twice over, so that they always lie in a row.
    kept: [[f32; 2 * TAPS]; CHANNELS],
    next: usize,
}
impl Rates {
    /// To a device that takes `to` samples a second; none where it takes them as they are made.
    pub fn to(to: f32) -> Option<Rates> {
        if (to - RATE).abs() < 1.0 || to < 1000.0 {
            return None;
        }
        let by = f64::from(RATE) / f64::from(to);
        // (To a slower one, what it cannot hold is left out.)
        let top = (1.0 / by).min(1.0);
        let looks = (0..=PLACES).map(|k| {
            let off = k as f64 / PLACES as f64;
            let h: [f64; TAPS] = std::array::from_fn(|i| {
                let x = i as f64 - (REACH as f64 - 1.0) - off;
                let sine = if x.abs() < 1e-9 { 1.0 } else { (PI * x * top).sin() / (PI * x * top) };
                sine * (0.5 * PI * (x / REACH as f64).clamp(-1.0, 1.0)).cos().powi(2)
            });
            let sum = h.iter().sum::<f64>();
            h.map(|v| (v / sum) as f32)
        });
        Some(Rates { by, at: 0.0, looks: looks.collect(), kept: [[0.0; 2 * TAPS]; CHANNELS], next: 0 })
    }
    /// The next sample of each channel that goes out, `made` giving the next of those mixed.
    pub fn next(&mut self, out: &mut [f32], mut made: impl FnMut(&mut [f32])) {
        self.at += self.by;
        let ch = out.len().min(CHANNELS);
        while self.at >= 1.0 {
            self.at -= 1.0;
            made(&mut out[..ch]);
            for (kept, x) in self.kept.iter_mut().zip(out.iter()) {
                (kept[self.next], kept[self.next + TAPS]) = (*x, *x);
            }
            self.next = (self.next + 1) % TAPS;
        }
        let k = self.at * PLACES as f64;
        let (i, u) = (k as usize, k.fract() as f32);
        let (a, b) = (&self.looks[i], &self.looks[i + 1]);
        for (kept, o) in self.kept.iter().zip(&mut out[..ch]) {
            let row = &kept[self.next..self.next + TAPS];
            *o = row.iter().zip(a.iter().zip(b)).map(|(x, (a, b))| x * (a + (b - a) * u)).sum();
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What a tone of `hz` made at `RATE` is on a device of `to`: how loud against what it was, dB, and how far off its own pitch, by what is left once a tone
    /// of just that pitch is taken away, dB.
    fn tone(hz: f32, to: f32) -> (f32, f32) {
        let mut r = Rates::to(to).unwrap_or_else(|| panic!("{to}: as it is made"));
        let mut n = 0u32;
        let y: Vec<f64> = (0..to as usize)
            .map(|_| {
                let mut out = [0.0; 2];
                r.next(&mut out, |x| {
                    x.fill((std::f64::consts::TAU * f64::from(hz) * f64::from(n) / f64::from(RATE)).sin() as f32);
                    n += 1;
                });
                assert_eq!(out[0], out[1]);
                f64::from(out[0])
            })
            .skip(200)
            .collect();
        let w = std::f64::consts::TAU * f64::from(hz) / f64::from(to);
        let (s, c) = y.iter().enumerate().fold((0.0, 0.0), |(s, c), (k, v)| (s + v * (w * k as f64).sin(), c + v * (w * k as f64).cos()));
        let (s, c) = (2.0 * s / y.len() as f64, 2.0 * c / y.len() as f64);
        let left = y.iter().enumerate().map(|(k, v)| (v - s * (w * k as f64).sin() - c * (w * k as f64).cos()).powi(2)).sum::<f64>() / y.len() as f64;
        ((20.0 * s.hypot(c).log10()) as f32, (10.0 * (2.0 * left).log10()) as f32)
    }
    #[test]
    fn a_device_of_another_rate_hears_every_pitch_as_it_was_made() {
        assert!(Rates::to(RATE).is_none());
        for to in [44_100.0, 96_000.0, 192_000.0] {
            for hz in [100.0, 1000.0, 8000.0, 15_000.0] {
                let (loud, off) = tone(hz, to);
                println!("{to} Hz, a tone of {hz} Hz: {loud:.2} dB, all else {off:.0} dB");
                assert!(loud.abs() < 0.5 && off < -55.0, "{hz} Hz to {to}: {loud} {off}");
            }
        }
    }
}
