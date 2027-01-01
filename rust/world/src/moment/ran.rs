//! The water simulated near the eye (docs/rust-plan/28-water/07, WA12), as its passes are told of it each beat (`draw/src/ran.rs`, `draw/shaders/ran.wgsl`): a net of points half a metre
//! apart that stays on the eye's chart as the eye goes, how long a step it takes, which way the sea's own waves come in and how deep the water is where they become its own.
use base::bytemuck::{Pod, Zeroable};
use base::sums::length;
use rules::light::V3;
use rules::vec3::dot3;

use super::place::Chart;
use super::waves::Waves;

/// So many points a side, so far apart, m.
pub const SIDE: usize = 512;
pub const APART: f64 = 0.5;
/// None from higher over the water than this, m, nor for who goes faster, m/s: the ruled waves alone.
const HIGHEST: f64 = 60.0;
const FASTEST: f64 = 60.0;
/// It holds water no deeper than this, m, where the pull is the Earth's: its waves then run no faster than 6.3 m/s on any world, and a step of `LONGEST` s is short enough for them.
const DEEPEST: f64 = 4.0;
const LONGEST: f64 = 0.02;
/// The most steps a frame: a slower one leaves it behind the clock.
const MOST: u32 = 3;
/// How much of what stands over the still level goes back to it in a second; how fast a thin sheet sinks into the sand, m/s; how long its white stays, s.
const BACK: f64 = 1.0 / 90.0;
const SINKS: f64 = 0.001;
const LINGERS: f64 = 4.0;
/// Its waves are handed over no nearer than this to where they are half its own, m: a few of its points, for a reef's edge.
const OVER: f32 = 1.25;

/// It stands no higher over its still level than so much, m, and so many times what the sea's waves are high there: the highest runs measured on steep beaches are some twice as high.
const TALLEST: [f64; 2] = [1.0, 2.5];

/// `RanAsk_` (draw/shaders/ran.wgsl).
#[repr(C)]
#[derive(Clone, Copy, Debug, Default, PartialEq, Pod, Zeroable)]
#[bytemuck(crate = "base::bytemuck")]
pub struct Ask {
    /// Its first point, by whole points of the eye's chart; that of the frame it was last worked out in (`Done`).
    pub first: [i32; 4],
    /// Where the eye is on its chart, m; where it was as the water was last drawn from above (`Done`).
    pub eye: [f32; 4],
    /// How high the eye is over its sea's level, m: in the shader's, how high it then was; a half of what the planet's round is one over, 1/m; whether it is where the beat before was: in the
    /// shader's, whether the water was drawn from above since; whether it runs.
    pub stood: [f32; 4],
    /// How long a step is, s; the world's pull, m/s²; the deepest it holds, m; how much of its white is left after a step.
    pub step: [f32; 4],
    /// The way the waves come in; over which depths they become its own, m.
    pub comes: [f32; 4],
    /// How much of it goes back to its level in a step; how much sinks into dry ground, m; over how far either side its waves are handed over at the least, m; how high over its still level it may stand, m
    /// (nought: as high as it does).
    pub loses: [f32; 4],
    /// How many steps this frame.
    pub steps: [u32; 4],
}
impl Ask {
    /// A step so long, s, under a pull.
    pub fn stepped(&mut self, step: f64, pull: f64) {
        self.step = [step, pull, DEEPEST * 9.81 / pull.max(0.1), (-step / LINGERS).exp()].map(|v| v as f32);
        (self.loses[0], self.loses[1]) = ((BACK * step) as f32, (SINKS * step) as f32);
    }
    /// Where waves so high, m, become its own, its step told before. They break in water some 1.3 times as deep as they are high: a little before. Over a short way, for the ruled waves
    /// run as over the deep and its own as the shallows let them: handed over on a long one, they come in out of step with themselves, and lower.
    pub fn joined(&mut self, tall: f64) {
        let deepest = f64::from(self.step[2]);
        (self.loses[2], self.loses[3]) = (OVER, (TALLEST[0] + TALLEST[1] * tall) as f32);
        (self.comes[2], self.comes[3]) = ((1.6 * tall).clamp(0.15 * deepest, 0.6 * deepest) as f32, (2.1 * tall).clamp(0.25 * deepest, 0.8 * deepest) as f32);
    }
}

/// What the card has done of it where the eye is. Not each beat is drawn, nor the water from above in each frame that is (none under a loading screen): taken for the frame before's, the
/// water of the place left stood over the land come to.
#[derive(Default)]
pub struct Done {
    now: Option<Ask>,
    worked: Option<Ask>,
    above: Option<Ask>,
}
impl Done {
    /// What a beat asks, as its passes are to have it: its points let go of but those last worked out, its bed read by where the eye was as the water was drawn from above.
    pub fn told(&mut self, ask: &Ask) -> Ask {
        if ask.stood[2] == 0.0 {
            *self = Done::default();
        }
        self.now = (ask.stood[3] > 0.0).then_some(*ask);
        let mut out = *ask;
        let far = ask.first[0] + 4 * SIDE as i32;
        [out.first[2], out.first[3]] = self.worked.map_or([far; 2], |w| [w.first[0], w.first[1]]);
        out.stood[2] = f32::from(self.above.is_some());
        if let Some(a) = self.above {
            ([out.eye[2], out.eye[3]], out.stood[0]) = ([a.eye[0], a.eye[1]], a.stood[0]);
        }
        out
    }
    /// Its points are worked out as last told.
    pub fn worked(&mut self) {
        self.worked = self.now;
    }
    /// The water is drawn from above, by the eye last told.
    pub fn from_above(&mut self) {
        self.above = self.now;
    }
}

/// What it goes by from one beat to the next.
#[derive(Default)]
pub struct Ran {
    was: Option<(Chart, [f64; 2])>,
    pub ask: Ask,
}
impl Ran {
    /// A beat of `since` s: the eye's chart, the way up there, how high over the water and over its sea's level, m; whether it is under the water; the planet's radius and pull.
    pub fn beat(&mut self, waves: &Waves, (chart, eye): (&Chart, V3), [high, over]: [f64; 2], wet: bool, [radius, pull]: [f64; 2], since: f64) {
        let at = chart.flat(eye, radius);
        let was = self.was.take().filter(|(on, _)| on == chart);
        let gone = was.as_ref().map_or(0.0, |(_, was)| length([at[0] - was[0], 0.0, at[1] - was[1]]));
        let (Some(raising), true) = (waves.raising(), waves.told.world[0] > 0.0 && !wet && high < HIGHEST && gone <= FASTEST * since.max(1e-3)) else {
            self.ask = Ask::default();
            return;
        };
        let first = at.map(|v| (v / APART).round() as i32 - SIDE as i32 / 2);
        self.was = Some((*chart, at));
        let steps = ((since / LONGEST).ceil() as u32).min(MOST);
        let mut ask = Ask { first: [first[0], first[1], first[0], first[1]], eye: [at[0], at[1], at[0], at[1]].map(|v| v as f32), steps: [steps, 0, 0, 0], ..Default::default() };
        ask.stood = [over as f32, (0.5 / radius) as f32, f32::from(was.is_some()), 1.0];
        ask.stepped((since / f64::from(steps.max(1))).min(LONGEST), pull);
        // (Which way: the wind's and the swell's, each by how much of the height is its own.)
        let own = chart.frame(eye);
        let (all, swell) = (waves.high_there().powi(2), raising.swell.high.powi(2));
        let swell = (swell / (all + swell).max(1e-9)).min(1.0) * (1.0 - raising.on_lake);
        let to: V3 = core::array::from_fn(|k| raising.to[k] * (1.0 - swell) + raising.swell.to[k] * swell);
        let to = [dot3(to, own[0]), dot3(to, own[2])];
        let much = length([to[0], 0.0, to[1]]).max(1e-6);
        (ask.comes[0], ask.comes[1]) = ((to[0] / much) as f32, (to[1] / much) as f32);
        ask.joined(waves.high_there());
        self.ask = ask;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::moment::waves::{Body, Raising, Swell};

    fn sea() -> Waves {
        let raising = Raising { wind: 8.0, to: [1.0, 0.0, 0.0], storm: [0.0; 3], sea: 3e5, lake: 900.0, on_lake: 0.0, swell: Swell { to: [1.0, 0.0, 0.0], long: 150.0, high: 0.5 } };
        let chart = Chart::default();
        Waves::told_outright(raising, Body { radius: 6e6, pull: 9.81, push: 1.0, seed: 3 }, &chart, chart.way([0.0; 2], 6e6), 10.0)
    }

    /// It stays on its points as the eye goes, takes no step longer than its waves allow, and is let go by who is high or swift.
    #[test]
    fn it_follows_the_eye_by_whole_points() {
        let (waves, chart, radius) = (sea(), Chart::default(), 6e6);
        let (mut ran, mut done) = (Ran::default(), Done::default());
        let mut go = |x: f64, high: f64, since: f64| {
            ran.beat(&waves, (&chart, chart.way([x, 0.0], radius)), [high, high], false, [radius, 9.81], since);
            let told = done.told(&ran.ask);
            done.worked();
            done.from_above();
            told
        };
        let a = go(0.0, 2.0, 0.016);
        assert!(a.first[2] - a.first[0] >= SIDE as i32 && a.stood[2] == 0.0, "all of it anew");
        let b = go(0.6, 2.0, 0.016);
        assert_eq!((b.first[0] - a.first[0], b.first[2], b.steps[0], b.stood[2]), (1, a.first[0], 1, 1.0));
        assert!((b.eye[0] - 0.6).abs() < 1e-3 && b.eye[2].abs() < 1e-3);
        let slow = go(0.7, 2.0, 0.5);
        assert!(slow.steps[0] == MOST && f64::from(slow.step[0]) <= LONGEST + 1e-9);
        assert_eq!(go(0.7, 2.0, 0.0).steps[0], 0, "none while the clock stands");
        assert_eq!(go(20.0, 2.0, 0.016).stood[3], 0.0, "too swift");
        assert!(go(20.1, 2.0, 0.016).first[2] > SIDE as i32, "anew after");
        assert_eq!(go(20.1, 90.0, 0.016).stood[3], 0.0, "too high");
    }

    /// Come to another place, as far as a stride or a whole planet off, under a loading screen: nothing of the place left is read there, neither its water nor its bed from above, until the
    /// card has drawn that of the new one; and what moved while nothing was drawn is let go of. (The water by the gate stood over a hill by the shore gone to, 2027-01-01.)
    #[test]
    fn the_water_of_the_place_left_stays_there() {
        let (waves, chart, radius) = (sea(), Chart::default(), 6e6);
        let (mut ran, mut done) = (Ran::default(), Done::default());
        let mut to = |done: &mut Done, x: f64, over: f64| {
            ran.beat(&waves, (&chart, chart.way([x, 0.0], radius)), [2.0, over], false, [radius, 9.81], 0.016);
            done.told(&ran.ask)
        };
        for _ in 0..3 {
            to(&mut done, 0.0, 2.0);
            done.worked();
            done.from_above();
        }
        assert_eq!(to(&mut done, 0.0, 2.0).stood[2], 1.0);
        // (Each beat worked out, none drawn from above: the screen is covered.)
        for _ in 0..5 {
            let covered = to(&mut done, 3000.0, 30.0);
            assert!(covered.stood[2] == 0.0, "the bed of the place left");
            done.worked();
        }
        done.from_above();
        let there = to(&mut done, 3000.4, 31.0);
        assert!(there.stood[2] == 1.0 && there.stood[0] == 30.0 && (there.eye[2] - 3000.0).abs() < 1e-2, "{there:?}");
        // (Beats told that are never drawn: its points are those last worked out, its bed by the eye that saw it.)
        for k in 1..=40 {
            let late = to(&mut done, 3000.0 + 0.5 * f64::from(k), 31.0);
            assert!(late.stood[0] == 30.0 && late.first[2] == there.first[2] && late.first[0] - late.first[2] >= k - 1, "{late:?}");
        }
    }

    /// The waves it holds run no faster than its step allows, whatever the pull.
    #[test]
    fn a_step_is_short_enough_on_any_world() {
        for pull in [1.6, 9.81, 25.0] {
            let mut ask = Ask::default();
            ask.stepped(LONGEST, pull);
            let speed = (f64::from(ask.step[1]) * f64::from(ask.step[2])).sqrt();
            assert!(speed * LONGEST / APART < 0.5 / 2f64.sqrt(), "{speed} m/s under {pull}");
        }
    }
}
