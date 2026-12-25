//! The place behind an open gate's water, as it is heard by who stands in it (docs/systems/the-ride-heard.md): the horizon's own calm sound round one, dulled; under
//! it, made, a hush with soft streaks of air drifting by, which is next to nothing till the wormhole is about to take one, and a rush then. The water sounds as one goes
//! through it, either way: its recording, whole. What of the world is still heard in there: `score/shut.rs`.
use base::glam::Vec3;

use crate::craft::THROUGH_WALLS;
use crate::dsp::{Noise, Swell, Swept, even, hann, smooth, turn};
use crate::events::{splashes, through, through_from};
use crate::made::{ClipPlay, Drive, Gen};
use crate::score::{Hearing, Ticket};

/// How it stands with who goes through a gate, told each frame: how much of what the ear has round it is that place, 0 to 1; whether one's body is in there; how
/// near the wormhole is to taking one, 0 to 1; taken, for how long, s.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Water {
    pub ear: f32,
    pub body: bool,
    pub near: f32,
    pub taken: Option<f32>,
    /// How soon one comes out through the water by oneself, s; none: not by oneself.
    pub out_in: Option<f32>,
}
/// Its four sides: the ways to them, along the gate (its side, up, before it), so that they stay where they are as one looks round.
const SIDES: [Vec3; 4] = [Vec3::new(-0.8, 0.1, -0.6), Vec3::new(0.8, 0.1, -0.6), Vec3::new(0.8, 0.0, 0.6), Vec3::new(-0.8, 0.0, 0.6)];
/// Taken, it is gone under the tunnel's own sound in so long, s.
const GIVES_WAY: f32 = 0.9;
/// The horizon's calm sound from behind it, to each side of one: the way, s into its recording (other moments than those heard from before it, `events`); all of it under so
/// many Hz.
const CALM: [(Vec3, f32); 2] = [(Vec3::new(-0.94, 0.0, 0.34), 7.0), (Vec3::new(0.94, 0.0, 0.34), 21.0)];
const DULLED: f32 = 650.0;
/// What is made there, of what it is as the wormhole takes one, till it nears.
const AT_REST: f32 = 0.3;

/// What is heard of it as one goes: kept as the game says.
#[derive(Clone, Copy, Debug, Default)]
pub struct Behind {
    sides: Option<[Ticket; 4]>,
    calm: Option<[Ticket; 2]>,
    /// Whether one's body was in there, as last told.
    body: Option<bool>,
    /// The way out through the water is heard already, begun ahead of it.
    ahead: bool,
}
impl Behind {
    /// `seed`: which of the seven ways through is heard, where one goes through the water.
    pub fn set(&mut self, h: &mut Hearing, w: &Water, seed: u32) {
        let loud = w.ear * w.taken.map_or(1.0, |t| 1.0 - smooth(0.0, GIVES_WAY, t));
        h.beyond(w.ear, w.body);
        if loud <= 0.0 {
            let all = self.sides.take().into_iter().flatten().chain(self.calm.take().into_iter().flatten());
            all.for_each(|t| h.stop(t));
        } else {
            let sides = *self.sides.get_or_insert_with(|| {
                std::array::from_fn(|k| h.with_one("behind the water", h.about(SIDES[k]), (0.0, 20_000.0), Gen::Beyond(Beyond::new(k as u32 * 977 + 5)), true))
            });
            let near = if w.taken.is_some() { 1.0 } else { w.near };
            let d = Drive { a: loud * (AT_REST + (1.0 - AT_REST) * near), b: near, ..Drive::default() };
            sides.into_iter().for_each(|t| h.drive(t, d));
            if self.calm.is_none() {
                self.calm = calm(h);
            }
            self.calm.into_iter().flatten().for_each(|t| h.louder(t, crate::dsp::db(loud.max(1e-4))));
        }
        // (Taken, it is the tunnel's to say; what one had done before one listened is not heard.)
        let crossed = self.body.replace(w.body).is_some_and(|was| was != w.body) && w.taken.is_none();
        // (Coming out by oneself, the moment is known: its recording begun so much ahead that its splash falls as one's body goes through.)
        if let Some(early) = w.out_in.filter(|_| w.body && w.taken.is_none() && !self.ahead).map(|s| splashes(seed) - s).filter(|e| *e >= 0.0) {
            through_from(h, None, seed, early);
            self.ahead = true;
        } else if crossed && !self.ahead {
            through(h, None, seed);
        }
        self.ahead &= w.body;
    }
}
fn calm(h: &mut Hearing) -> Option<[Ticket; 2]> {
    let clip = h.clips().find("stargate/wormholeLoop")?;
    let rate = f64::from(h.clips().rates[clip]);
    let of = |(way, from): (Vec3, f32)| {
        let way = h.about(way);
        let play = ClipPlay { clip, at: f64::from(from) * rate, pitch: 1.0, looped: true };
        h.with_one("horizon from behind", way, (0.0, DULLED), Gen::Clip(play), true)
    };
    Some(CALM.map(of))
}

/// So many streaks go by on each side at once.
const STREAKS: usize = 3;
/// One of them: from one pitch to another (Hz) in so long (s), how loud, how far on it is, 0 to 1.
#[derive(Clone, Copy, Debug, Default)]
struct Streak {
    hz: [f32; 2],
    long: f32,
    loud: f32,
    on: f32,
    f: Swept,
    was: f32,
}
impl Streak {
    fn drawn(noise: &mut Noise, on: f32) -> Streak {
        let hz = 380.0 * 6f32.powf(noise.share());
        // (Up or down by a third at the most: air going by, no note that slides.)
        Streak { hz: [hz, hz * (0.75 + 0.55 * noise.share())], long: 2.6 + 3.6 * noise.share(), loud: 0.45 + 0.55 * noise.share(), on, ..Streak::default() }
    }
}
/// One side of the place, made as it is heard.
#[derive(Clone, Copy, Debug)]
pub struct Beyond {
    /// How loud it is let be and how near the wormhole is to taking one, as told, and as they are now.
    pub to: [f32; 2],
    now: [f32; 2],
    noise: Noise,
    hush: [Swept; 3],
    was: [f32; 3],
    swell: Swell,
    streaks: [Streak; STREAKS],
    phases: [f32; 3],
}
/// How soon each follows what it is told, s.
const FOLLOWS: [f32; 2] = [0.16, 0.1];
/// Its lowest notes, Hz, how loud each: two that beat slowly together, one over them.
const DRAWS: [(f32, f32); 3] = [(47.0, 0.17), (47.6, 0.12), (71.0, 0.07)];
impl Beyond {
    pub fn new(seed: u32) -> Beyond {
        let mut noise = Noise::new(seed);
        let streaks = std::array::from_fn(|k| {
            let on = (k as f32 + 0.8 * noise.share()) / STREAKS as f32;
            Streak::drawn(&mut noise, on)
        });
        let (swell, phases) = (Swell::new(0.22, 0.35, &mut noise), std::array::from_fn(|_| noise.share()));
        Beyond { to: [1.0, 0.0], now: [0.0; 2], noise, hush: Default::default(), was: [0.0; 3], swell, streaks, phases }
    }
    pub fn fill(&mut self, out: &mut [f32], rate: f32) -> bool {
        out.fill(0.0);
        let (n, dt) = (out.len() as f32, out.len() as f32 / rate);
        for ((now, to), follows) in self.now.iter_mut().zip(self.to).zip(FOLLOWS) {
            *now += (to - *now) * (dt / follows).min(1.0);
        }
        let [loud, near] = self.now;
        let swell = self.swell.on(dt, &mut self.noise);
        // Its hush: soft, over 200 Hz, a little breath far over it; drawn up and torn open as the wormhole nears.
        let up = 5f32.powf(near);
        let bands = [
            (420.0 * up, 0.6, 0.17 * swell * (1.0 + 1.6 * near)),
            (2600.0 * (1.0 + 0.9 * near), 0.8, 0.032 * (2.0 - swell) * (1.0 + 7.0 * near)),
            (105.0, 0.8, 0.15 + 0.25 * near),
        ];
        for ((f, was), (hz, q, k)) in self.hush.iter_mut().zip(&mut self.was).zip(bands) {
            f.tune(hz, q, rate);
            let k = k * loud * even(hz, q, rate);
            for (i, o) in out.iter_mut().enumerate() {
                *o += f.run(self.noise.white())[1] * (*was + (k - *was) * (i + 1) as f32 / n);
            }
            *was = k;
        }
        // The streaks, each a soft band of air that comes and goes; faster by far as they rush.
        for s in &mut self.streaks {
            s.on += dt / s.long * (1.0 + 5.0 * near);
            if s.on >= 1.0 {
                *s = Streak { f: s.f, was: s.was, ..Streak::drawn(&mut self.noise, 0.0) };
            }
            let (hz, q) = (s.hz[0] * (s.hz[1] / s.hz[0]).powf(s.on) * 2.2f32.powf(near), 3.2 - 1.6 * near);
            s.f.tune(hz, q, rate);
            // (Softer the higher: some 3 dB an octave.)
            let k = 0.2 * loud * s.loud * hann(s.on) * (500.0 / hz).sqrt() * (1.0 + 1.2 * near) * even(hz, q, rate);
            for (i, o) in out.iter_mut().enumerate() {
                *o += s.f.run(self.noise.white())[1] * (s.was + (k - s.was) * (i + 1) as f32 / n);
            }
            s.was = k;
        }
        for (phase, (hz, k)) in self.phases.iter_mut().zip(DRAWS) {
            let k = k * loud * (1.0 + near);
            for o in out.iter_mut() {
                *o += turn(phase, hz * (1.0 + 0.25 * near), rate) * k;
            }
        }
        true
    }
}

/// The highs of the world that come through the water, Hz: duller than through a ship's walls.
pub const THROUGH_WATER: f32 = 0.3 * THROUGH_WALLS;
