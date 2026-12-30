//! Each kind of star's own glare in the eye, out in space (docs/rust-plan/19-the-suns/11-the-glare-in-space.md): the owner's choices of 2026-12-30, drawn by
//! `sunHalo_` (draw/shaders/halo.wgsl). As it is shown, whatever the eye's opening: a glow so strong at its star's edge, half of it so far out, in degrees.
use base::sums::{exp, log, pow, smooth};
use rules::light::{V3, each};
use rules::stars::{Star, StellarKind};
use std::f64::consts::PI;

use super::faces::four;

/// How it goes with the distance (the owner: "When you're very far the glare should be faint, as you get closer, it should get stronger until the star isn't a single dot
/// anymore"). Farther than its own world, by that power of the light left: how strong, how wide, and no narrower than such a share.
const FARTHER: [f64; 2] = [0.35, 0.12];
const NARROWEST: f64 = 0.3;
/// Nearer, by that power of how much more comes, till its disc is so wide, its radius in radians, or so much more has come: one a point almost to its ground.
const NEARER: [f64; 2] = [0.15, 0.1];
const A_DISC: f64 = PI / 180.0;
const MOST_LIGHT: f64 = 30.0;
/// From such a disc to such a disc it draws back to an edge, so much of it left; round a dead star less, for what stands round it to be seen.
const DRAWS_BACK: [f64; 2] = [2.0 * PI / 180.0, 6.0 * PI / 180.0];
const EDGE_LEFT: f64 = 0.35;
const DEAD_LEFT: f64 = 0.05;

/// As the owner chose it, seen from its own world's way round it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub(super) struct Halo {
    strong: f64,
    /// Half as strong so far out, and how fast it goes there.
    reach: f64,
    steep: f64,
    /// It begins no nearer its star's middle than that: one narrower is a point in it.
    from: f64,
    /// Its colour by its star, before it goes to `outer`; how white it is at first.
    tone: V3,
    outer: V3,
    white: f64,
    /// How much sooner it is gone across its poles, and along them.
    pressed: [f64; 2],
    /// A long point over each pole: how strong, how long, how wide at its foot.
    points: V3,
    /// Broken shells: how strong, how far out, how thick; less than none: an even haze to there.
    shells: V3,
    /// How much is left from close.
    left: f64,
}
/// A star's own colour, deep: what a glow is some way out.
fn deep(tone: V3) -> V3 {
    tone.map(|c| pow(c, 1.6))
}
impl Halo {
    const NONE: Halo = Halo { strong: 0.0, reach: 1.0, steep: 2.3, from: 0.0, tone: [1.0; 3], outer: [1.0; 3], white: 0.45, pressed: [1.0; 2], points: [0.0; 3], shells: [0.0; 3], left: EDGE_LEFT };

    fn soft([strong, reach, steep]: V3, tone: V3) -> Halo {
        Halo { strong, reach, steep, tone: deep(tone), outer: deep(tone), ..Halo::NONE }
    }
    pub fn of(star: &Star) -> Halo {
        let dead = |from: f64, halo: Halo| Halo { from, left: DEAD_LEFT, ..halo };
        match star.kind {
            StellarKind::Main => Halo::burning(star.temperature),
            StellarKind::Giant | StellarKind::Supergiant => Halo::soft([0.786, 0.309, 1.7], [1.0, 0.5, 0.2]),
            StellarKind::WolfRayet => Halo { from: 0.05, outer: [0.65, 0.12, 0.6], ..Halo::soft([0.96, 0.92, 2.3], [0.62, 0.66, 1.0]) },
            StellarKind::WhiteDwarf => Halo { from: 0.09, outer: [0.35, 0.5, 1.0], shells: [0.057, 1.76, -1.0], ..Halo::soft([0.152, 0.385, 2.2], [0.88, 0.94, 1.0]) },
            StellarKind::BrownDwarf => Halo { outer: [0.35, 0.02, 0.2], white: 0.07, ..Halo::soft([0.43, 0.76, 1.7], [0.85, 0.2, 0.13]) },
            StellarKind::NeutronStar => dead(0.05, Halo { outer: [0.2, 0.35, 1.0], points: [1.049, 1.6, 0.104], ..Halo::soft([0.918, 0.4, 2.3], [0.68, 0.82, 1.0]) }),
            // ("keep the halo but remove the two rays".)
            StellarKind::Pulsar => dead(0.12, Halo { outer: [0.25, 0.3, 1.0], pressed: [3.2, 1.0], ..Halo::soft([1.393, 0.712, 2.3], [0.62, 0.76, 1.0]) }),
            StellarKind::Magnetar => dead(0.12, Halo { shells: [2.212, 0.131, 0.016], ..Halo::soft([2.212, 0.05, 2.3], [0.76, 0.55, 1.0]) }),
            StellarKind::BlackHole => Halo { white: 0.0, pressed: [1.0, 3.2], left: DEAD_LEFT, ..Halo::soft([0.45, 1.425, 2.3], [1.0, 0.68, 0.38]) },
        }
    }
    /// One on the main sequence, between two of those chosen by its warmth.
    fn burning(kelvin: f64) -> Halo {
        let own = |kelvin: f64, how: V3, tone: V3, outer: Option<V3>| (log(kelvin), Halo { outer: outer.unwrap_or(deep(tone)), ..Halo::soft(how, tone) });
        let all = [
            own(3200.0, [1.573, 0.249, 1.7], [1.0, 0.45, 0.24], None),
            own(4700.0, [1.887, 0.4, 2.3], [1.0, 0.74, 0.45], None),
            own(5800.0, [1.196, 0.475, 1.7], [1.0, 0.93, 0.8], None),
            own(8800.0, [1.946, 0.202, 1.7], [0.84, 0.91, 1.0], Some([0.3, 0.5, 1.0])),
            own(20_000.0, [0.63, 1.52, 2.3], [0.5, 0.7, 1.0], Some([0.35, 0.12, 0.95])),
        ];
        let at = log(kelvin.max(1.0)).clamp(all[0].0, all[4].0);
        let k = all.iter().rposition(|a| a.0 <= at).unwrap_or(0).min(3);
        let ((from, a), (to, b)) = (all[k], all[k + 1]);
        let share = (at - from) / (to - from);
        let mix = |a: f64, b: f64| a + (b - a) * share;
        Halo { strong: mix(a.strong, b.strong), reach: exp(mix(log(a.reach), log(b.reach))), steep: mix(a.steep, b.steep), from: 0.05, tone: each(|c| mix(a.tone[c], b.tone[c])), outer: each(|c| mix(a.outer[c], b.outer[c])), ..a }
    }
    /// How much stronger and how much wider it is than from its own world, where its light is so many times what it is there and its disc so wide, its radius in radians.
    fn by_distance(&self, light: f64, wide: f64) -> [f64; 2] {
        if light < 1.0 {
            let l = light.max(1e-30);
            return [pow(l, FARTHER[0]), pow(l, FARTHER[1]).max(NARROWEST)];
        }
        let more = light.min((A_DISC / wide.max(1e-12)).powi(2) * light).clamp(1.0, MOST_LIGHT);
        let back = 1.0 + (self.left - 1.0) * smooth(DRAWS_BACK[0], DRAWS_BACK[1], wide);
        [pow(more, NEARER[0]) * back, pow(more, NEARER[1])]
    }
    /// What the card is told of it, `much` of it there (`sunHalo_`, whose lines say what each is).
    pub fn told(&self, much: f64, light: f64, wide: f64) -> [[f32; 4]; 5] {
        let [strong, reach] = self.by_distance(light, wide);
        let strong = much * strong;
        if self.strong * strong < 1e-3 {
            return [[0.0; 4]; 5];
        }
        let from = wide.to_degrees().max(self.from * reach);
        let ([point, long, foot], [shell, at, thick]) = (self.points, self.shells);
        [
            four([self.strong * strong, self.reach * reach, self.steep], from),
            four(self.tone, self.white),
            four(self.outer, point * strong),
            four([self.pressed[0], self.pressed[1], long * reach], foot * reach),
            four([shell * strong, at * reach, thick * reach], 0.0),
        ]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Flown to from far away, a star's glare is faint, then stronger and stronger until it is a disc, and draws back to an edge as that fills the view; never by a jump.
    #[test]
    fn stronger_as_one_comes_until_it_is_a_disc() {
        let sun = Halo::burning(5800.0);
        let home = 0.27f64.to_radians();
        // (So many times as far as its world is.)
        let at = |far: f64| sun.by_distance(far.powi(-2), (home / far).min(1.5));
        let ways: Vec<f64> = (0..=900).map(|k| 1000.0 * (0.02f64 / 1000.0).powf(f64::from(k) / 900.0)).collect();
        assert!(at(1000.0)[0] < 0.01 && at(40.0)[0] < 0.1 && (at(1.0)[0] - 1.0).abs() < 1e-9, "{:?} {:?}", at(1000.0), at(40.0));
        for w in ways.windows(2) {
            let ([a, x], [b, y]) = (at(w[0]), at(w[1]));
            assert!((a / b - 1.0).abs() < 0.03 && y >= x - 1e-9, "{}: {a} {b}, {x} {y}", w[1]);
            assert!(home / w[1] > DRAWS_BACK[0] || b >= a - 1e-9, "{} fainter as it nears", w[1]);
        }
        assert!(at(0.27)[0] > 1.4 && at(0.02)[0] < 0.6);
    }
    /// The five chosen for the main sequence are met at their own warmth, and nothing jumps between them.
    #[test]
    fn from_one_warmth_to_the_next() {
        assert!((Halo::burning(5800.0).reach - 0.475).abs() < 1e-9 && (Halo::burning(40_000.0).reach - 1.52).abs() < 1e-9 && (Halo::burning(2400.0).strong - 1.573).abs() < 1e-9);
        for k in 0..400 {
            let [a, b] = [k, k + 1].map(|k| Halo::burning(2400.0 * 1.0075f64.powi(k)));
            assert!((a.strong - b.strong).abs() < 0.04 && (a.reach / b.reach - 1.0).abs() < 0.04);
        }
    }
}
