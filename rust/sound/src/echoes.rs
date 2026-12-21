//! What the place sends back: its first echoes, each from the side its wall stands on, then its tail (eight lines fed back into each other, each
//! from its side), as long and as dull as the place makes them (`place::Room`).
use base::glam::Vec3;

use crate::dsp::{Delay, OnePole, corner};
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
            for i in 0..LINES {
                let mut m = 0.0;
                for (j, o) in outs.iter().enumerate() {
                    m += if (i & j).count_ones() % 2 == 0 { *o } else { -*o };
                }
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
