//! A river heard by how it runs: a still reach hardly speaks, a brook babbles, a rapid roars, a fall thunders (docs/systems/the-lands-voices.md). What makes running water loud is what it
//! loses as it comes down, its flow by its fall, and only where its top breaks and takes air in: where it runs nearly as fast as its own waves, or drops.
use crate::beds::Run;
use crate::dsp::smooth;

/// How white a river is whose land does not tell: a brook over its stones.
pub const BROOK: f32 = 0.35;
/// W a metre of its bed: what such a brook loses as it comes down.
const LOSES: f32 = 60.0;
/// dB over a brook: a river that glides still laps and trickles along its banks; a great fall.
const STILL: f32 = -10.0;
const LOUDEST: f32 = 18.0;
/// m³/s: what carries 0 and 1 stand for (`desk::lay::carried`).
const FLOWS: [f32; 2] = [0.1, 500.0];

impl Run {
    /// How white its water is: 0 a top as smooth as a lake's, 1 a fall, all of it foam.
    pub fn white(&self) -> f32 {
        0.6 * smooth(0.35, 1.0, self.froude) + 0.4 * smooth(0.02, 0.3, self.fall)
    }
    /// dB over a brook's: by what it loses as it comes down, carrying so much (0 to 1), and by how white it is.
    pub fn loud(&self, carries: f32) -> f32 {
        let flow = FLOWS[0] * (FLOWS[1] / FLOWS[0]).powf(carries.clamp(0.0, 1.0));
        let loses = 9810.0 * flow * self.fall.max(1e-5);
        (4.0 * (loses / LOSES).log10() + 12.0 * ((self.white() + 0.03) / (BROOK + 0.03)).log10()).clamp(STILL, LOUDEST)
    }
}

/// How white, and carrying how much, it was measured; how much louder than a brook over its stones it comes out by itself there, dB (`tests/flowing.rs` prints it).
pub const WHITES: [f32; 6] = [0.0, 0.2, BROOK, 0.55, 0.75, 1.0];
pub const CARRIES: [f32; 3] = [0.15, 0.5, 0.9];
const OVER: [[f32; 6]; 3] = [[-4.1, -1.1, 0.0, 3.6, 9.6, 13.6], [-4.7, -1.6, 0.0, 3.6, 9.3, 14.0], [-7.9, -2.5, 0.0, 4.0, 10.3, 15.2]];
fn over(white: f32, carries: f32) -> f32 {
    // (Which two of a list a number lies between, and how far on from the first.)
    let between = |all: &[f32], x: f32| {
        let k = all.partition_point(|a| *a < x).clamp(1, all.len() - 1);
        (k - 1, ((x - all[k - 1]) / (all[k] - all[k - 1])).clamp(0.0, 1.0))
    };
    let ((i, u), (j, v)) = (between(&CARRIES, carries), between(&WHITES, white));
    let along = |row: &[f32; 6]| row[j] + (row[j + 1] - row[j]) * v;
    along(&OVER[i]) + (along(&OVER[i + 1]) - along(&OVER[i])) * u
}
/// How a brook's voice goes for how white it is: how much of its babble, its splashes, its rush and its foam's steady hiss there is, how low its rush lies, how long a splash
/// lasts, and what holds it to one loudness (each 1 for a brook over its stones, but the hiss).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Goes {
    pub babble: f32,
    pub splashes: f32,
    pub rush: f32,
    pub hiss: f32,
    pub low: f32,
    pub lasts: f32,
    pub held: f32,
    /// How much of it is foam, 0 to 1: its drops, great and small, each heard by itself over the rush.
    pub foam: f32,
}
pub fn goes(white: f32, carries: f32) -> Goes {
    // (Under a brook's it stills; over it, the foam drowns the babble; a fall is deeper than any rapid.)
    let (still, foam, falls) = (1.0 - smooth(0.0, BROOK, white), smooth(BROOK, 1.0, white), smooth(0.9, 1.0, white));
    Goes {
        babble: (1.0 - 0.6 * still) * (1.0 - 0.85 * foam),
        splashes: (1.0 - 0.85 * still) * (1.0 + foam),
        rush: (1.0 - 0.5 * still) * (1.0 + (4.0 + 2.0 * falls) * foam),
        hiss: 0.05 * foam,
        low: (1.0 - 0.2 * foam) * (1.0 - 0.45 * falls),
        lasts: 1.0 - 0.3 * foam,
        held: crate::dsp::gain(-over(white, carries)),
        foam,
    }
}
