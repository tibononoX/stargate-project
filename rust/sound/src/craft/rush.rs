//! The rush of a ship that goes by near and fast, from outside it (docs/systems/the-jumper-heard.md): dull from afar, it opens to the highest pitches as the ship comes, falls faster
//! than it rose, and its lows hit a little after its highs. After what was measured of each ship's in the show: noise shaped so, nothing of the show's in it.
use base::glam::Vec3;

use super::Ship;
use crate::dsp::{Biquad, Kind, Noise, Swell, gain, smooth};
use crate::made::Drive;

/// Its bands' middles, Hz, and how sharp each is.
const BANDS: [(f32, f32); 6] = [(42.0, 0.9), (95.0, 0.8), (280.0, 0.7), (900.0, 0.6), (2600.0, 0.6), (6800.0, 0.5)];
/// So many dB each is under what it is at its nearest, `RISES` s before or `FALLS` s after.
const UNDER: [f32; 6] = [13.0, 14.0, 13.0, 15.0, 20.0, 25.0];
const RISES: f32 = 1.7;
const FALLS: f32 = 0.9;
/// At its nearest it is there whole if it is no more than so many s away at the pace it goes.
const NEAR: f32 = 0.4;
/// Under so many m/s nothing rushes; from so many on, all of it does.
const PACE: [f32; 2] = [12.0, 60.0];
/// s: its highs follow what it is told, and its lows after them.
const FOLLOWS: [f32; 6] = [0.28, 0.25, 0.07, 0.04, 0.04, 0.04];

/// At its nearest it is so much over its engine, dB.
const OVER: f32 = 5.0;
/// How loud pink noise comes out of each band (`each_band_is_as_loud_as_it_says`): asked of it as a ship comes, it would hold the game up.
const COMES_OUT: [f32; 6] = [0.0736, 0.0762, 0.0800, 0.0837, 0.0823, 0.0802];

/// Each band at its nearest, dB, all of them together near none.
fn at_its_nearest(ship: Ship) -> [f32; 6] {
    match ship {
        // (Both deep, each octave less than the one under it; the jumper's middle is the fuller.)
        Ship::Jumper => [-14.0, -2.5, -5.0, -9.0, -17.0, -25.0],
        Ship::Teltak => [-8.5, -3.0, -7.0, -11.0, -16.5, -18.0],
    }
}
/// The note that rides on it, Hz, and how loud at its nearest, dB: the jumper's own, one pure note, the same in every pass of it in the show.
fn note(ship: Ship) -> Option<(f32, f32)> {
    match ship {
        Ship::Jumper => Some((632.0, -2.5)),
        Ship::Teltak => None,
    }
}
/// Its note is so many dB under it `RISES` s before; it wavers so much, so many times a second.
const NOTE_UNDER: f32 = 15.0;
const WAVERS: (f32, f32) = (0.004, 1.5);
/// How it goes by one, from where it is (m, from the ear) and how fast it goes: how near it is to its nearest, 1 there and less by its time before or after; how much of it rushes.
pub fn rushes(at: Vec3, goes: Vec3) -> Drive {
    let fast = goes.length();
    let away = (at.length() / fast.max(1.0) - NEAR).max(0.0);
    let near = 1.0 - away / if at.dot(goes) < 0.0 { RISES } else { FALLS };
    Drive { a: near.max(-3.0), b: smooth(PACE[0], PACE[1], fast), ..Drive::default() }
}
/// Whether so fast a ship rushes at all.
pub fn is_fast(goes: Vec3) -> bool {
    goes.length() > PACE[0]
}
#[derive(Clone, Copy, Debug)]
pub struct Rush {
    /// How near its nearest, how much of it.
    pub near: f32,
    pub pace: f32,
    most: [f32; 6],
    bands: [Biquad; 6],
    /// Each band's level as the last block ended.
    was: [f32; 6],
    noise: Noise,
    note: Option<(f32, f32)>,
    /// Its note's level as the last block ended; where in its wave it is, 0 to 1; how it wavers.
    sung: f32,
    at: f32,
    wavers: Swell,
}
impl Rush {
    pub fn new(ship: Ship, d: Drive, seed: u32, rate: f32) -> Rush {
        let bands = BANDS.map(|(hz, q)| Biquad::new(Kind::Band, hz, q, rate));
        let whole = gain(crate::loudness::NOMINAL + OVER);
        let at = at_its_nearest(ship);
        let most = std::array::from_fn(|k| whole * gain(at[k]) / COMES_OUT[k]);
        let mut noise = Noise::new(seed ^ 0x7a5);
        let wavers = Swell::new(WAVERS.1, WAVERS.0, &mut noise);
        let mut r = Rush { near: d.a, pace: d.b, most, bands, was: [0.0; 6], noise, note: note(ship), sung: 0.0, at: 0.0, wavers };
        r.was = r.now();
        r
    }
    fn now(&self) -> [f32; 6] {
        std::array::from_fn(|k| self.most[k] * self.pace * gain((self.near - 1.0) * UNDER[k]))
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let n = out.len() as f32;
        let (to, was) = (self.now(), self.was);
        let now: [f32; 6] = std::array::from_fn(|k| was[k] + (to[k] - was[k]) * (1.0 - (-n / (rate * FOLLOWS[k])).exp()));
        for (i, o) in out.iter_mut().enumerate() {
            let (u, pink) = (i as f32 / n, self.noise.pink());
            *o = (0..6).map(|k| self.bands[k].run(pink) * (was[k] + (now[k] - was[k]) * u)).sum();
        }
        self.was = now;
        if let Some((hz, db)) = self.note {
            let to = std::f32::consts::SQRT_2 * self.pace * gain(crate::loudness::NOMINAL + OVER + db + (self.near - 1.0) * NOTE_UNDER);
            let (was, now) = (self.sung, self.sung + (to - self.sung) * (1.0 - (-n / (rate * FOLLOWS[2])).exp()));
            let step = hz * self.wavers.on(n / rate, &mut self.noise) / rate;
            for (i, o) in out.iter_mut().enumerate() {
                self.at = (self.at + step).fract();
                *o += (was + (now - was) * i as f32 / n) * (std::f32::consts::TAU * self.at).sin();
            }
            self.sung = now;
        }
        true
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RATE;

    #[test]
    fn each_band_is_as_loud_as_it_says() {
        let mut noise = Noise::new(5);
        let n = 1usize << 20;
        let out = BANDS.map(|(hz, q)| {
            let mut f = Biquad::new(Kind::Band, hz, q, RATE);
            ((0..n).map(|_| f64::from(f.run(noise.pink())).powi(2)).sum::<f64>() / n as f64).sqrt() as f32
        });
        println!("comes out {out:.4?}");
        assert!(out.iter().zip(COMES_OUT).all(|(a, b)| (a / b - 1.0).abs() < 0.12), "{out:.4?}");
    }
}
