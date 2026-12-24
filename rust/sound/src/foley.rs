//! What one's body and hands make: steps on each ground, cloth, gear, breath; keys and beeps; and the jumper's drive.
use crate::dsp::{Biquad, Kind, Noise, OnePole, hann, smooth, turn};

/// What lies underfoot, as it sounds.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Ground {
    Grass,
    Dirt,
    Gravel,
    Rock,
    Sand,
    Snow,
    Ice,
    Mud,
    Water,
    Metal,
    Wood,
    Litter,
}
pub const GROUNDS: [Ground; 12] =
    [Ground::Grass, Ground::Dirt, Ground::Gravel, Ground::Rock, Ground::Sand, Ground::Snow, Ground::Ice, Ground::Mud, Ground::Water, Ground::Metal, Ground::Wood, Ground::Litter];
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HitKind {
    /// A foot set down, `force` 0 to 1 (a walk's heel some 0.4).
    Step(Ground, f32),
    Scuff(Ground),
    Land(Ground, f32),
    Cloth,
    Gear,
    /// Breath out (or in), so long, s.
    Breath(bool, f32),
    Key,
    /// A tone, Hz, so long, s.
    Beep(f32, f32),
    /// The jumper's ramp or hatch met its stop.
    Clunk,
    /// Its drive going over to another mode: a low note that swells and dies, Hz.
    Shift(f32),
}
/// How a hit is made: its noise (band, how long), grains in it, its thump below, rings above.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Recipe {
    len: f32,
    band: (f32, f32, f32),
    grains: (f32, f32),
    thump: (f32, f32, f32),
    modes: [(f32, f32, f32); 3],
}
const NO: (f32, f32, f32) = (0.0, 0.0, 0.0);
const fn r(len: f32, band: (f32, f32, f32), grains: (f32, f32), thump: (f32, f32, f32), modes: [(f32, f32, f32); 3]) -> Recipe {
    Recipe { len, band, grains, thump, modes }
}
fn of_ground(g: Ground) -> Recipe {
    use Ground::*;
    match g {
        Grass => r(0.18, (3500.0, 0.6, 0.7), (60.0, 0.006), (90.0, 0.35, 0.03), [NO; 3]),
        Dirt => r(0.12, (900.0, 0.8, 0.6), (0.0, 0.0), (80.0, 0.8, 0.04), [NO; 3]),
        Gravel => r(0.2, (2500.0, 1.0, 0.3), (250.0, 0.003), (100.0, 0.4, 0.03), [NO; 3]),
        Rock => r(0.08, (1800.0, 1.5, 0.7), (0.0, 0.0), (140.0, 0.5, 0.02), [(1200.0, 0.03, 0.2), NO, NO]),
        Sand => r(0.2, (2200.0, 0.5, 0.6), (400.0, 0.002), (70.0, 0.3, 0.03), [NO; 3]),
        Snow => r(0.25, (1400.0, 0.7, 0.5), (300.0, 0.004), (60.0, 0.3, 0.04), [NO; 3]),
        Ice => r(0.1, (3000.0, 2.0, 0.4), (0.0, 0.0), (150.0, 0.3, 0.02), [(2400.0, 0.08, 0.3), (3700.0, 0.05, 0.2), NO]),
        Mud => r(0.25, (500.0, 1.0, 0.6), (30.0, 0.02), (60.0, 0.8, 0.06), [NO; 3]),
        Water => r(0.3, (1200.0, 0.5, 0.7), (80.0, 0.01), (70.0, 0.5, 0.05), [(900.0, 0.02, 0.15), NO, NO]),
        Metal => r(0.25, (2000.0, 2.0, 0.3), (0.0, 0.0), (110.0, 0.6, 0.03), [(420.0, 0.25, 0.4), (1130.0, 0.18, 0.3), (2350.0, 0.12, 0.2)]),
        Wood => r(0.15, (1000.0, 1.0, 0.5), (0.0, 0.0), (120.0, 0.6, 0.05), [(650.0, 0.06, 0.3), NO, NO]),
        Litter => r(0.22, (3000.0, 0.7, 0.6), (200.0, 0.005), (80.0, 0.3, 0.03), [NO; 3]),
    }
}
fn recipe(kind: HitKind) -> Recipe {
    match kind {
        HitKind::Step(g, f) => {
            let mut x = of_ground(g);
            x.len *= 0.7 + 0.6 * f;
            x
        }
        HitKind::Scuff(g) => {
            let mut x = of_ground(g);
            x.len *= 1.8;
            x.thump.1 *= 0.2;
            x
        }
        HitKind::Land(g, f) => {
            let mut x = of_ground(g);
            x.len *= 1.4;
            x.thump = (x.thump.0 * 0.7, 1.0, 0.08 + 0.04 * f);
            x
        }
        HitKind::Cloth => r(0.3, (2500.0, 0.5, 0.5), (80.0, 0.01), NO, [NO; 3]),
        HitKind::Gear => r(0.1, (5000.0, 3.0, 0.4), (0.0, 0.0), NO, [(2800.0, 0.05, 0.4), (4100.0, 0.04, 0.3), NO]),
        HitKind::Breath(out, s) => r(s, (if out { 1200.0 } else { 1800.0 }, 0.4, 0.8), (0.0, 0.0), NO, [NO; 3]),
        HitKind::Key => r(0.03, (3000.0, 1.0, 1.2), (0.0, 0.0), (200.0, 0.8, 0.01), [NO; 3]),
        HitKind::Beep(hz, s) => r(s, NO, (0.0, 0.0), NO, [(hz, s, 0.5), NO, NO]),
        HitKind::Shift(hz) => r(1.3, NO, (0.0, 0.0), NO, [(hz, 1.3, 0.62), (2.0 * hz, 1.3, 0.26), (3.01 * hz, 1.3, 0.09)]),
        HitKind::Clunk => r(0.4, (1500.0, 1.5, 0.25), (0.0, 0.0), (50.0, 0.6, 0.12), [(300.0, 0.3, 0.25), (870.0, 0.2, 0.2), (1900.0, 0.1, 0.1)]),
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    x: Recipe,
    breath: bool,
    beep: bool,
    t: f32,
    noise: Noise,
    band: Biquad,
    grain: f32,
    phase: [f32; 4],
}
impl Hit {
    pub fn new(kind: HitKind, seed: u32, rate: f32) -> Hit {
        let mut x = recipe(kind);
        let mut noise = Noise::new(seed);
        // (Never twice the same: a few cents and a little length either way.)
        let vary = 0.92 + 0.16 * noise.share();
        x.band.0 *= vary;
        x.len *= 2.0 - vary;
        let band = if x.band.2 > 0.0 { Biquad::new(Kind::Band, x.band.0, x.band.1, rate) } else { Biquad::default() };
        Hit { x, breath: matches!(kind, HitKind::Breath(..)), beep: matches!(kind, HitKind::Beep(..) | HitKind::Shift(_)), t: 0.0, noise, band, grain: 0.0, phase: [0.0; 4] }
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let x = self.x;
        let end = x.len.max(x.thump.2 * 6.0).max(x.modes.iter().map(|m| m.1 * 5.0).fold(0.0, f32::max));
        for o in out.iter_mut() {
            let t = self.t;
            let env = if self.breath || self.beep { hann(t / x.len).sqrt() } else { smooth(0.0, 0.002, t) * (-t / (x.len / 3.0)).exp() };
            let mut s = 0.0;
            if x.band.2 > 0.0 {
                let mut n = self.noise.white();
                if x.grains.0 > 0.0 {
                    if self.noise.share() < x.grains.0 / rate {
                        self.grain = 1.0;
                    }
                    self.grain *= (-1.0 / (x.grains.1 * rate)).exp();
                    n *= 0.35 + 1.6 * self.grain;
                }
                s += self.band.run(n) * x.band.2 * 2.2;
            }
            if x.thump.1 > 0.0 {
                s += turn(&mut self.phase[0], x.thump.0 * (1.0 + 0.5 * (-t / x.thump.2).exp()), rate) * x.thump.1 * (-t / x.thump.2).exp() / env.max(1e-3) * smooth(0.0, 0.002, t);
            }
            for (i, m) in x.modes.iter().enumerate().filter(|(_, m)| m.2 > 0.0) {
                let e = if self.beep { 1.0 } else { (-t / m.1).exp() / env.max(1e-3) };
                s += turn(&mut self.phase[i + 1], m.0, rate) * m.2 * e;
            }
            *o = s * env * 0.9;
            self.t += 1.0 / rate;
        }
        self.t < end
    }
}

/// The jumper's drive: a deep hum, higher and rougher the harder it strains, its turbines' whine with it, quiet as it coasts however fast; wound up from
/// nothing as it starts and down again as it stops, its turbines heard doing it; the air over its hull, by how hard it presses there (`sim::felt`), its
/// engine on or off: none in space.
#[derive(Clone, Copy, Debug)]
pub struct Engine {
    /// How hard it strains, how hard the air presses on it, each 0 to 1.
    pub strain: f32,
    pub press: f32,
    /// How far up it is wound, 0 stopped to 1.
    pub up: f32,
    winds: OnePole,
    noise: Noise,
    whine: Biquad,
    rush: Biquad,
    hum: OnePole,
    phase: [f32; 6],
}
impl Engine {
    pub fn new(seed: u32, rate: f32) -> Engine {
        Engine { strain: 0.0, press: 0.0, up: 1.0, winds: OnePole { y: 1.0, ..OnePole::new(6.0, rate) }, noise: Noise::new(seed), whine: Biquad::default(), rush: Biquad::default(), hum: OnePole::new(2.0, rate), phase: [0.0; 6] }
    }
    /// The same, wound so far up as it is first heard: at a hatch, it is not started again.
    pub fn wound(mut self, up: f32) -> Engine {
        (self.up, self.winds.y) = (up, up);
        self
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let up = self.up.clamp(0.0, 1.0);
        let t = self.strain.clamp(0.0, 1.0);
        // (As its speed is to the most that air lets it go: what presses goes by the square of it.)
        let over = self.press.clamp(0.0, 1.0).sqrt();
        self.whine.set(Kind::Band, (2200.0 + 1800.0 * t) * (0.2 + 0.8 * self.winds.y), 10.0, rate);
        self.rush.set(Kind::Low, 280.0 + 5000.0 * over, 0.6, rate);
        let air = smooth(0.02, 0.95, over);
        for o in out.iter_mut() {
            let (now, u) = (self.hum.low(t), self.winds.low(up));
            let f = (46.0 + 38.0 * now) * (0.3 + 0.7 * u);
            let mut s = 0.0;
            for h in 1..=4 {
                s += turn(&mut self.phase[h - 1], f * h as f32 * (1.0 + 0.004 * h as f32), rate) / h as f32;
            }
            // (It labours: some twenty beats a second in its hum, as deep as it strains.)
            let beat = 0.85 + 0.15 * turn(&mut self.phase[5], 0.7 + 0.5 * t, rate) + 0.22 * now * turn(&mut self.phase[4], 17.0 + 7.0 * t, rate);
            let n = self.noise.white();
            let whines = (0.08 + 0.92 * now) * u + 1.2 * u * (1.0 - u);
            let all = s * 0.32 * beat * (0.3 + 0.7 * now) * u * u.sqrt() + self.whine.run(n) * 0.9 * whines + self.rush.run(self.noise.pink()) * 3.2 * air;
            // (Its loudest rounded off, both at their hardest.)
            *o = (0.92 * all).tanh();
        }
        true
    }
}
