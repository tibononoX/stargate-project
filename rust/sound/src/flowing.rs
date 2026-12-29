//! Water heard near, voice by voice (docs/rust-plan/21-the-sound/06-the-steps.md, S4), beside the wide sounds that are left of it far off (`made::Surf`, `made::Sea`). What makes water sound like water is the air in it: each bubble rings at its size (Minnaert's pitch,
//! van den Doel's dying: a millimetre's gone in three thousandths of a second; longer, and it is a glass that rings), and they come in groups, a hollow of a brook
//! letting go a run of about one size, then another. The recipes are the web game's (`lib/ambience/liquids.ts`), made here as they play, for a point on a bank.
use crate::dsp::{Biquad, Kind, Noise, OnePole, smooth};
use crate::rapids::{self, BROOK};
use crate::turbulence::{Tumbling, along};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    /// Running water, from a brook to a great river, by what it carries.
    Brook,
    /// Small waves on a still water's bank.
    Lap,
    /// The sea's wash, by what its beach is of: sand, shingle, bare rock.
    Sand,
    Shingle,
    Rocks,
}
pub const ALL: [Voice; 5] = [Voice::Brook, Voice::Lap, Voice::Sand, Voice::Shingle, Voice::Rocks];

/// A voice's numbers, each of which a proposition may change (`voiced`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nature {
    /// Runs of bubbles a second (a bank's: after each wave); lone small bubbles a second (a beach's: its foam's, at a wave's height).
    pub runs: f32,
    pub alone: f32,
    /// The runs' bubbles, the least and the greatest, mm of radius; how many times longer they ring than such a bubble does.
    pub size: [f32; 2],
    pub rings: f32,
    /// Splashes a second; how loud against the bubbles.
    pub splashes: f32,
    pub splash: f32,
    /// The rush under it all (a beach's: its foam's hiss up it), how loud.
    pub rush: f32,
    /// Pebbles knocked together a second as a wave draws back.
    pub stones: f32,
    /// What brings it to today's level (`tests/flowing.rs`).
    pub k: f32,
}
pub const fn nature(v: Voice) -> Nature {
    match v {
        Voice::Brook => Nature { runs: 16.0, alone: 900.0, size: [1.0, 4.5], rings: 1.0, splashes: 20.0, splash: 0.5, rush: 0.7, stones: 0.0, k: 0.87 },
        Voice::Lap => Nature { runs: 2.0, alone: 3.0, size: [1.4, 6.0], rings: 1.0, splashes: 0.4, splash: 0.7, rush: 1.0, stones: 0.0, k: 2.6 },
        Voice::Sand => Nature { runs: 0.0, alone: 3000.0, size: [0.3, 1.2], rings: 1.0, splashes: 60.0, splash: 0.5, rush: 1.4, stones: 0.0, k: 1.17 },
        Voice::Shingle => Nature { runs: 0.0, alone: 500.0, size: [0.4, 1.6], rings: 1.0, splashes: 70.0, splash: 0.5, rush: 0.8, stones: 700.0, k: 0.97 },
        Voice::Rocks => Nature { runs: 1.2, alone: 600.0, size: [4.0, 13.0], rings: 1.0, splashes: 520.0, splash: 0.8, rush: 1.2, stones: 0.0, k: 1.1 },
    }
}

/// Hz and 1/s: how a bubble so wide (m of radius) rings and dies; past 4 mm it is no sphere, wobbles, tears, and dies sooner.
pub fn bubble(radius: f32) -> (f32, f32) {
    let torn = (radius / 0.004).powf(0.8).max(1.0);
    (3.26 / radius, (0.13 / radius + 0.0072 * radius.powf(-1.5)) * torn)
}

/// So many ring at once at a point: past them the new ones are not heard.
const RINGING: usize = 28;
/// One that rings: its turning pair, its pitch, how fast it dies, how much its pitch climbs meanwhile (Hz a second), from which sample of the block it is there.
#[derive(Clone, Copy, Debug, Default)]
struct Ringing {
    x: f32,
    y: f32,
    hz: f32,
    dies: f32,
    climbs: f32,
    from: u32,
}
#[derive(Clone, Copy, Debug, Default)]
pub(crate) struct Rings([Ringing; RINGING]);
impl Rings {
    pub(crate) fn ring(&mut self, from: usize, gain: f32, (hz, dies): (f32, f32), rise: f32) {
        if hz < 16_000.0
            && let Some(r) = self.0.iter_mut().find(|r| r.x == 0.0 && r.y == 0.0)
        {
            *r = Ringing { x: gain, y: 0.0, hz, dies, climbs: hz * rise * dies, from: from as u32 };
        }
    }
    /// All that ring, added to `out`.
    pub(crate) fn add(&mut self, out: &mut [f32], rate: f32) {
        for r in self.0.iter_mut().filter(|r| r.x != 0.0 || r.y != 0.0) {
            let (s, c) = (std::f32::consts::TAU * r.hz / rate).sin_cos();
            let fades = (-r.dies / rate).exp();
            let (s, c) = (s * fades, c * fades);
            for o in &mut out[r.from as usize..] {
                (r.x, r.y) = (r.x * c - r.y * s, r.x * s + r.y * c);
                *o += r.y;
            }
            r.from = 0;
            r.hz = (r.hz + r.climbs * out.len() as f32 / rate).min(0.4 * rate);
            if r.x * r.x + r.y * r.y < 1e-7 {
                (r.x, r.y) = (0.0, 0.0);
            }
        }
    }
}
/// So many hollows let go at once.
const RUNS: usize = 8;
/// A run of bubbles from one hollow: how many are left, samples to the next, between two of them, their size (m), how loud.
#[derive(Clone, Copy, Debug, Default)]
struct Run {
    left: u32,
    wait: f32,
    gap: f32,
    radius: f32,
    gain: f32,
}
/// A wave on a bank: how long since it came (s), how loud, how fast it rises and falls (1/s).
#[derive(Clone, Copy, Debug, Default)]
struct Slosh {
    since: f32,
    gain: f32,
    rises: f32,
    falls: f32,
}

/// One water at one point of its bank.
#[derive(Clone, Copy, Debug)]
pub struct Flowing {
    pub voice: Voice,
    pub nature: Nature,
    /// 0 to 1: how much a river carries; how high a still water's waves are, or the sea's.
    pub much: f32,
    /// s from one wave to the next.
    pub every: f32,
    /// How white a river's water is (`rapids`), and as it is heard, a while behind: a walk's next reach is no switch.
    white: f32,
    whitens: f32,
    noise: Noise,
    rings: Rings,
    runs: [Run; RUNS],
    /// To the next run, the next lone bubble, the next splash, the next wave on a bank, each in the mean time between two of them now.
    waits: [f32; 4],
    /// The splashes in the air, dying.
    spatter: f32,
    sloshes: [Slosh; 2],
    /// The sea's waves: which one, s since its time; what gives each its own size (the same all along a beach).
    wave: u32,
    t: f32,
    swell: u32,
    bands: [Biquad; 4],
    tumbles: Tumbling,
    drops: OnePole,
}
/// A number of 0 to 1 of a wave's own, whoever asks.
fn own(swell: u32, wave: u32, what: u32) -> f32 {
    let mut n = Noise::new(swell ^ wave.wrapping_mul(0x2545_F491) ^ what.wrapping_mul(0x9E37_79B9));
    n.white();
    n.white();
    n.share()
}
/// A wave of a swell: how late it is, a share of the time between two; how great. They come in sets, a few great ones, then lesser ones.
pub(crate) fn wave_of(swell: u32, wave: u32) -> (f32, f32) {
    let set = 0.93 + 0.4 * (std::f32::consts::TAU * ((wave % 6700) as f32 / 6.7 + 0.3 * own(swell, wave / 7, 3))).cos();
    (0.25 * own(swell, wave, 1), (0.45 + 0.55 * own(swell, wave, 2)) * set)
}
/// Between two sizes, spread evenly by their ratio.
fn scaled(n: &mut Noise, [lo, hi]: [f32; 2]) -> f32 {
    lo * (hi / lo).powf(n.share())
}
fn between(n: &mut Noise, lo: f32, hi: f32) -> f32 {
    lo + (hi - lo) * n.share()
}
/// To the next of what comes by chance, in the mean time between two.
fn next(n: &mut Noise) -> f32 {
    -(n.share().max(1e-6)).ln()
}
/// s: a river's sound follows how it runs in about so long.
const WHITENS: f32 = 0.6;
/// How loud the pebbles that roll are together, for each that is told apart a second.
const CLATTER: f32 = 0.0037;
/// s before it breaks a wave is first heard.
const HEAVES: f32 = 1.1;
/// How a wave goes on a beach, s after it breaks: what lies low in it, its foam's hiss, its foam's pops, what it draws back.
fn wave_at(t: f32, voice: Voice) -> [f32; 4] {
    let after = |from: f32, falls: f32| (-(t - from).max(0.0) / falls).exp();
    let heaves = 0.22 * smooth(-HEAVES, 0.0, t) * if t < 0.0 { 1.0 } else { (-t / 0.3).exp() };
    if voice == Voice::Rocks {
        return [
            heaves + smooth(-0.03, 0.09, t) * after(0.09, 0.5),
            0.7 * smooth(-0.03, 0.12, t) * after(0.12, 0.35) + 0.2 * smooth(0.6, 1.5, t) * after(1.5, 1.6),
            smooth(0.4, 0.9, t) * after(0.9, 0.9),
            smooth(1.5, 2.6, t) * after(2.6, 1.6),
        ];
    }
    // (It topples along its crest, a third of a second and more: never as if switched on.)
    let falls = smooth(-0.15, 0.4, t);
    let up = smooth(0.2, 1.3, t) * after(1.3, 0.9);
    let back = smooth(2.1, 3.3, t) * after(3.3, 1.2);
    [heaves + falls * after(0.4, 0.6), 0.55 * falls * after(0.4, 0.5) + 0.6 * up + 0.35 * back, smooth(0.4, 1.0, t) * after(1.0, 1.5), back]
}

impl Flowing {
    /// A brook's, or a still bank's.
    pub fn new((voice, nature): (Voice, Nature), seed: u32, much: f32, every: f32, rate: f32) -> Flowing {
        let mut noise = Noise::new(seed);
        let waits = [0; 4].map(|_| next(&mut noise));
        // (A brook's rush, its splashes, its hiss; a breaker's roar, its foam, its spray.)
        let tumbles = Tumbling::new(if voice == Voice::Brook { [0.35, 0.8, 0.5] } else { [0.7, 1.3, 1.0] }, &mut noise);
        Flowing {
            voice,
            nature,
            much,
            every,
            white: BROOK,
            whitens: BROOK,
            noise,
            rings: Rings::default(),
            runs: [Run::default(); RUNS],
            waits,
            spatter: 0.0,
            sloshes: [Slosh { since: 1e3, ..Slosh::default() }; 2],
            wave: 0,
            t: 0.0,
            swell: 0,
            bands: [Biquad::default(); 4],
            tumbles,
            drops: OnePole::new(if voice == Voice::Brook { 45.0 } else { 160.0 }, rate),
        }
    }
    /// A beach's, its waves those of a `swell` (all of one beach the same) told by the clock, s: each point a little after its neighbour is told a little less.
    pub fn beach(of: (Voice, Nature), (seed, swell): (u32, u32), much: f32, every: f32, clock: f64, rate: f32) -> Flowing {
        let wave = (clock / f64::from(every)).floor();
        Flowing { wave: wave as i64 as u32, t: (clock - wave * f64::from(every)) as f32, swell, ..Flowing::new(of, seed, much, every, rate) }
    }
    /// A river's, so white (`rapids`).
    pub fn white(self, white: f32) -> Flowing {
        Flowing { white, whitens: white, ..self }
    }
    /// How it goes now: how much of it; how white a river is, or s from one wave to the next.
    pub fn told(&mut self, much: f32, how: f32) {
        self.much = much;
        *if self.voice == Voice::Brook { &mut self.white } else { &mut self.every } = how;
    }
    /// The same heard from afar: its rush alone, no bubble told from another.
    pub fn far(self) -> Flowing {
        Flowing { nature: Nature { runs: 0.0, alone: 0.0, ..self.nature }, ..self }
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        out.fill(0.0);
        match self.voice {
            Voice::Brook => self.brook(out, rate),
            Voice::Lap => self.laps(out, rate),
            Voice::Sand | Voice::Shingle | Voice::Rocks => self.breaks(out, rate),
        }
        self.bubbles(out, rate);
        for o in out.iter_mut() {
            *o *= self.nature.k;
        }
        true
    }
    /// The runs that go on, and all that rings.
    fn bubbles(&mut self, out: &mut [f32], rate: f32) {
        let long = out.len() as f32;
        let rings = self.nature.rings.max(0.05);
        for k in 0..self.runs.len() {
            let mut r = self.runs[k];
            while r.left > 0 && r.wait < long {
                let radius = r.radius * between(&mut self.noise, 0.75, 1.3);
                let (hz, dies) = bubble(radius);
                let rise = 0.12 * self.noise.share();
                self.rings.ring(r.wait.max(0.0) as usize, r.gain * between(&mut self.noise, 0.35, 1.0), (hz, dies / rings), rise);
                r.wait += r.gap * between(&mut self.noise, 0.4, 1.7);
                r.left -= 1;
            }
            r.wait -= long;
            self.runs[k] = r;
        }
        self.rings.add(out, rate);
    }
    fn run(&mut self, run: Run) {
        if let Some(r) = self.runs.iter_mut().find(|r| r.left == 0) {
            *r = run;
        }
    }
    /// What comes by chance so many times a second within a block of so many samples: from which sample each does. (The wait goes by as fast as they come now:
    /// one drawn in the lull before a wave is over as it breaks.)
    fn chances(&mut self, which: usize, a_second: f32, long: usize, rate: f32, mut each: impl FnMut(&mut Flowing, usize)) {
        if a_second <= 0.0 {
            return;
        }
        let each_s = a_second / rate;
        while self.waits[which] < long as f32 * each_s {
            let at = ((self.waits[which] / each_s).max(0.0) as usize).min(long - 1);
            each(self, at);
            self.waits[which] += next(&mut self.noise);
        }
        self.waits[which] -= long as f32 * each_s;
    }
    /// A brook babbles over its stones; more water makes bigger hollows, more splashes, a lower and louder rush; a great river, deep and wide, hardly speaks.
    fn brook(&mut self, out: &mut [f32], rate: f32) {
        let (n, c) = (self.nature, self.much.clamp(0.0, 1.0));
        self.whitens += (self.white - self.whitens) * (out.len() as f32 / (WHITENS * rate)).min(1.0);
        let g = rapids::goes(self.whitens, c);
        let babbles = (1.0 - smooth(0.4, 0.75, c)) * g.babble;
        let grown = 1.0 + 3.0 * c;
        self.chances(0, n.runs * babbles, out.len(), rate, |f, at| {
            let radius = 0.001 * grown * scaled(&mut f.noise, n.size);
            let left = 3 + (8.0 * f.noise.share()) as u32;
            // (Bigger bubbles come slower.)
            let gap = scaled(&mut f.noise, [0.008, 0.03]) * grown.min(1.8) * rate;
            let gain = 0.5 * g.held * between(&mut f.noise, 0.2, 0.75);
            f.run(Run { left, wait: at as f32, gap, radius, gain });
        });
        // (Hundreds a second, most hardly heard: sixty as loud as one another were a patter over a hush. In the foam, greater ones and louder.)
        self.chances(1, n.alone * (0.3 * g.babble + 0.7 * babbles + 1.1 * g.foam), out.len(), rate, |f, at| {
            let radius = scaled(&mut f.noise, [0.0005, 0.0018 + 0.0014 * g.foam]);
            let gain = 0.06 * g.held * (1.0 + 2.4 * g.foam) * f.noise.share().max(0.01).powf(-0.45 - 0.15 * g.foam);
            f.rings.ring(at, gain, bubble(radius), 0.1);
        });
        let splashes = n.splashes * (0.4 + 1.6 * c) * g.splashes;
        self.bands[0].set(Kind::Band, (1500.0 - 1050.0 * c) * g.low, 0.5, rate);
        self.bands[1].set(Kind::High, 700.0 - 300.0 * c, 0.7, rate);
        self.bands[2].set(Kind::Low, 12_000.0 - 5000.0 * c, 0.7, rate);
        // (A drop into foam is heard as a drop: no softer at its start than half a millisecond.)
        self.drops.k = crate::dsp::corner(45.0 + 355.0 * g.foam, rate);
        let dies = (-1.0 / ((0.008 + 0.03 * c) * g.lasts * rate)).exp();
        let mut hits = [0.0f32; crate::BLOCK];
        self.chances(2, splashes, out.len(), rate, |f, at| hits[at.min(crate::BLOCK - 1)] += 0.3 * f.noise.share().max(0.01).powf(-0.5 * g.foam));
        let rush = n.rush * (0.6 + 1.6 * c) * g.rush;
        // (Over each stone it runs its own way, never evenly: a rush of one strength is a tap left on.)
        let tumbles = self.tumbles.on(out.len() as f32 / rate, [0.26, 0.3, 0.34], &mut self.noise);
        let long = out.len() as f32;
        for (k, (o, hit)) in out.iter_mut().zip(hits).enumerate() {
            let [rushes, splashes, hisses] = tumbles.map(|t| along(t, k as f32 / long));
            self.spatter = self.spatter * dies + hit;
            // (Soft at its start, in some three milliseconds: a splash is water on water, no tick.)
            let wet = self.drops.low(self.spatter) * splashes;
            let w = self.noise.white();
            let high = self.bands[1].run(w * (wet * n.splash + (0.02 + g.hiss) * hisses));
            *o += g.held * (self.bands[2].run(high) * 2.0 + self.bands[0].run(self.noise.pink()) * rush * rushes);
        }
    }
    /// Small waves, one after another by chance: each a slosh up the bank, now and then its slap, and the water gurgling back out of what it filled.
    fn laps(&mut self, out: &mut [f32], rate: f32) {
        let (n, high) = (self.nature, self.much.clamp(0.0, 1.0));
        self.chances(3, 1.0 / self.every.max(0.3), out.len(), rate, |f, at| {
            let a = between(&mut f.noise, 0.35, 1.0);
            // (The one that is over the longest gives its place.)
            let old = usize::from(f.sloshes[1].since > f.sloshes[0].since);
            f.sloshes[old] = Slosh { since: 0.0, gain: a * n.rush, rises: 1.0 / between(&mut f.noise, 0.07, 0.18), falls: 1.0 / between(&mut f.noise, 0.1, 0.26) };
            let top = scaled(&mut f.noise, [900.0, 2400.0]);
            f.bands[old].set(Kind::Band, (280.0 * top).sqrt(), 0.45, rate);
            if f.noise.share() < n.splashes {
                f.spatter += 1.2 * a * n.splash;
                let hz = between(&mut f.noise, 120.0, 230.0);
                f.rings.ring(at, 0.35 * a * n.splash, (hz, hz / 0.7), 0.0);
            }
            let mut wait = at as f32 + between(&mut f.noise, 0.15, 0.45) * rate;
            for _ in 0..(n.runs * (0.5 + f.noise.share())) as u32 {
                let run = Run {
                    left: 2 + (5.0 * f.noise.share()) as u32,
                    wait,
                    gap: between(&mut f.noise, 0.025, 0.07) * rate,
                    radius: 0.001 * scaled(&mut f.noise, n.size),
                    gain: 0.5 * a,
                };
                f.run(run);
                wait += between(&mut f.noise, 0.15, 0.5) * rate;
            }
        });
        self.chances(1, n.alone * (0.3 + high), out.len(), rate, |f, at| {
            let radius = scaled(&mut f.noise, [0.0006, 0.002]);
            let gain = between(&mut f.noise, 0.02, 0.09);
            f.rings.ring(at, gain, bubble(radius), 0.1);
        });
        self.bands[2].set(Kind::Band, 700.0, 0.4, rate);
        let dies = (-1.0 / (0.014 * rate)).exp();
        let step = 1.0 / rate;
        for o in out.iter_mut() {
            let w = self.noise.white();
            for (s, b) in self.sloshes.iter_mut().zip(&mut self.bands) {
                let up = (s.since * s.rises).min(1.0);
                let env = up * up * (3.0 - 2.0 * up) * (-(s.since - 1.0 / s.rises.max(1e-3)).max(0.0) * s.falls).exp();
                *o += b.run(w) * env * s.gain;
                s.since += step;
            }
            self.spatter *= dies;
            *o += self.bands[2].run(w * self.spatter) * 1.5;
        }
    }
    /// The sea's waves on a beach: each heaves, breaks, runs up hissing, its foam popping, and draws back, over sand softly, over shingle with a rattle; on rock it
    /// slams, its spray rains down, the water sucked out of the hollows.
    fn breaks(&mut self, out: &mut [f32], rate: f32) {
        let (n, heavy, every) = (self.nature, self.much.clamp(0.0, 1.0), self.every.max(3.0));
        let step = out.len() as f32 / rate;
        // (A wave is still drawing back as the next one comes.)
        let mut all = [[0.0f32; 4]; 2];
        for (back, ahead) in [(0u32, 0.0f32), (0, step), (1, 0.0), (1, step)] {
            let w = self.wave.wrapping_sub(back);
            let (late, size) = wave_of(self.swell, w);
            let t = self.t + ahead + back as f32 * every - late * every - HEAVES;
            let size = size * (0.35 + 0.65 * heavy);
            for (sum, e) in all[usize::from(ahead > 0.0)].iter_mut().zip(wave_at(t, self.voice)) {
                *sum += e * size;
            }
            // (As it falls: its thump, on rock a slam that is felt.)
            if ahead == 0.0 && t <= 0.0 && t + step > 0.0 {
                let (hz, thump) = if self.voice == Voice::Rocks { (scaled(&mut self.noise, [38.0, 60.0]), 0.45) } else { (scaled(&mut self.noise, [55.0, 95.0]), 0.3) };
                self.rings.ring(0, thump * size, (hz, 0.8 * hz), 0.0);
            }
        }
        let [now, then] = all;
        let popping = 0.5 * (now[2] + then[2]);
        self.chances(1, n.alone * popping, out.len(), rate, |f, at| {
            let radius = if f.voice == Voice::Rocks { scaled(&mut f.noise, [0.0004, 0.002]) } else { 0.001 * scaled(&mut f.noise, n.size) };
            // (Most hardly heard, one in some fifty by itself: it fizzes, it does not hiss.)
            let gain = if f.voice == Voice::Sand { 0.025 } else { 0.034 } * f.noise.share().max(0.02).powf(-0.5) * (0.4 + 0.6 * popping);
            f.rings.ring(at, gain, bubble(radius), 0.0);
        });
        let rattles = 0.5 * (now[3] + then[3]);
        if n.stones > 0.0 {
            self.chances(0, n.stones * (rattles + 0.25 * popping), out.len(), rate, |f, at| {
                let hz = scaled(&mut f.noise, [600.0, 3600.0]);
                let gain = 0.22 * (0.25 + 1.3 * f.noise.share().powi(3)) * (0.3 + 0.7 * rattles.max(popping));
                f.rings.ring(at, gain, (hz, 0.35 * hz), 0.0);
            });
        } else if n.runs > 0.0 {
            self.chances(0, n.runs * 2.0 * rattles, out.len(), rate, |f, at| {
                let run = Run {
                    left: 4 + (9.0 * f.noise.share()) as u32,
                    wait: at as f32,
                    gap: between(&mut f.noise, 0.03, 0.09) * rate,
                    radius: 0.001 * scaled(&mut f.noise, n.size),
                    gain: 0.35 * rattles,
                };
                f.run(run);
            });
        }
        let mut hits = [0.0f32; crate::BLOCK];
        self.chances(2, n.splashes * (now[1] + 0.8 * popping), out.len(), rate, |f, at| hits[at.min(crate::BLOCK - 1)] += 0.1 + 0.5 * f.noise.share().powi(2));
        self.bands[0].set(Kind::Low, if self.voice == Voice::Rocks { 420.0 } else { 650.0 }, 0.7, rate);
        // (A real beach's foam is loudest near 1 kHz: a hiss at 2.3 left a hole under it.)
        let foams = match self.voice {
            Voice::Shingle => 1000.0,
            Voice::Sand => 1200.0,
            _ => 1400.0,
        };
        self.bands[1].set(Kind::Band, foams, 0.42, rate);
        // (Thousands of pebbles roll at once: too many to ring one by one, they are a clatter, over which the nearest are told apart.)
        self.bands[3].set(Kind::Band, 1000.0, 0.5, rate);
        let clatter = CLATTER * n.stones;
        // (Spray too has less and less at the top: a hiss up to where nothing more is heard is a tyre's.)
        self.bands[2].set(Kind::Band, 2800.0, 0.4, rate);
        let dies = (-1.0 / (0.006 * rate)).exp();
        let long = out.len() as f32;
        // (The water tumbles as it falls, its roar, its foam and its spray each by itself: never an even hiss.)
        let tumbles = self.tumbles.on(step, [0.3, 0.38, 0.5], &mut self.noise);
        for (k, (o, hit)) in out.iter_mut().zip(hits).enumerate() {
            let [roars, foams, sprays] = tumbles.map(|t| along(t, k as f32 / long));
            let at = |i: usize| now[i] + (then[i] - now[i]) * k as f32 / long;
            self.spatter = self.spatter * dies + hit;
            let w = self.noise.white();
            let low = self.bands[0].run(self.noise.brown() + 0.5 * self.noise.pink()) * at(0) * if self.voice == Voice::Rocks { 2.6 } else { 1.6 };
            let foam = self.bands[1].run(w) * at(1) * n.rush * 1.5;
            // (Each drop soft at its start, in a millisecond: water, no tick.)
            let spray = self.bands[2].run(w * self.drops.low(self.spatter)) * n.splash * 0.5;
            let rolls = if clatter > 0.0 { self.bands[3].run(self.noise.white()) * clatter * (at(3) + 0.25 * at(2)) } else { 0.0 };
            *o += low * roars + foam * foams + (spray + rolls) * sprays;
        }
        self.t += step;
        if self.t >= every {
            self.t -= every;
            self.wave = self.wave.wrapping_add(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// No part of a wave comes as if switched on: from one block to the next each goes up or down by little; and all of it is over before it is let go.
    #[test]
    fn a_wave_swells_and_sinks_and_is_never_switched_on() {
        for voice in [Voice::Sand, Voice::Shingle, Voice::Rocks] {
            let at = |k: i32| wave_at(k as f32 * 0.0027 - 2.0, voice);
            let most = (0..6000).map(|k| (0..4).map(|i| (at(k + 1)[i] - at(k)[i]).abs()).fold(0.0, f32::max)).fold(0.0, f32::max);
            println!("{voice:?}: {most:.3} of a wave from one block to the next, at the most");
            assert!(most < if voice == Voice::Rocks { 0.05 } else { 0.02 }, "{voice:?}: {most}");
            assert!(wave_at(-HEAVES, voice).iter().chain(&wave_at(9.0, voice)).all(|e| *e < 0.02), "{voice:?}");
        }
    }
}
