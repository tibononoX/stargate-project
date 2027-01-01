//! The sea from afar, where no bubble is told from another (docs/rust-plan/21-the-sound/06-the-steps.md): a shore, wave after wave along it; the open water.
//! A wave far off is no hiss that comes and goes: its low roar gathers before it breaks, the crash runs along the beach for a second or more, its foam's hiss comes
//! last and stays longest; the next one is there before it is over. Waves come in sets, a few great ones, then lesser ones. The beach at one's feet
//! (`flowing.rs`) has the same swell: a great wave is great along the whole shore.
use crate::dsp::{Biquad, Kind, Noise, OnePole, smooth, turn};
use crate::flowing::wave_of;
use crate::turbulence::{Eddies, Tumbling, along, torn};

/// So many stretches of the shore are told apart on one side, a crest comes to them within so long, s; to one side it comes so much later than to another, at the most.
const STRETCHES: usize = 3;
const ALONG: f32 = 3.0;
const APART: f32 = 6.0;
/// s before it breaks a wave is first heard; so many waves are heard at once.
const GATHERS: f32 = 1.8;
const WAVES: u32 = 3;
/// What is always heard of the shore farther off: its low roar, its crash, its hiss.
const FARTHER: [f32; 3] = [0.16, 0.1, 0.035];
/// What brings each to the level of the plain sound it takes the place of (`tests/shore.rs`).
const LEVELS: (f32, f32) = (1.25, 0.95);
/// Hz: over it a crash has less and less the farther it is, as a great surf recorded from afar has it (`tests/beside_real.rs`).
const FAR: f32 = 800.0;

/// A shore on one side, far.
#[derive(Clone, Copy, Debug)]
pub struct Shore {
    /// The sea's size, 0 to 1.
    pub heavy: f32,
    swell: u32,
    every: f32,
    /// The wave that comes, how long since its time, s.
    wave: u32,
    t: f32,
    late: [f32; STRETCHES],
    was: Option<[f32; 3]>,
    noise: Noise,
    bands: [Biquad; 3],
    tumbles: Tumbling,
    deep: OnePole,
    far: OnePole,
}
/// How loud a wave's roar, its crash and its foam are, s after it breaks.
fn stages(t: f32) -> [f32; 3] {
    let goes = |from: f32, whole: f32, falls: f32| smooth(from, whole, t) * (-(t - whole).max(0.0) / falls).exp();
    [goes(-GATHERS, 0.3, 1.9), goes(-0.1, 1.3, 2.0), 0.5 * goes(0.8, 3.0, 2.6)]
}
impl Shore {
    /// Waves of a `swell`, one each `every` s by the clock, all along the shore; its own noise and its own stretches by its seed.
    pub fn new((seed, swell): (u32, u32), heavy: f32, every: f32, clock: f64, rate: f32) -> Shore {
        let mut noise = Noise::new(seed);
        let first = APART * noise.share();
        let late = std::array::from_fn(|k| first + ALONG * (k as f32 + noise.share()) / STRETCHES as f32);
        let wave = (clock / f64::from(every)).floor();
        let bands = [Biquad::new(Kind::Low, 420.0, 0.6, rate), Biquad::new(Kind::Band, 450.0, 0.45, rate), Biquad::new(Kind::Band, 2200.0, 0.45, rate)];
        let t = (clock - wave * f64::from(every)) as f32;
        let tumbles = Tumbling::new([0.4, 0.8, 0.6], &mut noise);
        Shore { heavy, swell, every, wave: wave.max(0.0) as u32, t, late, was: None, noise, bands, tumbles, deep: OnePole::new(150.0, rate), far: OnePole::new(FAR, rate) }
    }
    /// The sea's size; what the clock says, in whole seconds, and one (0: not told). A side turned away from the shore is not played, and its waves stand still:
    /// taken back to where all the others are.
    pub fn told(&mut self, heavy: f32, clock: f32) {
        self.heavy = heavy;
        let (now, its) = (f64::from(clock) - 0.5, f64::from(self.wave) * f64::from(self.every) + f64::from(self.t));
        if clock > 0.0 && (now - its).abs() > 1.5 {
            let wave = (now / f64::from(self.every)).floor().max(0.0);
            (self.wave, self.t, self.was) = (wave as u32, (now - wave * f64::from(self.every)) as f32, None);
        }
    }
    /// All its waves together, now.
    fn now(&self) -> [f32; 3] {
        let mut sum = FARTHER.map(|x| x * x);
        for back in 0..WAVES {
            let (late, size) = wave_of(self.swell, self.wave.wrapping_sub(back));
            for along in self.late {
                let t = self.t + back as f32 * self.every - late * self.every - along - GATHERS;
                // (Each stretch is a share of the shore: their powers add up.)
                sum.iter_mut().zip(stages(t)).for_each(|(s, e)| *s += (e * size).powi(2) / STRETCHES as f32);
            }
        }
        let much = 0.35 + 0.65 * self.heavy.clamp(0.0, 1.0);
        sum.map(|s| s.sqrt() * much)
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let long = out.len() as f32;
        let from = self.was.unwrap_or_else(|| self.now());
        self.t += long / rate;
        if self.t >= self.every {
            self.t -= self.every;
            self.wave = self.wave.wrapping_add(1);
        }
        let to = self.now();
        self.was = Some(to);
        // (Water that tumbles, its roar, its crash and its foam each by itself: never an even hiss.)
        let tumbles = self.tumbles.on(long / rate, [0.2, 0.36, 0.26], &mut self.noise);
        for (k, o) in out.iter_mut().enumerate() {
            let at = |i: usize| (from[i] + (to[i] - from[i]) * k as f32 / long) * along(tumbles[i], k as f32 / long);
            // (One noise for all three, each its own band of it.)
            let white = self.noise.white();
            let low = self.bands[0].run(self.deep.low(white)) * at(0) * 6.0;
            let crash = self.bands[1].run(self.far.low(white)) * at(1) * 1.3;
            let foam = self.bands[2].run(white) * at(2) * 0.16;
            // (Turned over: of one noise, the two would take from one another between them.)
            *o = LEVELS.0 * (low + crash - foam);
        }
        true
    }
}

/// So many crests at once are heard to break on the open water, each somewhere between two pitches, Hz.
const CRESTS: usize = 32;
const PITCHES: [f32; 2] = [500.0, 1300.0];
/// Hz: over it less and less of them is left by the way.
const DULL: f32 = 3000.0;
/// One: how long since it began, its rise and its fall, s; how loud in each of the two.
#[derive(Clone, Copy, Debug)]
struct Crest {
    t: f32,
    rises: f32,
    falls: f32,
    loud: [f32; 2],
}
/// The open water, near and far: the swell's low roar, never even, and the crests that break in the wind, each a rush of a second.
#[derive(Clone, Copy, Debug)]
pub struct Open {
    /// m/s.
    pub wind: f32,
    every: f32,
    phase: [f32; 2],
    /// How its roar comes and goes besides.
    heaves: Eddies,
    noise: Noise,
    deep: OnePole,
    low: Biquad,
    crests: [Option<Crest>; CRESTS],
    bands: [Biquad; 2],
    dull: Biquad,
    was: [f32; 2],
}
impl Open {
    pub fn new(seed: u32, wind: f32, every: f32, rate: f32) -> Open {
        let mut noise = Noise::new(seed);
        let phase = [noise.share(), noise.share()];
        let bands = PITCHES.map(|hz| Biquad::new(Kind::Band, hz, 0.6, rate));
        let heaves = Eddies::new(0.25, &mut noise);
        Open { wind, every, phase, heaves, noise, deep: OnePole::new(150.0, rate), low: Biquad::new(Kind::Low, 280.0, 0.6, rate), crests: [None; CRESTS], bands, dull: Biquad::new(Kind::Low, DULL, 0.6, rate), was: [0.0; 2] }
    }
    /// The crests on by a block, one more by chance; how loud they are together in each band, over a wash that never stops.
    fn breaking(&mut self, step: f32) -> [f32; 2] {
        // (Under a light breeze none breaks: the first at some 3 m/s, some four a second in a gale.)
        let a_second = 0.28 * (self.wind - 2.5).max(0.0);
        if self.noise.share() < a_second * step
            && let Some(free) = self.crests.iter_mut().find(|c| c.is_none())
        {
            let n = &mut self.noise;
            let (high, loud) = (n.share(), 0.08 + 0.27 * n.share().powi(2));
            *free = Some(Crest { t: 0.0, rises: 0.35 + 0.7 * n.share(), falls: 0.5 + 0.9 * n.share(), loud: [1.5 * loud * (1.0 - high).sqrt(), 0.95 * loud * high.sqrt()] });
        }
        let mut sum = [0.004f32.powi(2) * self.wind.clamp(0.0, 10.0); 2];
        for crest in &mut self.crests {
            let Some(c) = crest else { continue };
            c.t += step;
            let now = smooth(0.0, c.rises, c.t) * (-(c.t - c.rises).max(0.0) / c.falls).exp();
            // (Each breaks in its own time: their powers add up.)
            sum.iter_mut().zip(c.loud).for_each(|(s, l)| *s += (l * now).powi(2));
            if c.t > c.rises + 6.0 * c.falls {
                *crest = None;
            }
        }
        sum.map(f32::sqrt)
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let (long, blocks) = (out.len() as f32, rate / out.len() as f32);
        // (Two swells that cross: never the same rise twice.)
        let swell = 0.7 + 0.2 * turn(&mut self.phase[0], 1.0 / self.every, blocks) + 0.12 * turn(&mut self.phase[1], 1.0 / (1.37 * self.every), blocks);
        let swell = swell * torn(self.heaves.on(long / rate, &mut self.noise), 0.16);
        let (from, to) = (self.was, self.breaking(long / rate));
        self.was = to;
        for (k, o) in out.iter_mut().enumerate() {
            let at = |i: usize| from[i] + (to[i] - from[i]) * k as f32 / long;
            let white = self.noise.white();
            let low = self.low.run(self.deep.low(white)) * swell * 4.9;
            let crests = self.bands[0].run(white) * at(0) + self.bands[1].run(white) * at(1);
            *o = LEVELS.1 * (low + self.dull.run(crests));
        }
        true
    }
}
