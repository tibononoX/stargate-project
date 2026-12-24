//! What is seen of the jumper's speed (rust/docs/systems/the-feel-of-speed.md), laid each frame from what it feels like (`sim::felt`), in the frame's
//! own eye, from its seats and from outside it alike: cruising in space, faint grains gone by, more and longer the faster, none in the middle of the view.
//! Nothing in an air: a jumper does not glow as it comes in (the owner, 2026-12-24). Told the scene, which draws them (`draw::sped`); nothing told while
//! there is nothing to see.
use base::sums::{log, smooth};
use draw::scene::Scene;
use draw::sped::{Block, MOST, Mark};
use sim::felt::{Feeling, Mode};
use sim::ship::{matrix_of, out_of};
use sim::space::{CRUISE_LEAST, CRUISE_TOP};

use crate::card::Card;
use crate::hud_lens::Lens;

type V = [f64; 3];
/// So many grains, from the slowest cruise to the fastest; how far round its way they are, m, and how far behind and ahead of it; how fast they go by, m/s, as
/// the eye is shown it; how long the eye keeps one, s; half its width, m; their light.
const GRAINS: [f64; 2] = [130.0, 380.0];
const ROUND: [f64; 2] = [3.5, 46.0];
const ALONG: [f64; 2] = [-12.0, 150.0];
const PASSES: [f64; 2] = [28.0, 760.0];
const KEPT: f64 = 0.022;
const FINE: f64 = 0.02;
const PALE: [f32; 4] = [0.62, 0.8, 1.0, 0.0];
const GRAIN: f64 = 1.5;

/// What of it is kept from frame to frame: its marks' room, the grains where they are in the jumper's frame (port, up, nose; m), its clock as it was.
pub struct Sped {
    marks: Vec<Mark>,
    grains: Vec<V>,
    time: f64,
    turn: u32,
}
impl Default for Sped {
    fn default() -> Sped {
        let grains = (0..GRAINS[1] as u32).map(|k| placed(k, ALONG[0] + (ALONG[1] - ALONG[0]) * told(k, 9))).collect();
        Sped { marks: Vec::with_capacity(MOST), grains, time: 0.0, turn: GRAINS[1] as u32 }
    }
}
/// A number from 0 to 1 of its own for a thing and one of its ways.
fn told(k: u32, way: u32) -> f64 {
    let mut h = k.wrapping_mul(0x9e37_79b9) ^ way.wrapping_mul(0x85eb_ca6b);
    h = (h ^ (h >> 15)).wrapping_mul(0x2c1b_3c6d);
    h = (h ^ (h >> 12)).wrapping_mul(0x297a_2d39);
    f64::from(h ^ (h >> 15)) / f64::from(u32::MAX)
}
/// A grain's place so far along its way, as thick everywhere across it.
fn placed(k: u32, along: f64) -> V {
    let (a, r) = (core::f64::consts::TAU * told(k, 1), (ROUND[0] * ROUND[0] + (ROUND[1] * ROUND[1] - ROUND[0] * ROUND[0]) * told(k, 2)).sqrt());
    [r * a.cos(), r * a.sin(), along]
}
/// How fast it cruises, 0 to 1, from the slowest cruise to the fastest there is: as many times faster, as much more.
pub fn cruises(speed: f64) -> f64 {
    (log(speed.max(1.0) / CRUISE_LEAST) / log(CRUISE_TOP / CRUISE_LEAST)).clamp(0.0, 1.0)
}
/// A way of the jumper's own frame, or a place of it, in the eye's.
pub struct Told<'a> {
    pub feels: &'a Feeling,
    /// How it turns, in its own frame, radians a second.
    pub turns: V,
    /// A place of its own frame in the eye's (right, up, ahead; m).
    pub seen: &'a dyn Fn(V) -> V,
}
impl Sped {
    /// A frame's marks: what there is to see now.
    pub fn lay(&mut self, t: &Told<'_>) -> &[Mark] {
        self.marks.clear();
        let dt = (t.feels.time - self.time).clamp(0.0, 0.1);
        self.time = t.feels.time;
        // (In space mode, once it goes faster than its own engines take it.)
        let much = if t.feels.mode == Mode::Space { smooth(0.25 * CRUISE_LEAST, 2.0 * CRUISE_LEAST, t.feels.speed) } else { 0.0 };
        if much > 0.0 {
            self.dust(t, much, dt);
        }
        &self.marks
    }
    /// The grains, moved and turned back as it goes and turns, those gone by put ahead of it again.
    fn dust(&mut self, t: &Told<'_>, much: f64, dt: f64) {
        let fast = cruises(t.feels.speed);
        // (As many times faster to the eye for as many times faster.)
        let by = PASSES[0] * (PASSES[1] / PASSES[0]).powf(fast);
        let many = GRAINS[0] + (GRAINS[1] - GRAINS[0]) * fast;
        let w = t.turns;
        for i in 0..self.grains.len() {
            let p = self.grains[i];
            let turned = [w[1] * p[2] - w[2] * p[1], w[2] * p[0] - w[0] * p[2], w[0] * p[1] - w[1] * p[0]];
            let mut p = [p[0] - turned[0] * dt, p[1] - turned[1] * dt, p[2] - turned[2] * dt - by * dt];
            let round = p[0].hypot(p[1]);
            if p[2] < ALONG[0] || p[2] > ALONG[1] || round > ROUND[1] {
                self.turn = self.turn.wrapping_add(1);
                let far = ALONG[1] - ALONG[0];
                p = placed(self.turn, if round > ROUND[1] { ALONG[0] + far * told(self.turn, 9) } else { ALONG[0] + (p[2] - ALONG[0]).rem_euclid(far) });
            }
            self.grains[i] = p;
            // (The last of them faint, so that more come as it goes faster and none at once; faint too where they come from and past the sides.)
            let there = (many - i as f64).clamp(0.0, 1.0) * smooth(0.0, 50.0, ALONG[1] - p[2]) * smooth(0.0, 10.0, ROUND[1] - round) * smooth(0.0, 2.0, round - 0.5 * ROUND[0]);
            if there <= 0.0 {
                continue;
            }
            let (a, b) = ((t.seen)(p), (t.seen)([p[0], p[1], p[2] + (by * KEPT).max(0.25)]));
            let strong = GRAIN * much * there * (0.35 + 0.65 * told(i as u32, 12)) * aside(a, [3.0, 9.0]) * (1.0 - smooth(0.62, 1.0, a[0].hypot(a[1]) / a[2].max(0.1) / 1.6));
            // (Its head is where it comes from: its tail behind it, which goes by last.)
            if self.marks.len() < MOST && strong > 0.002 {
                self.marks.push([[b[0] as f32, b[1] as f32, b[2] as f32, FINE as f32], [a[0] as f32, a[1] as f32, a[2] as f32, strong as f32]]);
            }
        }
    }
}
/// How far from the middle of the view a place of the eye's frame is, 0 within so many degrees of it, 1 from so many on.
fn aside([x, y, z]: V, [from, to]: [f64; 2]) -> f64 {
    smooth(from, to, x.hypot(y).atan2(z).to_degrees())
}

impl crate::flown::Flown {
    /// What is seen of the jumper's speed this frame, from the frame's own eye (its HUD laid already: `asked.rs`), told the scene.
    pub(crate) fn sped_laid(&mut self, card: &Card, scene: &mut Scene) -> Result<(), String> {
        let Some(p) = self.ship.as_ref().filter(|_| self.seated && !self.bare) else {
            scene.sped_told(&card.queue, &Block::default(), &[]);
            return Ok(());
        };
        if !scene.sped_has() {
            scene.sped_put(&card.device)?;
        }
        let size = scene.size();
        let focal = f64::from(size[0]) / (2.0 * f64::from(self.wide()));
        let [ex, ez] = self.over.under.chart.flat(self.at.up, self.over.radius());
        let lens = Lens::of([ex, self.at.y, ez], &self.at, focal, size.map(f64::from));
        let (b, turn) = (&p.flying.ship, matrix_of(p.flying.ship.q));
        let seen = |v: V| {
            let c = out_of(&turn, v);
            lens.turned([0, 1, 2].map(|k| b.at[k] + c[k] - lens.eye[k]))
        };
        let marks = self.hud.sped.lay(&Told { feels: &p.feeling, turns: b.w, seen: &seen });
        let block = Block { window: size.map(|s| s as f32), per_px: (1.0 / focal) as f32, pad: 0.0, light: PALE };
        scene.sped_told(&card.queue, &block, marks);
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const LIGHT: f64 = sim::space::LIGHT;
    /// The eye in the pilot's seat, looking along the nose.
    fn seen(p: V) -> V {
        [0.56 - p[0], p[1] - 1.5, p[2] - 1.6]
    }
    fn of(speed: f64, mode: Mode, time: f64) -> Feeling {
        Feeling { mode, speed, time, ..Feeling::default() }
    }
    fn laid(s: &mut Sped, f: &Feeling) -> Vec<Mark> {
        s.lay(&Told { feels: f, turns: [0.0; 3], seen: &seen }).to_vec()
    }

    /// Nothing while it hovers, flies, comes down fast into an air, or goes through space no faster than its own engines take it: no mark told.
    #[test]
    fn nothing_is_drawn_where_there_is_nothing_to_see() {
        let mut s = Sped::default();
        for f in [of(0.0, Mode::Hover, 1.0), of(500.0, Mode::Flight, 2.0), of(2500.0, Mode::Flight, 3.0), of(5000.0, Mode::Space, 4.0)] {
            assert_eq!(laid(&mut s, &f).len(), 0);
        }
    }
    /// 1 c and 50 c told apart by the grains alone: more of them, and longer; none in the middle of the view; their number never past the room there is.
    #[test]
    fn a_cruise_at_1_c_and_at_50_c_are_told_apart() {
        let mut told = Vec::new();
        for c in [1.0, 50.0] {
            let mut s = Sped::default();
            let (mut many, mut long) = (0, 0.0);
            for k in 0..120 {
                let marks = laid(&mut s, &of(c * LIGHT, Mode::Space, 1.0 + f64::from(k) / 60.0));
                many += marks.len();
                long += marks.iter().map(|m| f64::from((m[0][2] - m[1][2]).abs())).sum::<f64>();
                for m in &marks {
                    let [x, y, z, _] = m[1].map(f64::from);
                    assert!(x.hypot(y).atan2(z).to_degrees() > 3.0, "{m:?} in the middle of the view");
                }
                assert!(marks.len() < MOST && s.marks.capacity() == MOST);
            }
            told.push((many / 120, long / many as f64));
        }
        println!("at 1 c {:?} (grains, m long), at 50 c {:?}", told[0], told[1]);
        assert!(told[1].0 as f64 > 1.12 * told[0].0 as f64 && told[1].1 > 1.8 * told[0].1);
    }
    /// The grains it turns from sweep across the view the other way, and none is left out of their room.
    #[test]
    fn they_turn_as_it_turns() {
        let mut s = Sped::default();
        s.time = 1.0;
        let was = s.grains.clone();
        let f = of(LIGHT, Mode::Space, 1.0 + 1.0 / 60.0);
        s.lay(&Told { feels: &f, turns: [0.0, 0.5, 0.0], seen: &seen });
        // (Turned to port, round its up: what is ahead goes to starboard, less port.)
        let moved = was.iter().zip(&s.grains).filter(|(a, b)| a[2] > 40.0 && (a[1] - b[1]).abs() < 1e-9).map(|(a, b)| b[0] - a[0]);
        assert!(moved.clone().count() > 50 && moved.into_iter().all(|d| d < 0.0));
        for k in 0..600 {
            s.lay(&Told { feels: &Feeling { time: 1.1 + f64::from(k) / 60.0, ..f }, turns: [0.3, 0.5, 1.0], seen: &seen });
        }
        assert!(s.grains.iter().all(|p| p[0].hypot(p[1]) <= ROUND[1] + 1e-9 && (ALONG[0]..=ALONG[1]).contains(&p[2])));
    }
}
