//! The day's birds, each a kind one can come to know: what it sings is its own (its seed: its notes, their rhythm, the few songs it has), and each time it sings
//! one of them anew, never quite alike. Made by rule, no recording, and no bird of the Earth: only what real songs are built of. A note is a throat's, not a
//! tone: it glides up and down, sways a little, has a breath in it, and a second voice beside the first in some.
//! (Before, a phrase's notes were drawn from nothing each time: no bird was ever the same bird.)
use std::f32::consts::TAU;

use crate::calls::SongKind;
use crate::dsp::{Biquad, Kind, Noise, gain, smooth, turn};
use crate::nights::own;

/// A note: when, how long, s; its pitch as it begins, at its middle and as it ends, Hz; its loudness; a second voice's pitch beside it (times; 0: none);
/// how rich it is (0 a pure whistle, 3 a crow's), how hoarse, 0 to 1; beats a second it purrs by (0: none).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Note {
    pub at: f32,
    pub lasts: f32,
    pub hz: [f32; 3],
    pub gain: f32,
    pub second: f32,
    pub rich: f32,
    pub hoarse: f32,
    pub purrs: f32,
}
const NOTES: usize = 32;
/// The pitch and the hoarseness are looked at again each so many samples.
const STEP: usize = 16;

/// One bird's song, once.
#[derive(Clone, Copy, Debug)]
pub struct Song {
    notes: [Note; NOTES],
    n: usize,
    i: usize,
    t: f32,
    /// Its first voice's phase, what enriches it, its second voice's, its purr's.
    phase: [f32; 4],
    sway: f32,
    crack: f32,
    k: f32,
    breath: Biquad,
    throat: Biquad,
    noise: Noise,
}
/// A song as it is put together.
struct Sheet {
    notes: [Note; NOTES],
    n: usize,
    at: f32,
}
impl Sheet {
    fn put(&mut self, note: Note, then: f32) {
        if self.n < NOTES {
            self.notes[self.n] = Note { at: self.at, ..note };
            self.n += 1;
            self.at += note.lasts + then;
        }
    }
}

impl Song {
    /// Which songs are sung by day; none: another's voice (`nights`, `calls`).
    pub fn is(kind: SongKind) -> bool {
        use SongKind::*;
        matches!(kind, Whistle | Trill | Warble | Chirps | Coo | Caw | Cry | Pipe)
    }
    /// `bird`: what this kind always is (its seed); `take`: this song's own.
    pub fn new(kind: SongKind, pitch: f32, (bird, take): (u32, u32)) -> Song {
        let mut s = Sheet { notes: [Note::default(); NOTES], n: 0, at: 0.0 };
        let of = Of { bird, take, p: pitch * (0.985 + 0.03 * own(take, 1)) };
        match kind {
            SongKind::Trill => of.trill(&mut s),
            SongKind::Warble => of.warble(&mut s),
            SongKind::Chirps => of.chirps(&mut s),
            SongKind::Coo => of.coo(&mut s),
            SongKind::Caw => of.caw(&mut s),
            SongKind::Cry => of.cry(&mut s),
            SongKind::Pipe => of.pipe(&mut s),
            _ => of.whistle(&mut s),
        }
        // (What brings each kind to about the level it had: `tests/songs.rs`.)
        let k = gain(match kind {
            SongKind::Caw => -11.0,
            SongKind::Cry => -4.0,
            SongKind::Coo => -4.4,
            SongKind::Trill => -5.0,
            _ => -3.5,
        });
        Song { notes: s.notes, n: s.n, i: 0, t: 0.0, phase: [0.0; 4], sway: 0.0, crack: 0.0, k, breath: Biquad::default(), throat: Biquad::default(), noise: Noise::new(take) }
    }
    pub fn notes(&self) -> &[Note] {
        &self.notes[..self.n]
    }
    /// s.
    pub fn length(&self) -> f32 {
        self.notes().last().map_or(0.0, |n| n.at + n.lasts) + 0.02
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        for (k, o) in out.iter_mut().enumerate() {
            self.t += 1.0 / rate;
            while self.i < self.n && self.t > self.notes[self.i].at + self.notes[self.i].lasts {
                self.i += 1;
            }
            *o = 0.0;
            let Some(note) = self.notes.get(self.i).filter(|n| self.i < self.n && self.t >= n.at).copied() else { continue };
            let x = (self.t - note.at) / note.lasts;
            // (From its first pitch by its middle one to its last, as one glide.)
            let [a, b, c] = note.hz;
            let bend = b - 0.5 * (a + c);
            let hz = (a + (c - a) * x + 4.0 * bend * x * (1.0 - x)) * (1.0 + self.sway);
            if k % STEP == 0 {
                self.sway += 0.12 * (0.006 * self.noise.white() - self.sway);
                self.crack += 0.35 * (self.noise.white() - self.crack);
                self.breath.set(Kind::Band, hz.clamp(60.0, 0.45 * rate), 5.0, rate);
                if note.rich > 1.0 {
                    // (A crow's mouth, open as it calls.)
                    self.throat.set(Kind::Band, (2.6 * b).clamp(900.0, 1900.0), 1.1, rate);
                }
            }
            // (Quick to open, slower to close.)
            let opens = (0.008 / note.lasts).clamp(0.08, 0.3);
            let mut env = smooth(0.0, opens, x) * (1.0 - smooth(0.62, 1.0, x)) * (0.85 + 0.15 * (TAU * 0.5 * x).sin());
            if note.purrs > 0.0 {
                env *= 0.62 + 0.38 * turn(&mut self.phase[3], note.purrs, rate);
            }
            // (Its overtones by a bend of the wave, stronger the harder it sings; hoarse, it cracks at half its pitch too.)
            self.phase[0] = (self.phase[0] + hz / rate).fract();
            self.phase[1] = (self.phase[1] + 0.5 * hz / rate).fract();
            let first = TAU * self.phase[0];
            let cracks = note.hoarse * (0.7 * (TAU * self.phase[1]).sin() + 2.0 * self.crack);
            let mut voice = (first + (0.05 + note.rich) * env * first.sin() + cracks).sin();
            if note.rich > 1.0 {
                voice = 0.45 * voice + 1.3 * self.throat.run(voice);
            }
            if note.second > 0.0 {
                voice = 0.75 * voice + 0.45 * turn(&mut self.phase[2], hz * note.second, rate);
            }
            let breath = self.breath.run(self.noise.white());
            *o = self.k * note.gain * env * (voice + (0.14 + 0.9 * note.hoarse) * breath);
        }
        self.i < self.n
    }
}

/// Whose song, and which time; at what pitch, Hz.
pub(crate) struct Of {
    pub bird: u32,
    pub take: u32,
    pub p: f32,
}
impl Of {
    /// A number of the kind's own, always the same; and one of this time's.
    pub fn it(&self, what: u32, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * own(self.bird, what)
    }
    pub fn now(&self, what: u32, lo: f32, hi: f32) -> f32 {
        lo + (hi - lo) * own(self.take, what)
    }
    /// So many, one of `lo` to `hi`, of the kind's own.
    pub fn some(&self, what: u32, lo: u32, hi: u32) -> u32 {
        lo + ((hi - lo + 1) as f32 * own(self.bird, what)) as u32
    }
    fn note(&self, lasts: f32, [a, b, c]: [f32; 3], gain: f32) -> Note {
        Note { lasts, hz: [a * self.p, b * self.p, c * self.p], gain, ..Note::default() }
    }
    /// A few clear whistled notes of its own scale, one of the handful of tunes it has; said again two or three times by some; a thin twitter after it by others.
    fn whistle(&self, s: &mut Sheet) {
        let tune = 100 * (1 + (self.now(2, 0.0, 1.0) * self.some(1, 3, 6) as f32) as u32);
        let said = if self.it(2, 0.0, 1.0) < 0.35 { 2 + (2.0 * self.now(3, 0.0, 1.0)) as u32 } else { 1 };
        let many = if said > 1 { self.some(tune, 2, 3) } else { self.some(tune, 3, 6) };
        let second = if self.it(3, 0.0, 1.0) < 0.3 { self.it(4, 1.32, 1.52) } else { 0.0 };
        for again in 0..said {
            for j in 0..many {
                let what = tune + 10 * j;
                // (One of the five steps it sings on.)
                let on = self.it(40 + self.some(what + 1, 0, 4), 0.74, 1.3);
                let long = self.it(what + 2, 0.0, 1.0);
                let lasts = (0.09 + 0.3 * long * long) * self.now(10 + j, 0.94, 1.06);
                let (up, arch) = (self.it(what + 3, -0.16, 0.16), self.it(what + 4, -0.05, 0.09));
                let note = self.note(lasts, [on * (1.0 - up), on * (1.0 + arch), on * (1.0 + up)], self.it(what + 5, 0.65, 1.0));
                let then = if j + 1 == many { 0.14 + 0.1 * again as f32 } else { self.it(what + 7, 0.015, 0.09) };
                s.put(Note { second: if self.it(what + 6, 0.0, 1.0) < 0.4 { second } else { 0.0 }, ..note }, then);
            }
        }
        if said == 1 && self.it(5, 0.0, 1.0) < 0.55 {
            for j in 0..3 + (4.0 * self.now(4, 0.0, 1.0)) as u32 {
                let on = self.now(30 + j, 1.35, 1.95);
                s.put(self.note(self.now(40 + j, 0.022, 0.045), [on * 1.15, on, on * 0.85], 0.22), self.now(50 + j, 0.012, 0.04));
            }
        }
    }
    /// One short stroke of its own again and again, a dozen or a score to the second, swelling, falling or rising as it goes; led in by some, ended with a turn by others.
    fn trill(&self, s: &mut Sheet) {
        for j in 0..self.some(1, 0, 3) {
            let on = 1.0 + 0.06 * j as f32;
            s.put(self.note(self.it(2, 0.06, 0.12), [on * 0.92, on * 1.04, on], 0.5), self.it(3, 0.03, 0.08));
        }
        let (from, to, arch) = (self.it(4, 1.08, 1.45), self.it(5, 0.72, 0.95), self.it(6, -0.1, 0.2));
        // (Upward, by some.)
        let (from, to) = if self.it(7, 0.0, 1.0) < 0.35 { (to, from) } else { (from, to) };
        let (lasts, gap) = (self.it(8, 0.02, 0.05), self.it(9, 0.01, 0.035));
        let (drift, slows) = (self.it(10, -0.16, 0.06), self.it(11, 0.7, 1.45));
        let many = (self.it(12, 9.0, 17.0) * self.now(2, 0.8, 1.25)) as u32;
        for j in 0..many {
            let x = j as f32 / many as f32;
            let on = 1.0 + drift * x;
            let slower = 1.0 + (slows - 1.0) * x;
            s.put(self.note(lasts * slower, [on * from, on * (0.5 * (from + to) + arch), on * to], 0.35 + 0.65 * smooth(0.0, 0.35, x)), gap * slower);
        }
        if self.it(13, 0.0, 1.0) < 0.5 {
            s.at += 0.02;
            s.put(self.note(self.it(14, 0.08, 0.14), [0.8, self.it(15, 1.2, 1.5), 1.0], 0.9), 0.02);
            s.put(self.note(self.it(16, 0.06, 0.12), [1.1, 0.9, 0.75], 0.7), 0.0);
        }
    }
    /// A quick run through a dozen little figures of its own, in an order drawn afresh, most of them said twice.
    fn warble(&self, s: &mut Sheet) {
        let has = self.some(1, 6, 9);
        let mut which = (self.now(2, 0.0, 1.0) * has as f32) as u32;
        let many = 9 + (9.0 * self.now(3, 0.0, 1.0)) as u32;
        let mut j = 0;
        while j < many {
            let what = 100 * (which + 1);
            let on = self.it(what, 0.72, 1.32);
            let (a, b, c) = (self.it(what + 1, 0.78, 1.25), self.it(what + 2, 0.85, 1.25), self.it(what + 3, 0.78, 1.25));
            let second = if self.it(what + 4, 0.0, 1.0) < 0.2 { self.it(what + 5, 1.25, 1.6) } else { 0.0 };
            let (lasts, gap) = (self.it(what + 6, 0.035, 0.12), self.it(what + 7, 0.008, 0.03));
            for _ in 0..if self.it(what + 8, 0.0, 1.0) < 0.55 { 2 } else { 1 } {
                let soft = 0.55 + 0.45 * smooth(0.0, 4.0, j as f32);
                s.put(Note { second, ..self.note(lasts * self.now(20 + j, 0.93, 1.07), [on * a, on * b, on * c], soft * self.it(what + 9, 0.6, 1.0)) }, gap);
                j += 1;
            }
            // (On to another, near or far in what it has.)
            which = (which + 1 + (self.now(60 + j, 0.0, 1.0) * (has - 1) as f32) as u32) % has;
        }
    }
    /// A handful of chirps, up and down again, a little rough: two sorts of them, at its own pace.
    fn chirps(&self, s: &mut Sheet) {
        let pace = self.it(1, 0.09, 0.3);
        for j in 0..1 + (self.some(2, 2, 6) as f32 * self.now(2, 0.2, 1.0)) as u32 {
            let sort = 10 * (1 + u32::from(self.now(10 + j, 0.0, 1.0) < 0.35));
            let top = self.it(sort, 1.1, 1.4);
            let note = self.note(self.it(sort + 1, 0.045, 0.1), [self.it(sort + 2, 0.62, 0.95), top, self.it(sort + 3, 0.65, 1.0)], self.now(20 + j, 0.7, 1.0));
            s.put(Note { rich: self.it(3, 0.15, 0.6), hoarse: self.it(4, 0.0, 0.12), ..note }, pace * self.now(30 + j, 0.75, 1.4));
        }
    }
    /// A dove's: its own rhythm, always the same, low and round, a breath in it, one note over the others; purred by some.
    fn coo(&self, s: &mut Sheet) {
        let many = self.some(1, 3, 5);
        let strong = self.some(2, 1, 2);
        let purrs = if self.it(3, 0.0, 1.0) < 0.35 { self.it(4, 17.0, 26.0) } else { 0.0 };
        for _ in 0..1 + (2.0 * self.now(2, 0.0, 1.0)) as u32 {
            for j in 0..many {
                let on = if j == strong { 1.08 } else { self.it(10 + j, 0.92, 1.0) };
                let lasts = if j == strong { self.it(5, 0.35, 0.6) } else { self.it(20 + j, 0.14, 0.36) };
                let note = self.note(lasts, [on * 0.94, on, on * 0.93], if j == strong { 1.0 } else { 0.62 });
                s.put(Note { rich: 0.12, hoarse: 0.05, purrs: if j == strong { purrs } else { 0.0 }, ..note }, self.it(30 + j, 0.06, 0.2));
            }
            s.at += 0.35;
        }
    }
    /// A crow's: one to four, harsh, through an open mouth, sinking as they end.
    fn caw(&self, s: &mut Sheet) {
        let lasts = self.it(1, 0.19, 0.36);
        for j in 0..1 + (self.some(2, 1, 4) as f32 * self.now(2, 0.0, 0.99)) as u32 {
            let on = self.now(10 + j, 0.96, 1.04);
            let note = self.note(lasts * self.now(20 + j, 0.9, 1.12), [on * 0.9, on * self.it(3, 1.02, 1.12), on * self.it(4, 0.78, 0.92)], self.now(30 + j, 0.85, 1.0));
            s.put(Note { rich: self.it(5, 1.8, 2.8), hoarse: self.it(6, 0.35, 0.7), ..note }, self.it(7, 0.16, 0.34));
        }
    }
    /// A cry that carries: up, then a long fall, hoarse at its edge; one, or a run of them each shorter.
    fn cry(&self, s: &mut Sheet) {
        let run = self.it(1, 0.0, 1.0) < 0.45;
        let many = if run { 3 + (4.0 * self.now(2, 0.0, 1.0)) as u32 } else { 1 + (2.0 * self.now(2, 0.0, 1.0)) as u32 };
        let lasts = self.it(2, 0.45, 0.85);
        for j in 0..many {
            let shorter = if run { (0.62f32).powi(j as i32).max(0.3) } else { 1.0 };
            let on = self.now(10 + j, 0.97, 1.03);
            let note = self.note(lasts * shorter, [on * self.it(3, 0.8, 1.0), on * self.it(4, 1.15, 1.35), on * self.it(5, 0.7, 0.9)], 1.0 - 0.08 * j as f32);
            s.put(Note { rich: self.it(6, 0.6, 1.0), hoarse: self.it(7, 0.04, 0.25), ..note }, self.it(8, 0.06, 0.16) * if run { 1.0 } else { 3.0 });
        }
    }
    /// A shore bird's: clear pipes, each slid up into, evenly, drawing closer or apart.
    fn pipe(&self, s: &mut Sheet) {
        let many = self.some(1, 3, 6) + (3.0 * self.now(2, 0.0, 1.0)) as u32;
        let (lasts, gap, closer) = (self.it(2, 0.07, 0.17), self.it(3, 0.05, 0.16), self.it(4, 0.88, 1.12));
        let (up, two) = (self.it(5, 0.04, 0.2), self.it(6, 0.0, 1.0) < 0.4);
        for j in 0..many {
            // (Every other one lower, by some.)
            let on = if two && j % 2 == 1 { self.it(7, 0.8, 0.9) } else { 1.0 };
            let slower = closer.powi(j as i32);
            s.put(Note { rich: 0.08, ..self.note(lasts * slower, [on * (1.0 - up), on, on * (1.0 + 0.3 * up)], 0.75 + 0.25 * smooth(0.0, 2.0, j as f32)) }, gap * slower);
        }
    }
}
