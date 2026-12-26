//! What one wears and carries, and one's own breath (the web game's `foleySounds.ts`, whose figures these are): fatigues rubbing as a limb swings, pouches and a
//! buckle shifting, a leg through tall grass, air through the nose or the mouth.
use crate::dsp::Noise;
use crate::grains::{Each, Shape, Shower, Take};

/// The weave catching on itself, once or twice.
pub fn cloth(seed: u32, rate: f32) -> Take {
    let mut t = Take::new(seed, 0.3, rate);
    let (n, mut at) = (1 + (2.4 * t.noise.share()) as u32, 0.005);
    for _ in 0..n {
        let (long, high, top, level, grain) = (t.between(0.07, 0.17), t.scaled([2600.0, 5200.0]), t.between(0.3, 0.6), t.between(0.6, 1.0), t.scaled([160.0, 420.0]));
        t.rub((at, long), 1.4 * level, [450.0, high], Shape::Swing(top), (0.45, grain));
        at += t.between(0.05, 0.1);
    }
    t.heard(0.62, 20_000.0, 0.0)
}
/// Pouches and pack shifting on their straps, a buckle, something hard in a pocket: two to five small things, close together.
pub fn gear(seed: u32, rate: f32) -> Take {
    let mut t = Take::new(seed, 0.34, rate);
    let (n, mut at) = (2 + (4.0 * t.noise.share()) as u32, 0.004);
    for _ in 0..n {
        let (what, a) = (t.noise.share(), t.between(0.4, 1.0));
        if what < 0.55 {
            // (Webbing and what it holds: a soft thump.)
            let hz = t.scaled([130.0, 300.0]);
            t.knock(at, 0.45 * a, &[(hz, 0.8, 1.0)]);
            t.burst(at, 0.8 * a, 0.008, [250.0, 1500.0], 0.0015);
        } else if what < 0.85 {
            let hz = t.scaled([650.0, 1500.0]);
            t.knock(at, 0.35 * a, &[(hz, 1.8, 1.0), (hz * 1.63, 1.8, 0.5)]);
            t.burst(at, 0.5 * a, 0.0015, [500.0, 3500.0], 0.0003);
        } else {
            let (hz, cycles) = (t.scaled([2100.0, 4600.0]), t.between(4.0, 9.0));
            t.knock(at, 0.11 * a, &[(hz, cycles, 1.0), (hz * 1.47, 5.0, 0.5)]);
            t.burst(at, 0.2 * a, 0.0005, [2000.0, 9000.0], 0.0002);
        }
        t.rub((at, 0.06), 0.18 * a, [700.0, 3600.0], Shape::Hill, (0.6, 200.0));
        at += t.between(0.012, 0.07);
    }
    t.heard(2.7, 20_000.0, 0.0)
}
/// A leg through grass to the knees: a rush swelling and dying with the swing, the blades flicking back off it one by one.
pub fn brush(seed: u32, rate: f32) -> Take {
    let mut t = Take::new(seed, 0.5, rate);
    let (swing, top, level) = (t.between(0.26, 0.4), t.between(0.35, 0.55), t.between(0.7, 1.0));
    let (low, high, grain, n) = (t.scaled([1300.0, 2000.0]), t.scaled([6500.0, 9500.0]), t.scaled([180.0, 360.0]), t.between(14.0, 30.0));
    t.rub((0.006, swing), 1.4 * level, [low, high], Shape::Swing(top), (0.55, grain));
    t.shower(Shower { each: Each::Burst([0.0003, 0.0011], 2200.0, [5500.0, 10_500.0], 0.0002), n, level: 1.0, from: 0.01, over: swing, early: 1.0, shape: Shape::Swing(top), steady: false });
    t.heard(0.5, 20_000.0, 0.0)
}

/// The nose's and the open mouth's resonances (Hz, width, share), in and out.
type Tract = [(f32, f32, f32); 4];
const NOSE: [Tract; 2] = [[(980.0, 420.0, 0.5), (2300.0, 800.0, 0.8), (4100.0, 1300.0, 0.55), (6000.0, 2000.0, 0.0)], [(420.0, 260.0, 0.9), (1050.0, 380.0, 0.5), (2250.0, 700.0, 0.3), (6000.0, 2000.0, 0.0)]];
const MOUTH: [Tract; 2] = [[(880.0, 260.0, 0.55), (1650.0, 360.0, 0.8), (2850.0, 520.0, 0.75), (4300.0, 900.0, 0.5)], [(590.0, 190.0, 1.0), (1230.0, 240.0, 0.75), (2550.0, 420.0, 0.4), (3600.0, 700.0, 0.22)]];

/// Air through a throat and a mouth: no voice in it.
#[derive(Clone, Copy, Debug)]
pub struct Breath {
    tract: Tract,
    out: bool,
    /// When it is at its fullest, a share of it; how it goes off.
    top: f32,
    long: f32,
    at: f32,
    waver: f32,
    air: f32,
    y: [[f32; 2]; 4],
    noise: Noise,
}
impl Breath {
    /// `long` s, out or in; `hard`: through the mouth.
    pub fn new((out, hard): (bool, bool), long: f32, seed: u32) -> Breath {
        let mut noise = Noise::new(seed);
        let mut tract = if hard { MOUTH } else { NOSE }[usize::from(out)];
        tract.iter_mut().for_each(|b| b.0 *= 0.95 + 0.1 * noise.share());
        // (In: drawn faster and faster, then stopped. Out: let go at once, then dying away.)
        let (lo, hi) = if !out { (0.6, 0.75) } else if hard { (0.1, 0.18) } else { (0.2, 0.32) };
        Breath { tract, out, top: lo + (hi - lo) * noise.share(), long: long.max(0.15), at: 0.0, waver: 0.0, air: 0.0, y: [[0.0; 2]; 4], noise }
    }
    pub fn length(&self) -> f32 {
        self.long + 0.05
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        const PI: f32 = std::f32::consts::PI;
        for part in out.chunks_mut(32) {
            let u = self.at / self.long;
            let shape = if u < self.top { (0.5 * PI * u / self.top).sin().powf(1.6) } else { (0.5 * PI * (u - self.top) / (1.0 - self.top)).min(0.5 * PI).cos().max(0.0).powf(if self.out { 2.0 } else { 1.2 }) };
            self.waver += 0.05 * (self.noise.white() - self.waver);
            let level = 0.17 * shape * (1.0 + 1.2 * self.waver);
            // (The mouth closing a little as it ends.)
            let shut = 1.0 + if self.out { -0.1 } else { 0.06 } * u;
            let bands = self.tract.map(|(hz, wide, share)| {
                let (r, turns) = ((-PI * wide / rate).exp(), 2.0 * PI * hz * shut / rate);
                (2.0 * r * turns.cos(), -r * r, 2.0 * (1.0 - r).sqrt() * turns.sin(), share)
            });
            for o in part {
                let x = self.noise.white();
                self.air += 0.35 * (x - self.air);
                let mut v = 0.05 * self.air;
                for ((a1, a2, g, share), y) in bands.iter().zip(&mut self.y) {
                    let now = g * x + a1 * y[0] + a2 * y[1];
                    *y = [now, y[0]];
                    v += share * now;
                }
                *o = v * level;
                self.at += 1.0 / rate;
            }
        }
        self.at < self.length()
    }
}
