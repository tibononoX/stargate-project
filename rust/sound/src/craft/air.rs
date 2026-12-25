//! The air torn past the jumper, as it is heard from outside it (docs/systems/the-jumper-heard.md): its blunt body's wake beating low, the roar along its hull, the air
//! tearing off its pods and its edges, the hiss over it. Each band climbs in pitch as it goes faster and swells in gusts of its own, on each of its sides otherwise.
use crate::dsp::{Biquad, Kind, Noise, Swell, gain};

/// One band of it: its pitch at rest, what its most speed adds, Hz; its level; the power of its speed it grows by; its gusts, so many a second, so many dB up and down.
struct Of(f32, f32, f32, f32, f32, f32);
const BANDS: [Of; 4] = [Of(50.0, 70.0, 1.9, 1.3, 1.1, 6.0), Of(150.0, 420.0, 2.1, 1.4, 2.3, 6.0), Of(600.0, 1700.0, 1.05, 1.8, 5.0, 6.5), Of(3200.0, 3300.0, 0.5, 2.6, 9.0, 7.0)];
/// All of it, in long gusts and in short ones: so many a second, so many dB up and down at its most speed.
const GUSTS: [[f32; 2]; 2] = [[0.45, 6.0], [2.6, 5.0]];
/// The highs come and go with the roar under them, as torn air's do: so much of them does.
const TORN: f32 = 0.6;
/// Under so much of the most speed the air lets it have, nothing is heard of it.
const STILL: f32 = 0.01;

#[derive(Clone, Copy, Debug)]
pub struct Air {
    bands: [Biquad; 4],
    swells: [Swell; 6],
    /// How loud each band was as the last block ended.
    was: [f32; 4],
}
impl Air {
    pub fn new(noise: &mut Noise) -> Air {
        let swell = |k: usize| BANDS.get(k).map_or(GUSTS[k % 2][0], |b| b.4);
        Air { bands: Default::default(), swells: std::array::from_fn(|k| Swell::new(swell(k), 1.0, noise)), was: [0.0; 4] }
    }
    /// Added to `out`: at `fast` of the most speed the air there lets it have.
    pub fn add(&mut self, out: &mut [f32], fast: f32, noise: &mut Noise, rate: f32) {
        if fast < STILL && self.was == [0.0; 4] {
            return;
        }
        let dt = out.len() as f32 / rate;
        let gusts: [f32; 6] = std::array::from_fn(|k| self.swells[k].on(dt, noise) - 1.0);
        let now: [f32; 4] = std::array::from_fn(|k| {
            let b = &BANDS[k];
            // (The faster, the deeper it gusts.)
            let deep = (0.6 + 0.4 * fast) * (b.5 * gusts[k] + GUSTS[0][1] * gusts[4] + GUSTS[1][1] * gusts[5]);
            if fast < STILL { 0.0 } else { b.2 * fast.powf(b.3) * gain(deep) }
        });
        for (k, (f, b)) in self.bands.iter_mut().zip(&BANDS).enumerate() {
            f.set(Kind::Band, b.0 + b.1 * fast, if k < 2 { 0.6 } else { 0.5 }, rate);
        }
        let n = out.len() as f32;
        for (i, o) in out.iter_mut().enumerate() {
            let l = |k: usize| self.was[k] + (now[k] - self.was[k]) * i as f32 / n;
            let (white, pink) = (noise.white(), noise.pink());
            let (wake, roar) = (self.bands[0].run(pink), self.bands[1].run(pink));
            let torn = 1.0 - TORN + TORN * 7.0 * roar.abs();
            *o += wake * l(0) + roar * l(1) + (self.bands[2].run(white) * l(2) + self.bands[3].run(white) * l(3)) * torn;
        }
        self.was = now;
    }
}
