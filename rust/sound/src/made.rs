//! What is made as it plays: one kind of sound a maker, each at the nominal level when driven at its fullest. Wide ones are made as several
//! that do not sound alike (other seeds), each from its own side.
use crate::beasts::Beast;
use crate::beyond::Beyond;
use crate::blown::Blown;
use crate::calls::{Chorus, Phrase};
use crate::clips::Clips;
pub use crate::craft::Engine;
use crate::dsp::{Biquad, Kind, Noise, OnePole, smooth, turn};
use crate::flock::Flock;
use crate::flowing::Flowing;
use crate::foley::Hit;
use crate::grains::Take;
use crate::nights::{Bird, Caller};
use crate::rare::Rare;
use crate::shore::{Open, Shore};
use crate::songs::Song;
use crate::strange::Strange;
use crate::sung::Sung;
use crate::swarm::Swarm;
use crate::takes::Cut;
use crate::wings::Wings;
use crate::worn::Breath;

/// A source, all its state kept here (none on the heap: it goes to the mixer's thread as it is).
#[derive(Clone, Debug, Default)]
pub enum Gen {
    #[default]
    Silent,
    Clip(ClipPlay),
    /// One take of a recording that holds several (`takes.rs`).
    Cut(Cut),
    Wind(Wind),
    Leaves(Leaves),
    Sea(Sea),
    Surf(Surf),
    River(River),
    Drone(Drone),
    Chorus(Chorus),
    Phrase(Phrase),
    Engine(Engine),
    /// A ship going by near and fast (`craft/rush.rs`).
    Rush(crate::craft::rush::Rush),
    /// The air out of a ship's room, or into it, by an opening (`craft/leak.rs`).
    Leak(crate::craft::leak::Leak),
    /// One faster than sound, as it breaks through or goes by (`craft/breaks.rs`).
    Breaks(crate::craft::breaks::Breaks),
    Hit(Hit),
    /// A boot on its ground, cloth, gear, a leg through grass (`treads.rs`, `worn.rs`); a breath.
    Take(Take),
    Breath(Breath),
    /// A cover's own voice of the wind, heard where it was tried or saved alone (`blown.rs`, `own.rs`); water, the night's callers and birds, the same (`flowing.rs`,
    /// `nights.rs`).
    Blown(Blown),
    Caller(Caller),
    Bird(Bird),
    /// A day bird's own song (`songs.rs`).
    Song(Song),
    /// The same, or a far beast's call, by a real one's notes (`sung.rs`).
    Sung(Sung),
    Flowing(Flowing),
    /// One side of the place behind an open gate's water (`beyond.rs`).
    Beyond(Beyond),
    /// A far beast's call (`beasts.rs`).
    Beast(Beast),
    /// A crowd of insects afar (`swarm.rs`).
    Swarm(Swarm),
    /// An alien wood's, afar (`strange.rs`).
    Strange(Strange),
    /// Insects on the wing (`wings.rs`).
    Wings(Wings),
    /// The birds afar (`flock.rs`).
    Flock(Flock),
    /// The sea from afar: a shore, the open water (`shore.rs`).
    Shore(Shore),
    Open(Open),
    /// One of the land's rare sounds (`rare.rs`).
    Rare(Rare),
}
/// What drives one as it plays: a wind's speed, how hard an engine strains, the air presses on it, how far up it is wound, its pods out, how it moves about, its ramp down; each maker reads its own.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Drive {
    pub a: f32,
    pub b: f32,
    pub c: f32,
    pub d: f32,
    pub e: f32,
    pub f: f32,
}
impl Gen {
    /// Whether it plays on until it is stopped.
    pub fn lasts(&self) -> bool {
        match self {
            Gen::Clip(c) => c.looped,
            Gen::Silent | Gen::Cut(_) | Gen::Breaks(_) | Gen::Hit(_) | Gen::Take(_) | Gen::Breath(_) | Gen::Phrase(_) | Gen::Bird(_) | Gen::Song(_) | Gen::Sung(_) | Gen::Rare(_) | Gen::Beast(_) => false,
            _ => true,
        }
    }
    /// `out` filled (not added to); false once it has ended.
    pub fn fill(&mut self, out: &mut [f32], clips: &Clips, rate: f32) -> bool {
        match self {
            Gen::Silent => {
                out.fill(0.0);
                false
            }
            Gen::Clip(c) => c.fill(out, clips, rate),
            Gen::Cut(c) => c.fill(out, clips, rate),
            Gen::Wind(g) => g.fill(out, rate),
            Gen::Leaves(g) => g.fill(out, rate),
            Gen::Sea(g) => g.fill(out, rate),
            Gen::Surf(g) => g.fill(out, rate),
            Gen::River(g) => g.fill(out, rate),
            Gen::Drone(g) => g.fill(out, rate),
            Gen::Chorus(g) => g.fill(out, rate),
            Gen::Phrase(g) => g.fill(out, rate),
            Gen::Engine(g) => g.fill(out, clips, rate),
            Gen::Rush(g) => g.fill(out, rate),
            Gen::Leak(g) => g.fill(out, rate),
            Gen::Breaks(g) => g.fill(out, rate),
            Gen::Hit(g) => g.fill(out, rate),
            Gen::Take(g) => g.fill(out, rate),
            Gen::Breath(g) => g.fill(out, rate),
            Gen::Blown(g) => g.fill(out, rate),
            Gen::Flowing(g) => g.fill(out, rate),
            Gen::Caller(g) => g.fill(out, clips, rate),
            Gen::Bird(g) => g.fill(out, rate),
            Gen::Song(g) => g.fill(out, rate),
            Gen::Sung(g) => g.fill(out, clips, rate),
            Gen::Beyond(g) => g.fill(out, rate),
            Gen::Rare(g) => g.fill(out, rate),
            Gen::Beast(g) => g.fill(out, rate),
            Gen::Shore(g) => g.fill(out, rate),
            Gen::Swarm(g) => g.fill(out, rate),
            Gen::Strange(g) => g.fill(out, rate),
            Gen::Wings(g) => g.fill(out, rate),
            Gen::Flock(g) => g.fill(out, clips, rate),
            Gen::Open(g) => g.fill(out, rate),
        }
    }
    pub fn drive(&mut self, d: Drive) {
        match self {
            Gen::Wind(g) => (g.speed, g.passing) = (d.a, d.b),
            Gen::Leaves(g) => g.speed = d.a,
            Gen::Blown(g) => (g.speed, g.passing) = (d.a, d.b),
            Gen::Surf(g) => g.heavy = d.a,
            Gen::Shore(g) => g.told(d.a, d.b),
            Gen::Open(g) => g.wind = d.a,
            Gen::Flowing(g) => g.told(d.a, d.b),
            Gen::Caller(g) => (g.pace, g.hushed) = (d.a.max(0.1), d.b > 0.0),
            Gen::River(g) => g.flow = d.a,
            Gen::Drone(g) => g.wind = d.a,
            Gen::Chorus(g) => g.pace = d.a.max(0.1),
            Gen::Swarm(g) => g.pace = d.a.max(0.1),
            Gen::Strange(g) => g.pace = d.a.max(0.1),
            Gen::Flock(g) => g.busy = d.a,
            Gen::Beyond(g) => g.to = [d.a, d.b],
            Gen::Engine(g) => [g.strain, g.press, g.up, g.pods, g.moves, g.open] = [d.a, d.b, d.c, d.d, d.e, d.f],
            Gen::Rush(g) => g.told = d,
            Gen::Leak(g) => g.told = d.a,
            _ => {}
        }
    }
}

/// A recording played once or looped, at a pitch.
#[derive(Clone, Copy, Debug, Default)]
pub struct ClipPlay {
    pub clip: usize,
    pub at: f64,
    pub pitch: f32,
    pub looped: bool,
}
impl ClipPlay {
    pub(crate) fn fill(&mut self, out: &mut [f32], clips: &Clips, rate: f32) -> bool {
        let Some(pcm) = clips.pcm.get(self.clip) else {
            out.fill(0.0);
            return false;
        };
        let n = pcm.len();
        let step = f64::from(clips.rates[self.clip] / rate * self.pitch);
        let mut live = n > 1;
        for o in out.iter_mut() {
            if self.looped && self.at >= n as f64 - 1.0 {
                self.at -= n as f64 - 1.0;
            }
            let i = self.at as usize;
            if !live || i + 1 >= n {
                *o = 0.0;
                live = false;
                continue;
            }
            // (A curve through four of its samples, not a line through two: a line took 3 dB of a recording's highs at 10 kHz where its rate is not the device's.)
            let f = (self.at - i as f64) as f32;
            let (b, c) = (pcm[i], pcm[i + 1]);
            let (a, d) = (pcm[i.saturating_sub(1)], pcm[(i + 2).min(n - 1)]);
            *o = b + 0.5 * f * (c - a + f * (2.0 * a - 5.0 * b + 4.0 * c - d + f * (3.0 * (b - c) + d - a)));
            self.at += step;
        }
        live
    }
}

/// The wind over the land: low and broad, its body climbing with its speed, a whistle round edges in a strong one; its gusts as they go by, or, told of none,
/// the slow swell any wind has.
#[derive(Clone, Copy, Debug)]
pub struct Wind {
    pub speed: f32,
    /// The gust now, times that; none told, 0.
    pub passing: f32,
    follows: f32,
    noise: Noise,
    body: Biquad,
    edge: Biquad,
    phase: [f32; 3],
}
impl Wind {
    pub fn new(seed: u32, speed: f32) -> Wind {
        Wind { speed, passing: 0.0, follows: 1.0, noise: Noise::new(seed), body: Biquad::default(), edge: Biquad::default(), phase: [0.0, 0.31, 0.67] }
    }
    fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let per = rate / out.len() as f32;
        self.follows += (if self.passing > 0.0 { self.passing } else { 1.0 } - self.follows) * (6.0 / per).min(1.0);
        let v = self.speed.max(0.0) * self.follows;
        let turns = 0.15 * turn(&mut self.phase[0], 0.07, per) + 0.1 * turn(&mut self.phase[1], 0.19, per);
        // (Its level is by its mean speed; a gust's own rise is here.)
        let swell = if self.passing > 0.0 { 0.75 * self.follows.powf(1.6) + 0.4 * turns } else { 0.75 + turns };
        self.body.set(Kind::Band, (110.0 + 30.0 * v) * (0.85 + 0.3 * swell.min(1.0)), 0.55, rate);
        self.edge.set(Kind::Band, 520.0 + 45.0 * v + 80.0 * turn(&mut self.phase[2], 0.11, per), 9.0, rate);
        let whistle = 0.5 * smooth(9.0, 22.0, v);
        for o in out.iter_mut() {
            let x = self.noise.pink() + 0.6 * self.noise.brown();
            *o = (self.body.run(x) * 1.4 + whistle * self.edge.run(x) * 3.0) * swell;
        }
        true
    }
}

/// Leaves and grass in the wind: a hiss that comes in rustles, more as it blows.
#[derive(Clone, Copy, Debug)]
pub struct Leaves {
    pub speed: f32,
    noise: Noise,
    hp: Biquad,
    lp: Biquad,
    rustle: OnePole,
    want: f32,
    left: u32,
}
impl Leaves {
    pub fn new(seed: u32, speed: f32, rate: f32) -> Leaves {
        Leaves {
            speed,
            noise: Noise::new(seed),
            hp: Biquad::new(Kind::High, 1600.0, 0.7, rate),
            lp: Biquad::new(Kind::Low, 9000.0, 0.7, rate),
            rustle: OnePole::new(12.0, rate),
            want: 0.5,
            left: 0,
        }
    }
    fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let busy = smooth(0.5, 12.0, self.speed);
        for o in out.iter_mut() {
            if self.left == 0 {
                self.want = self.noise.share().powf(1.5 - busy);
                self.left = (rate * (0.06 + 0.2 * self.noise.share())) as u32;
            }
            self.left -= 1;
            let a = self.rustle.low(self.want);
            *o = self.lp.run(self.hp.run(self.noise.white())) * a * 0.85;
        }
        true
    }
}

/// The sea itself, away from its shore: its low roar, swelling with its waves.
#[derive(Clone, Copy, Debug)]
pub struct Sea {
    noise: Noise,
    lp: Biquad,
    phase: f32,
    period: f32,
}
impl Sea {
    pub fn new(seed: u32, period: f32, rate: f32) -> Sea {
        Sea { noise: Noise::new(seed), lp: Biquad::new(Kind::Low, 320.0, 0.6, rate), phase: (seed % 97) as f32 / 97.0, period: period.max(3.0) }
    }
    fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let swell = 0.65 + 0.35 * turn(&mut self.phase, 1.0 / self.period, rate / out.len() as f32);
        for o in out.iter_mut() {
            *o = self.lp.run(self.noise.brown() + 0.3 * self.noise.pink()) * swell * 1.2;
        }
        true
    }
}

/// Waves on a shore: each breaks (bright, sudden), then washes up and draws back, duller as it goes; `heavy` the sea's size.
#[derive(Clone, Copy, Debug)]
pub struct Surf {
    pub heavy: f32,
    noise: Noise,
    lp: Biquad,
    t: f32,
    period: f32,
    mean: f32,
}
impl Surf {
    pub fn new(seed: u32, period: f32, heavy: f32) -> Surf {
        let mut noise = Noise::new(seed);
        let t = noise.share() * period;
        Surf { heavy, noise, lp: Biquad::default(), t, period, mean: period.max(4.0) }
    }
    fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let u = self.t / self.period;
        let cut = if u < 0.12 { 5500.0 } else { 5500.0 * (1.0 - smooth(0.12, 0.9, u)) + 450.0 };
        self.lp.set(Kind::Low, cut, 0.6, rate);
        let size = 0.55 + 0.45 * self.heavy.clamp(0.0, 1.0);
        let env_at = |u: f32| if u < 0.1 { smooth(0.0, 0.1, u) } else { (1.0 - smooth(0.1, 0.95, u)).powf(1.3) * (0.7 + 0.3 * smooth(0.35, 0.5, u)) };
        let (e0, e1) = (env_at(u), env_at(u + out.len() as f32 / rate / self.period));
        let n = out.len() as f32;
        for (k, o) in out.iter_mut().enumerate() {
            let env = e0 + (e1 - e0) * k as f32 / n;
            *o = self.lp.run(self.noise.pink() + 0.5 * self.noise.white()) * env * size * 1.35;
            self.t += 1.0 / rate;
            if self.t >= self.period {
                self.t = 0.0;
                self.period = self.mean * (0.8 + 0.4 * self.noise.share());
            }
        }
        true
    }
}

/// Running water: its rush, and the bubbles that make a brook babble (each a little sine climbing as it dies, Minnaert's).
#[derive(Clone, Copy, Debug)]
pub struct River {
    pub flow: f32,
    noise: Noise,
    band: Biquad,
    bubbles: [(f32, f32, f32, f32); 8],
}
impl River {
    pub fn new(seed: u32, flow: f32, rate: f32) -> River {
        River { flow, noise: Noise::new(seed), band: Biquad::new(Kind::Band, 900.0, 0.45, rate), bubbles: [(0.0, 0.0, 0.0, 0.0); 8] }
    }
    fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let f = self.flow.clamp(0.0, 1.0);
        let chance = (25.0 + 50.0 * (1.0 - f)) / rate;
        for o in out.iter_mut() {
            if self.noise.share() < chance
                && let Some(b) = self.bubbles.iter_mut().find(|b| b.3 <= 0.0)
            {
                let hz = 500.0 + 2500.0 * self.noise.share().powi(2);
                *b = (hz, 0.0, 0.25 + 0.5 * self.noise.share(), 1.0);
            }
            let mut s = 0.0;
            for b in self.bubbles.iter_mut().filter(|b| b.3 > 0.0) {
                b.0 *= 1.0 + 4.0 / rate;
                s += turn(&mut b.1, b.0, rate) * b.2 * b.3;
                b.3 -= b.3 * 90.0 / rate + 1e-4;
            }
            *o = self.band.run(self.noise.pink()) * (0.9 + 0.9 * f) + s * (0.5 - 0.3 * f);
        }
        true
    }
}

/// What hums alive: bees, an alien wood's bladders breathing, its pipes sounding in the wind.
#[derive(Clone, Copy, Debug)]
pub enum DroneKind {
    Bees(f32),
    Bladders([f32; 5]),
    Pipes([f32; 5], f32),
}
#[derive(Clone, Copy, Debug)]
pub struct Drone {
    pub kind: DroneKind,
    pub wind: f32,
    noise: Noise,
    phase: [f32; 6],
    slow: [f32; 5],
    bands: [Biquad; 5],
}
impl Drone {
    pub fn new(kind: DroneKind, seed: u32, rate: f32) -> Drone {
        let mut bands = [Biquad::default(); 5];
        if let DroneKind::Pipes(p, q) = kind {
            for (b, hz) in bands.iter_mut().zip(p) {
                b.set(Kind::Band, hz.max(20.0), q, rate);
            }
        }
        let mut noise = Noise::new(seed);
        let slow = [noise.share(), noise.share(), noise.share(), noise.share(), noise.share()];
        Drone { kind, wind: 0.0, noise, phase: [0.0; 6], slow, bands }
    }
    fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        match self.kind {
            DroneKind::Bees(hz) => {
                for o in out.iter_mut() {
                    let jitter = 1.0 + 0.04 * turn(&mut self.phase[5], 3.1, rate) + 0.02 * self.noise.white();
                    let mut s = 0.0;
                    for h in 1..=5 {
                        s += turn(&mut self.phase[h - 1], hz * jitter * h as f32, rate) / h as f32;
                    }
                    *o = s * 0.38 * (0.7 + 0.3 * turn(&mut self.slow[0], 0.4, rate));
                }
            }
            DroneKind::Bladders(p) => {
                for o in out.iter_mut() {
                    let mut s = 0.0;
                    for (i, hz) in p.iter().enumerate().filter(|(_, h)| **h > 0.0) {
                        let breath = 0.5 + 0.5 * turn(&mut self.slow[i], 0.05 + 0.03 * i as f32, rate);
                        s += turn(&mut self.phase[i], *hz, rate) * breath;
                    }
                    *o = s * 0.22;
                }
            }
            DroneKind::Pipes(p, _) => {
                let on = smooth(3.0, 15.0, self.wind);
                for o in out.iter_mut() {
                    let x = self.noise.white();
                    let mut s = 0.0;
                    for (i, b) in self.bands.iter_mut().enumerate().filter(|(i, _)| p[*i] > 0.0) {
                        s += b.run(x) * (0.6 + 0.4 * turn(&mut self.slow[i], 0.09 + 0.05 * i as f32, rate));
                    }
                    *o = s * 6.0 * on;
                }
            }
        }
        true
    }
}
