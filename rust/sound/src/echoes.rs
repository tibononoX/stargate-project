//! What the place sends back: its first echoes, each from the side its wall stands on, then its tail (eight lines fed back into each other, each
//! from its side), as long and as dull as the place makes them (`place::Room`).
use base::glam::Vec3;

use crate::dsp::{Delay, OnePole, Unlike, corner};
use crate::ears::{Round, encode};

/// One echo: how late after the sound (s), how loud, from where (the world's frame, from the ear), how much of its highs are kept (Hz).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tap {
    pub late: f32,
    pub gain: f32,
    pub dir: Vec3,
    pub bright: f32,
}
pub const TAPS: usize = 12;
/// What the place sends back.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Room {
    pub taps: [Tap; TAPS],
    pub n: usize,
    /// s for the tail to fall by 60 dB.
    pub tail: f32,
    pub tail_gain: f32,
    /// Hz kept in the tail.
    pub bright: f32,
    /// s before the tail.
    pub pre: f32,
}
pub const OPEN: Room = Room { taps: [Tap { late: 0.0, gain: 0.0, dir: Vec3::Y, bright: 8000.0 }; TAPS], n: 0, tail: 0.3, tail_gain: 0.0, bright: 6000.0, pre: 0.02 };

/// Eight values mixed into each other, power kept but for a factor of √8 (Hadamard's, by halves: 24 sums in place of 64).
#[inline]
fn mixed(mut v: [f32; LINES]) -> [f32; LINES] {
    for half in [1, 2, 4] {
        for i in (0..LINES).filter(|i| i & half == 0) {
            (v[i], v[i + half]) = (v[i] + v[i + half], v[i] - v[i + half]);
        }
    }
    v
}

/// What a wood gives back of all that sounds in it: trunk after trunk, leaf after leaf, dense and from every side, dull, over in a second or so; no echo to be told in it.
/// Its lines stray a little all the time, as leaves do, so that no note rings on in them.
pub struct Bloom {
    first: Unlike,
    low: OnePole,
    lines: [Delay; LINES],
    late: [f32; LINES],
    damp: [OnePole; LINES],
    feed: [f32; LINES],
    from: [Round; LINES],
    /// Where each line's straying is.
    strays: [f32; LINES],
    /// Samples since anything came in: past its length nothing is worked out.
    quiet: usize,
    rate: f32,
}
/// s it takes to fall by 60 dB; ms: its lines' lengths; Hz it keeps, and from which on.
const BLOOMS: f32 = 1.15;
const BLOOM: [f32; LINES] = [31.0, 41.0, 47.0, 59.0, 67.0, 79.0, 89.0, 101.0];
const KEEPS: f32 = 4200.0;
const OVER: f32 = 200.0;
/// How far each line strays, ms, and how many times a second.
const STRAYS: (f32, f32) = (0.35, 0.31);
impl Bloom {
    pub fn new(rate: f32) -> Bloom {
        let late = BLOOM.map(|m| m * 0.001 * rate);
        Bloom {
            first: Unlike::new([4.7, 7.3, 11.9], rate),
            low: OnePole::new(OVER, rate),
            lines: late.map(|n| Delay::new((n + STRAYS.0 * 0.001 * rate) as usize + 4)),
            late,
            damp: [OnePole::new(KEEPS, rate); LINES],
            feed: BLOOM.map(|m| 10f32.powf(-3.0 * m * 0.001 / BLOOMS) * 0.353_553_4),
            from: std::array::from_fn(|i| {
                let a = (i as f32 * 135.0 + 22.5).to_radians();
                encode(Vec3::new(a.sin(), 0.25, a.cos()), 0.15).map(|g| g * 0.24)
            }),
            strays: std::array::from_fn(|i| i as f32 / LINES as f32),
            quiet: usize::MAX,
            rate,
        }
    }
    /// The block sent to it in, what comes back added round the ear (the world's frame).
    pub fn run(&mut self, send: &[f32], round: &mut [[f32; crate::BLOCK]; 4]) {
        self.quiet = if send.iter().any(|x| x.abs() > 1e-7) { 0 } else { self.quiet.saturating_add(send.len()) };
        if self.quiet as f32 > 2.0 * BLOOMS * self.rate {
            return;
        }
        let long = send.len() as f32;
        let [from, to] = [0.0, long].map(|n| {
            std::array::from_fn::<f32, LINES, _>(|i| {
                let hz = STRAYS.1 * (1.0 + 0.13 * i as f32);
                self.late[i] + STRAYS.0 * 0.001 * self.rate * (std::f32::consts::TAU * (self.strays[i] + hz * n / self.rate)).sin()
            })
        });
        self.strays.iter_mut().enumerate().for_each(|(i, s)| *s = (*s + STRAYS.1 * (1.0 + 0.13 * i as f32) * long / self.rate).fract());
        for (k, x) in send.iter().enumerate() {
            let at = k as f32 / long;
            let into = self.first.run(*x - self.low.low(*x));
            let outs: [f32; LINES] = std::array::from_fn(|i| self.lines[i].read(from[i] + (to[i] - from[i]) * at - 1.0));
            for (i, m) in mixed(outs).into_iter().enumerate() {
                self.lines[i].push(self.damp[i].low(m * self.feed[i]) + into);
                for c in 0..4 {
                    round[c][k] += self.from[i][c] * outs[i];
                }
            }
        }
    }
}

const LINES: usize = 8;
/// ms: the lines' lengths, primes so they never ring together.
const LENGTHS: [f32; LINES] = [31.0, 37.0, 43.0, 53.0, 61.0, 71.0, 79.0, 89.0];
pub struct Echoes {
    early: Delay,
    taps: [(Tap, OnePole); TAPS],
    n: usize,
    lines: [Delay; LINES],
    damp: [OnePole; LINES],
    feed: [f32; LINES],
    tail_gain: f32,
    pre: f32,
    rate: f32,
}
impl Echoes {
    pub fn new(rate: f32) -> Echoes {
        let lines = std::array::from_fn(|i| Delay::new((LENGTHS[i] * 0.001 * rate) as usize + 2));
        let mut e = Echoes {
            early: Delay::new((1.5 * rate) as usize),
            taps: [(OPEN.taps[0], OnePole::default()); TAPS],
            n: 0,
            lines,
            damp: [OnePole::default(); LINES],
            feed: [0.0; LINES],
            tail_gain: 0.0,
            pre: 0.02,
            rate,
        };
        e.room(&OPEN);
        e
    }
    pub fn room(&mut self, room: &Room) {
        self.n = room.n.min(TAPS);
        for i in 0..self.n {
            self.taps[i].0 = room.taps[i];
            self.taps[i].1.k = corner(room.taps[i].bright, self.rate);
        }
        for i in 0..LINES {
            let s = LENGTHS[i] * 0.001;
            self.feed[i] = 10f32.powf(-3.0 * s / room.tail.max(0.05)).min(0.97);
            self.damp[i].k = corner(room.bright, self.rate);
        }
        self.tail_gain = room.tail_gain;
        self.pre = room.pre;
    }
    /// The send's block in, what comes back added round the ear (the world's frame).
    pub fn run(&mut self, send: &[f32], round: &mut [[f32; crate::BLOCK]; 4]) {
        let enc: [Round; TAPS] = std::array::from_fn(|i| encode(self.taps[i].0.dir, 0.1));
        let line_enc: [Round; LINES] = std::array::from_fn(|i| {
            let a = (i as f32 * 45.0 + 22.5).to_radians();
            encode(Vec3::new(a.sin(), if i % 2 == 0 { 0.3 } else { -0.1 }, a.cos()), 0.5)
        });
        for (k, x) in send.iter().enumerate() {
            self.early.push(*x);
            let mut back = [0.0; 4];
            for i in 0..self.n {
                let (tap, lp) = &mut self.taps[i];
                let y = lp.low(self.early.read(tap.late * self.rate)) * tap.gain;
                for c in 0..4 {
                    back[c] += enc[i][c] * y;
                }
            }
            let into = self.early.read(self.pre * self.rate) * self.tail_gain;
            let outs: [f32; LINES] = std::array::from_fn(|i| self.lines[i].read((LENGTHS[i] * 0.001 * self.rate) - 1.0));
            // (Hadamard's: each line fed by all, power kept.)
            for (i, m) in mixed(outs).into_iter().enumerate() {
                let y = self.damp[i].low(m * 0.353_553_4 * self.feed[i]) + into;
                self.lines[i].push(y);
                for c in 0..4 {
                    back[c] += line_enc[i][c] * outs[i] * 0.5;
                }
            }
            for c in 0..4 {
                round[c][k] += back[c];
            }
        }
    }
}
