//! What is made under the gate's and the DHD's recordings (the owner, 2026-12-24: "make the gate and dhd sound less "closed" and more wide"): each recording is
//! one channel, dull over 4 kHz, with nothing under 50 Hz, and the open wormhole's holds nothing over 500 Hz. So: a chevron's own clack from where it stands on
//! the ring, the gate's weight, felt; the air the kawoosh throws before it and to its sides; the shimmer of the open pool; the DHD's stone under one's hand. Each
//! in step with its recording, whose bursts were measured (s from its start).
use crate::dsp::{Biquad, Kind, Noise, Swept, even, smooth, turn};

/// A stroke of one: from `at` s, up in `rise`, then falling by `fall`; its pitch going from `hz` to `to` over `over` s; `q`: noise through a band so narrow,
/// or none: a pure tone; `k`: how loud, by its mean power.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Stroke {
    at: f32,
    rise: f32,
    fall: f32,
    hz: f32,
    to: f32,
    over: f32,
    q: f32,
    k: f32,
}
const fn tone(at: f32, (rise, fall): (f32, f32), (hz, to, over): (f32, f32, f32), k: f32) -> Stroke {
    Stroke { at, rise, fall, hz, to, over, q: 0.0, k }
}
const fn air(at: f32, (rise, fall): (f32, f32), (hz, to, over): (f32, f32, f32), q: f32, k: f32) -> Stroke {
    Stroke { at, rise, fall, hz, to, over, q, k }
}
impl Stroke {
    fn loud(&self, t: f32) -> f32 {
        let t = t - self.at;
        if t <= 0.0 { 0.0 } else { self.k * smooth(0.0, self.rise, t) * (-(t - self.rise).max(0.0) / self.fall).exp() }
    }
    fn pitch(&self, t: f32) -> f32 {
        self.hz * (self.to / self.hz).powf(smooth(0.0, self.over.max(1e-3), t - self.at))
    }
    fn ends(&self) -> f32 {
        self.at + self.rise + 7.0 * self.fall
    }
}

/// What of the gate's or the DHD's it is under.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Under {
    /// A chevron's lock: its clack, at its place on the ring; the ring's weight under it.
    Clack,
    Chevron,
    /// The kawoosh: its weight; the air it throws.
    Blast,
    Thrown,
    /// The wormhole gone: the pool drawn in, then out as it snaps.
    Drawn,
    Snap,
    /// Something met the iris.
    Struck,
    /// The DHD: a key's stone, its glass; its dome as it charges the gate; refused.
    Key,
    Dome,
    Refused,
}
pub const ALL: [Under; 10] = [Under::Clack, Under::Chevron, Under::Blast, Under::Thrown, Under::Drawn, Under::Snap, Under::Struck, Under::Key, Under::Dome, Under::Refused];
/// The most strokes one has.
const MOST: usize = 8;
impl Under {
    pub const fn strokes(self) -> &'static [Stroke] {
        match self {
            Under::Clack => {
                const {
                    &[
                        air(0.0, (0.002, 0.024), (3600.0, 2700.0, 0.05), 1.1, 0.30),
                        air(0.0, (0.002, 0.05), (980.0, 620.0, 0.08), 1.0, 0.24),
                        tone(0.0, (0.002, 0.075), (742.0, 742.0, 1.0), 0.07),
                        tone(0.0, (0.002, 0.06), (1187.0, 1187.0, 1.0), 0.06),
                        tone(0.0, (0.002, 0.045), (1693.0, 1693.0, 1.0), 0.05),
                        tone(0.0, (0.002, 0.035), (2411.0, 2411.0, 1.0), 0.04),
                        air(0.115, (0.002, 0.03), (2300.0, 1500.0, 0.05), 1.0, 0.11),
                    ]
                }
            }
            Under::Chevron => {
                const {
                    &[
                        tone(0.0, (0.006, 0.17), (66.0, 41.0, 0.12), 0.24),
                        tone(0.0, (0.02, 0.3), (33.0, 30.0, 0.3), 0.13),
                        air(0.0, (0.004, 0.13), (260.0, 120.0, 0.15), 0.8, 0.11),
                        // (The ring itself, struck: notes that make no chord.)
                        tone(0.0, (0.01, 0.5), (96.5, 96.5, 1.0), 0.05),
                        tone(0.0, (0.01, 0.4), (143.0, 143.0, 1.0), 0.035),
                        tone(0.0, (0.01, 0.32), (211.0, 211.0, 1.0), 0.025),
                        tone(0.0, (0.01, 0.26), (298.0, 298.0, 1.0), 0.018),
                    ]
                }
            }
            Under::Blast => {
                const {
                    &[
                        tone(0.5, (0.02, 0.75), (58.0, 27.0, 0.5), 0.23),
                        air(0.5, (0.03, 0.85), (130.0, 62.0, 0.7), 0.7, 0.16),
                        tone(1.3, (0.25, 0.35), (34.0, 47.0, 0.4), 0.13),
                        tone(2.5, (0.6, 1.2), (40.0, 36.0, 1.5), 0.09),
                    ]
                }
            }
            Under::Thrown => {
                const {
                    &[
                        // (Drawn in as it forms, thrown, its spray, drawn back, then the wash of the pool as it settles.)
                        air(0.0, (0.47, 0.03), (260.0, 1500.0, 0.5), 1.0, 0.07),
                        air(0.5, (0.014, 0.38), (2500.0, 420.0, 0.7), 0.6, 0.25),
                        air(0.5, (0.01, 0.17), (6800.0, 3900.0, 0.4), 0.8, 0.11),
                        air(0.75, (0.25, 0.5), (5400.0, 2600.0, 1.0), 0.9, 0.08),
                        air(1.12, (0.4, 0.06), (480.0, 2600.0, 0.45), 1.1, 0.13),
                        air(2.5, (0.8, 1.1), (900.0, 1500.0, 1.2), 0.6, 0.06),
                    ]
                }
            }
            Under::Drawn => {
                const {
                    &[
                        air(0.0, (1.1, 0.14), (300.0, 1900.0, 1.15), 0.9, 0.17),
                        air(0.4, (0.8, 0.1), (2200.0, 6200.0, 0.8), 1.0, 0.09),
                        air(2.18, (0.05, 0.28), (3000.0, 650.0, 0.5), 0.6, 0.24),
                        air(2.18, (0.03, 0.12), (6500.0, 4200.0, 0.3), 0.8, 0.10),
                    ]
                }
            }
            Under::Snap => {
                const { &[tone(0.7, (0.45, 0.2), (37.0, 45.0, 0.5), 0.13), tone(2.18, (0.03, 0.5), (72.0, 31.0, 0.4), 0.24), air(2.18, (0.02, 0.4), (150.0, 70.0, 0.4), 0.7, 0.14)] }
            }
            Under::Struck => {
                const {
                    &[
                        tone(0.0, (0.004, 0.2), (74.0, 38.0, 0.15), 0.24),
                        air(0.0, (0.002, 0.06), (1500.0, 500.0, 0.1), 0.8, 0.14),
                        tone(0.0, (0.004, 0.55), (163.0, 163.0, 1.0), 0.05),
                        tone(0.0, (0.004, 0.4), (377.0, 377.0, 1.0), 0.03),
                    ]
                }
            }
            Under::Key => {
                const {
                    &[
                        tone(0.0, (0.002, 0.045), (120.0, 74.0, 0.05), 0.24),
                        air(0.0, (0.002, 0.03), (460.0, 300.0, 0.05), 1.0, 0.14),
                        air(0.0, (0.001, 0.012), (4200.0, 3000.0, 0.03), 0.9, 0.12),
                        tone(0.0, (0.008, 0.26), (1046.0, 1046.0, 1.0), 0.032),
                        tone(0.0, (0.008, 0.16), (2887.0, 2887.0, 1.0), 0.016),
                    ]
                }
            }
            Under::Dome => {
                const {
                    &[
                        tone(0.0, (0.45, 0.5), (43.0, 66.0, 0.55), 0.21),
                        air(0.05, (0.44, 0.09), (480.0, 3200.0, 0.5), 1.2, 0.12),
                        tone(0.1, (0.4, 0.5), (392.0, 392.0, 1.0), 0.035),
                        tone(0.14, (0.4, 0.45), (590.0, 590.0, 1.0), 0.028),
                        tone(0.18, (0.4, 0.4), (787.0, 787.0, 1.0), 0.02),
                        tone(0.22, (0.4, 0.35), (1183.0, 1183.0, 1.0), 0.013),
                    ]
                }
            }
            Under::Refused => {
                const { &[tone(0.015, (0.01, 0.28), (92.0, 48.0, 0.3), 0.24), air(0.015, (0.006, 0.16), (420.0, 180.0, 0.2), 0.8, 0.12), tone(1.365, (0.02, 0.4), (70.0, 38.0, 0.4), 0.19)] }
            }
        }
    }
}

/// One of them, played once: from so many s after it is asked for, its notes over 500 Hz so much higher.
#[derive(Clone, Copy, Debug)]
pub struct Great {
    pub of: Under,
    t: f32,
    tuned: f32,
    noise: Noise,
    phases: [f32; MOST],
    bands: [Swept; MOST],
}
impl Great {
    pub fn new(of: Under, after: f32, tuned: f32, seed: u32) -> Great {
        let mut noise = Noise::new(seed);
        let phases = std::array::from_fn(|k| if of.strokes().get(k).is_some_and(|s| s.q == 0.0 && s.hz > 80.0) { noise.share() } else { 0.0 });
        Great { of, t: -after, tuned, noise, phases, bands: Default::default() }
    }
    pub fn length(&self) -> f32 {
        self.of.strokes().iter().map(Stroke::ends).fold(0.0, f32::max) - self.t
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        out.fill(0.0);
        let (n, t0) = (out.len() as f32, self.t);
        self.t += n / rate;
        let t1 = self.t;
        for (s, (phase, h)) in self.of.strokes().iter().zip(self.phases.iter_mut().zip(&mut self.bands)) {
            let (g0, g1) = (s.loud(t0), s.loud(t1));
            if g0 < 1e-5 && g1 < 1e-5 {
                continue;
            }
            // (One that begins within the block begins there, not over the whole of it.)
            let from = if t0 < s.at { ((s.at - t0) * rate) as usize } else { 0 };
            let hz = s.pitch(0.5 * (t0 + t1));
            let up = |k: usize| g0 + (g1 - g0) * (k + 1 - from) as f32 / (n - from as f32);
            if s.q == 0.0 {
                let hz = if s.hz > 500.0 { hz * self.tuned } else { hz };
                for (k, o) in out.iter_mut().enumerate().skip(from) {
                    *o += turn(phase, hz, rate) * std::f32::consts::SQRT_2 * up(k);
                }
            } else {
                // (A band that sweeps, as loud wherever it is.)
                h.tune(hz, s.q, rate);
                let even = even(hz, s.q, rate).min(20.0);
                for (k, o) in out.iter_mut().enumerate().skip(from) {
                    *o += h.run(self.noise.white())[1] * even * up(k);
                }
            }
        }
        self.of.strokes().iter().any(|s| t1 < s.ends())
    }
}

/// The open wormhole's pool, as light on water sounds: ripples running over it, each a band of noise that glides and swells by itself, a breath over them; its
/// recording gives the hum under it.
#[derive(Clone, Copy, Debug)]
pub struct Pool {
    noise: Noise,
    bands: [Biquad; RIPPLES],
    /// Where each ripple goes from and to: its pitch (Hz), its loudness; how far on it is, how long it takes, s.
    goes: [Ripple; RIPPLES],
    breath: [Biquad; 2],
    slow: [f32; 2],
}
const RIPPLES: usize = 6;
#[derive(Clone, Copy, Debug, Default)]
struct Ripple {
    hz: [f32; 2],
    k: [f32; 2],
    t: f32,
    over: f32,
}
impl Pool {
    pub fn new(seed: u32, rate: f32) -> Pool {
        let mut noise = Noise::new(seed);
        let slow = [noise.share(), noise.share()];
        let goes = std::array::from_fn(|k| Ripple { hz: [reach(k)[0]; 2], k: [0.0; 2], t: 0.2 * noise.share(), over: 0.2 });
        Pool { noise, bands: [Biquad::default(); RIPPLES], goes, breath: [Biquad::new(Kind::High, 2600.0, 0.6, rate), Biquad::new(Kind::Low, 9000.0, 0.6, rate)], slow }
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        out.fill(0.0);
        let dt = out.len() as f32 / rate;
        for (i, (r, b)) in self.goes.iter_mut().zip(&mut self.bands).enumerate() {
            let was = r.at();
            r.t += dt;
            if r.t >= r.over {
                // (On to another place in its reach: now and then nearly gone, as light on water.)
                let ends = reach(i);
                let next = (ends[0] * (ends[1] / ends[0]).powf(self.noise.share()), self.noise.share().powi(2));
                *r = Ripple { hz: [r.hz[1], next.0], k: [r.k[1], next.1], t: 0.0, over: 0.12 + 0.5 * self.noise.share() };
            }
            let (hz, g1) = r.at();
            let q = 5.0;
            b.set(Kind::Band, hz, q, rate);
            // (Softer the higher: some 4 dB an octave.)
            let even = (3.0 * 0.5 * rate * q / (1.571 * hz)).sqrt() * 0.16 * (500.0 / hz).powf(0.62);
            let n = out.len() as f32;
            for (k, o) in out.iter_mut().enumerate() {
                *o += b.run(self.noise.white()) * even * (was.1 + (g1 - was.1) * k as f32 / n);
            }
        }
        let per = 1.0 / dt;
        let swell = 0.6 + 0.25 * turn(&mut self.slow[0], 0.31, per) + 0.15 * turn(&mut self.slow[1], 0.83, per);
        for o in out.iter_mut() {
            let x = self.breath[0].run(self.noise.pink());
            *o += 0.35 * swell * self.breath[1].run(x);
        }
        true
    }
}
impl Ripple {
    fn at(&self) -> (f32, f32) {
        let u = smooth(0.0, self.over.max(1e-3), self.t);
        (self.hz[0] * (self.hz[1] / self.hz[0]).powf(u), self.k[0] + (self.k[1] - self.k[0]) * u)
    }
}
/// How low and how high a ripple goes, Hz.
fn reach(k: usize) -> [f32; 2] {
    [[260.0, 620.0], [480.0, 1100.0], [820.0, 1900.0], [1400.0, 3100.0], [2300.0, 4800.0], [3600.0, 7000.0]][k % RIPPLES]
}
