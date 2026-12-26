//! The night's callers, one by one (docs/rust-plan/21-the-sound/06-the-steps.md, S6), near, over the wide choruses that have no place (`calls::Chorus`). Made by rule, no recording: a cricket's wing rung by its file, a bush cricket's teeth
//! drawn one by one, a frog's sac rung by each beat of its throat, after the web game's (`lib/ambience/creatures.ts`, `vocal.ts`). A caller is a point that stays
//! where it is, sings in bouts, by the warmth, and falls silent as one comes near; a frog answers its neighbour. With them the day's two, 2026-12-24: a cicada in its
//! tree, whose drum buckles in and out some hundreds of times a second; a grasshopper in the grass, whose leg is drawn over its wing.
use crate::calls::{Call, ChorusKind, Pulse, SongKind};
use crate::clips::Clips;
use crate::dsp::{Biquad, Kind, Noise, smooth, turn};
use crate::flowing::Rings;
use crate::takes::Cut;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Voice {
    Cricket,
    BushCricket,
    Frog,
    Owl,
    Nightjar,
    Cicada,
    Grasshopper,
}
pub const ALL: [Voice; 7] = [Voice::Cricket, Voice::BushCricket, Voice::Frog, Voice::Owl, Voice::Nightjar, Voice::Cicada, Voice::Grasshopper];
impl Voice {
    /// What a chorus's own are; none: it stays a wide sound (an alien wood's).
    pub fn of(kind: ChorusKind) -> Option<Voice> {
        match kind {
            ChorusKind::Crickets => Some(Voice::Cricket),
            ChorusKind::Katydids => Some(Voice::BushCricket),
            ChorusKind::Frogs => Some(Voice::Frog),
            ChorusKind::Cicadas => Some(Voice::Cicada),
            ChorusKind::Grasshoppers => Some(Voice::Grasshopper),
            _ => None,
        }
    }
    /// How much louder it is than its row, dB: a cicada is among the loudest of all insects, a grasshopper is soft.
    pub fn over(self) -> f32 {
        match self {
            Voice::Cicada => 10.0,
            Voice::Grasshopper => -6.0,
            _ => 0.0,
        }
    }
    pub fn bird(kind: SongKind) -> Option<Voice> {
        match kind {
            SongKind::Hoot => Some(Voice::Owl),
            SongKind::Churr => Some(Voice::Nightjar),
            _ => None,
        }
    }
}
/// How those that call from their own place are there.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Callers {
    /// How many near where they are thickest; the nearest and the farthest of them, m.
    pub many: f32,
    pub near: [f32; 2],
    /// The share of its time one rests, between two bouts.
    pub rests: f32,
    /// How far a call strays from its beat, as a share of the time between two.
    pub uneven: f32,
    /// m: one who comes nearer silences it.
    pub hushes: f32,
    /// dB the wide chorus of its kind is held down beside them.
    pub far: f32,
}
/// A voice's numbers, each of which a proposition may change (`voiced`).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Nature {
    /// None: a bird's, which sings a phrase now and then from its perch.
    pub callers: Option<Callers>,
    /// Times its kind's pitch; how much sounds over its first tone (an owl's: its breath too).
    pub pitch: f32,
    pub body: f32,
    /// What brings it to its row's level (`tests/nights.rs`).
    pub k: f32,
}
pub const fn nature(v: Voice) -> Nature {
    // (Their wide chorus alone is some 74 dB at the ear, one of them ten metres off some 60: held far down, or none near would be heard over it.)
    let (callers, k) = match v {
        Voice::Cricket => (Some(Callers { many: 4.0, near: [4.0, 16.0], rests: 0.3, uneven: 0.03, hushes: 3.0, far: 18.0 }), 0.363),
        Voice::BushCricket => (Some(Callers { many: 3.0, near: [5.0, 18.0], rests: 0.3, uneven: 0.05, hushes: 2.5, far: 18.0 }), 0.93),
        Voice::Frog => (Some(Callers { many: 4.0, near: [6.0, 30.0], rests: 0.25, uneven: 0.1, hushes: 6.0, far: 14.0 }), 0.331),
        Voice::Cicada => (Some(Callers { many: 3.0, near: [7.0, 30.0], rests: 0.0, uneven: 0.3, hushes: 5.0, far: 9.0 }), 0.51),
        Voice::Grasshopper => (Some(Callers { many: 4.0, near: [3.0, 14.0], rests: 0.25, uneven: 0.35, hushes: 2.5, far: 14.0 }), 0.9),
        Voice::Owl => (None, 0.58),
        Voice::Nightjar => (None, 1.36),
    };
    Nature { callers, pitch: 1.0, body: 1.0, k }
}

/// A tone held for a while: how long it has been, how long it lasts (s), from which pitch to which, how much of it is its rise, its first two harmonics.
#[derive(Clone, Copy, Debug, Default)]
struct Held {
    since: f32,
    lasts: f32,
    hz: [f32; 2],
    rise: f32,
    gain: f32,
    over: [f32; 2],
    phase: f32,
    from: usize,
}
impl Held {
    fn add(&mut self, out: &mut [f32], rate: f32) {
        if self.gain == 0.0 {
            return;
        }
        for o in &mut out[self.from..] {
            let x = self.since / self.lasts;
            if x >= 1.0 {
                self.gain = 0.0;
                break;
            }
            let env = if x < self.rise {
                (std::f32::consts::FRAC_PI_2 * x / self.rise).sin().powi(2)
            } else {
                (std::f32::consts::FRAC_PI_2 * (x - self.rise) / (1.0 - self.rise)).cos().max(0.0).powf(1.5)
            };
            let first = turn(&mut self.phase, self.hz[0] + (self.hz[1] - self.hz[0]) * x, rate);
            let a = std::f32::consts::TAU * self.phase;
            *o += self.gain * env * (first + self.over[0] * (2.0 * a).sin() + self.over[1] * (3.0 * a).sin());
            self.since += 1.0 / rate;
        }
        self.from = 0;
    }
}
/// A file drawn once over its scraper: how many teeth are left and were there, samples to the next, between two, its pitch, how loud.
#[derive(Clone, Copy, Debug, Default)]
struct File {
    left: u32,
    many: u32,
    wait: f32,
    gap: f32,
    hz: f32,
    gain: f32,
}
/// So many pegs a grasshopper's leg draws over its wing at a stroke.
const PEGS: u32 = 9;
/// The day's two sing longer than their chorus's calls told: a cicada some ten seconds, each beat of its drum two; one grasshopper in three goes on and on, slower.
fn songs_of(v: Voice, c: Call) -> Call {
    let own = (c.hz * 7.31).fract();
    match v {
        Voice::Cicada => Call { rate: 2.0 * c.rate, pulses: (2.0 * c.rate * (7.0 + 9.0 * own)) as u32, ..c },
        Voice::Grasshopper if own < 0.33 => Call { rate: 0.4 * c.rate, pulses: 4 * c.pulses, ..c },
        _ => c,
    }
}
/// How loud a cicada's drum is and how its pitch bends, `t` s into its song, `x` of the way through: a whine that shimmers, a rattle that runs together into one, or
/// waves that sink at their ends; by its kind.
fn drummed(c: &Call, t: f32, x: f32) -> (f32, f32) {
    let own = (c.hz * 3.77).fract();
    let whole = (0.3 + 0.7 * smooth(0.0, 0.35, x)) * smooth(0.0, 0.03, x) * (1.0 - smooth(0.93, 1.0, x));
    let (much, shade) = if own < 0.4 {
        (0.8 + 0.2 * (std::f32::consts::TAU * (4.0 + 6.0 * own) * t).sin(), 1.0 + 0.02 * smooth(0.0, 0.5, x))
    } else if own < 0.72 {
        let at = (t * (4.0 + 10.0 * (own - 0.4))).fract();
        let beats = 0.06 + 0.94 * smooth(0.0, 0.12, at) * (1.0 - smooth(0.5, 0.66, at));
        (beats + (0.8 - beats) * smooth(0.6, 0.75, x), 1.0)
    } else {
        let at = (t * (0.7 + 1.5 * (own - 0.72))).fract();
        (0.2 + 0.8 * smooth(0.0, 0.55, at) * (1.0 - smooth(0.82, 1.0, at)), 1.0 - 0.07 * smooth(0.78, 1.0, at))
    };
    (whole * much, shade)
}
/// A number of 0 to 1 of an animal's own, or of one of its calls.
pub(crate) fn own(seed: u32, what: u32) -> f32 {
    let mut n = Noise::new(seed ^ what.wrapping_mul(0x9E37_79B9));
    n.white();
    n.white();
    n.share()
}

/// What brings a real frog's call to the made one's level (`tests/nights.rs`).
const REAL: f32 = 2.8;

/// One caller.
#[derive(Clone, Copy, Debug)]
pub struct Caller {
    pub voice: Voice,
    pub nature: Nature,
    /// How fast for its warmth, against 20 °C (`life::pace`).
    pub pace: f32,
    /// Silenced by who comes near.
    pub hushed: bool,
    call: Call,
    seed: u32,
    /// Its own shade of the pitch, its own time between two calls (its kind's 1).
    tune: f32,
    slow: f32,
    /// s since its beat, how many beats ago it began; when in this one it calls (s), its next pulse; whether it calls this time.
    t: f32,
    n: u32,
    begins: f32,
    next: u32,
    calls: bool,
    /// Its bout: s since it began, how long with its rest, how much later than its fellows' it joins and leaves.
    bout: f32,
    every: f32,
    joins: f32,
    held: [Held; 2],
    file: File,
    rings: Rings,
    noise: Noise,
    /// A real one's calls in place of its pulses: which recording, how many it holds, its pitch; the one that sounds.
    real: Option<(usize, u32, f32)>,
    cut: Option<Cut>,
}
impl Caller {
    /// `which` of its kind here: frogs of one water keep one beat, every other one in the silences of the one before, and begin and end together; each insect has its
    /// own time. `clock`, s: what their beats are told by.
    pub fn new((voice, nature): (Voice, Nature), call: Call, (seed, which): (u32, u32), clock: f64, pace: f32) -> Caller {
        let me = seed ^ (which + 1).wrapping_mul(0x5851_F42D);
        let frogs = voice == Voice::Frog;
        let slow = if frogs { 1.0 + 0.06 * (which / 2) as f32 } else { 0.9 + 0.2 * own(me, 1) };
        let phase = if frogs { 0.5 * (which % 2) as f32 + own(seed, 2 + which / 2) } else { own(me, 2) };
        let every = if frogs { 32.0 + 26.0 * own(seed, 9) } else { 9.0 + 16.0 * own(me, 3) };
        let bout = (clock / f64::from(every) + f64::from(if frogs { 0.0 } else { own(me, 4) })).rem_euclid(1.0) as f32 * every;
        let call = songs_of(voice, call);
        let mut c = Caller {
            voice,
            nature,
            pace,
            hushed: false,
            call,
            seed: me,
            tune: 2f32.powf(0.06 * (own(me, 5) - 0.5)),
            slow,
            t: 0.0,
            n: 0,
            begins: 0.0,
            next: 0,
            calls: false,
            bout,
            every,
            joins: if frogs { 0.8 * which as f32 } else { 0.0 },
            held: [Held::default(); 2],
            file: File::default(),
            rings: Rings::default(),
            noise: Noise::new(me),
            real: None,
            cut: None,
        };
        let beats = clock / f64::from(c.period()) + f64::from(phase);
        (c.n, c.t) = (beats as u32, beats.fract() as f32 * c.period());
        // (Begun between two calls: its first is the next.)
        c.next = u32::MAX;
        if matches!(voice, Voice::Cicada | Voice::Grasshopper) {
            // (The day's songs are long, and so are the rests between: met in the middle of one, or of the other.)
            c.calls = c.sings();
            c.begins = c.callers().uneven * c.period() * own(c.seed, 100 + c.n);
            c.next = ((c.t - c.begins).max(0.0) * c.call.rate * c.quick()).ceil() as u32;
        }
        c
    }
    /// By a real frog's calls, where one was recorded that calls as it does: a croak, a snore. Else as it is.
    pub fn real(mut self, clips: &Clips) -> Caller {
        let (name, hz) = match self.call.pulse {
            Pulse::Ring if self.voice != Voice::Frog => return self,
            Pulse::Ring if self.call.hz < 300.0 => ("takes/frogs/bullfrog", 220.0),
            Pulse::Ring if self.call.hz < 1000.0 => ("takes/frogs/pig frog", 520.0),
            _ => return self,
        };
        let Some(clip) = clips.find(name) else { return self };
        let pitch = (self.call.hz / hz).powf(0.5).clamp(0.8, 1.35) * self.tune;
        let long = (0..clips.takes[clip].parts.len()).filter_map(|n| Cut::new(clips, clip, n, pitch)).map(|c| c.length()).fold(0.0, f32::max);
        if long > 0.0 {
            self.real = Some((clip, clips.takes[clip].parts.len() as u32, pitch));
            // (One stroke a call, as long as the longest it has.)
            self.call = Call { pulses: 1, length: long, ..self.call };
        }
        self
    }
    fn quick(&self) -> f32 {
        self.pace.powf(0.8)
    }
    /// s one of its calls lasts.
    fn long(&self) -> f32 {
        self.call.pulses.saturating_sub(1) as f32 / (self.call.rate * self.quick()) + self.call.length / self.quick()
    }
    /// s from one beat to the next: never less than a call and a breath.
    fn period(&self) -> f32 {
        // (The day's two begin when they will, and end what they began.)
        let spare = match self.voice {
            Voice::Frog => 0.25,
            Voice::Cicada => 0.5,
            Voice::Grasshopper => 0.65,
            _ => 0.05,
        };
        (self.call.period * self.slow / self.pace).max(self.long() * (1.0 + spare) + 0.05)
    }
    fn callers(&self) -> Callers {
        self.nature.callers.unwrap_or(Callers { many: 0.0, near: [0.0; 2], rests: 0.0, uneven: 0.0, hushes: 0.0, far: 0.0 })
    }
    /// Whether it is in a bout now.
    pub fn sings(&self) -> bool {
        !self.hushed && self.bout >= self.joins && self.bout < self.every * (1.0 - self.callers().rests) + 0.5 * self.joins
    }
    pub fn fill(&mut self, out: &mut [f32], clips: &Clips, rate: f32) -> bool {
        out.fill(0.0);
        let block = out.len() as f32 / rate;
        self.bout += block;
        if self.bout >= self.every {
            self.bout -= self.every;
        }
        // (Frightened in the middle of a call, it drops it: what it had not sung yet is not sung all at once after.)
        self.calls &= !self.hushed;
        let (mut done, period) = (0.0, self.period());
        loop {
            // (A drum's beats are never quite even: even ones would hum a tone of their own.)
            let strays = if self.voice == Voice::Cicada { 0.35 * own(self.seed, 7000u32.wrapping_add(self.next)) } else { 0.0 };
            let pulse = self.begins + (self.next as f32 + strays) / (self.call.rate * self.quick());
            let waits = self.calls && self.next < self.call.pulses;
            // (Its next pulse, or its next beat, whichever comes first within the block.)
            let to = if waits { pulse.min(period) } else { period } - self.t;
            if to >= block - done {
                break;
            }
            (self.t, done) = (self.t + to.max(0.0), done + to.max(0.0));
            if waits && pulse < period {
                if let Some((clip, many, pitch)) = self.real {
                    let which = (own(self.seed, 300 + self.n) * many as f32) as usize;
                    let hz = pitch * (0.98 + 0.04 * own(self.seed, 5000 + self.n));
                    self.cut = Cut::new(clips, clip, which, hz).map(|c| c.heard(REAL * (0.8 + 0.2 * self.noise.share()), 20_000.0, done));
                } else {
                    self.pulse(((done * rate) as usize).min(out.len() - 1), rate);
                }
                self.next += 1;
            } else {
                (self.t, self.n, self.next) = (0.0, self.n.wrapping_add(1), 0);
                self.calls = self.sings();
                self.begins = self.callers().uneven * period * own(self.seed, 100 + self.n);
            }
        }
        self.t += block - done;
        self.teeth(out.len(), rate);
        for h in &mut self.held {
            h.add(out, rate);
        }
        self.rings.add(out, rate);
        let mut part = [0.0; 128];
        for o in out.chunks_mut(128) {
            let Some(cut) = self.cut.as_mut() else { break };
            let part = &mut part[..o.len()];
            let live = cut.fill(part, clips, rate);
            o.iter_mut().zip(part).for_each(|(o, x)| *o += *x);
            if !live {
                self.cut = None;
            }
        }
        for o in out.iter_mut() {
            *o *= self.nature.k;
        }
        true
    }
    /// One pulse of its call, as its kind makes it.
    fn pulse(&mut self, at: usize, rate: f32) {
        let (c, j, body) = (self.call, self.next, self.nature.body);
        let x = if c.pulses > 1 { j as f32 / (c.pulses - 1) as f32 } else { 0.5 };
        let swell = 1.0 - c.swell + c.swell * (std::f32::consts::PI * x).sin();
        let a = swell * (0.85 + 0.15 * self.noise.share());
        let warm = self.pace.powf(0.15) * self.tune * self.nature.pitch;
        let (hz, lasts) = (c.hz * warm, c.length / self.quick());
        match (self.voice, c.pulse) {
            (Voice::Cricket, _) => {
                // (Each pulse of a chirp louder than the last, its pitch settling a little: the harp rung by its file.)
                let gain = a * if c.pulses > 20 { 1.0 } else { 0.55 + 0.45 * x };
                self.hold(Held { lasts, hz: [hz * 1.015, hz * 0.985], rise: 0.3, gain, over: [0.05 * body, 0.02 * body], from: at, ..Held::default() });
            }
            (Voice::BushCricket, _) => {
                let many = ((lasts * 1100.0) as u32).max(6);
                self.file = File { left: many, many, wait: at as f32, gap: lasts * rate / many as f32, hz, gain: a };
            }
            (Voice::Cicada, _) => {
                // (The drum buckles in, then springs back, softer and lower; the hollow body rings each.)
                let (much, shade) = drummed(&c, j as f32 / c.rate, x);
                let back = j % 2 == 1;
                let gain = much * (0.7 + 0.6 * self.noise.share()) * if back { 0.5 } else { 1.0 };
                let hz = hz * shade * if back { 0.94 } else { 1.0 } * (0.985 + 0.03 * self.noise.share());
                self.rings.ring(at, gain, (hz, hz * std::f32::consts::PI / c.q.max(1.0)), 0.0);
                self.rings.ring(at, 0.22 * body * gain, (1.62 * hz, 1.62 * hz * std::f32::consts::PI / 6.0), 0.0);
            }
            (Voice::Grasshopper, _) => {
                // (One stroke of the leg, its pegs over the wing's edge; the song grows as it goes.)
                let stroke = 0.65 * rate / (c.rate * self.quick());
                let gain = a * (0.35 + 0.65 * smooth(0.0, 0.6, x));
                self.file = File { left: PEGS, many: PEGS, wait: at as f32, gap: stroke / PEGS as f32, hz, gain };
            }
            (_, Pulse::Tone) => {
                let to = if c.to > 0.0 { c.to * warm } else { hz };
                self.hold(Held { lasts, hz: [hz, to], rise: 0.35, gain: 0.7 * a, over: [0.1 * body, 0.03 * body], from: at, ..Held::default() });
            }
            _ => {
                // (A sac full of air rung by each beat of the throat, its pitch climbing as it fills; its own body over it.)
                let pitch = hz * (0.95 + 0.1 * x);
                let deep = body * (900.0 / hz).min(1.0);
                let ratio = 1.9 + 0.7 * (c.hz * 7.31).fract();
                for (r, g) in [(1.0, 1.0), (ratio, 0.35 * deep), (1.8 * ratio, 0.1 * deep)] {
                    self.rings.ring(at, a * g, (pitch * r, pitch * std::f32::consts::PI / c.q.max(1.0)), 0.0);
                }
            }
        }
    }
    fn hold(&mut self, h: Held) {
        let k = usize::from(self.held[0].gain != 0.0 && (self.held[1].gain == 0.0 || self.held[1].since > self.held[0].since));
        self.held[k] = h;
    }
    /// The file's teeth, one after the other, harder and harder, then its stop.
    fn teeth(&mut self, long: usize, rate: f32) {
        let mut f = self.file;
        while f.left > 0 && f.wait < long as f32 {
            let hard = f.gain * ((f.many - f.left + 1) as f32 / f.many as f32).powf(1.3) * (0.7 + 0.3 * self.noise.share());
            let hz = f.hz * (0.96 + 0.08 * self.noise.share());
            let at = f.wait.max(0.0) as usize;
            self.rings.ring(at, hard, (hz, hz / 4.0), 0.0);
            let high = (1.37 * f.hz).min(0.45 * rate);
            self.rings.ring(at, 0.5 * hard * self.nature.body, (high, high / 4.0), 0.0);
            f.wait += f.gap * (0.8 + 0.4 * self.noise.share());
            f.left -= 1;
        }
        f.wait -= long as f32;
        self.file = f;
    }
}

/// A note of a night bird's phrase: when, how long, s; its pitch, its loudness; beats a second it quavers or churrs by (0: held).
#[derive(Clone, Copy, Debug, Default)]
struct Note {
    at: f32,
    lasts: f32,
    hz: f32,
    gain: f32,
    beats: f32,
}
const NOTES: usize = 8;
/// A night bird's phrase, once.
#[derive(Clone, Copy, Debug)]
pub struct Bird {
    pub voice: Voice,
    nature: Nature,
    notes: [Note; NOTES],
    n: usize,
    i: usize,
    t: f32,
    /// Its first tone's phase, its quaver's or its beat's.
    phase: [f32; 2],
    breath: Biquad,
    rings: Rings,
    noise: Noise,
}
impl Bird {
    /// `kind`: what this bird always is (its seed); `take`: this phrase's own.
    pub fn new((voice, nature): (Voice, Nature), pitch: f32, (kind, take): (u32, u32)) -> Bird {
        let mut notes = [Note::default(); NOTES];
        let (mut n, mut at) = (0, 0.0);
        let mut put = |lasts: f32, hz: f32, gain: f32, beats: f32, then: f32| {
            if n < NOTES {
                notes[n] = Note { at, lasts, hz, gain, beats };
                (n, at) = (n + 1, at + lasts + then);
            }
        };
        let it = |what: u32, lo: f32, hi: f32| lo + (hi - lo) * own(kind, what);
        let now = |what: u32, lo: f32, hi: f32| lo + (hi - lo) * own(take, what);
        let hz = pitch * nature.pitch * now(1, 0.985, 1.015);
        if voice == Voice::Nightjar {
            // (Thirty-odd little knocks a second, on and on, dropping to a lower gear and back.)
            let (f, gear) = (1.6 * hz, it(1, 1.15, 1.3));
            for k in 0..3 + (4.0 * own(take, 2)) as u32 {
                let low = k % 2 == 1;
                let beats = it(2, 30.0, 38.0) * if low { 0.8 } else { 1.0 };
                put(now(3 + k, 1.0, if low { 1.8 } else { 3.6 }), if low { f / gear } else { f }, 1.0, beats, 0.0);
            }
        } else if own(kind, 3) < 0.5 {
            // (A wood owl's: one long, a wait, one short, then the long quavering one.)
            put(it(4, 0.55, 0.8), hz * 1.05, 0.9, 0.0, it(5, 0.9, 1.4) * now(4, 0.9, 1.2));
            put(0.1, hz, 0.5, 0.0, 0.2);
            put(it(6, 1.1, 1.6), hz, 1.0, it(7, 11.0, 15.0), 0.0);
        } else {
            // (A great owl's: a deep fixed rhythm.)
            for k in 0..3 + (3.0 * own(kind, 8)) as u32 {
                let short = k == 1 || k == 2;
                put(if short { it(9, 0.12, 0.2) } else { it(10, 0.32, 0.5) }, 0.8 * hz, if k == 0 { 0.8 } else { 1.0 }, 0.0, if k == 1 { 0.1 } else { it(11, 0.22, 0.45) });
            }
        }
        Bird { voice, nature, notes, n, i: 0, t: 0.0, phase: [0.0; 2], breath: Biquad::default(), rings: Rings::default(), noise: Noise::new(take) }
    }
    /// s.
    pub fn length(&self) -> f32 {
        self.n.checked_sub(1).map_or(0.0, |k| self.notes[k].at + self.notes[k].lasts) + 0.05
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        out.fill(0.0);
        for (k, o) in out.iter_mut().enumerate() {
            self.t += 1.0 / rate;
            while self.i < self.n && self.t > self.notes[self.i].at + self.notes[self.i].lasts {
                self.i += 1;
            }
            let Some(note) = self.notes.get(self.i).filter(|n| self.i < self.n && self.t >= n.at).copied() else { continue };
            let x = (self.t - note.at) / note.lasts;
            if self.voice == Voice::Nightjar {
                let was = self.phase[1];
                turn(&mut self.phase[1], note.beats * (1.0 + 0.02 * x), rate);
                if self.phase[1] < was {
                    let gain = note.gain * (0.8 + 0.2 * self.noise.share()) * (6.0 * x.min(1.0 - x) + 0.5).min(1.0);
                    self.rings.ring(k, gain, (note.hz, note.hz * std::f32::consts::PI / 11.0), 0.0);
                    self.rings.ring(k, 0.2 * self.nature.body * gain, (2.02 * note.hz, 2.02 * note.hz * std::f32::consts::PI / 9.0), 0.0);
                }
                continue;
            }
            // (Up in its first 60 ms, down over its last third; its pitch up a little, then settling.)
            let rise = (0.06 / note.lasts).min(0.35);
            let env = crate::dsp::smooth(0.0, rise, x) * (1.0 - crate::dsp::smooth(0.7, 1.0, x));
            let quaver = if note.beats > 0.0 { turn(&mut self.phase[1], note.beats, rate) } else { 0.0 };
            let hz = note.hz
                * (0.95 + 0.07 * crate::dsp::smooth(0.0, 0.2, x) - 0.02 * crate::dsp::smooth(0.2, 0.75, x) - 0.07 * crate::dsp::smooth(0.75, 1.0, x))
                * (1.0 + 0.012 * quaver);
            if k % 64 == 0 {
                self.breath.set(Kind::Band, hz, 4.0, rate);
            }
            let first = turn(&mut self.phase[0], hz, rate);
            let a = std::f32::consts::TAU * self.phase[0];
            let voice = first + self.nature.body * (0.06 * (2.0 * a).sin() + 0.05 * (3.0 * a).sin() + 0.5 * self.breath.run(self.noise.white()));
            *o = voice * env * note.gain * (1.0 - if note.beats > 0.0 { 0.4 - 0.4 * quaver } else { 0.0 });
        }
        self.rings.add(out, rate);
        for o in out.iter_mut() {
            *o *= self.nature.k;
        }
        self.t < self.length()
    }
}
