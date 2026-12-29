//! Recorded motion (today's `lib/character/anim/motion.ts`): how real people walked, ran, set off, stopped and turned (Carnegie Mellon's Motion
//! Capture Database), put on our skeleton. Motion matching: several times a second, of every recorded moment (and its mirror image), the one whose
//! legs are most like his now and whose way ahead is most like what is asked of him goes on from there. Lengths in shares of his size. Pure.
mod read;

use base::sums::{cos, log, sin};
use forms::person::math::{Quat, V3, blend, clamp, turn};
use forms::person::skeleton::{Sided, bone, parent, reference, sided};
pub use read::motion_of;

/// How many bones' turns are kept, in the way he faces: his trunk's (6), then his left side's and his right's: shoulder, upper arm, lower arm,
/// hand, upper leg, lower leg, foot, toes (today's `KEPT`).
pub const KEPT: usize = 22;
const SIDED: [Sided; 8] = [Sided::Shoulder, Sided::UpperArm, Sided::LowerArm, Sided::Hand, Sided::UpperLeg, Sided::LowerLeg, Sided::Foot, Sided::Toes];
/// The bone a kept turn is of.
pub fn bone_kept(i: usize) -> usize {
    if i < 6 { i } else { sided(SIDED[(i - 6) % 8], (i - 6) / 8) }
}
/// Where a bone's turn is kept, if it is.
pub fn kept_of(b: usize) -> Option<usize> {
    (0..KEPT).find(|i| bone_kept(*i) == b)
}
/// A moment's numbers in the file; once read; a turn's numbers are kept in shares of `TURN`.
pub(crate) const WIDTH: usize = 7 + KEPT * 3;
pub(crate) const READ: usize = 7 + KEPT * 4;
pub(crate) const TURN: f64 = 4096.0;
/// How far ahead his way counts, s.
pub const AHEAD: [f64; 4] = [0.2, 0.4, 0.7, 1.0];
pub const TRAITS: usize = 15 + AHEAD.len() * 4;

/// One moment: his place along the recording (m, radians), his hips from there, his feet down, his bones' turns.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Moment {
    pub x: f64,
    pub z: f64,
    pub heading: f64,
    pub hips: V3,
    pub down: [bool; 2],
    pub turns: [Quat; KEPT],
}
/// A figure's recordings, read (today's `Motion`).
#[derive(Clone, Debug, PartialEq)]
pub struct Motion {
    pub rate: f64,
    /// Within a stride that goes round: its speed, m/s, and how many moments it has; 0 elsewhere.
    pub round: Vec<f32>,
    pub period: Vec<u8>,
    /// The speeds of those there are.
    pub speeds: Vec<f64>,
    /// How many moments, and their numbers one after another (`moment_of`).
    pub count: usize,
    pub numbers: Vec<f32>,
    /// For each moment, its clip's last one, and its first.
    pub last: Vec<i32>,
    pub from: Vec<i32>,
    /// Whether he runs then, or is about to: 1 hardly more than a fast walk, 2 surely. Whether he is gathering speed.
    pub runs: Vec<u8>,
    pub launches: Vec<u8>,
    pub traits: Vec<f32>,
    pub means: Vec<f32>,
    pub weigh: Vec<f32>,
}

/// A joint's place in a moment, on the average man, his hips at `hips` (today's `jointAt`): of his hips, his thighs, his knees, his ankles and
/// his trunk (the bones whose parents' turns are kept).
pub fn joint_at(turns: &[Quat; KEPT], hips: V3, b: usize) -> V3 {
    let Some(up) = parent(b) else { return hips };
    let p = joint_at(turns, hips, up);
    let (a, to) = (reference(up), reference(b));
    let off = turn(kept_of(up).map_or(forms::person::math::NO_TURN, |i| turns[i]), [to[0] - a[0], to[1] - a[1], to[2] - a[2]]);
    [p[0] + off[0], p[1] + off[1], p[2] + off[2]]
}

impl Motion {
    /// A moment, by its number (today's `momentOf`).
    pub fn moment_of(&self, i: usize) -> Moment {
        let n = &self.numbers[i * READ..(i + 1) * READ];
        let down = n[6] as i32;
        Moment {
            x: f64::from(n[0]),
            z: f64::from(n[1]),
            heading: f64::from(n[2]),
            hips: [f64::from(n[3]), f64::from(n[4]), f64::from(n[5])],
            down: [down & 1 > 0, down & 2 > 0],
            turns: std::array::from_fn(|b| std::array::from_fn(|k| f64::from(n[7 + b * 4 + k]))),
        }
    }
    /// Between two moments of a recording, `at` counted in moments (today's `momentAt`).
    pub fn moment_at(&self, at: f64) -> Moment {
        let i = at.floor() as usize;
        let a = self.moment_of(i);
        let t = clamp(at - i as f64, 0.0, 1.0);
        if t == 0.0 || i as i32 >= self.last[i] {
            return a;
        }
        let b = self.moment_of(i + 1);
        let mix = |p: f64, q: f64| p + (q - p) * t;
        Moment { x: mix(a.x, b.x), z: mix(a.z, b.z), heading: mix(a.heading, b.heading), hips: [mix(a.hips[0], b.hips[0]), mix(a.hips[1], b.hips[1]), mix(a.hips[2], b.hips[2])], down: a.down, turns: std::array::from_fn(|k| blend(a.turns[k], b.turns[k], t)) }
    }
    /// The stride that goes round nearest to a speed, by its own; 0: none can go so fast (today's `loopFor`).
    pub fn loop_for(&self, speed: f64) -> f64 {
        self.speeds.iter().fold(0.0, |best, v| if speed > v * LOOP_RATES[0] && speed < v * LOOP_RATES[1] && (best == 0.0 || apart(*v, speed) < apart(best, speed)) { *v } else { best })
    }
    /// The same, whatever the speed: the nearest there is (0: he has none). Backwards he goes by these alone: a stride that goes round is as good run backwards, a start is not.
    pub fn nearest_loop(&self, speed: f64) -> f64 {
        self.speeds.iter().fold(0.0, |best, v| if best == 0.0 || apart(*v, speed) < apart(best, speed) { *v } else { best })
    }
    /// What he is like now, for `best`: a moment's legs (`like`), going where `way` says (today's `asked`).
    pub fn asked(&self, like: usize, way: &Way) -> [f32; TRAITS] {
        let mut t: [f32; TRAITS] = std::array::from_fn(|k| self.traits[like * TRAITS + k]);
        for (k, [left, ahead, turned]) in way.iter().enumerate() {
            let o = 15 + k * 4;
            for (j, v) in [*left, *ahead, sin(*turned), cos(*turned)].into_iter().enumerate() {
                t[o + j] = ((v - f64::from(self.means[o + j])) * f64::from(self.weigh[o + j])) as f32;
            }
        }
        t
    }
    /// Asked of one not on a recording yet, going `v` (to his left, ahead, m/s), his legs so (today's `fromOwn`).
    pub fn from_own(&self, way: &Way, v: [f64; 2], legs: &Legs) -> [f32; TRAITS] {
        let mut t = self.asked(0, way);
        let own = [legs[0].0, legs[1].0, legs[0].1, legs[1].1, [v[0], 0.0, v[1]]];
        for (k, v) in own.iter().flatten().enumerate() {
            t[k] = ((v - f64::from(self.means[k])) * f64::from(self.weigh[k])) as f32;
        }
        t
    }
    /// How far a moment is from what is asked (today's `differs`); given up once past `most`.
    pub fn differs(&self, i: usize, t: &[f32; TRAITS], most: f64) -> f64 {
        let mut sum = 0.0;
        for (own, asked) in self.traits[i * TRAITS..(i + 1) * TRAITS].iter().zip(t) {
            if !(sum < most) {
                break;
            }
            let d = f64::from(*own) - f64::from(*asked);
            sum += d * d;
        }
        sum
    }
    /// Whether a moment is on a stride that goes round, and as good as any for that speed (today's `fitsLoop`).
    pub fn fits_loop(&self, i: usize, speed: f64) -> bool {
        let near = self.loop_for(speed);
        let own = f64::from(self.round[i]);
        near > 0.0 && own > 0.0 && apart(own, speed) < apart(near, speed) + 0.06
    }
    /// The moment nearest to what is asked, with a little of its recording left, and how far off it is (today's `best`).
    pub fn best(&self, t: &[f32; TRAITS], among: &Among) -> (usize, f64) {
        let Among { walks, jogs, steady, round, back } = *among;
        let (mut i, mut off) = (0, f64::INFINITY);
        for j in 0..self.count {
            if (if back { j as i32 - self.from[j] } else { self.last[j] - (j as i32) }) < 8 || (walks && self.runs[j] > 0) || (jogs && self.runs[j] < 2) || (steady && self.launches[j] > 0) || (round > 0.0 && f64::from(self.round[j]) != round) {
                continue;
            }
            let d = self.differs(j, t, off);
            if d < off {
                (i, off) = (j, d);
            }
        }
        (i, off)
    }
}
/// Which moments `best` looks among: `walks`, those who walk; `jogs`, those who run; `steady`, not gathering speed; `round`, of the stride that goes round at
/// that speed, m/s (0: of any); `back`: they are played backwards.
#[derive(Clone, Copy, Debug, Default)]
pub struct Among {
    pub walks: bool,
    pub jogs: bool,
    pub steady: bool,
    pub round: f64,
    pub back: bool,
}
/// Played so much slower or faster at most, a stride still looks itself.
const LOOP_RATES: [f64; 2] = [0.82, 1.35];
/// How far off a speed is for one going at another.
fn apart(a: f64, b: f64) -> f64 {
    log(a / b).abs()
}
/// His way ahead in his own terms: for each of `AHEAD`, where he will be (to his left, ahead, m) and the way he will face from now (radians).
pub type Way = [[f64; 3]; 4];
/// His legs: where each ankle is from under his hips (to his left, up, ahead, m), and how fast it goes, m/s.
pub type Legs = [(V3, V3); 2];

/// The trunk's bones are kept as they are numbered.
const _: () = assert!(bone::HEAD == 5);
