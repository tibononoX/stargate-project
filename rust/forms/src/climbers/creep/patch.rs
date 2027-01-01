//! What creeps over the ground of a world's woods (docs/rust-plan/22-how-plants-look/08): the plant its gates wear (`super`), in patches a metre or two
//! wide, a few flat mats of its leaves, its runners over them and out past them, a leaf at each of their joints; four of them, laid side by side where the world's rules have it
//! (world/rules/creepPlaces.wgsl), so that together they are a floor of it.
use std::f64::consts::PI;

use base::stream::Stream;
use base::sums::{cos, sin};

use super::habit::Habit;
use super::{Card, Climber, Flat, Rope, Season, V3, half_of, leaves, long_of, lot_of, rope};
use crate::flora::year::{Look, LookNow};
use crate::flora::{self, Plant, cacti, plant_of};
use crate::grow::{add, mul, unit};
use crate::mesh::{Mesh, mat};
use crate::place::lerp;
use crate::species::seed_in;
use crate::things::Ball;

/// Its patches' own numbers.
const MODEL: u32 = 6150;
/// How many patches are made.
pub const EACH: usize = 4;
/// How big one is, m, its least and how much more: its model is of a middling one, as it lies.
pub const SIZED: [f64; 2] = [0.85, 0.3];

/// Its runners: how many a patch has, how thick at their foot, m; so many joints each.
const RUNNERS: usize = 3;
const GIRTH: f64 = 0.017;
const JOINTS: usize = 7;

/// A world's own: its climber, its colours and its year, how long its leaves are and its loose cards; what the things' block is told of it.
#[derive(Clone, Debug, PartialEq)]
pub struct Patch {
    seed: u32,
    pub its: Climber,
    pub season: Season,
    long: [f64; 2],
    pub scale: f64,
    pub ball: Ball,
    pub mean: V3,
}
impl Patch {
    /// A world's, from the climber that creeps there.
    pub fn of(seed: u32, its: Climber, season: Season) -> Patch {
        let long = long_of(&its, Habit::of(seed, 0.5, &crate::dhd::told::place_at(0.0)).leaf);
        let scale = 1.0 / (SIZED[0] + 0.5 * SIZED[1]);
        let mean = mul(add(season.cols[0], season.cols[1]), 0.46);
        let mut p = Patch { seed, its, season, long, scale, ball: Ball::NONE, mean };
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
            let (a, off) = (2.0 * PI * ((i as f64 + 0.5 * far) / many as f64 + turn), if i == 0 { 0.0 } else { lerp(0.42, 0.72, far) });
            let lift = if i == 0 { 0.2 } else { 0.07 + 0.09 * way };
            // (Longer than wide, the way it went: none alone is a round disc.)
            let ((c, s), [far_out, across]) = ((cos(a + way - 0.5), sin(a + way - 0.5)), if i == 0 { [1.0; 2] } else { [1.2, lerp(0.72, 0.95, light)] });
            let at = std::array::from_fn(|k| {
                let (u, v) = ((k % 3) as f64 - 1.0, (k / 3) as f64 - 1.0);
                let (x, z) = (u * far_out, v * across);
                let out = [half * (x * c - z * s), 0.0, half * (x * s + z * c)];
                let rim = 0.5 * (u * u + v * v);
                let p = add([off * cos(a), lerp(lift, 0.012, rim), off * sin(a)], out);
                (p, unit(add([0.0, 1.0, 0.0], mul(out, 0.85 / half))))
            });
            flats.push(Flat { at, young: 0.0, lot: lot_of(half, self.long[0]), tone, light: 0.82 + 0.26 * light });
        }
        let (runners, cards) = self.runners(r, turn);
        let mut m = Mesh { out: Vec::new() };
        leaves(&mut m, (&flats, &cards), &self.its, &(self.season.cols, self.season.shoot), level);
        if level == 0 {
            let radii: [f64; JOINTS] = std::array::from_fn(|i| GIRTH * lerp(1.0, 0.45, i as f64 / (JOINTS - 1) as f64));
            for pts in &runners {
                rope(&mut m, &Rope { pts, radii: &radii, sides: 3, flat: 1.0, twist: 0.0, aside: None }, std::array::from_fn(|k| 0.62 * self.its.wood[k] + 0.35 * self.season.cols[0][k]), mat::ROPE + 0.449);
            }
        }
        // (Its own number, each of the four its own: a patch's leaves are thinner than what is heaped at a gate, and its mats' rims run out in lobes of its own,
        // draw/shaders/climbers.wgsl `climbRim_`. What of it falls is told by its look, not its material.)
        let own = 0.2 + 0.05 * nth as f64;
        m.out.chunks_exact_mut(flora::STRIDE).for_each(|c| c[9] = if c[9] < mat::CREEPER { mat::ROPE } else { mat::CREEPER } + own);
        flora::Mesh { out: m.out, bark: self.its.wood }
    }
    /// Its runners, from about its middle over its mats and out past them, swerving; and what they bear, a leaf or a spray of them at each joint, one side then the
    /// other, the youngest at their ends. (Its stems unseen, it looked like leaves fallen from the trees: the owner, 2026-12-26.)
    fn runners(&self, r: &mut Stream, turn: f64) -> (Vec<[V3; JOINTS]>, Vec<Card>) {
        let mut cards = Vec::new();
        let all = (0..RUNNERS).map(|k| {
            let [aside, far, swerve, bend, first]: [f64; 5] = std::array::from_fn(|_| r.share());
            let a = 2.0 * PI * ((k as f64 + 0.7 * aside) / RUNNERS as f64 + turn);
            let (long, curl) = (lerp(1.05, 1.5, far), 1.5 * (swerve - 0.5));
            let pts: [V3; JOINTS] = std::array::from_fn(|i| {
                let u = i as f64 / (JOINTS - 1) as f64;
                let off = 0.12 + (long - 0.12) * u;
                let a = a + curl * u + 0.2 * sin(5.0 * u + 6.0 * bend);
                [off * cos(a), 0.018 + 0.2 * base::sums::power(1.0 - (off / 0.95).min(1.0), 1.4), off * sin(a)]
            });
            for i in (1..JOINTS).filter(|i| i % 2 == 1 || *i > 4) {
                let [tilt, tone, light, size]: [f64; 4] = std::array::from_fn(|_| r.share());
                let u = i as f64 / (JOINTS - 1) as f64;
                let way = unit(add(pts[i], mul(pts[i - 1], -1.0)));
                let side = if (i / 2 % 2 == 0) == (first < 0.5) { 1.0 } else { -1.0 };
                // (At its end on ahead; else out to one side.)
                let out = if i + 1 == JOINTS { way } else { unit([way[0] - 1.6 * side * way[2], 0.0, way[2] + 1.6 * side * way[0]]) };
                let to = unit([out[0], 0.12 + 0.4 * tilt * tilt, out[2]]);
                let face = unit([-0.4 * to[0], 1.0, -0.4 * to[2]]);
                let long = self.long[1] * lerp(1.05, 0.6, u) * (0.8 + 0.4 * size);
                cards.push(Card { hung: None, young: crate::place::clamp((u - 0.6) / 0.4) * (0.4 + 0.5 * tilt), a: pts[i], to, face, long, tone, light: 0.86 + 0.26 * light });
            }
            pts
        });
        (all.collect(), cards)
    }
    /// At `phase` of its year (0 its spring's equinox): green all year, or turned and fallen as its host's leaves are, its runners left bare.
    pub fn look(&self, phase: f64) -> LookNow {
        let ([tone_a, tone_b], leaves) = self.season.at(phase);
        LookNow { tone_a, tone_b, leaves, bloom: [0.0; 4], fruit: [0.0; 4], buds: 0.0 }
    }
    /// What its mean is multiplied by then, from afar.
    pub fn look_seen(&self, now: &LookNow) -> V3 {
        mul(add(now.tone_a, now.tone_b), 0.5)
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

    /// Its four are flat, a couple of metres wide, under two hundred triangles; none like another; the same each time.
    #[test]
    fn its_patches_are_flat_and_few_triangles() {
        let its = Climber { form: Form::Ivy, seed: 5, girth: 0.02, many: 4.0, high: 0.8, long: 0.42, cover: 0.8, load: 0.4, leaf: Leaf::Lobed, section: Section::Round, hand: 1.0, falls: false, cols: [[0.2, 0.32, 0.12], [0.14, 0.24, 0.1]], wood: [0.3, 0.25, 0.2] };
        for seed in 0..12 {
            let p = Patch::of(seed, its, Season::of(seed, &its, None));
            assert!(p.ball.radius > 0.7 && p.ball.radius < 1.9, "{:?}", p.ball);
            let all = p.plants();
            for q in &all {
                let (full, mid) = (q.full.len() / STRIDE / 3, q.mid.len() / STRIDE / 3);
                assert!(full <= 200 && (16..=40).contains(&mid), "{full} and {mid}");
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
