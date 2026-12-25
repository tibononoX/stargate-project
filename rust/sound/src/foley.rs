//! What lies underfoot, as it is heard (`treads.rs`: a boot on each); a screen's keys and beeps; the jumper's ramp met its stop, its drive going over to
//! another mode.
use crate::dsp::{Biquad, Kind, Noise, hann, smooth, turn};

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
    Moss,
    Ash,
    /// A salt crust.
    Salt,
    Crystal,
    DampSand,
    WetLitter,
    /// Snow in a hard frost, and in a thaw.
    HardSnow,
    Slush,
    /// Laid stone: the gate's platform.
    Stone,
    /// The bottom, under the water.
    Seabed,
    /// No ground one could name: behind a gate's water.
    Pale,
}
pub const GROUNDS: [Ground; 23] = {
    use Ground::*;
    [Grass, Dirt, Gravel, Rock, Sand, Snow, Ice, Mud, Water, Metal, Wood, Litter, Moss, Ash, Salt, Crystal, DampSand, WetLitter, HardSnow, Slush, Stone, Seabed, Pale]
};
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum HitKind {
    Key,
    /// A tone, Hz, so long, s.
    Beep(f32, f32),
    /// The jumper's ramp or hatch met its stop.
    Clunk,
    /// On the game's own screens: a press, a bar moved a step, a screen opened, shut.
    Press,
    Tick,
    Opens,
    Shuts,
    /// Its drive going over to another mode: a low note that swells and dies, Hz.
    Shift(f32),
}
/// How a hit is made: its noise (band, how long), its thump below, rings above.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Recipe {
    len: f32,
    band: (f32, f32, f32),
    thump: (f32, f32, f32),
    modes: [(f32, f32, f32); 3],
}
const NO: (f32, f32, f32) = (0.0, 0.0, 0.0);
const fn r(len: f32, band: (f32, f32, f32), thump: (f32, f32, f32), modes: [(f32, f32, f32); 3]) -> Recipe {
    Recipe { len, band, thump, modes }
}
fn recipe(kind: HitKind) -> Recipe {
    match kind {
        HitKind::Key => r(0.03, (3000.0, 1.0, 1.2), (200.0, 0.8, 0.01), [NO; 3]),
        // (Soft, short and low: heard many times an hour.)
        HitKind::Press => r(0.05, (2300.0, 0.8, 0.45), (170.0, 0.6, 0.012), [(1174.7, 0.035, 0.16), (1760.0, 0.02, 0.06), NO]),
        HitKind::Tick => r(0.016, (3600.0, 1.0, 0.3), (300.0, 0.2, 0.005), [NO; 3]),
        HitKind::Opens => r(0.12, (900.0, 0.7, 0.12), (110.0, 0.4, 0.03), [(587.3, 0.09, 0.2), (880.0, 0.12, 0.17), (1174.7, 0.06, 0.05)]),
        HitKind::Shuts => r(0.1, (700.0, 0.7, 0.1), (95.0, 0.4, 0.03), [(587.3, 0.05, 0.14), (440.0, 0.09, 0.2), NO]),
        HitKind::Beep(hz, s) => r(s, NO, NO, [(hz, s, 0.5), NO, NO]),
        HitKind::Shift(hz) => r(1.3, NO, NO, [(hz, 1.3, 0.62), (2.0 * hz, 1.3, 0.26), (3.01 * hz, 1.3, 0.09)]),
        HitKind::Clunk => r(0.4, (1500.0, 1.5, 0.25), (50.0, 0.6, 0.12), [(300.0, 0.3, 0.25), (870.0, 0.2, 0.2), (1900.0, 0.1, 0.1)]),
    }
}
#[derive(Clone, Copy, Debug)]
pub struct Hit {
    x: Recipe,
    beep: bool,
    t: f32,
    noise: Noise,
    band: Biquad,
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
        Hit { x, beep: matches!(kind, HitKind::Beep(..) | HitKind::Shift(_)), t: 0.0, noise, band, phase: [0.0; 4] }
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let x = self.x;
        let end = x.len.max(x.thump.2 * 6.0).max(x.modes.iter().map(|m| m.1 * 5.0).fold(0.0, f32::max));
        for o in out.iter_mut() {
            let t = self.t;
            let env = if self.beep { hann(t / x.len).sqrt() } else { smooth(0.0, 0.002, t) * (-t / (x.len / 3.0)).exp() };
            let mut s = 0.0;
            if x.band.2 > 0.0 {
                let n = self.noise.white();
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
