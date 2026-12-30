//! The air rushing out of a ship's room, or into it, by an opening (docs/systems/the-jumper-heard.md): a jet's own roar, broad, its pitch by how wide the hole is, a hiss by a crack and a low roar by
//! an open ramp; its level by how much goes through.
use crate::dsp::{Biquad, Kind, Noise, Swell, gain};

/// Its middle is where a jet's is: a fifth of how often its air goes its own width, at the speed of sound. No lower nor higher than so, Hz.
const FIFTH: f32 = 0.2 * 340.0;
const ENDS: [f32; 2] = [70.0, 5200.0];
/// Its three bands: how many times its middle, how loud.
const BANDS: [[f32; 2]; 3] = [[1.0, 2.2], [2.7, 1.1], [7.0, 0.45]];
/// It beats unevenly: so many a second, so many dB up and down.
const BEATS: [[f32; 2]; 2] = [[3.1, 3.5], [11.0, 3.0]];
/// It comes and goes no faster than so, s.
const COMES: f32 = 0.05;
/// So much a second makes so many dB more than the table's row has, for each ten times as much; the most of it, dB.
const LEAST: f32 = 0.01;
const TENFOLD: f32 = 8.0;
const MOST: f32 = 26.0;

/// How it is heard, so much going through, kg/s, by a hole so big, m²: how much louder than its row, dB (none: not heard); its middle, Hz.
pub fn heard(kg: f32, wide: f32) -> Option<[f32; 2]> {
    let db = TENFOLD * (kg / LEAST).max(1e-9).log10();
    (db > -12.0 && wide > 0.0).then(|| [db.min(MOST), (FIFTH / (4.0 * wide / std::f32::consts::PI).sqrt()).clamp(ENDS[0], ENDS[1])])
}
#[derive(Clone, Copy, Debug)]
pub struct Leak {
    /// Its middle, Hz, as it is told and as it is.
    pub told: f32,
    at: f32,
    up: f32,
    bands: [Biquad; 3],
    beats: [Swell; 2],
    noise: Noise,
}
impl Leak {
    pub fn new(middle: f32, seed: u32) -> Leak {
        let mut noise = Noise::new(seed);
        let beats = BEATS.map(|b| Swell::new(b[0], 1.0, &mut noise));
        Leak { told: middle, at: middle, up: 0.0, bands: Default::default(), beats, noise }
    }
    /// It goes on till it is stopped.
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let dt = out.len() as f32 / rate;
        self.at += (self.told - self.at) * (dt / COMES).min(1.0);
        let beats: f32 = self.beats.iter_mut().zip(BEATS).map(|(s, b)| b[1] * (s.on(dt, &mut self.noise) - 1.0)).sum();
        for (f, b) in self.bands.iter_mut().zip(BANDS) {
            f.set(Kind::Band, (b[0] * self.at).min(12_000.0), 0.45, rate);
        }
        let (was, now) = (self.up, gain(beats).min(2.0));
        self.up = was + (now - was) * (dt / COMES).min(1.0);
        let n = out.len() as f32;
        for (i, o) in out.iter_mut().enumerate() {
            let up = was + (self.up - was) * i as f32 / n;
            let x = self.noise.pink();
            *o = up * self.bands.iter_mut().zip(BANDS).map(|(f, b)| b[1] * f.run(x)).sum::<f32>();
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Louder the more goes through, higher the smaller the hole; none where next to nothing goes.
    #[test]
    fn it_is_louder_by_more_and_higher_by_a_crack() {
        let [[crack, high], [ramp, low]] = [(0.015, 1e-4), (400.0, 3.0)].map(|(through, falls)| heard(through, falls).unwrap_or_else(|| panic!("silent")));
        assert!(ramp > crack + 15.0 && high > 40.0 * low, "{crack} dB {high} Hz, {ramp} dB {low} Hz");
        assert_eq!((heard(1e-6, 1.0), heard(1.0, 0.0)), (None, None));
    }
    /// It is all there, loud enough and never past full.
    #[test]
    fn it_roars_whole() {
        for hz in [70.0, 600.0, 5200.0] {
            let (mut l, mut all) = (Leak::new(hz, 5), vec![0.0; 48_000]);
            all.chunks_mut(256).for_each(|c| assert!(l.fill(c, 48_000.0)));
            let loud = (all[4800..].iter().map(|x| x * x).sum::<f32>() / 43_200.0).sqrt();
            assert!((0.03..0.6).contains(&loud) && all.iter().all(|x| x.abs() < 4.0), "{hz} Hz: {loud}");
        }
    }
}
