//! Small sounds in their tens and hundreds, as they come: grains sliding, stones turning over, stems snapping, bubbles closing, cloth rubbing. What a boot, a
//! leg or a hand sets going is a `Take`: a few things struck, a few rubs, and showers of grains drawn one by one as it plays (the web game's `waterDrops.ts`
//! `Field`, which wrote each into a prepared loop; here nothing is prepared and no two are alike). None of it on the heap: a `Take` goes to the mixer as it is.
use crate::dsp::{Noise, turn};

/// So many grains sound at once: one more, and the faintest makes room.
const GRAINS: usize = 22;
const RUBS: usize = 4;
const SHOWERS: usize = 4;

/// Noise dying away between two pitches, or a tone that does.
#[derive(Clone, Copy, Debug, Default)]
struct Grain {
    /// Samples until it begins.
    waits: f32,
    level: f32,
    dies: f32,
    /// How far up it is, 0 to 1, and how much further each sample.
    up: f32,
    rises: f32,
    /// A tone's turns a sample, and how they climb; none: noise, through its two edges.
    turns: f32,
    climbs: f32,
    phase: f32,
    edges: [f32; 2],
    s: [f32; 2],
}
/// How loud something is along its time, 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Shape {
    /// A weight coming on quickly, going off slowly.
    #[default]
    Load,
    /// Dragged: up and down.
    Drag,
    /// A skid, hardest as it bites.
    Skid,
    /// Up at once, then falling, the faster the greater.
    Falls(f32),
    Hill,
    /// A limb's swing, fastest so far along.
    Swing(f32),
}
impl Shape {
    pub fn at(self, u: f32) -> f32 {
        let u = u.clamp(0.0, 1.0);
        let pi = std::f32::consts::PI;
        match self {
            Shape::Load => (u / 0.14).min(1.0) * (-3.0 * (u - 0.14).max(0.0)).exp() * (1.0 - u),
            Shape::Drag => (pi * u.powf(0.7)).sin().max(0.0).powf(0.8),
            Shape::Skid => (12.0 * u).min(1.0) * (1.0 - u).powf(0.7),
            Shape::Falls(p) => (6.0 * u).min(1.0) * (1.0 - u).powf(p),
            Shape::Hill => (pi * u.powf(0.6)).sin().max(0.0),
            Shape::Swing(top) => (if u < top { 0.5 * pi * u / top } else { 0.5 * pi * (1.0 + (u - top) / (1.0 - top)) }).sin().max(0.0).powf(1.35),
        }
    }
}
/// Something rubbed along something: noise between two pitches, along its shape; how much it catches and slips.
#[derive(Clone, Copy, Debug, Default)]
struct Rub {
    from: f32,
    long: f32,
    level: f32,
    shape: Shape,
    edges: [f32; 2],
    s: [f32; 4],
    rough: f32,
    grain: f32,
    catching: f32,
    now: f32,
    step: f32,
}
/// What one grain of a shower is; where two numbers stand, one drawn between them.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Each {
    /// Noise: how it dies (s), its low edge, its high one (Hz), how soon it is up (s).
    Burst([f32; 2], f32, [f32; 2], f32),
    /// A stone knocked against another, at its own note.
    Stone([f32; 2]),
    /// A chip of something hard as glass, ringing.
    Chip([f32; 2]),
    /// A bubble closing: its radius (m), how much it climbs, how much sooner it dies than a round one.
    Bubble([f32; 2], f32, f32),
    /// Spray falling back: tiny bubbles and ticks.
    Spray,
    /// One jerk of something that sticks and slips, ringing so (Hz, cycles, share).
    Jerk([(f32, f32, f32); 3]),
}
/// Grains one after the other: how many, how loud, from when and for how long (s), how early most of them come (1 evenly, over it early), along what shape;
/// `steady`: at a pace, not by chance, all as loud (a creak).
#[derive(Clone, Copy, Debug)]
pub struct Shower {
    pub each: Each,
    pub n: f32,
    pub level: f32,
    pub from: f32,
    pub over: f32,
    pub early: f32,
    pub shape: Shape,
    pub steady: bool,
}
#[derive(Clone, Copy, Debug)]
struct Falling {
    of: Shower,
    left: u32,
    many: f32,
    u: f32,
    next: f32,
}

/// One thing done once, as it is heard: `long` s of it.
#[derive(Clone, Copy, Debug)]
pub struct Take {
    pub noise: Noise,
    rate: f32,
    /// Samples since it began (under 0: it is still to), and how many it lasts.
    at: f32,
    ends: f32,
    level: f32,
    /// The highs it keeps: a one-pole's share a sample.
    soft: f32,
    low: f32,
    grains: [Grain; GRAINS],
    live: usize,
    rubs: [Rub; RUBS],
    rubbed: usize,
    showers: [Option<Falling>; SHOWERS],
    showered: usize,
}
/// A one-pole's share a sample at `hz`.
fn pole(hz: f32, rate: f32) -> f32 {
    1.0 - (-std::f32::consts::TAU * hz.min(0.45 * rate) / rate).exp()
}
impl Take {
    pub fn new(seed: u32, long: f32, rate: f32) -> Take {
        Take {
            noise: Noise::new(seed),
            rate,
            at: 0.0,
            ends: long * rate,
            level: 1.0,
            soft: 1.0,
            low: 0.0,
            grains: [Grain::default(); GRAINS],
            live: 0,
            rubs: [Rub::default(); RUBS],
            rubbed: 0,
            showers: [None; SHOWERS],
            showered: 0,
        }
    }
    /// So much louder; its highs above `hz` lost; begun `later` s.
    pub fn heard(mut self, level: f32, hz: f32, later: f32) -> Take {
        self.level *= level;
        self.soft = self.soft.min(if hz > 15_000.0 { 1.0 } else { pole(hz, self.rate) });
        self.at = -later * self.rate;
        self
    }
    /// Over after so long, s, its end faded.
    pub fn cut(self, long: f32) -> Take {
        Take { ends: self.ends.min(long * self.rate), ..self }
    }
    /// How long it is, s, from now.
    pub fn length(&self) -> f32 {
        (self.ends - self.at) / self.rate
    }
    pub fn between(&mut self, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * self.noise.share()
    }
    /// Between two, spread evenly by its ratio.
    pub fn scaled(&mut self, [lo, hi]: [f32; 2]) -> f32 {
        lo * (hi / lo).powf(self.noise.share())
    }
    fn put(&mut self, g: Grain) {
        if self.live < GRAINS {
            self.grains[self.live] = g;
            self.live += 1;
        } else if let Some(faint) = self.grains.iter_mut().min_by(|a, b| a.level.abs().total_cmp(&b.level.abs())).filter(|f| f.level.abs() < g.level.abs()) {
            *faint = g;
        }
    }
    /// Noise between two edges (Hz) from `at` s, up in `up` s and dying over `tau`.
    pub fn burst(&mut self, at: f32, level: f32, tau: f32, [low, high]: [f32; 2], up: f32) {
        let r = self.rate;
        let waits = (at * r - self.at.max(0.0)).max(0.0);
        self.put(Grain { waits, level, dies: (-1.0 / (tau * r)).exp(), rises: 1.0 / (up * r).max(1.0), edges: [pole(low, r), pole(high, r)], ..Grain::default() });
    }
    fn tone(&mut self, at: f32, level: f32, [hz, dies, climbs]: [f32; 3]) {
        let r = self.rate;
        if hz < 0.45 * r {
            let waits = (at * r - self.at.max(0.0)).max(0.0);
            self.put(Grain { waits, level, dies: (-dies / r).exp(), up: 1.0, turns: hz / r, climbs: hz * climbs / (r * r), ..Grain::default() });
        }
    }
    /// Something struck: each mode a pitch, how many cycles it lasts (one or two: a tap, not a note), its share.
    pub fn knock(&mut self, at: f32, level: f32, modes: &[(f32, f32, f32)]) {
        for (hz, cycles, share) in modes {
            self.tone(at, level * share, [*hz, hz / cycles.max(0.1), 0.0]);
        }
    }
    /// A trapped bubble's ring (Minnaert's pitch, its own damping): `climbs`, how much of its pitch by its own time; `torn`, how much sooner it dies.
    pub fn bubble(&mut self, at: f32, level: f32, radius: f32, climbs: f32, torn: f32) {
        let hz = 3.26 / radius;
        let dies = (0.13 / radius + 0.0072 * radius.powf(-1.5)) * torn;
        self.tone(at, level, [hz, dies, climbs * dies]);
    }
    /// A rub from `from` s for `long`, between two edges; `rough`: 0 a smooth hiss, 1 all grain, so many a second.
    pub fn rub(&mut self, (from, long): (f32, f32), level: f32, [low, high]: [f32; 2], shape: Shape, (rough, grain): (f32, f32)) {
        if self.rubbed < RUBS {
            let r = self.rate;
            self.rubs[self.rubbed] = Rub { from: from * r, long: long * r, level, shape, edges: [pole(low, r), pole(high, r)], rough, grain: pole(grain, r), ..Rub::default() };
            self.rubbed += 1;
        }
    }
    pub fn shower(&mut self, of: Shower) {
        let left = of.n.round().max(0.0) as u32;
        if self.showered < SHOWERS && left > 0 {
            let mut f = Falling { of, left, many: left as f32, u: 0.0, next: 0.0 };
            self.follows(&mut f);
            self.showers[self.showered] = Some(f);
            self.showered += 1;
        }
    }
    /// When its next one comes: by chance, in order (the least of so many left), or at its pace.
    fn follows(&mut self, f: &mut Falling) {
        if f.of.steady {
            f.u += (1.0 + 0.28 * (self.noise.share() - 0.5)) / f.many;
        } else {
            f.u += (1.0 - f.u) * (1.0 - self.noise.share().max(1e-4).powf(1.0 / f.left as f32));
        }
        f.next = (f.of.from + f.of.over * f.u.min(1.0).powf(f.of.early)) * self.rate;
    }
    fn one(&mut self, s: &Shower, at: f32, u: f32) {
        let along = s.shape.at(u);
        // (Few loud ones, many faint; a creak's, each about as loud.)
        let level = s.level * if s.steady { along * self.between(0.55, 1.0) } else { (0.35 + 0.65 * along) * (0.07 * self.noise.share().max(1e-4).powf(-0.75)).min(1.0) };
        match s.each {
            Each::Burst(tau, low, high, up) => {
                let (tau, high) = (self.scaled(tau), self.scaled(high));
                self.burst(at, level, tau, [low, high], up);
            }
            Each::Stone(note) => {
                let (hz, c, over) = (self.scaled(note), self.between(1.0, 2.6), self.between(1.5, 1.9));
                self.knock(at, level, &[(hz, c, 1.0), (hz * over, 1.4, 0.55)]);
                self.burst(at, 1.6 * level, 0.0006, [0.5 * hz, (3.2 * hz).min(13_000.0)], 0.0002);
            }
            Each::Chip(note) => {
                let (hz, c, over) = (self.scaled(note), self.between(6.0, 20.0), self.between(1.4, 1.7));
                self.knock(at, 0.8 * level, &[(hz, c, 1.0), (hz * over, 9.0, 0.4)]);
                self.burst(at, 1.1 * level, 0.0005, [2500.0, 13_000.0], 0.0002);
            }
            Each::Bubble(radius, climbs, torn) => {
                let (r, c) = (self.scaled(radius), climbs * self.noise.share());
                self.bubble(at, level, r, c, torn);
            }
            Each::Spray => {
                if self.noise.share() < 0.55 {
                    let (r, c) = (self.scaled([0.000_28, 0.0007]), 0.1 * self.noise.share());
                    self.bubble(at, level, r, c, 1.4);
                } else {
                    let tau = self.between(0.0003, 0.0009);
                    self.burst(at, level, tau, [2500.0, 11_000.0], 0.0002);
                }
            }
            Each::Jerk(modes) => {
                let k = self.between(0.94, 1.06) * (0.92 + 0.16 * u);
                self.knock(at, level, &modes.map(|(hz, c, share)| (hz * k, c, share)));
            }
        }
    }
    /// `out` filled; false once it is over.
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let fade = (0.25 * self.ends).min(0.12 * rate).max(1.0);
        for o in out.iter_mut() {
            if self.at < 0.0 {
                self.at += 1.0;
                *o = 0.0;
                continue;
            }
            for k in 0..self.showered {
                while let Some(mut f) = self.showers[k].filter(|f| f.next <= self.at) {
                    self.one(&f.of, f.next / self.rate, f.u.min(1.0).powf(f.of.early));
                    f.left -= 1;
                    self.showers[k] = if f.left > 0 {
                        self.follows(&mut f);
                        Some(f)
                    } else {
                        None
                    };
                }
            }
            let y = self.sounds() * self.level;
            self.low += self.soft * (y - self.low);
            *o = self.low * ((self.ends - self.at) / fade).clamp(0.0, 1.0) * (self.at / 24.0).min(1.0);
            self.at += 1.0;
        }
        self.at < self.ends
    }
    /// One sample of all that sounds now.
    #[inline]
    fn sounds(&mut self) -> f32 {
        let mut y = 0.0;
        let mut k = 0;
        while k < self.live {
            let g = &mut self.grains[k];
            if g.waits > 0.5 {
                g.waits -= 1.0;
                k += 1;
                continue;
            }
            let x = if g.turns > 0.0 {
                g.turns += g.climbs;
                turn(&mut g.phase, g.turns, 1.0)
            } else {
                g.s[0] += g.edges[1] * (self.noise.white() - g.s[0]);
                g.s[1] += g.edges[0] * (g.s[0] - g.s[1]);
                g.s[0] - g.s[1]
            };
            g.up = (g.up + g.rises).min(1.0);
            y += x * g.level * g.up;
            g.level *= g.dies;
            if g.level.abs() < 1e-4 {
                self.live -= 1;
                self.grains[k] = self.grains[self.live];
            } else {
                k += 1;
            }
        }
        for r in self.rubs.iter_mut().take(self.rubbed) {
            let t = self.at - r.from;
            if !(0.0..r.long).contains(&t) {
                continue;
            }
            if (t as u32).is_multiple_of(16) {
                r.step = (r.shape.at((t + 16.0) / r.long) - r.now) / 16.0;
            }
            r.now += r.step;
            let [low, high] = r.edges;
            r.s[0] += high * (self.noise.white() - r.s[0]);
            r.s[1] += high * (r.s[0] - r.s[1]);
            r.s[2] += low * (r.s[1] - r.s[2]);
            r.s[3] += low * (r.s[1] - r.s[2] - r.s[3]);
            r.catching += r.grain * (self.noise.white() - r.catching);
            let spread = (r.grain / (2.0 - r.grain) / 3.0).sqrt();
            y += (r.s[1] - r.s[2] - r.s[3]) * r.level * r.now * (1.0 - r.rough + r.rough * (r.catching / spread).powi(2).min(4.0));
        }
        y
    }
}
