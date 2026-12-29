//! Insects on the wing (docs/systems/the-animals-voices.md): bees over what flowers, flies and midges over wet ground and tundra. Each flies its own way past the ear,
//! its note bent as it comes and goes, and sits a while between two flights; in place of one hum that never moved.
use crate::dsp::{Noise, smooth};

/// So many on one side at the most.
pub const FEW: usize = 5;
/// m: from farther than this one is not heard.
const REACH: f32 = 9.0;
/// What brings them to the level the bees' plain hum had (`tests/days.rs`).
const K: f32 = 4.267;
/// Above this a wing whines (a midge's), below it buzzes, Hz.
const WHINES: f32 = 350.0;
/// One of them: how long since it was nearest (before that, less than nothing), s; how near it comes, m; how fast it goes, m/s; its own pitch, how it strays from it;
/// its tone; how loud it was as the last block ended.
#[derive(Clone, Copy, Debug, Default)]
struct One {
    t: f32,
    near: f32,
    speed: f32,
    hz: f32,
    strays: f32,
    tone: [f32; 2],
    was: f32,
}
#[derive(Clone, Copy, Debug)]
pub struct Wings {
    hz: f32,
    /// How much of each higher tone a wing has beside the one below it.
    rich: f32,
    few: [One; FEW],
    many: usize,
    /// How long one sits between two flights at the most, s.
    sits: f32,
    noise: Noise,
}
impl Wings {
    /// `hz`: how fast its kind beats its wings; `many` of them, the fewer the longer each sits.
    pub fn new(hz: f32, many: usize, seed: u32) -> Wings {
        let mut noise = Noise::new(seed);
        noise.white();
        let mut w = Wings { hz, rich: if hz > WHINES { 0.45 } else { 0.6 }, few: [One::default(); FEW], many: many.min(FEW), sits: 3.0 * FEW as f32 / many.max(1) as f32, noise };
        for k in 0..w.many {
            w.few[k] = w.sets_off();
            // (Met in the middle of what they do.)
            w.few[k].t *= 1.0 - 2.0 * w.noise.share();
        }
        w
    }
    /// How long one is heard on either side of where it is nearest, s.
    fn span(one: &One) -> f32 {
        (REACH * REACH - one.near * one.near).max(1.0).sqrt() / one.speed
    }
    fn sets_off(&mut self) -> One {
        let n = &mut self.noise;
        let mut one = One { near: 1.7 + 5.3 * n.share(), speed: 0.9 + 1.8 * n.share(), hz: self.hz * (0.9 + 0.2 * n.share()), tone: [1.0, 0.0], ..One::default() };
        one.t = -Wings::span(&one) - 0.2 - self.sits * n.share();
        one
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        out.fill(0.0);
        let (step, long, a) = (out.len() as f32 / rate, out.len() as f32, self.rich);
        let level = K * (2.0 * (1.0 - a * a)).sqrt();
        for k in 0..self.many {
            let mut one = self.few[k];
            one.t += step;
            let span = Wings::span(&one);
            if one.t > span && one.was == 0.0 {
                self.few[k] = self.sets_off();
                continue;
            }
            let along = one.speed * one.t;
            let far = (one.near * one.near + along * along).sqrt();
            one.strays += (self.noise.white() - one.strays) * (4.0 * step).min(1.0);
            // (It turns as it flies, now its side to one, now its back: louder and fainter, its note with it.)
            let flutters = (1.0 + 7.0 * one.strays + 0.12 * self.noise.white()).max(0.15);
            // (It comes out of nothing and goes into it: at its reach it is as faint as what is round it.)
            let now = if one.t.abs() < span { (1.0 / (far + 2.0) - 1.0 / (REACH + 2.0)) * smooth(0.0, 0.25, span - one.t.abs()) * flutters } else { 0.0 };
            if now > 0.0 || one.was > 0.0 {
                let hz = one.hz * (1.0 + 0.5 * one.strays) * (1.0 - one.speed * along / (far * 340.0));
                let (s, c) = (std::f32::consts::TAU * hz / rate).sin_cos();
                let ([mut x, mut y], up) = (one.tone, (now - one.was) / long);
                for (i, o) in out.iter_mut().enumerate() {
                    (x, y) = (x * c - y * s, x * s + y * c);
                    // (Every higher tone of it at once, each `a` times the one below.)
                    *o += y / (1.0 - 2.0 * a * x + a * a) * (one.was + up * i as f32) * level;
                }
                let round = 1.5 - 0.5 * (x * x + y * y);
                one.tone = [x * round, y * round];
            }
            one.was = now;
            self.few[k] = one;
        }
        true
    }
}
