//! A sun over its world's edge, one rule from the ground out to space: how far the air turns its light, how much of it is seen, what the air leaves of that
//! (docs/rust-plan/15-the-new-light, part 11; its table `rules::light::rim`).
use base::sums::{asin, sin_cos, smooth};
use rules::heavens::{Heavens, covered};
use rules::light::{V3, each};
use std::f64::consts::PI;

use super::hour::Hour;
use super::{ORBIT_FROM, Sky};

/// How much `Hour::hides` tells of what the world's edge hides of its suns from so high, m: none under where an eye is aloft, all of it in orbit.
pub(super) fn told_from(y: f64) -> f64 {
    smooth(ORBIT_FROM, 2.0 * ORBIT_FROM, y)
}

impl Sky {
    /// By how much what looks so high, radians, from so high, m, is turned down by the air on its way to the eye: one rule from the ground out to space (`rim.wgsl` `rimWay_`
    /// has it the same; the owner, 2026-12-29: "both should be the same effect that gradually and realistically shifts as you go higher"). None from so far that the air is a thread.
    pub fn bent_down(&self, up: f64, y: f64) -> f64 {
        let high = y.max(0.0) / self.radius;
        self.turns.turn(high, up) * (1.0 - smooth(4.0, 12.0, high))
    }
    /// How high what is so high looks from there, degrees.
    fn lift(&self, there: f64, y: f64) -> f64 {
        let there = there * PI / 180.0;
        let most = self.bent_down(self.edge(y)[0], y);
        let (mut under, mut over) = (there, there + most);
        for _ in 0..40 {
            let mid = 0.5 * (under + over);
            if mid - self.bent_down(mid, y) < there { under = mid } else { over = mid }
        }
        over * 180.0 / PI
    }
    /// Where the world ends, seen from so high, m: how high its edge looks, and how high truly is what is seen just over it, radians.
    pub(super) fn edge(&self, y: f64) -> [f64; 2] {
        let looks = self.turns.edge(y.max(0.0) / self.radius);
        [looks, looks - self.bent_down(looks, y)]
    }
    /// How much of a sun's disc is seen over the world's edge from so high, m, its middle so high, radians: of all the light it sends when nothing hides it. Seen
    /// through the rim it is pressed flat, a lens many times as wide as high, as bright a place of it as ever: less of it by as much.
    pub fn seen_past_rim(&self, there: f64, radius: f64, y: f64) -> f64 {
        self.comes(there, radius, y).0
    }
    /// The same, and what the air leaves of the light of what is seen of it, by colour: what its disc is drawn with, so its glare and its beams go by one sum with it.
    pub fn comes(&self, there: f64, radius: f64, y: f64) -> (f64, V3) {
        const PLACES: usize = 48;
        let ([looks, truly], high) = (self.edge(y), y.max(0.0) / self.radius);
        let whole = 1.0 - covered(radius, (PI / 2.0 + truly).max(0.0), PI / 2.0 + there);
        // (High up in the sky it is as round as it is, and of one colour.)
        if there - radius > 0.35 {
            return (whole, self.turns.leaves(high, there));
        }
        if whole <= 0.0 {
            return (0.0, self.turns.leaves(high, looks));
        }
        let at = |t: f64| self.lift(t * 180.0 / PI, y) * PI / 180.0;
        let (low, tall) = (at(there - radius).max(looks), at(there + radius));
        let step = (tall - low) / PLACES as f64;
        let (mut looked, mut true_, mut left) = (0.0, 0.0, [0.0; 3]);
        let mut was = low - self.bent_down(low, y);
        for k in 0..PLACES {
            let a = low + step * (k + 1) as f64;
            let next = a - self.bent_down(a, y);
            let off = 0.5 * (was + next) - there;
            let wide = (radius * radius - off * off).max(0.0).sqrt();
            let leaves = self.turns.leaves(high, a - 0.5 * step);
            left = each(|c| left[c] + leaves[c] * wide * step);
            (looked, true_) = (looked + wide * step, true_ + wide * (next - was));
            was = next;
        }
        if looked <= 0.0 || true_ <= 0.0 {
            return (whole, self.turns.leaves(high, 0.5 * (low + tall)));
        }
        (whole * (looked / true_).clamp(0.0, 1.0), left.map(|c| c / looked))
    }
    /// What is left of its star's light, by colour, on what flies where the eye is, out of the air: what the edge of the world, its moons and all else between let by, and the
    /// air it came through on its way, as deep as it was: red behind a world's rim as it rises, and the less of it, by the one sum its disc is drawn by.
    /// `k`: which of its suns, as `Hour::hides` counts them.
    pub fn sun_out_there(&self, h: &Hour, k: usize, y: f64) -> V3 {
        let (at, radius) = k.checked_sub(1).and_then(|k| h.suns.get(k)).map_or((h.sun.at, h.sun.radius), |s| (s.at, s.radius));
        let (sine, radius) = (at[1].clamp(-1.0, 1.0), radius.max(1e-5));
        let (shows, left) = ((1.0 - h.hides[k]) * self.over_edge(sine, radius, y), self.comes(asin(sine), radius, y).1);
        left.map(|c| c * shows)
    }
    /// The light in its own shadow so far from its middle, m, by its air (`Turns::in_shadow`), as `Hour::umbra` has it: in thousandths of the sun's.
    pub(super) fn shadow_there(&self, h: &Heavens, far: f64) -> V3 {
        if self.airy() { self.turns.in_shadow(far / self.radius, h.sun_radius).map(|c| c / super::bodies::UMBRA_SHARE) } else { [0.0; 3] }
    }
    /// Where a sun is seen from so high, raised by the air: where its glare is.
    pub(super) fn raised(&self, way: V3, y: f64) -> V3 {
        let flat = (way[0] * way[0] + way[2] * way[2]).sqrt();
        if flat < 1e-6 {
            return way;
        }
        let up = self.lift(asin(way[1].clamp(-1.0, 1.0)) * 180.0 / PI, y);
        let (s, c) = sin_cos(up * PI / 180.0);
        [way[0] / flat * c, s, way[2] / flat * c]
    }
    /// How much of a sun's disc is over the planet's edge from so high, m, its middle's height a sine; once in orbit that is told by what hides it (`Hour::hides`).
    pub(super) fn over_edge(&self, sine: f64, radius: f64, y: f64) -> f64 {
        let shows = self.seen_past_rim(asin(sine.clamp(-1.0, 1.0)), radius.max(1e-5), y);
        // (What `Hour::hides` tells of it already, by degrees, is not told twice.)
        let told = 1.0 - told_from(y) * (1.0 - shows);
        if told <= 0.0 { 1.0 } else { shows / told }
    }
}
