//! What creeps over the ground of a world's woods (docs/rust-plan/22-how-plants-look/08): the plant its gates wear (`super`), in patches a metre or two
//! wide, a few flat mats of its leaves and some loose ones; four of them, laid side by side where the world's rules have it
//! (world/rules/creepPlaces.wgsl), so that together they are a floor of it.
use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{cos, sin};

use super::habit::Habit;
use super::{COLOURS, Card, Climber, Flat, V3, half_of, leaves, long_of, lot_of};
use crate::flora::year::{Look, LookNow, look_now};
use crate::flora::{self, Plant, cacti, plant_of};
use crate::grow::{add, mul, unit};
use crate::mesh::Mesh;
use crate::place::lerp;
use crate::species::seed_in;
use crate::things::Ball;

/// Its patches' own numbers.
const MODEL: u32 = 6150;
/// How many patches are made.
pub const EACH: usize = 4;
/// How big one is, m, its least and how much more: its model is of a middling one, as it lies.
pub const SIZED: [f64; 2] = [0.85, 0.3];

/// A world's own: its climber, its tones and its shoots', how long its leaves are and its loose cards; what the things' block is told of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    seed: u32,
    its: Climber,
    cols: ([V3; 2], V3),
    long: [f64; 2],
    pub scale: f64,
    pub ball: Ball,
    pub mean: V3,
}
impl Patch {
    /// A world's, from the climber that creeps there.
    pub fn of(seed: u32, its: Climber) -> Patch {
        let cols = crate::pigment::crept(its.cols, &mut Stream::new(seed, COLOURS));
        let long = long_of(&its, Habit::of(seed, 0.5, &crate::dhd::told::place_at(0.0)).leaf);
        let scale = 1.0 / (SIZED[0] + 0.5 * SIZED[1]);
        let mean = mul(add(cols.0[0], cols.0[1]), 0.46);
        let mut p = Patch { seed, its, cols, long, scale, ball: Ball::NONE, mean };
        let all = p.plants();
        p.ball = cacti::ball_from(&all.iter().map(|p| &p.full[..]).collect::<Vec<_>>(), p.scale);
        p
    }
    /// Its four, each in full and at its middle level.
    pub fn plants(&self) -> Vec<Plant> {
        (0..EACH).map(|nth| plant_of(|l| self.one(nth, usize::from(l.mid)))).collect()
    }
    fn one(&self, nth: usize, level: usize) -> flora::Mesh {
        let r = &mut Stream::new(seed_in(self.seed, nth as u32), MODEL);
        let (many, turn) = (4 + nth % 2, r.share());
        let mut flats = Vec::new();
        for i in 0..=many {
            let [far, wide, way, tone, light]: [f64; 5] = std::array::from_fn(|_| r.share());
            // (One in the middle over the others' rims, the others round it.)
            let half = half_of(self.long[0], if i == 0 { 0.52 } else { lerp(0.36, 0.55, wide) });
            let (a, off) = (2.0 * PI * ((i as f64 + 0.5 * far) / many as f64 + turn), if i == 0 { 0.0 } else { lerp(0.5, 0.85, far) });
            let lift = if i == 0 { 0.2 } else { 0.07 + 0.09 * way };
            let (c, s) = (cos(2.0 * PI * way), sin(2.0 * PI * way));
            let at = std::array::from_fn(|k| {
                let (u, v) = ((k % 3) as f64 - 1.0, (k / 3) as f64 - 1.0);
                let out = [half * (u * c - v * s), 0.0, half * (u * s + v * c)];
                let rim = 0.5 * (u * u + v * v);
                let p = add([off * cos(a), lerp(lift, 0.012, rim), off * sin(a)], out);
                (p, unit(add([0.0, 1.0, 0.0], mul(out, 0.85 / half))))
            });
            flats.push(Flat { at, young: if tone > 0.72 { 0.5 } else { 0.0 }, lot: lot_of(half, self.long[0]), tone, light: 0.82 + 0.26 * light });
        }
        let cards: Vec<Card> = (0..6)
            .map(|_| {
                let [a, far, way, up, tone, light, size]: [f64; 7] = std::array::from_fn(|_| r.share());
                let (a, off, way) = (2.0 * PI * a, 0.2 + 0.75 * far, 2.0 * PI * way);
                let to = unit([cos(way), 0.15 + 0.5 * up * up, sin(way)]);
                let face = unit([-0.4 * to[0], 1.0, -0.4 * to[2]]);
                Card { hung: None, young: 0.8 * up, a: [off * cos(a), 0.13 - 0.08 * far, off * sin(a)], to, face, long: self.long[1] * (0.75 + 0.4 * size), tone, light: 0.86 + 0.26 * light }
            })
            .collect();
        let mut m = Mesh { out: Vec::new() };
        leaves(&mut m, (&flats, &cards), &self.its, &self.cols, level);
        // (Its own number: a patch's, thinner than what is heaped at a gate, draw/shaders/climbers.wgsl `climbPaint_`.)
        m.out.chunks_exact_mut(flora::STRIDE).for_each(|c| c[9] = crate::mesh::mat::CREEPER + 0.25);
        flora::Mesh { out: m.out, bark: self.its.wood }
    }
    /// The same all year.
    pub fn look(&self) -> LookNow {
        look_now(&[self.picture_look(); 4], 0.0)
    }
    pub fn picture_look(&self) -> Look {
        Look { tone: [[1.0; 3]; 2], leaves: 1.0, bloom: None, fruit: None, on_buds: false }
    }
}

#[cfg(test)]
mod tests {
    use super::super::spread_of;
    use super::*;
    use crate::climbers::{Form, Leaf, Section};
    use crate::flora::STRIDE;

    /// Its four are flat, a couple of metres wide, a few dozen triangles; none like another; the same each time.
    #[test]
    fn its_patches_are_flat_and_few_triangles() {
        let its = Climber { form: Form::Ivy, seed: 5, girth: 0.02, many: 4.0, high: 0.8, long: 0.42, cover: 0.8, load: 0.4, leaf: Leaf::Lobed, section: Section::Round, hand: 1.0, falls: false, cols: [[0.2, 0.32, 0.12], [0.14, 0.24, 0.1]], wood: [0.3, 0.25, 0.2] };
        for seed in 0..12 {
            let p = Patch::of(seed, its);
            assert!(p.ball.radius > 0.7 && p.ball.radius < 1.7, "{:?}", p.ball);
            let all = p.plants();
            for q in &all {
                let (full, mid) = (q.full.len() / STRIDE / 3, q.mid.len() / STRIDE / 3);
                assert!(full <= 60 && mid <= 32 && mid >= 16, "{full} and {mid}");
                assert!(q.full.chunks_exact(STRIDE).all(|c| c[1] < 0.5));
            }
            assert!(all[0].full != all[2].full && all[0].full == p.plants()[0].full);
        }
    }
    /// Some worlds have none over their ground, some floors of it.
    #[test]
    fn so_many_worlds_have_it_over_their_ground() {
        let all: Vec<f64> = (0..400).map(spread_of).collect();
        let of = |f: &dyn Fn(f64) -> bool| all.iter().filter(|v| f(**v)).count();
        assert!((25..110).contains(&of(&|v| v == 0.0)) && of(&|v| v > 0.6) > 60 && all.iter().all(|v| (0.0..=1.0).contains(v)), "{} {}", of(&|v| v == 0.0), of(&|v| v > 0.6));
    }
}
