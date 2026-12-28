//! What tears as a ship passes right by one (docs/systems/the-jumper-heard.md): short bursts at every pitch at once, one after another and never evenly, fewer and fewer a second as it
//! goes: a rip, where plain noise only rushes. After what was measured in the show: from 1 to 10 kHz all of it bursts together there, for half a second, and at no other moment.
use crate::BLOCK;
use crate::dsp::{Biquad, Kind, Noise, OnePole, Swell};

/// So many bursts a second as it comes and as it goes; how unevenly, of the time between two; how loud the softest is, of the loudest.
const EACH: [f32; 2] = [75.0, 28.0];
const UNEVEN: f32 = 0.45;
const SOFTEST: f32 = 0.35;
/// s: how fast one comes, how long it lasts.
const COMES: f32 = 0.0007;
const LASTS: f32 = 0.009;
/// All of them flutter: so many times a second, so deep.
const FLUTTERS: (f32, f32) = (26.0, 0.55);
/// What bursts: noise over and under so many Hz, driven so hard.
const FROM: f32 = 260.0;
const TO: f32 = 3800.0;
const HARD: f32 = 2.2;
/// How loud pink noise comes out between those.
const PINK: f32 = 0.17;
/// How loud it comes out (`it_is_as_loud_as_it_says`).
pub const COMES_OUT: f32 = 0.3167;

#[derive(Clone, Copy, Debug)]
pub struct Tears {
    /// s till the next; how loud the last still is, and how loud it is heard.
    next: f32,
    left: f32,
    is: f32,
    flutters: Swell,
    /// How it fluttered as the last block ended.
    was: f32,
    bands: [Biquad; 2],
    soft: OnePole,
}
impl Tears {
    pub fn new(noise: &mut Noise, rate: f32) -> Tears {
        Tears {
            next: 0.0,
            left: 0.0,
            is: 0.0,
            flutters: Swell::new(FLUTTERS.0, FLUTTERS.1, noise),
            was: 1.0,
            bands: [Biquad::new(Kind::High, FROM, 0.7, rate), Biquad::new(Kind::Low, TO, 0.6, rate)],
            soft: OnePole::new(7000.0, rate),
        }
    }
    /// A block of it, `gone` of the way from its coming to its going (0 to 1): each sample's burst, near 0 to 1, and what is heard of the bursts themselves.
    pub fn block(&mut self, gone: f32, bursts: &mut [f32], out: &mut [f32], noise: &mut Noise, rate: f32) {
        let n = out.len().min(BLOCK);
        let each = EACH[0] * (EACH[1] / EACH[0]).powf(gone);
        let (up, down) = (1.0 - (-1.0 / (COMES * rate)).exp(), (-1.0 / (LASTS * rate)).exp());
        let now = self.flutters.on(n as f32 / rate, noise);
        for (i, (b, o)) in bursts.iter_mut().zip(out.iter_mut()).take(n).enumerate() {
            self.next -= 1.0 / rate;
            if self.next <= 0.0 {
                self.next += (1.0 + UNEVEN * noise.white()) / each;
                self.left = self.left.max(SOFTEST + (1.0 - SOFTEST) * noise.share());
            }
            self.left *= down;
            self.is += (self.left - self.is) * up;
            *b = self.is * (self.was + (now - self.was) * i as f32 / n as f32);
            let x = self.bands[0].run(noise.pink());
            let x = (HARD * self.bands[1].run(x) / PINK * *b).tanh();
            *o = self.soft.low(x);
        }
        self.was = now;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RATE;

    #[test]
    fn it_is_as_loud_as_it_says() {
        let mut noise = Noise::new(9);
        let mut t = Tears::new(&mut noise, RATE);
        let (mut sum, mut bursts, mut out) = (0.0, [0.0; BLOCK], [0.0; BLOCK]);
        for _ in 0..4000 {
            t.block(0.4, &mut bursts, &mut out, &mut noise, RATE);
            sum += out.iter().map(|v| v * v).sum::<f32>() / BLOCK as f32;
        }
        let is = (sum / 4000.0f32).sqrt();
        println!("tears come out {is:.4}");
        assert!((is / COMES_OUT - 1.0).abs() < 0.12, "{is:.4}");
    }
}
