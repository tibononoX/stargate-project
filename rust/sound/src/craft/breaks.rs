//! A ship faster than sound (docs/systems/the-jumper-heard.md): what one hears as it breaks through, and as it goes by at such a speed: no clean boom but the sky ripped open, nearer thunder,
//! each ship's its own (the owner, 2026-12-28). It stays where the ship was and rolls on there; from afar it rips less, comes later and rolls longer.
use super::Ship;
use super::tears::{Cloth, Tears};
use crate::BLOCK;
use crate::dsp::{Biquad, Kind, Noise, Swell, gain, smooth};

/// What tears before its first clap, s; its claps: when after it, s, how loud, dB; so much each may stray.
#[derive(Debug)]
struct Sky {
    before: f32,
    claps: [(f32, f32); 4],
    strays: f32,
    /// A clap's noise: over so many Hz; under so many as it comes, and as it has died, and the s it takes; how long its blow and what follows it last.
    from: f32,
    to: [f32; 2],
    shuts: f32,
    lasts: [f32; 2],
    /// What tears: its cloth, how loud, dB, how long it takes to die.
    cloth: Cloth,
    tears: f32,
    torn: f32,
    /// Its roar: its pitch sinks from one to the other, Hz, over so long; how loud, dB; how long it takes to die.
    sinks: ([f32; 2], f32),
    roars: f32,
    rolls: f32,
    /// What shrieks in it as it tears, times the pitch it falls to, Hz; from how many times that, over how long; how loud, dB.
    shrieks: Option<(f32, f32, f32, f32)>,
    /// So much louder than the other's, dB.
    over: f32,
    /// All of it is over after so long, s; how loud its loudest 0.2 s comes out (`each_is_as_loud_as_it_says`).
    long: f32,
    comes_out: f32,
}
/// The Tel'tak's: heavy canvas torn by hand, clap after clap, then a long low roll.
static TELTAK: Sky = Sky {
    before: 0.16,
    claps: [(0.0, 0.0), (0.17, -3.0), (0.41, -5.0), (0.8, -9.0)],
    strays: 0.05,
    from: 70.0,
    to: [6000.0, 420.0],
    shuts: 0.13,
    lasts: [0.045, 0.26],
    cloth: Cloth { each: [95.0, 16.0], uneven: 0.6, lasts: 0.013, from: 180.0, to: 3600.0, soft: 6500.0 },
    tears: 0.0,
    torn: 0.42,
    sinks: ([105.0, 34.0], 1.1),
    roars: 3.0,
    rolls: 1.3,
    shrieks: None,
    over: 0.0,
    long: 5.0,
    comes_out: 1.350,
};
/// The jumper's: one sharp crack and its answer, a quick bright rip that shrieks down through its own note; little rolls after.
static JUMPER: Sky = Sky {
    before: 0.07,
    claps: [(0.0, 0.0), (0.085, -2.0), (0.24, -7.0), (0.5, -13.0)],
    strays: 0.02,
    from: 160.0,
    to: [13_000.0, 900.0],
    shuts: 0.07,
    lasts: [0.022, 0.13],
    cloth: Cloth { each: [210.0, 48.0], uneven: 0.5, lasts: 0.0045, from: 650.0, to: 9000.0, soft: 13_000.0 },
    tears: 0.0,
    torn: 0.4,
    sinks: ([150.0, 62.0], 0.6),
    roars: -2.0,
    rolls: 0.6,
    shrieks: Some((632.0, 3.2, 0.55, -3.0)),
    // (Short, it needs more of it.)
    over: 5.0,
    long: 3.2,
    comes_out: 0.970,
};
/// The notes that shriek, times the first; how narrow each is.
const NOTES: [f32; 3] = [1.0, 1.83, 2.77];
const NARROW: f32 = 9.0;
/// A blow comes in so many s near, and so many afar.
const BLOW: [f32; 2] = [0.0008, 0.03];
/// m: near till so far, and as far as it gets from so far on; how much of what tears is left there, dB; so many times as long it all takes there.
const FAR: [f32; 2] = [150.0, 2500.0];
const RIPS_AFAR: f32 = -9.0;
const LONGER: f32 = 1.6;
/// It rolls: so many times a second, so deep.
const UNEVEN: [(f32, f32); 2] = [(11.0, 0.55), (3.5, 0.5)];
/// How loud pink noise comes out of an octave, near enough.
pub(super) const AN_OCTAVE: f32 = 0.0865;
/// Over so much it gives way, so that no blow stands far over the rest.
const GIVES: f32 = 2.4;

#[derive(Clone, Copy, Debug)]
pub struct Breaks {
    sky: &'static Sky,
    /// s since it began; how far it is heard from, 0 near to 1.
    t: f32,
    far: f32,
    claps: [(f32, f32); 4],
    tears: Tears,
    low: Biquad,
    high: Biquad,
    roar: Biquad,
    notes: [Biquad; NOTES.len()],
    uneven: [Swell; 2],
    rolled: f32,
    noise: Noise,
}
impl Breaks {
    /// One heard from so far off, m.
    pub fn new(ship: Ship, off: f32, seed: u32, rate: f32) -> Breaks {
        let sky = match ship {
            Ship::Jumper => &JUMPER,
            Ship::Teltak => &TELTAK,
        };
        let mut noise = Noise::new(seed ^ 0x3b1d);
        let far = smooth(FAR[0].ln(), FAR[1].ln(), off.max(1.0).ln());
        let spread = 1.0 + (LONGER - 1.0) * far;
        let claps = std::array::from_fn(|k| {
            let (at, db) = sky.claps[k];
            let strays = if k == 0 { 0.0 } else { sky.strays * noise.white() };
            (sky.before + (at + strays) * spread, gain(db + if k == 0 { 0.0 } else { 2.0 * noise.white() }))
        });
        Breaks {
            sky,
            t: 0.0,
            far,
            claps,
            tears: Tears::of(sky.cloth, &mut noise, rate),
            low: Biquad::default(),
            high: Biquad::new(Kind::High, sky.from, 0.7, rate),
            roar: Biquad::default(),
            notes: [Biquad::default(); NOTES.len()],
            uneven: UNEVEN.map(|(per, deep)| Swell::new(per, deep, &mut noise)),
            rolled: 1.0,
            noise,
        }
    }
    pub fn length(&self) -> f32 {
        self.sky.long * self.longer()
    }
    fn longer(&self) -> f32 {
        1.0 + (LONGER - 1.0) * self.far
    }
    /// How hard its claps blow `t` s in: a blow each, then what follows it.
    fn blows(&self, t: f32) -> f32 {
        let comes = BLOW[0] * (BLOW[1] / BLOW[0]).powf(self.far);
        let [blow, after] = self.sky.lasts.map(|s| s * self.longer());
        let of = |(at, loud): (f32, f32)| {
            let s = t - at;
            if s < 0.0 { 0.0 } else { loud * (1.0 - (-s / comes).exp()) * ((-s / blow).exp() + 0.3 * (-s / after).exp()) }
        };
        self.claps.into_iter().map(of).fold(0.0, |a, b| a.hypot(b))
    }
    /// How loud what tears is then: it comes up faster and faster till the first clap, and dies from there.
    fn rips(&self, t: f32) -> f32 {
        let (sky, s) = (self.sky, t - self.sky.before);
        let on = if s < 0.0 { (1.0 + s / sky.before).max(0.0).powi(2) } else { (-s / (sky.torn * self.longer())).exp() };
        on * gain(sky.tears + RIPS_AFAR * self.far)
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let (sky, n) = (self.sky, out.len().min(BLOCK));
        let dt = n as f32 / rate;
        let (t0, t1) = (self.t, self.t + dt);
        self.t = t1;
        let since = (t1 - sky.before).max(0.0);
        // (Each clap opens it again.)
        let last = self.claps.iter().filter(|c| c.0 <= t1).fold(0.0f32, |a, c| a.max(c.0));
        let [open, shut] = sky.to;
        self.low.set(Kind::Low, (shut * (open / shut).powf((-(t1 - last).max(0.0) / sky.shuts).exp())).min(0.45 * rate), 0.6, rate);
        let ([high, low], by) = sky.sinks;
        self.roar.set(Kind::Band, high * (low / high).powf((since / by).min(1.0)), 0.8, rate);
        let (rolled, rolls): (f32, f32) = (self.rolled, self.uneven.iter_mut().map(|s| s.on(dt, &mut self.noise)).product());
        self.rolled = rolls;
        let falls = |(hz, times, over, _): (f32, f32, f32, f32)| hz * times.powf((1.0 - since / over).max(-0.4));
        if let Some(s) = sky.shrieks {
            for (f, note) in self.notes.iter_mut().zip(NOTES) {
                f.set(Kind::Band, (falls(s) * note).min(0.45 * rate), NARROW, rate);
            }
        }
        let shriek = sky.shrieks.map_or(0.0, |s| gain(s.3) / (AN_OCTAVE * (1.44 / NARROW).sqrt()));
        let (mut torn, mut bursts) = ([0.0; BLOCK], [0.0; BLOCK]);
        self.tears.block((t1 / (sky.before + 2.0 * sky.torn)).min(1.0), &mut bursts[..n], &mut torn[..n], &mut self.noise, rate);
        let roars = |t: f32| {
            if t < sky.before {
                0.0
            } else {
                let s = t - sky.before;
                gain(sky.roars) * (1.0 - (-s / 0.03).exp()) * (-s / (sky.rolls * self.longer())).exp()
            }
        };
        let (b, r, l) = ([self.blows(t0), self.blows(t1)], [self.rips(t0), self.rips(t1)], [roars(t0), roars(t1)]);
        // (It goes to nothing as it ends.)
        let ends = |t: f32| smooth(self.length(), self.length() - 0.5, t);
        let e = [ends(t0), ends(t1)].map(|e| e / sky.comes_out * gain(crate::loudness::NOMINAL + sky.over));
        let wide = 1.0 / (AN_OCTAVE * (sky.to[0] / sky.from).log2().sqrt());
        for (i, o) in out[..n].iter_mut().enumerate() {
            let u = i as f32 / n as f32;
            let on = |v: [f32; 2]| v[0] + (v[1] - v[0]) * u;
            let pink = self.noise.pink();
            let clap = (1.5 * wide * self.low.run(self.high.run(pink))).tanh() * on(b);
            let roar = (1.8 * self.roar.run(pink) / AN_OCTAVE).tanh() * on(l) * (rolled + (rolls - rolled) * u) * (0.45 + 1.3 * bursts[i]);
            let cries: f32 = if shriek > 0.0 { self.notes.iter_mut().map(|f| f.run(pink)).sum::<f32>() * shriek * bursts[i] } else { 0.0 };
            let x = 2.0 * clap + 1.4 * roar + (2.0 * torn[i] + cries) * on(r);
            *o = GIVES * (x / GIVES).tanh() * on(e);
        }
        t1 < self.length()
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::RATE;

    fn all_of(ship: Ship, off: f32, seed: u32) -> Vec<f32> {
        let mut b = Breaks::new(ship, off, seed, RATE);
        let mut x = Vec::new();
        loop {
            let mut out = [0.0; BLOCK];
            let on = b.fill(&mut out, RATE);
            x.extend(out);
            if !on {
                return x;
            }
        }
    }
    #[test]
    fn each_is_as_loud_as_it_says() {
        for (ship, sky) in [(Ship::Jumper, &JUMPER), (Ship::Teltak, &TELTAK)] {
            let each = |seed| {
                let x = all_of(ship, 40.0, seed);
                x.windows((0.2 * RATE) as usize).step_by(480).map(|w| w.iter().map(|v| v * v).sum::<f32>() / w.len() as f32).fold(0.0, f32::max)
            };
            let is = ((0..12).map(each).sum::<f32>() / 12.0).sqrt() / gain(crate::loudness::NOMINAL + sky.over) * sky.comes_out;
            println!("{ship:?} breaks comes out {is:.3}");
            assert!((is / sky.comes_out - 1.0).abs() < 0.12, "{ship:?}: {is:.3}");
        }
    }
    /// It dies to nothing, and no two are alike.
    #[test]
    fn it_ends_in_silence_and_never_comes_twice_alike() {
        for ship in [Ship::Jumper, Ship::Teltak] {
            let [a, b] = [1, 2].map(|s| all_of(ship, 40.0, s));
            assert!(a.iter().all(|v| v.is_finite()) && a[a.len() - 200..].iter().all(|v| v.abs() < 2e-3), "{ship:?}");
            let of = |u: &[f32], v: &[f32]| u.iter().zip(v).map(|(u, v)| u * v).sum::<f32>();
            assert!((of(&a, &b) / (of(&a, &a) * of(&b, &b)).sqrt()).abs() < 0.2, "{ship:?}");
        }
    }
}
