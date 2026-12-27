//! The small parts every sound is made of: filters, noises, delays, ramps.
use std::f32::consts::{PI, TAU};

use base::num::F8;

/// A value carried to its target over one block, no step heard.
#[derive(Clone, Copy, Debug, Default)]
pub struct Ramp {
    pub now: f32,
    pub to: f32,
}
impl Ramp {
    pub fn at(v: f32) -> Ramp {
        Ramp { now: v, to: v }
    }
    /// Its value at each of `n` samples, ending at the target.
    pub fn step(&self, n: usize) -> f32 {
        (self.to - self.now) / n as f32
    }
    pub fn land(&mut self) {
        self.now = self.to;
    }
}

/// Two poles, two zeros (RBJ's cookbook), transposed direct form II.
#[derive(Clone, Copy, Debug)]
pub struct Biquad {
    b: [f32; 3],
    a: [f32; 2],
    z: [f32; 2],
}
impl Default for Biquad {
    fn default() -> Biquad {
        Biquad { b: [1.0, 0.0, 0.0], a: [0.0, 0.0], z: [0.0; 2] }
    }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Kind {
    Low,
    High,
    Band,
    /// Gain at the shelf, dB.
    HighShelf(f32),
    LowShelf(f32),
    Peak(f32),
    /// All of it let through, its phase alone turned, once round from under it to over it.
    Turn,
}
impl Biquad {
    pub fn new(kind: Kind, hz: f32, q: f32, rate: f32) -> Biquad {
        let mut f = Biquad::default();
        f.set(kind, hz, q, rate);
        f
    }
    /// New coefficients, its state kept (moved each block without a click).
    pub fn set(&mut self, kind: Kind, hz: f32, q: f32, rate: f32) {
        let w = TAU * hz.clamp(10.0, rate * 0.49) / rate;
        let (s, c) = w.sin_cos();
        let al = s / (2.0 * q.max(0.05));
        let ([b0, b1, b2], [a0, a1, a2]) = match kind {
            Kind::Low => ([(1.0 - c) / 2.0, 1.0 - c, (1.0 - c) / 2.0], [1.0 + al, -2.0 * c, 1.0 - al]),
            Kind::High => ([(1.0 + c) / 2.0, -(1.0 + c), (1.0 + c) / 2.0], [1.0 + al, -2.0 * c, 1.0 - al]),
            Kind::Band => ([al, 0.0, -al], [1.0 + al, -2.0 * c, 1.0 - al]),
            Kind::Turn => ([1.0 - al, -2.0 * c, 1.0 + al], [1.0 + al, -2.0 * c, 1.0 - al]),
            Kind::Peak(db) => {
                let g = 10f32.powf(db / 40.0);
                ([1.0 + al * g, -2.0 * c, 1.0 - al * g], [1.0 + al / g, -2.0 * c, 1.0 - al / g])
            }
            Kind::HighShelf(db) | Kind::LowShelf(db) => {
                let g = 10f32.powf(db / 40.0);
                let r = 2.0 * g.sqrt() * al;
                let hi = matches!(kind, Kind::HighShelf(_));
                let sg = if hi { 1.0 } else { -1.0 };
                (
                    [g * ((g + 1.0) + sg * (g - 1.0) * c + r), -sg * 2.0 * g * ((g - 1.0) + sg * (g + 1.0) * c), g * ((g + 1.0) + sg * (g - 1.0) * c - r)],
                    [(g + 1.0) - sg * (g - 1.0) * c + r, sg * 2.0 * ((g - 1.0) - sg * (g + 1.0) * c), (g + 1.0) - sg * (g - 1.0) * c - r],
                )
            }
        };
        self.b = [b0 / a0, b1 / a0, b2 / a0];
        self.a = [a1 / a0, a2 / a0];
    }
    #[inline]
    pub fn run(&mut self, x: f32) -> f32 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
    pub fn block(&mut self, xs: &mut [f32]) {
        for x in xs {
            *x = self.run(*x);
        }
    }
    pub fn clear(&mut self) {
        self.z = [0.0; 2];
    }
}

/// Eight of them side by side, each its own sums, as one: what eight sounds go through, for a little over what one takes.
#[derive(Clone, Copy)]
pub struct Biquads {
    b: [F8; 3],
    a: [F8; 2],
    z: [F8; 2],
}
impl Biquads {
    /// Eight's coefficients and states.
    pub fn of(all: [Biquad; 8]) -> Biquads {
        let lanes = |f: &dyn Fn(&Biquad) -> f32| F8::of(std::array::from_fn(|l| f(&all[l])));
        Biquads { b: std::array::from_fn(|i| lanes(&|q| q.b[i])), a: std::array::from_fn(|i| lanes(&|q| q.a[i])), z: std::array::from_fn(|i| lanes(&|q| q.z[i])) }
    }
    #[inline(always)]
    pub fn run(&mut self, x: F8) -> F8 {
        let y = self.b[0] * x + self.z[0];
        self.z[0] = self.b[1] * x - self.a[0] * y + self.z[1];
        self.z[1] = self.b[2] * x - self.a[1] * y;
        y
    }
    /// Their states, to be given back to each.
    pub fn states(&self) -> [[f32; 8]; 2] {
        self.z.map(F8::array)
    }
}
impl Biquad {
    /// Its state, as eight at once left it.
    pub fn left(&mut self, z: [f32; 2]) {
        self.z = z;
    }
}

/// One pole: lows let through above `hz`'s corner, cheap.
#[derive(Clone, Copy, Debug, Default)]
pub struct OnePole {
    pub k: f32,
    pub y: f32,
}
impl OnePole {
    pub fn new(hz: f32, rate: f32) -> OnePole {
        OnePole { k: corner(hz, rate), y: 0.0 }
    }
    #[inline]
    pub fn low(&mut self, x: f32) -> f32 {
        self.y += self.k * (x - self.y);
        self.y
    }
}
/// A one-pole's share for a corner at `hz`.
pub fn corner(hz: f32, rate: f32) -> f32 {
    1.0 - (-TAU * hz.max(1.0) / rate).exp()
}

/// White, pink (Kellett's) and brown noise from one fast stream.
#[derive(Clone, Copy, Debug)]
pub struct Noise {
    s: u32,
    p: [f32; 7],
    b: f32,
}
impl Noise {
    pub fn new(seed: u32) -> Noise {
        Noise { s: seed.wrapping_mul(0x9E37_79B9) | 1, p: [0.0; 7], b: 0.0 }
    }
    /// From -1 to 1.
    #[inline]
    pub fn white(&mut self) -> f32 {
        self.s ^= self.s << 13;
        self.s ^= self.s >> 17;
        self.s ^= self.s << 5;
        (self.s as f32 / u32::MAX as f32) * 2.0 - 1.0
    }
    /// 0 to 1.
    #[inline]
    pub fn share(&mut self) -> f32 {
        0.5 + 0.5 * self.white()
    }
    #[inline]
    pub fn pink(&mut self) -> f32 {
        let w = self.white();
        let p = &mut self.p;
        p[0] = 0.99886 * p[0] + w * 0.0555179;
        p[1] = 0.99332 * p[1] + w * 0.0750759;
        p[2] = 0.96900 * p[2] + w * 0.153852;
        p[3] = 0.86650 * p[3] + w * 0.3104856;
        p[4] = 0.55000 * p[4] + w * 0.5329522;
        p[5] = -0.7616 * p[5] - w * 0.0168980;
        let out = p[0] + p[1] + p[2] + p[3] + p[4] + p[5] + p[6] + w * 0.5362;
        p[6] = w * 0.115926;
        out * 0.11
    }
    #[inline]
    pub fn brown(&mut self) -> f32 {
        self.b = (self.b + 0.02 * self.white()) / 1.02;
        self.b * 3.5
    }
}

/// A line of past samples read at a fraction of a sample (late by the way, a Doppler as it changes). Its length a power of two.
#[derive(Clone, Debug)]
pub struct Delay {
    buf: Vec<f32>,
    at: usize,
    mask: usize,
}
impl Delay {
    pub fn new(len: usize) -> Delay {
        let n = len.max(4).next_power_of_two();
        Delay { buf: vec![0.0; n], at: 0, mask: n - 1 }
    }
    pub fn len(&self) -> usize {
        self.buf.len()
    }
    pub fn is_empty(&self) -> bool {
        self.buf.is_empty()
    }
    #[inline]
    pub fn push(&mut self, x: f32) {
        self.at = (self.at + 1) & self.mask;
        self.buf[self.at] = x;
    }
    /// `late` samples ago (0: the last pushed), linear between two.
    #[inline]
    pub fn read(&self, late: f32) -> f32 {
        let late = late.clamp(0.0, (self.mask - 1) as f32);
        let i = late as usize;
        let f = late - i as f32;
        let a = self.buf[self.at.wrapping_sub(i) & self.mask];
        let b = self.buf[self.at.wrapping_sub(i + 1) & self.mask];
        a + (b - a) * f
    }
    /// `late` whole samples ago (0: the last pushed).
    #[inline]
    pub fn back(&self, late: usize) -> f32 {
        self.buf[self.at.wrapping_sub(late) & self.mask]
    }
    pub fn clear(&mut self) {
        self.buf.fill(0.0);
    }
}

/// A sound made unlike itself, as loud at every pitch: three lines in a row, each passing all of it on, late by its own (some ms).
#[derive(Clone, Debug)]
pub struct Unlike {
    lines: [Delay; 3],
    late: [usize; 3],
}
impl Unlike {
    /// `ms`: its lines' lengths.
    pub fn new(ms: [f32; 3], rate: f32) -> Unlike {
        let late = ms.map(|m| ((m * 0.001 * rate) as usize).max(1));
        Unlike { lines: late.map(|n| Delay::new(n + 2)), late }
    }
    #[inline]
    pub fn run(&mut self, x: f32) -> f32 {
        const G: f32 = 0.55;
        let mut y = x;
        for (line, late) in self.lines.iter_mut().zip(self.late) {
            let was = line.back(late - 1);
            let v = y + G * was;
            line.push(v);
            y = was - G * v;
        }
        y
    }
    pub fn clear(&mut self) {
        self.lines.iter_mut().for_each(Delay::clear);
    }
}

/// A sound turned about, as loud at every pitch and none of it late (no line in it that could ring or be heard as a room): more to one ear here and to the other there by
/// its pitches, it makes a thing wide, and leaves of the two together what it was.
#[derive(Clone, Copy, Debug)]
pub struct Turned([Biquad; 6]);
const TURNS: [f32; 6] = [170.0, 390.0, 880.0, 1950.0, 4200.0, 9000.0];
impl Turned {
    pub fn new(rate: f32) -> Turned {
        Turned(TURNS.map(|hz| Biquad::new(Kind::Turn, hz, 0.8, rate)))
    }
    #[inline]
    pub fn run(&mut self, x: f32) -> f32 {
        self.0.iter_mut().fold(x, |x, f| f.run(x))
    }
    pub fn clear(&mut self) {
        self.0.iter_mut().for_each(Biquad::clear);
    }
}

/// dB to a gain, and back.
#[inline]
pub fn gain(db: f32) -> f32 {
    10f32.powf(db / 20.0)
}
#[inline]
pub fn db(gain: f32) -> f32 {
    20.0 * gain.max(1e-12).log10()
}
/// A smooth step from 0 at `a` to 1 at `b`.
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}
/// A sine's phase moved on: `hz` at `rate`.
#[inline]
pub fn turn(phase: &mut f32, hz: f32, rate: f32) -> f32 {
    *phase += hz / rate;
    *phase -= phase.floor();
    (*phase * TAU).sin()
}
/// A raised cosine over 0..1: a gentle window.
pub fn hann(t: f32) -> f32 {
    if !(0.0..=1.0).contains(&t) { 0.0 } else { 0.5 - 0.5 * (TAU * t).cos() }
}
pub const HALF_PI: f32 = PI / 2.0;

/// A filter whose pitch moves, steady however fast it does (a state-variable one): its low, its band (as loud at its middle as what goes in) and its high part.
#[derive(Clone, Copy, Debug, Default)]
pub struct Swept {
    s: [f32; 2],
    g: f32,
    k: f32,
    a: f32,
}
impl Swept {
    #[inline]
    pub fn tune(&mut self, hz: f32, q: f32, rate: f32) {
        self.g = (std::f32::consts::PI * (hz.max(10.0) / rate).min(0.45)).tan();
        self.k = 1.0 / q;
        self.a = 1.0 / (1.0 + self.g * (self.g + self.k));
    }
    #[inline]
    pub fn run(&mut self, x: f32) -> [f32; 3] {
        let v1 = self.a * (self.s[0] + self.g * (x - self.s[1]));
        let v2 = self.s[1] + self.g * v1;
        self.s = [2.0 * v1 - self.s[0], 2.0 * v2 - self.s[1]];
        [v2, v1 * self.k, x - self.k * v1 - v2]
    }
}
/// What white noise (`Noise::white`) is multiplied by for a power of one once through a band at `hz`, `q` narrow.
pub fn even(hz: f32, q: f32, rate: f32) -> f32 {
    (3.0 * 0.5 * rate * q / (1.571 * hz)).sqrt()
}

/// What swells and sinks round one, so many times a second, never twice alike.
#[derive(Clone, Copy, Debug)]
pub struct Swell {
    per: f32,
    deep: f32,
    ends: [f32; 2],
    u: f32,
}
impl Swell {
    pub fn new(per: f32, deep: f32, noise: &mut Noise) -> Swell {
        let of = |n: &mut Noise| 1.0 + deep * n.white();
        Swell { per, deep, ends: [of(noise), of(noise)], u: noise.share() }
    }
    /// On by `dt` s; what it is then.
    pub fn on(&mut self, dt: f32, noise: &mut Noise) -> f32 {
        self.u += dt * self.per;
        if self.u >= 1.0 {
            self.u = self.u.fract();
            self.ends = [self.ends[1], 1.0 + self.deep * noise.white()];
        }
        self.ends[0] + (self.ends[1] - self.ends[0]) * smooth(0.0, 1.0, self.u)
    }
}
