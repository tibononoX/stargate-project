//! The far beasts (docs/systems/the-animals-voices.md): what howls, roars, whoops, bugles and bellows some kilometre off, each by a throat: cords that beat, a mouth
//! that opens and closes over them, a breath; hoarse, they beat every other time harder. Each kind calls as its like on Earth does, none of it recorded: a pack howls
//! together, each at a pitch of its own; a roar comes after moans and dies away in grunts. A species has its own way of it (its seed), and no call is made twice.
//! (Before, a phrase of two or three plain tones.)
use crate::calls::SongKind;
use crate::dsp::{Noise, Swell, Swept, even, gain, smooth};
use crate::songs::Of;

/// How many throats at once, how many of a call's marks, of a throat's overtones; so many samples between two looks at them.
const THROATS: usize = 4;
const KNOTS: usize = 56;
const TONES: usize = 32;
const STEP: usize = 32;
/// No overtone over so many Hz: half a kilometre of air leaves none.
const TOP: f32 = 7000.0;

/// How a throat is at a moment of its call: when, s; its pitch, Hz; its loudness; how far its mouth is open, how hoarse it is, how much breath goes by, 0 to 1.
/// Between two it goes smoothly from one to the other.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Knot {
    pub at: f32,
    pub hz: f32,
    pub gain: f32,
    pub open: f32,
    pub hoarse: f32,
    pub breath: f32,
}
impl Knot {
    fn on(a: &Knot, b: &Knot, t: f32) -> Knot {
        let x = smooth(a.at, b.at.max(a.at + 1e-4), t);
        let of = |a: f32, b: f32| a + (b - a) * x;
        Knot { at: t, hz: a.hz * (b.hz / a.hz).powf(x), gain: of(a.gain, b.gain), open: of(a.open, b.open), hoarse: of(a.hoarse, b.hoarse), breath: of(a.breath, b.breath) }
    }
}
/// A throat at work: its marks, from which to which; where its cords are; how loud each overtone is now and by how much it moves a sample.
#[derive(Clone, Copy, Debug)]
struct Throat {
    knots: (u8, u8),
    phase: f32,
    crack: [f32; 2],
    /// How far off its pitch it has strayed, and where it strays to: no throat holds a note still.
    strays: [f32; 2],
    now: [f32; TONES],
    air: Swept,
    airs: f32,
}
/// What a kind's throat is like: its tube, m (its mouth's hollows lie by it); how much each overtone is under the one before, a power of its number.
#[derive(Clone, Copy, Debug)]
struct Make {
    tube: f32,
    falls: f32,
}

/// One call, played once: of one beast, or of a few of a pack.
#[derive(Clone, Copy, Debug)]
pub struct Beast {
    knots: [Knot; KNOTS],
    throats: [Throat; THROATS],
    many: usize,
    make: Make,
    t: f32,
    long: f32,
    k: f32,
    /// The air between, which lets it through better and worse: the whole, and its highs.
    airs: [Swell; 2],
    noise: Noise,
}
/// A call as it is put together: each throat's marks after the last one's.
struct Sheet {
    knots: [Knot; KNOTS],
    n: usize,
    ends: [usize; THROATS],
    many: usize,
    at: f32,
}
impl Sheet {
    /// Another of them, from so many s on.
    fn another(&mut self, at: f32) {
        self.many += 1;
        self.at = at;
        if let Some(e) = self.ends.get_mut(self.many - 1) {
            *e = self.n;
        }
    }
    /// One breath's call: its marks, each so long after the last one (s, pitch in Hz, loudness, open, hoarse, breath), out of silence and into it; then a while of nothing.
    fn call(&mut self, marks: &[[f32; 6]], then: f32) {
        if self.n + marks.len() > KNOTS || self.many > THROATS {
            return;
        }
        for &[after, hz, gain, open, hoarse, breath] in marks {
            self.at += after;
            self.knots[self.n] = Knot { at: self.at, hz, gain, open, hoarse, breath };
            self.n += 1;
        }
        self.ends[self.many - 1] = self.n;
        self.at += then;
    }
}

impl Beast {
    /// Which calls are a far beast's.
    pub fn is(kind: SongKind) -> bool {
        use SongKind::*;
        matches!(kind, Howl | Roar | Whoop | Bugle | Bellow)
    }
    /// `kin`: what its species always is (its seed); `take`: this call's own.
    pub fn new(kind: SongKind, pitch: f32, (kin, take): (u32, u32)) -> Beast {
        let mut s = Sheet { knots: [Knot::default(); KNOTS], n: 0, ends: [0; THROATS], many: 0, at: 0.0 };
        let of = Of { bird: kin, take, p: pitch };
        s.another(0.0);
        // (What brings each to the level its phrase had: `tests/beasts.rs`.)
        let (make, db) = match kind {
            SongKind::Roar => (of.roar(&mut s), -13.0),
            SongKind::Whoop => (of.whoop(&mut s), -10.3),
            SongKind::Bugle => (of.bugle(&mut s), -8.0),
            SongKind::Bellow => (of.bellow(&mut s), -8.0),
            _ => (of.howl(&mut s), -9.4),
        };
        let mut noise = Noise::new(take);
        let mut from = 0;
        let throats = std::array::from_fn(|k| {
            let knots = (from as u8, s.ends[k].max(from) as u8);
            from = s.ends[k].max(from);
            Throat { knots, phase: noise.share(), crack: [0.0; 2], strays: [0.0; 2], now: [0.0; TONES], air: Swept::default(), airs: 0.0 }
        });
        let long = s.knots[..s.n].iter().map(|k| k.at).fold(0.0, f32::max) + 0.05;
        let airs = [Swell::new(1.1, 0.3, &mut noise), Swell::new(0.7, 0.45, &mut noise)];
        Beast { knots: s.knots, throats, many: s.many.min(THROATS), make, t: 0.0, long, k: gain(db), airs, noise }
    }
    /// Each of them, by its marks.
    pub fn throats(&self) -> impl Iterator<Item = &[Knot]> {
        self.throats[..self.many].iter().map(|t| &self.knots[usize::from(t.knots.0)..usize::from(t.knots.1)])
    }
    /// s.
    pub fn length(&self) -> f32 {
        self.long
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        out.fill(0.0);
        for part in out.chunks_mut(STEP) {
            let dt = part.len() as f32 / rate;
            let [whole, highs] = [0, 1].map(|k| self.airs[k].on(dt, &mut self.noise));
            for k in 0..self.many {
                let (a, b) = self.throats[k].knots;
                let marks = &self.knots[usize::from(a)..usize::from(b)];
                // (The marks it is between now, and at this part's end.)
                let at = |t: f32| marks.windows(2).find(|w| t >= w[0].at && t < w[1].at).map(|w| Knot::on(&w[0], &w[1], t));
                let (from, to) = (at(self.t), at(self.t + dt));
                let Some(now) = to.or(from).filter(|n| n.gain > 0.0 || from.is_some_and(|f| f.gain > 0.0)) else { continue };
                let last = to.is_none();
                self.throats[k].sound(part, (&from.unwrap_or(now), &if last { Knot { gain: 0.0, ..now } } else { now }), (self.make, self.k * whole, highs), &mut self.noise, rate);
            }
            self.t += dt;
        }
        self.t < self.long
    }
}
impl Throat {
    /// Its part of some samples, added: from how it is to how it is at their end.
    fn sound(&mut self, out: &mut [f32], (from, to): (&Knot, &Knot), (make, k, highs): (Make, f32, f32), noise: &mut Noise, rate: f32) {
        let n = out.len();
        // (Each part of a sample's block, some 1500 a second: a stray of a tenth of a second or two.)
        self.strays[0] += 0.012 * (0.11 * noise.white() - self.strays[0]);
        self.strays[1] += 0.03 * (self.strays[0] - self.strays[1]);
        let strays = 1.0 + self.strays[1];
        // (Its cords beat at half its pitch too as it grows hoarse: every other overtone here is one of those between.)
        let base = 0.5 * to.hz;
        // (Its hollows, a tube's, the first one lower with the mouth closed; each as wide as a big soft mouth has it.)
        let first = 343.0 / (4.0 * make.tube);
        let hollows = [first * (0.62 + 0.75 * to.open), 3.0 * first * (0.85 + 0.2 * to.open), 5.0 * first];
        let mut goes = [0.0f32; TONES];
        let mut power = 1e-6;
        for (h, g) in goes.iter_mut().enumerate() {
            let hz = base * (h + 1) as f32;
            if hz > TOP {
                break;
            }
            let through: f32 = hollows.iter().zip([1.0, 0.55, 0.3]).map(|(f, w)| w / (1.0 + ((hz - f) / (60.0 + 0.16 * f)).powi(2))).sum();
            // (Louder is brighter: the cords shut harder.)
            let falls = make.falls + 0.9 * (1.0 - to.gain) + (1.0 - highs);
            let between = if h % 2 == 0 { 0.75 * to.hoarse } else { 1.0 };
            *g = between * (hz / to.hz).max(0.5).powf(-falls) * (0.12 + through);
            power += *g * *g;
        }
        // (As loud as its mark says, whatever passes by a hollow, all but a little.)
        let k = k * to.gain * std::f32::consts::SQRT_2 * power.powf(-0.42);
        let mut turns = [[0.0f32; STEP]; 2];
        for i in 0..n {
            // (Smoothed twice: shaken from one sample to the next, its overtones hiss.)
            self.crack[0] += 0.03 * (noise.white() - self.crack[0]);
            self.crack[1] += 0.05 * (self.crack[0] - self.crack[1]);
            let hz = strays * (from.hz + (to.hz - from.hz) * i as f32 / n as f32);
            self.phase = (self.phase + 0.5 * hz / rate).fract();
            let (sin, cos) = (std::f32::consts::TAU * (self.phase + (0.012 + 0.32 * to.hoarse) * 1.25 * self.crack[1])).sin_cos();
            (turns[0][i], turns[1][i]) = (sin, cos);
        }
        // (Overtone after overtone, each from the two before it.)
        let (mut before, mut this) = ([0.0f32; STEP], turns[0]);
        for (now, to) in self.now.iter_mut().zip(goes) {
            let by = (k * to - *now) / n as f32;
            if *now != 0.0 || by != 0.0 {
                for i in 0..n {
                    out[i] += this[i] * (*now + by * i as f32);
                }
            }
            *now = k * to;
            for i in 0..n {
                (before[i], this[i]) = (this[i], 2.0 * turns[1][i] * this[i] - before[i]);
            }
        }
        // (Its breath, through its mouth, in the time of its cords.)
        let through = hollows[0].max(1.3 * to.hz).min(TOP);
        self.air.tune(through, 1.6, rate);
        let goes = k * to.breath * even(through, 1.6, rate) * power.powf(0.42) * 0.7;
        let by = (goes - self.airs) / n as f32;
        for (i, o) in out.iter_mut().enumerate() {
            *o += self.air.run(noise.white())[1] * (self.airs + by * i as f32) * (1.0 + 0.6 * to.hoarse * turns[1][i]);
        }
        self.airs = goes;
    }
}

impl Of {
    /// A long call that climbs, breaks to its pitch, is held, and sinks; the rest of the pack comes in on it, each at a pitch no other has.
    fn howl(&self, s: &mut Sheet) -> Make {
        let pack = 1 + (self.now(1, 0.0, 1.0) * self.some(1, 2, 5) as f32) as usize;
        let (from, down) = (self.it(2, 0.55, 0.8), self.it(3, 0.6, 0.85));
        for j in 0..pack.min(THROATS) as u32 {
            if j > 0 {
                s.another(self.now(10 + j, 0.7, 1.6) * (0.6 + 1.1 * j as f32));
            }
            // (The first one's its own; the others over and under it, never as one.)
            let p = self.p * [1.0, 1.24, 0.84, 1.41][j as usize] * self.now(20 + j, 0.95, 1.05);
            let loud = if j == 0 { 1.0 } else { self.now(30 + j, 0.35, 0.8) };
            for again in 0..if self.now(40 + j, 0.0, 1.0) < 0.55 { 2 } else { 1 } {
                let what = 100 * (j + 1) + 20 * again;
                let held = self.now(what, 1.3, 3.4) * self.it(4, 0.8, 1.2);
                // (How it holds it, rising or sinking, is its kind's own; and whether it breaks to another step in the middle.)
                let bend = self.it(6, 0.88, 1.1) * self.now(what + 1, 0.975, 1.025);
                let step = if self.it(7, 0.0, 1.0) < 0.35 { self.it(5, 0.76, 0.86) } else { 1.0 };
                s.call(
                    &[
                        [0.0, p * from, 0.0, 0.1, 0.0, 0.25],
                        [0.16, p * from * 1.05, 0.45 * loud, 0.2, 0.05, 0.15],
                        [self.now(what + 3, 0.14, 0.4), p * 1.04, loud, 0.45, 0.0, 0.05],
                        [0.5 * held, p * bend, 0.92 * loud, 0.4, 0.0, 0.04],
                        [0.09, p * bend * step, 0.85 * loud, 0.35, 0.03, 0.05],
                        [0.5 * held, p * step * 0.97, 0.7 * loud, 0.25, 0.0, 0.05],
                        [self.now(what + 4, 0.5, 1.1), p * down * step, 0.0, 0.05, 0.05, 0.2],
                    ],
                    self.now(what + 5, 0.6, 1.8),
                );
            }
        }
        Make { tube: 0.2, falls: 2.3 }
    }
    /// Moans that grow, then the roars, the mouth wide open, then grunts, each fainter and later than the last. Some have no moans, some no grunts.
    fn roar(&self, s: &mut Sheet) -> Make {
        let p = self.p;
        let (moans, grunts) = (self.some(1, 0, 2), if self.it(2, 0.0, 1.0) < 0.75 { self.some(3, 3, 7) } else { 0 });
        for j in 0..moans {
            let loud = 0.22 + 0.16 * j as f32;
            s.call(
                &[[0.0, 0.75 * p, 0.0, 0.0, 0.1, 0.3], [0.5, 0.95 * p, loud, 0.25, 0.1, 0.1], [self.now(10 + j, 0.5, 1.1), 0.7 * p, 0.0, 0.05, 0.25, 0.3]],
                self.now(20 + j, 0.5, 1.0),
            );
        }
        for j in 0..self.some(4, 2, 4).min(1 + (self.now(1, 0.6, 1.0) * 4.0) as u32) {
            let on = self.now(30 + j, 0.94, 1.06) * p;
            let loud = 1.0 - 0.08 * j as f32;
            let held = self.now(40 + j, 0.35, 0.8);
            s.call(
                &[
                    [0.0, 0.7 * on, 0.0, 0.1, 0.3, 0.4],
                    [0.18, 0.95 * on, 0.6 * loud, 0.5, 0.35, 0.25],
                    [0.22, 1.12 * on, loud, 1.0, self.it(5, 0.5, 0.85), 0.3],
                    [held, 0.98 * on, 0.9 * loud, 0.85, self.it(6, 0.6, 0.95), 0.35],
                    [self.now(50 + j, 0.3, 0.6), 0.68 * on, 0.0, 0.2, 0.7, 0.6],
                ],
                self.now(60 + j, 0.45, 1.0),
            );
        }
        for j in 0..grunts {
            let x = j as f32 / grunts as f32;
            let on = p * (0.85 - 0.12 * x);
            s.call(
                &[[0.0, 0.85 * on, 0.0, 0.3, 0.7, 0.5], [0.07, on, 0.75 * (1.0 - 0.75 * x), 0.6, 0.85, 0.5], [self.now(70 + j, 0.16, 0.28), 0.75 * on, 0.0, 0.15, 0.8, 0.7]],
                0.26 + 0.3 * x,
            );
        }
        Make { tube: 0.36, falls: 0.75 }
    }
    /// Again and again: low, held, then thrown up two octaves or so and cut off; the last ones stay low.
    fn whoop(&self, s: &mut Sheet) -> Make {
        let p = self.p;
        let many = self.some(1, 4, 6) + (3.0 * self.now(1, 0.0, 1.0)) as u32;
        let (low, high) = (self.it(2, 0.7, 0.95), self.it(3, 2.0, 2.9));
        let gap = self.it(4, 0.5, 1.3);
        for j in 0..many {
            let up = if j + 1 >= many && many > 4 { 1.12 } else { high * self.now(10 + j, 0.9, 1.08) * (0.75 + 0.25 * smooth(0.0, 2.0, j as f32)) };
            let held = self.it(5, 0.25, 0.6) * self.now(20 + j, 0.8, 1.2);
            let loud = 0.6 + 0.4 * smooth(0.0, 2.0, j as f32);
            s.call(
                &[
                    [0.0, 0.9 * low * p, 0.0, 0.1, 0.2, 0.3],
                    [0.12, low * p, 0.5 * loud, 0.2, 0.2, 0.1],
                    [held, 1.05 * low * p, 0.6 * loud, 0.25, 0.15, 0.08],
                    [self.it(6, 0.22, 0.42), up * p, loud, 0.95, 0.12, 0.08],
                    [0.1, 0.9 * up * p, 0.0, 0.7, 0.25, 0.1],
                ],
                gap * self.now(30 + j, 0.8, 1.3),
            );
        }
        Make { tube: 0.21, falls: 1.3 }
    }
    /// A growl that climbs by steps to a whistle, held, then let fall; a few short grunts after it.
    fn bugle(&self, s: &mut Sheet) -> Make {
        let p = self.p;
        let held = self.it(1, 1.0, 2.2) * self.now(1, 0.8, 1.2);
        let steps = [self.it(2, 0.28, 0.36), self.it(3, 0.45, 0.55), self.it(4, 0.68, 0.8)];
        s.call(
            &[
                [0.0, 0.9 * steps[0] * p, 0.0, 0.2, 0.5, 0.4],
                [0.2, steps[0] * p, 0.35, 0.35, 0.5, 0.2],
                [0.3, steps[0] * 1.05 * p, 0.4, 0.4, 0.35, 0.15],
                [0.07, steps[1] * p, 0.5, 0.5, 0.2, 0.1],
                [self.it(5, 0.15, 0.35), steps[1] * 1.04 * p, 0.6, 0.55, 0.1, 0.1],
                [0.06, steps[2] * p, 0.75, 0.6, 0.05, 0.08],
                [self.it(6, 0.12, 0.3), steps[2] * 1.04 * p, 0.85, 0.7, 0.03, 0.08],
                [0.07, p, 1.0, 0.8, 0.0, 0.07],
                [held, self.it(7, 1.0, 1.1) * p, 0.9, 0.8, 0.0, 0.07],
                [0.3, 0.4 * p, 0.35, 0.4, 0.2, 0.2],
                [0.18, 0.25 * p, 0.0, 0.2, 0.5, 0.4],
            ],
            0.4,
        );
        let low = self.it(8, 0.2, 0.27) * p;
        for j in 0..(self.some(9, 2, 7) as f32 * self.now(2, 0.0, 0.99)) as u32 {
            s.call(
                &[[0.0, 0.8 * low, 0.0, 0.3, 0.8, 0.6], [0.05, 1.1 * low, 0.5 - 0.05 * j as f32, 0.6, 0.7, 0.5], [0.13, 0.75 * low, 0.0, 0.2, 0.8, 0.6]],
                self.now(20 + j, 0.16, 0.3),
            );
        }
        Make { tube: 0.27, falls: 1.0 }
    }
    /// From deep in a great chest: one to four long ones, by some; by others one drawn out, then a run of short ones on its heels.
    fn bellow(&self, s: &mut Sheet) -> Make {
        let p = self.p;
        let run = self.it(1, 0.0, 1.0) < 0.45;
        // (Its own way of it: climbing to its end, or sinking from its beginning.)
        let (early, late) = (self.it(9, 0.84, 1.3), self.it(10, 0.84, 1.25));
        for j in 0..if run { 1 } else { 1 + (self.some(2, 2, 4) as f32 * self.now(1, 0.2, 0.99)) as u32 } {
            let on = self.now(10 + j, 0.95, 1.05) * p;
            let held = self.now(20 + j, 0.7, 1.5) * self.it(3, 0.8, 1.3);
            s.call(
                &[
                    [0.0, 0.8 * on, 0.0, 0.05, 0.3, 0.3],
                    [0.45, early * on, 0.75, 0.4, 0.4, 0.15],
                    [0.5 * held, 0.5 * (early + late) * 1.06 * on, 1.0, 0.8, self.it(4, 0.3, 0.8), 0.15],
                    [0.5 * held, late * on, 0.8, 0.6, self.it(5, 0.4, 0.9), 0.2],
                    [0.6, 0.72 * late * on, 0.0, 0.1, 0.6, 0.4],
                ],
                if run { 0.12 } else { self.now(30 + j, 0.9, 2.0) },
            );
        }
        if run {
            let many = self.some(6, 3, 8);
            for j in 0..many {
                let x = j as f32 / many as f32;
                s.call(
                    &[[0.0, 1.1 * p, 0.0, 0.3, 0.6, 0.4], [0.06, 1.3 * p, 0.95 - 0.5 * x, 0.7, 0.6, 0.3], [self.it(7, 0.14, 0.26), p, 0.0, 0.2, 0.7, 0.4]],
                    self.it(8, 0.14, 0.28) * (1.0 + 0.5 * x),
                );
            }
        }
        Make { tube: 0.62, falls: 0.8 }
    }
}
