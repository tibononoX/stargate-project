//! How much light the open gate is seen to give, moment by moment as it opens and shuts, and of what colour: what it casts is in step with it (the owner,
//! 2026-12-25: "The light emitted by the kawoosh and when the gate starts to open and close should be really in synch with the volume and brightness"). Measured on pictures
//! of the gate as it is drawn, by night on Chulak, from before it (its kawoosh there as if no nearer than its water) and from its side (`desk --views`, `dialled=`), all that is bright of its water and its kawoosh summed:
//! where its opening is drawn otherwise, they are to be measured again.
use std::f64::consts::TAU;

use base::sums::{mix, sin, smooth};

use super::{Block, narrow, unit};
use crate::vortex::disc::whiten_at;
use crate::vortex::{Kind, Passage, SHUTS, VORTEX_DEFAULTS, WHEN, along};

/// Against its calm water's light, 1: its disc's; how white that is, 0 its own blue, 1 the white it opens and shuts in; its kawoosh's, by its size and how bright it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub water: f64,
    pub white: f64,
    pub plume: f64,
}
pub const CALM: Seen = Seen { water: 1.0, white: 0.0, plume: 0.0 };
/// How much more light the disc all white gives than its calm water.
const WHITE: f64 = 5.6;
/// So long after it began to open, ms: its disc's light, how white, its kawoosh's.
const OPENS: [[f64; 4]; 24] = [
    [550.0, 0.0, 1.0, 0.0],
    [700.0, 0.12, 1.0, 0.0],
    [850.0, 0.68, 1.0, 0.0],
    [1000.0, 3.65, 1.0, 0.0],
    [1150.0, 5.5, 1.0, 0.0],
    [1300.0, WHITE, 1.0, 0.0],
    [1600.0, 5.5, 1.0, 0.0],
    [1750.0, 4.2, 0.8, 0.5],
    [1900.0, 1.6, 0.35, 1.8],
    [2050.0, 1.1, 0.15, 2.7],
    [2200.0, 1.0, 0.15, 2.85],
    [2350.0, 1.0, 0.15, 1.9],
    [2500.0, 1.0, 0.15, 1.5],
    [2800.0, 1.1, 0.2, 1.35],
    [2950.0, 1.3, 0.25, 1.2],
    [3100.0, 1.8, 0.4, 1.0],
    [3250.0, 2.5, 0.6, 0.5],
    [3400.0, 2.9, 0.65, 0.2],
    [WHEN.flat, 2.5, 0.58, 0.0],
    [3700.0, 2.18, 0.5, 0.0],
    [4100.0, 1.43, 0.25, 0.0],
    [4900.0, 1.33, 0.08, 0.0],
    [5700.0, 1.17, 0.03, 0.0],
    [WHEN.calm, 1.0, 0.0, 0.0],
];
/// And of its white disc's light as it is torn, so long after it began to shut, ms.
const TORN: [[f64; 2]; 6] = [[SHUTS.tear, 1.0], [2280.0, 0.985], [2380.0, 0.74], [2460.0, 0.235], [2540.0, 0.03], [2640.0, 0.0]];

/// A row of a list at `ms`, its first number: between two of them, some of each; its first before it, its last after.
fn at<const N: usize>(list: &[[f64; N]], ms: f64) -> [f64; N] {
    let next = list.partition_point(|row| row[0] <= ms).clamp(1, list.len() - 1);
    let (from, to) = (list[next - 1], list[next]);
    let k = along(ms, from[0], to[0]);
    core::array::from_fn(|c| mix(from[c], to[c], k))
}
/// What is seen of it at `now`, the clock's ms.
pub fn seen(p: &Passage, now: f64) -> Seen {
    let ms = now - p.at;
    if p.kind == Kind::Closing {
        // (All of it white by degrees, as its disc is drawn; then torn from the ring.)
        let white = if ms >= SHUTS.white { 1.0 } else { whiten_at(ms, &VORTEX_DEFAULTS).pale };
        return Seen { water: mix(1.0, WHITE, white) * at(&TORN, ms)[1], white, plume: 0.0 };
    }
    let [_, water, white, plume] = at(&OPENS, ms);
    Seen { water, white, plume }
}

/// Their light by colour, any brightness, in amounts of light: a colour as it is painted is the screen's numbers (sRGB), and taken for light, as today's takes them, the
/// water's blue and the chevrons' orange lit the land nearly white (the owner, 2026-12-25: "right now it's only white/pale"). Its calm water's blue without its white
/// glints, a little deeper (the owner, the same day: "a bit more bluish tint too"); its disc all white and a chevron's glass, on the mean of a picture; the kawoosh's
/// foam, bluer than it is drawn (docs/LOOK_RULES.md: it "floods the place blue").
const CALM_LIGHT: [f64; 3] = [0.085, 0.22, 1.0];
const WHITE_LIGHT: [f64; 3] = [0.82, 0.93, 1.0];
const FOAM_LIGHT: [f64; 3] = [0.35, 0.55, 1.0];
const LAMP_LIGHT: [f64; 3] = [1.0, 0.385, 0.068];
/// How far from it a chevron lights by an open gate, m.
pub const BESIDE_IT: f64 = 2.5;

/// How much its calm water's light flickers on what it lights (the owner, 2026-12-25: "should flicker a little bit, following the actual normal ripples and flecks of the
/// event horizon"): in patches, each place at its own moments (`shimmer`, falls/lamps.wgsl), by so much of it; and all of it together, by a few hundredths at the most:
/// under a tenth from its least to its most, below what can harm a viewer (docs/LOOK_RULES.md: nothing makes the whole view flicker).
pub const PATCHES: f64 = 0.3;
const TOGETHER: [[f64; 2]; 3] = [[0.77, 0.018], [1.63, 0.014], [2.71, 0.01]];
/// After how long its clock is told from 0 again, s: every wave of it has gone a whole number of times by then.
const ROUND: f64 = 600.0;
/// All of its calm light at its own clock's moment, s: about 1.
pub fn flicker(clock: f64) -> f64 {
    1.0 + TOGETHER.iter().map(|[often, much]| much * sin(TAU * often * clock.rem_euclid(ROUND) + often)).sum::<f64>()
}

fn bright(c: [f32; 4]) -> f64 {
    0.2126 * f64::from(c[0]) + 0.7152 * f64::from(c[1]) + 0.0722 * f64::from(c[2])
}
fn lit(to: &mut [f32; 4], colour: [f64; 3], bright: f64) {
    to[..3].copy_from_slice(&narrow(unit(colour).map(|v| v * bright)));
}
impl Block {
    /// Its lights as it is seen now, `self` told with its water calm: of its sources' colours; the kawoosh as much light in all as it is seen to give, whatever its ball's
    /// size. And its chevrons drowned in that light but beside them: each is told for an eye used to it alone, 1.5 cd by thousands, and ten metres off they lit a hull as
    /// strongly as the water did, orange over blue: white. `clock`: its water's, s: what is calm of it flickers by it.
    pub fn as_seen(mut self, s: &Seen, clock: f64) -> Block {
        let calm = bright(self.gate_disc);
        lit(&mut self.gate_disc, core::array::from_fn(|c| mix(unit(CALM_LIGHT)[c], unit(WHITE_LIGHT)[c], s.white)), calm * s.water * mix(flicker(clock), 1.0, s.white));
        self.gate_on[1] = (PATCHES * (1.0 - s.white)) as f32;
        self.gate_plume[3] = clock.rem_euclid(ROUND) as f32;
        let wide = f64::from(self.gate_disc[3] / self.gate_plume[1].max(0.1));
        lit(&mut self.gate_plume_light, FOAM_LIGHT, if self.gate_plume[1] > 0.0 { calm * s.plume * wide * wide } else { 0.0 });
        let lamps = bright(self.gate_chevrons);
        lit(&mut self.gate_chevrons, LAMP_LIGHT, lamps);
        let drowned = if calm > 0.0 { smooth(0.0, 0.7, s.water + s.plume) as f32 } else { 0.0 };
        self.gate_lamps.iter_mut().for_each(|at| at[3] = drowned);
        self
    }
}
