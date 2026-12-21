//! The living things' calls, as today's game has them (`life.ts`): choruses of many alike (insects, frogs, an alien wood's), and one creature's
//! phrase (a bird's song, a far beast's call).
use base::stream::Stream;

use crate::dsp::{Biquad, Kind, Noise, hann, turn};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum ChorusKind {
    Crickets,
    Katydids,
    Cicadas,
    Grasshoppers,
    Frogs,
    Clicks,
    Ticks,
    Glass,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum SongKind {
    Whistle,
    Trill,
    Warble,
    Chirps,
    Coo,
    Caw,
    Hoot,
    Churr,
    Cry,
    Pipe,
    Howl,
    Roar,
    Whoop,
    Bugle,
    Bellow,
    Creak,
    Rattle,
    Clicks,
    Puff,
    Sigh,
    Scrape,
    Grunt,
    Knock,
    Moan,
    Bat,
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Pulse {
    Tone,
    Ring,
    Noise,
}
/// One call of a chorus: so many pulses of a kind at `hz` (gliding to `to`), so fast, again each `period` s; every other `alternate` higher; its
/// pulses swelling through it by `swell`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Call {
    pub pulse: Pulse,
    pub hz: f32,
    pub to: f32,
    pub length: f32,
    pub q: f32,
    pub pulses: u32,
    pub rate: f32,
    pub period: f32,
    pub alternate: f32,
    pub swell: f32,
    /// Its level against the others' (a sparse one made up).
    pub trim: f32,
}
fn between(r: &mut Stream, a: f32, b: f32) -> f32 {
    r.between(f64::from(a), f64::from(b)) as f32
}
fn count(r: &mut Stream, a: u32, n: u32) -> u32 {
    a + (r.share() * f64::from(n)) as u32
}
const fn call(pulse: Pulse, hz: f32, length: f32, q: f32, pulses: u32, rate: f32, period: f32) -> Call {
    Call { pulse, hz, to: 0.0, length, q, pulses, rate, period, alternate: 1.0, swell: 0.0, trim: 1.0 }
}
/// A chorus's call from its kind and its own stream (`callOf`).
pub fn call_of(kind: ChorusKind, r: &mut Stream) -> Call {
    let trim = match kind {
        ChorusKind::Crickets => 0.8,
        ChorusKind::Katydids => 1.2,
        ChorusKind::Cicadas => 1.6,
        ChorusKind::Grasshoppers => 1.4,
        ChorusKind::Clicks => 3.0,
        ChorusKind::Ticks => 3.0,
        _ => 1.0,
    };
    Call { trim, ..pulses_of(kind, r) }
}
fn pulses_of(kind: ChorusKind, r: &mut Stream) -> Call {
    use Pulse::*;
    match kind {
        ChorusKind::Crickets if r.share() < 0.3 => call(Tone, between(r, 2600.0, 3600.0), 0.012, 0.0, 120, between(r, 40.0, 60.0), 3.0),
        ChorusKind::Crickets => {
            let (hz, len, n, rate) = (between(r, 3500.0, 5000.0), between(r, 0.015, 0.025), count(r, 2, 3), between(r, 28.0, 45.0));
            call(Tone, hz, len, 0.0, n, rate, 1.0 / between(r, 1.2, 2.5))
        }
        ChorusKind::Katydids => {
            let (hz, len, n, rate) = (between(r, 6500.0, 10000.0), between(r, 0.008, 0.015), count(r, 2, 4), between(r, 12.0, 25.0));
            call(Noise, hz, len, 3.0, n, rate, between(r, 0.9, 1.8))
        }
        ChorusKind::Cicadas => {
            let (hz, n, rate) = (between(r, 4000.0, 6500.0), (between(r, 3.0, 6.0) * 250.0) as u32, between(r, 180.0, 320.0));
            Call { swell: 1.0, ..call(Ring, hz, 0.004, 8.0, n, rate, between(r, 7.0, 12.0)) }
        }
        ChorusKind::Grasshoppers => {
            let (hz, n, rate) = (between(r, 6000.0, 11000.0), count(r, 20, 40), between(r, 40.0, 80.0));
            Call { swell: 0.3, ..call(Noise, hz, 0.004, 2.0, n, rate, between(r, 3.0, 6.0)) }
        }
        ChorusKind::Frogs => match (r.share() * 4.0) as u32 {
            0 => {
                let hz = between(r, 2400.0, 3200.0);
                let len = between(r, 0.12, 0.2);
                Call { to: hz * 1.15, ..call(Tone, hz, len, 0.0, 1, 1.0, between(r, 0.8, 1.6)) }
            }
            1 => {
                let (hz, n, rate) = (between(r, 300.0, 900.0), count(r, 6, 14), between(r, 60.0, 150.0));
                Call { swell: 0.2, ..call(Ring, hz, 0.03, 11.0, n, rate, between(r, 1.5, 3.0)) }
            }
            2 => {
                let (hz, n, rate) = (between(r, 1400.0, 2600.0), count(r, 60, 90), between(r, 30.0, 50.0));
                Call { swell: 0.2, ..call(Ring, hz, 0.02, 36.0, n, rate, between(r, 5.0, 9.0)) }
            }
            _ => {
                let (hz, n, rate) = (between(r, 160.0, 300.0), count(r, 28, 30), between(r, 80.0, 110.0));
                Call { swell: 0.5, ..call(Ring, hz, 0.03, 9.0, n, rate, between(r, 2.0, 4.0)) }
            }
        },
        ChorusKind::Clicks => {
            let (hz, n, rate, period) = (between(r, 2000.0, 5000.0), count(r, 3, 7), between(r, 7.0, 19.0), between(r, 1.5, 4.0));
            Call { alternate: between(r, 1.1, 1.6), ..call(Ring, hz, 0.012, 15.0, n, rate, period) }
        }
        ChorusKind::Ticks => {
            let (hz, n, rate) = (between(r, 1500.0, 3000.0), count(r, 15, 25), between(r, 8.0, 15.0));
            Call { swell: 1.0, ..call(Ring, hz, 0.02, 4.0, n, rate, between(r, 6.0, 10.0)) }
        }
        ChorusKind::Glass => {
            let (hz, len, n, rate, period) = (between(r, 1800.0, 3500.0), between(r, 0.04, 0.08), count(r, 6, 10), between(r, 8.0, 14.0), between(r, 2.0, 5.0));
            let alternate = if r.share() < 0.5 { between(r, 1.22, 1.3) } else { between(r, 1.37, 1.45) };
            Call { alternate, ..call(Tone, hz, len, 0.0, n, rate, period) }
        }
    }
}

const MANY: usize = 6;
/// Several of a species calling, each its own time and pitch; `pace` how fast for its warmth.
#[derive(Clone, Copy, Debug)]
pub struct Chorus {
    pub call: Call,
    pub pace: f32,
    n: usize,
    t: [f32; MANY],
    own: [(f32, f32); MANY],
    phase: [f32; MANY],
    noise: Noise,
    band: Biquad,
}
impl Chorus {
    pub fn new(call: Call, individuals: usize, seed: u32, rate: f32) -> Chorus {
        let mut r = Stream::new(seed, 11);
        let n = individuals.clamp(1, MANY);
        let mut t = [0.0; MANY];
        let mut own = [(1.0, 1.0); MANY];
        for i in 0..n {
            t[i] = r.share() as f32 * call.period;
            own[i] = (between(&mut r, 0.97, 1.03), between(&mut r, 0.9, 1.1));
        }
        let band = Biquad::new(Kind::Band, call.hz, call.q.max(0.5), rate);
        Chorus { call, pace: 1.0, n, t, own, phase: [0.0; MANY], noise: Noise::new(seed), band }
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let c = self.call;
        let level = 0.75 * c.trim / (self.n as f32).sqrt();
        for o in out.iter_mut() {
            let mut tone = 0.0;
            let mut gate = 0.0;
            for i in 0..self.n {
                let (pitch, slow) = self.own[i];
                let period = c.period * slow / self.pace;
                self.t[i] += 1.0 / rate;
                if self.t[i] >= period {
                    self.t[i] -= period;
                }
                let pos = self.t[i] * self.pace;
                let j = (pos * c.rate) as u32;
                let into = pos - j as f32 / c.rate;
                if j >= c.pulses || into > c.length.max(c.q / (std::f32::consts::PI * c.hz)) * 3.0 {
                    continue;
                }
                let swell = 1.0 - c.swell + c.swell * (std::f32::consts::PI * j as f32 / c.pulses.max(1) as f32).sin();
                let hz = c.hz * pitch * if j % 2 == 1 { c.alternate } else { 1.0 };
                let hz = if c.to > 0.0 { hz * (c.to / c.hz).powf(into / c.length) } else { hz };
                match c.pulse {
                    Pulse::Tone => tone += turn(&mut self.phase[i], hz, rate) * hann(into / c.length) * swell,
                    Pulse::Ring => {
                        let decay = c.q / (std::f32::consts::PI * hz);
                        tone += turn(&mut self.phase[i], hz, rate) * (-into / decay).exp() * swell;
                    }
                    Pulse::Noise => gate += hann(into / c.length) * swell,
                }
            }
            let noisy = if gate > 0.0 { self.band.run(self.noise.white() * gate) * c.q.max(1.0).sqrt() * 2.0 } else { self.band.run(0.0) };
            *o = (tone + noisy) * level;
        }
        true
    }
}

/// A note of a phrase: when, how long, from what pitch to what, how it sounds (0 pure, 1 rich, 2 rough, 3 a click), a vibrato.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Note {
    pub at: f32,
    pub len: f32,
    pub from: f32,
    pub to: f32,
    pub timbre: u8,
    pub vib: f32,
}
const NOTES: usize = 24;
/// One creature's phrase, played once.
#[derive(Clone, Copy, Debug)]
pub struct Phrase {
    notes: [Note; NOTES],
    n: usize,
    i: usize,
    t: f32,
    phase: [f32; 5],
    noise: Noise,
    band: Biquad,
    trim: f32,
}
impl Phrase {
    pub fn new(kind: SongKind, pitch: f32, seed: u32) -> Phrase {
        let mut notes = [Note::default(); NOTES];
        let n = notes_of(kind, pitch, &mut Stream::new(seed, 5), &mut notes);
        let trim = match kind {
            SongKind::Caw => 1.6,
            SongKind::Roar => 2.0,
            SongKind::Bat => 2.5,
            SongKind::Puff => 1.4,
            SongKind::Clicks | SongKind::Knock => 1.6,
            _ => 1.0,
        };
        Phrase { notes, n, i: 0, t: 0.0, phase: [0.0; 5], noise: Noise::new(seed), band: Biquad::default(), trim }
    }
    /// s.
    pub fn length(&self) -> f32 {
        self.notes[..self.n].iter().map(|n| n.at + n.len).fold(0.0, f32::max)
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        let mut k = 0;
        for o in out.iter_mut() {
            *o = 0.0;
            while self.i < self.n && self.t > self.notes[self.i].at + self.notes[self.i].len {
                self.i += 1;
            }
            self.t += 1.0 / rate;
            let Some(note) = self.notes.get(self.i).filter(|_| self.i < self.n).copied() else { continue };
            let into = self.t - note.at;
            if into < 0.0 {
                continue;
            }
            let u = into / note.len;
            let vib = 1.0 + note.vib * turn(&mut self.phase[4], 6.0, rate);
            let hz = note.from * (note.to / note.from).powf(u) * vib;
            let env = hann(u).sqrt() * (1.0 - 0.3 * u);
            let s = match note.timbre {
                0 => turn(&mut self.phase[0], hz, rate),
                1 => (1..=4).map(|h| turn(&mut self.phase[h - 1], hz * h as f32, rate) / h as f32).sum::<f32>() * 0.8,
                2 => {
                    if k % 32 == 0 {
                        self.band.set(Kind::Band, hz, 3.0, rate);
                    }
                    self.band.run(self.noise.white()) * 2.5 + 0.3 * turn(&mut self.phase[0], hz, rate)
                }
                _ => self.noise.white() * (-into / 0.002).exp() * 4.0,
            };
            *o = s * env * 0.7 * self.trim;
            k += 1;
        }
        self.i < self.n
    }
}
/// A phrase's notes by its kind (a creature's own pitch about which it sings): written for each to sound like its kind, not today's exactly.
fn notes_of(kind: SongKind, p: f32, r: &mut Stream, out: &mut [Note; NOTES]) -> usize {
    use SongKind::*;
    let mut n = 0;
    let mut at = 0.0;
    let mut add = |at: &mut f32, len: f32, from: f32, to: f32, timbre: u8, vib: f32, gap: f32| {
        if n < NOTES {
            out[n] = Note { at: *at, len, from: from.max(5.0), to: to.max(5.0), timbre, vib };
            n += 1;
        }
        *at += len + gap;
    };
    let mut b = |a: f32, c: f32| between(r, a, c);
    match kind {
        Whistle => {
            for _ in 0..(2 + (b(0.0, 2.99) as u32)) {
                let f = p * b(0.85, 1.15);
                add(&mut at, b(0.15, 0.4), f, f * b(0.8, 1.25), 0, 0.0, b(0.05, 0.15));
            }
        }
        Trill => (0..(8 + b(0.0, 12.0) as u32)).for_each(|i| add(&mut at, 0.03, p * (1.0 - 0.01 * i as f32), p * 0.97, 0, 0.0, 0.012)),
        Warble => (0..(6 + b(0.0, 6.0) as u32)).for_each(|_| {
            let f = p * b(0.75, 1.25);
            add(&mut at, b(0.06, 0.12), f, f * b(0.9, 1.1), 0, 0.03, 0.01)
        }),
        Chirps => (0..(3 + b(0.0, 3.99) as u32)).for_each(|_| add(&mut at, 0.04, p * 0.7, p * 1.2, 0, 0.0, 0.06)),
        Coo => (0..(2 + b(0.0, 1.99) as u32)).for_each(|_| add(&mut at, b(0.3, 0.5), p, p * 0.93, 1, 0.0, 0.12)),
        Caw => (0..(1 + b(0.0, 2.99) as u32)).for_each(|_| add(&mut at, 0.25, p, p * 0.9, 2, 0.0, 0.18)),
        Hoot => (0..(1 + b(0.0, 2.99) as u32)).for_each(|_| add(&mut at, b(0.35, 0.6), p, p * 0.92, 0, 0.0, 0.25)),
        Churr => add(&mut at, b(1.0, 2.0), p, p, 2, 0.4, 0.0),
        Cry => (0..(1 + b(0.0, 2.99) as u32)).for_each(|_| add(&mut at, b(0.4, 0.7), p * 1.2, p * 0.8, 1, 0.01, 0.2)),
        Pipe => (0..(3 + b(0.0, 3.99) as u32)).for_each(|_| add(&mut at, b(0.1, 0.15), p, p * 1.02, 0, 0.0, 0.08)),
        Howl => {
            let len = b(2.0, 4.0);
            add(&mut at, len * 0.4, p * 0.8, p * 1.1, 1, 0.01, 0.0);
            add(&mut at, len * 0.6, p * 1.1, p * 0.85, 1, 0.015, 0.0);
        }
        Roar => (0..(1 + b(0.0, 2.99) as u32)).for_each(|_| add(&mut at, b(0.6, 1.2), p, p * 0.8, 2, 0.05, 0.3)),
        Whoop => (0..(3 + b(0.0, 5.99) as u32)).for_each(|i| add(&mut at, 0.3, p * (1.0 + 0.08 * i as f32), p * (1.25 + 0.08 * i as f32), 1, 0.0, 0.15)),
        Bugle => {
            add(&mut at, 1.5, p * 0.6, p, 1, 0.01, 0.2);
            (0..2).for_each(|_| add(&mut at, 0.3, p * 0.25, p * 0.2, 2, 0.0, 0.2));
        }
        Bellow => (0..(1 + b(0.0, 1.99) as u32)).for_each(|_| add(&mut at, b(1.0, 2.0), p, p * 0.9, 1, 0.02, 0.4)),
        Creak | Rattle | Clicks | Grunt | Knock => {
            let ring = match kind {
                Creak => 900.0,
                Rattle => 1600.0,
                Clicks => 3000.0,
                Grunt => 120.0,
                _ => 700.0,
            };
            let len = if matches!(kind, Grunt) { 0.03 } else { 0.006 };
            (0..((p * b(0.5, 1.5)) as u32).clamp(2, NOTES as u32)).for_each(|_| add(&mut at, len, ring, ring, if matches!(kind, Grunt) { 1 } else { 3 }, 0.0, 1.0 / p - len));
        }
        Puff => add(&mut at, 0.3, p, p * 0.8, 2, 0.0, 0.0),
        Sigh => add(&mut at, b(1.0, 1.5), p, p * 0.7, 2, 0.0, 0.0),
        Scrape => add(&mut at, 0.4, p, p * 1.1, 2, 0.0, 0.0),
        Moan => add(&mut at, b(8.0, 12.0), p, p * 1.15, 1, 0.01, 0.0),
        Bat => (0..(4 + b(0.0, 6.0) as u32)).for_each(|_| add(&mut at, 0.004, p, p * 0.6, 0, 0.0, 0.05)),
    }
    n
}
