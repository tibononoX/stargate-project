//! Planetshine: the light a body's sunlit face sends to a place over it, from its ground to far out in space by one sum (docs/rust-plan/15-the-new-light, part 12, G5c).
use base::sums::{cos, sin};
use std::f64::consts::PI;

use crate::light::{V3, each, lum};
use crate::vec3::{add3, cross3, dot3, scale3, unit3};

/// The light that comes to a place from a face of some width, as what it lights takes it: all of it whichever way it comes by colour, and by colour which way it goes on
/// the whole. Two of them together are their sums.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Shine {
    pub all: V3,
    pub ways: [V3; 3],
}
/// How it is told a thing it lights: the way it comes from on the whole, what it gives a face turned there, the sine of half its width (1: half of all there is to see).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ShineTold {
    pub way: V3,
    pub on: V3,
    pub wide: f64,
}
/// How finely a face is summed: rings from under the place to the edge, places round each.
const FINE: [usize; 2] = [14, 32];

impl Shine {
    /// Of level ground that sends up `gives` everywhere under one's feet, `up` away from it.
    pub fn of_ground(up: V3, gives: V3) -> Shine {
        Shine { all: gives.map(|c| 2.0 * c), ways: gives.map(|c| scale3(up, -c)) }
    }
    /// Of a ball so far off (its middle, its radii, over 1) the way against `up`: `gives`, what the place of it that way from its middle sends up, as level ground would. Its
    /// rings are cut from the way to its sun, `by`, so that nothing steps as one goes round it.
    pub fn of_ball(far: f64, up: V3, by: V3, gives: impl Fn(V3) -> V3) -> Shine {
        let far = far.max(1.0 + 1e-9);
        let side = add3(by, scale3(up, -dot3(by, up)));
        let side = if dot3(side, side) > 1e-12 { unit3(side) } else { unit3(cross3(up, if up[0].abs() < 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] })) };
        let other = cross3(up, side);
        let least = (1.0 - 1.0 / (far * far)).max(0.0).sqrt();
        // (Of a ball far away 1 - `least` itself, a small difference of two near 1.)
        let cap = 1.0 / (far * far) / (1.0 + least);
        let share = 2.0 * cap / (FINE[0] * FINE[1]) as f64;
        let mut out = Shine::default();
        for r in 0..FINE[0] {
            let under = 1.0 - cap * (r as f64 + 0.5) / FINE[0] as f64;
            let flat = ((1.0 - under) * (1.0 + under)).max(0.0).sqrt();
            let along = far * under - (1.0 - far * far * flat * flat).max(0.0).sqrt();
            for a in 0..FINE[1] {
                let round = 2.0 * PI * (a as f64 + 0.5) / FINE[1] as f64;
                let way = add3(scale3(up, -under), add3(scale3(side, flat * cos(round)), scale3(other, flat * sin(round))));
                let its = gives(unit3(add3(scale3(up, far), scale3(way, along))));
                out = each_of(&out, |c| (out.all[c] + share * its[c], add3(out.ways[c], scale3(way, share * its[c]))));
            }
        }
        out
    }
    pub fn with(&self, o: &Shine) -> Shine {
        each_of(self, |c| (self.all[c] + o.all[c], add3(self.ways[c], o.ways[c])))
    }
    pub fn times(&self, k: f64) -> Shine {
        each_of(self, |c| (self.all[c] * k, scale3(self.ways[c], k)))
    }
    /// `down`: which way it is told from where there is none.
    pub fn told(&self, down: V3) -> ShineTold {
        let to: V3 = each(|i| lum(each(|c| self.ways[c][i])));
        let (long, all) = (dot3(to, to).sqrt(), lum(self.all));
        if all <= 0.0 || long <= 1e-9 * all {
            return ShineTold { way: down, on: [0.0; 3], wide: 1.0 };
        }
        let way = scale3(to, 1.0 / long);
        // (A round face as wide as `edge`, a cosine, sends (1 + `edge`) / 2 of its light one way.)
        let edge = (2.0 * long / all - 1.0).clamp(0.0, 1.0);
        ShineTold { way, on: each(|c| dot3(self.ways[c], way).max(0.0)), wide: (1.0 - edge * edge).max(0.0).sqrt() }
    }
}
fn each_of(_: &Shine, f: impl Fn(usize) -> (f64, V3)) -> Shine {
    let [r, g, b] = [f(0), f(1), f(2)];
    Shine { all: [r.0, g.0, b.0], ways: [r.1, g.1, b.1] }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::heavens::planetshine;

    const UP: V3 = [0.0, 1.0, 0.0];
    fn sun(deg: f64) -> V3 {
        [cos(deg * PI / 180.0), sin(deg * PI / 180.0), 0.0]
    }
    fn lit(by: V3) -> impl Fn(V3) -> V3 {
        move |n| [dot3(n, by).max(0.0); 3]
    }
    #[test]
    fn near_it_is_the_ground_s_and_far_the_ball_s() {
        // (Every place alike, from just over it: as of level ground.)
        let (near, ground) = (Shine::of_ball(1.0 + 1e-7, UP, sun(30.0), |_| [0.3, 0.2, 0.1]).told(UP), Shine::of_ground(UP, [0.3, 0.2, 0.1]).told(UP));
        assert!((near.on[0] - ground.on[0]).abs() < 2e-3 && near.way[1] < -0.9999 && near.wide > 0.999 && ground.wide == 1.0, "{near:?} {ground:?}");
        // (From as far as a moon, by its phase as a Lambert ball's.)
        for deg in [90.0, 40.0, 0.0, -40.0] {
            let (told, moon) = (Shine::of_ball(60.0, UP, sun(deg), lit(sun(deg))).told(UP), planetshine([0.0, 60.0, 0.0], sun(deg), 1.0));
            // (That one's from without end: from 60 radii a thin crescent is a little thinner.)
            assert!((told.on[1] / moon - 1.0).abs() < if deg < 0.0 { 0.08 } else { 0.04 }, "{deg}: {told:?} {moon}");
        }
    }
    #[test]
    fn it_goes_by_degrees_and_comes_from_the_lit_side() {
        // (Round it from over its noon to over its midnight, 400 km up: never a step, and never none while a lit place is in sight.)
        let at = |deg: f64| Shine::of_ball(1.0627, UP, sun(deg), lit(sun(deg))).told([0.0, -1.0, 0.0]);
        let mut was = at(90.0);
        for k in 1..=240 {
            let deg = 90.0 - 0.5 * f64::from(k);
            let now = at(deg);
            assert!((now.on[1] - was.on[1]).abs() < 0.012, "{deg}: {was:?} {now:?}");
            assert!(now.on[1] == 0.0 || dot3(now.way, was.way) > 0.997, "{deg}: {was:?} {now:?}");
            was = now;
        }
        // (Its sun 10 degrees under the land below: that land is dark, the edge toward the sun is not.)
        let late = at(-10.0);
        assert!(late.on[1] > 5e-4 && late.way[0] > 0.5 && late.wide < 0.8, "{late:?}");
        assert_eq!(at(-60.0).on, [0.0; 3], "wholly in the dark");
    }
}
