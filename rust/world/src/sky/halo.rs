//! Each kind of star's own glare in the eye, out in space (docs/rust-plan/19-the-suns/11-the-glare-in-space.md): the owner's choices of 2026-12-30, drawn by
//! `sunHalo_` (draw/shaders/halo.wgsl). As it is shown, whatever the eye's opening: a glow so strong at its star's edge, half of it so far out, in degrees.
use base::sums::{exp, log, pow, smooth};
use rules::face::color_of;
use rules::light::{V3, each, lum};
use rules::stars::{Star, StellarKind};
use std::f64::consts::PI;

use super::faces::four;

/// How it goes with the distance (the owner: "When you're very far the glare should be faint, as you get closer, it should get stronger until the star isn't a single dot
/// anymore"), all in one go (theirs too, of the first try: "they don't grow seamlessly as they should"). By that power of the light: how strong, how wide; no narrower than such
/// a share from the farthest. Nearer than its own world it goes on from there at the same pace, slower and slower, to so many times as strong; and to so many times as wide, a
/// point that has farther to go before it is a disc more than a sun.
const BY_LIGHT: [f64; 2] = [0.35, 0.12];
const NARROWEST: f64 = 0.3;
const STRONGEST: f64 = 1.6;
const WIDEST: [f64; 2] = [1.5, 3.0];
/// From a disc so wide, no longer a point, to one so wide, its radius in radians: its own colour comes, it dims from what blinds to what it is from close, and its glare draws back to
/// an edge, all by the one curve (faces.rs; halo.wgsl has the two too), so much of the glare left at the end, or it stood round the ball as a ring brighter than it (the owner: "a
/// darked outline than the glow around it, which is not intented"); round a dead star less, for what stands round it to be seen.
pub(super) const WARMS: [f64; 2] = [0.12 * PI / 180.0, 11.0 * PI / 180.0];
/// Where it is no point any more, its radius in radians: as strong as it gets.
const A_DISC: f64 = 0.3 * PI / 180.0;
/// How near a star is, 0 to 1, from a disc so wide to one so wide: at one pace all the way in, eased at both ends alone.
pub(super) fn comes_near([from, to]: [f64; 2], wide: f64) -> f64 {
    const EASED: f64 = 0.3;
    let x = ((log(wide.max(1e-12)) - log(from)) / (log(to) - log(from))).clamp(0.0, 1.0);
    let eases = |x: f64| x * x / (2.0 * EASED * (1.0 - EASED));
    if x < EASED { eases(x) } else if x > 1.0 - EASED { 1.0 - eases(1.0 - x) } else { (x - 0.5 * EASED) / (1.0 - EASED) }
}
const EDGE_LEFT: f64 = 0.2;
const DEAD_LEFT: f64 = 0.1;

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
    /// How much is left from close.
    left: f64,
}
/// A star's own colour, deep: what a glow is some way out.
fn deep(tone: V3) -> V3 {
    tone.map(|c| pow(c, 1.6))
}
/// The colour of the light a star casts, on a world as in its sky, the Sun's white, as bright as 1: by its spectrum, as `color_of` has it, on the main sequence and a giant's; any other's leans as much
/// to what the owner chose its glare to be, so that its world is lit by the star that is seen over it, a magnetar's by violet.
pub(super) fn cast_color(star: &Star) -> V3 {
    let own = color_of(star);
    if matches!(star.kind, StellarKind::Main | StellarKind::Giant | StellarKind::Supergiant) || star.temperature <= 0.0 {
        return own;
    }
    let tone = Halo::of(star).tone;
    let both: V3 = each(|c| pow(own[c].max(0.0) * tone[c] / lum(tone), 0.5));
    both.map(|v| v / lum(both))
}

/// How much deeper a dead star's tone is by its ball, by that power more: as blue as that is shown.
const DEEPENS: f64 = 0.7;
/// A giant hotter than that, K, is none of the red ones the owner chose a glare for.
const REDDEST: f64 = 6500.0;

impl Halo {
    const NONE: Halo = Halo { strong: 0.0, reach: 1.0, steep: 2.3, from: 0.0, tone: [1.0; 3], outer: [1.0; 3], white: 0.45, left: EDGE_LEFT };

    fn soft([strong, reach, steep]: V3, tone: V3) -> Halo {
        Halo { strong, reach, steep, tone: deep(tone), outer: deep(tone), ..Halo::NONE }
    }
    pub fn of(star: &Star) -> Halo {
        let dead = |from: f64, halo: Halo| Halo { from, left: DEAD_LEFT, ..halo };
        match star.kind {
            StellarKind::Main => Halo::burning(star.temperature),
            // (A blue supergiant is no red one: as blue as others so hot.)
            StellarKind::Giant | StellarKind::Supergiant if star.temperature > REDDEST => Halo::burning(star.temperature),
            StellarKind::Giant | StellarKind::Supergiant => Halo::soft([0.786, 0.309, 1.7], [1.0, 0.5, 0.2]),
            StellarKind::WolfRayet => Halo { from: 0.05, outer: [0.65, 0.12, 0.6], ..Halo::soft([0.96, 0.92, 2.3], [0.62, 0.66, 1.0]) },
            StellarKind::WhiteDwarf => Halo { from: 0.05, outer: [0.35, 0.5, 1.0], ..Halo::soft([0.75, 0.3, 2.0], [0.88, 0.94, 1.0]) },
            StellarKind::BrownDwarf => Halo { outer: [0.35, 0.02, 0.2], white: 0.07, ..Halo::soft([0.43, 0.76, 1.7], [0.85, 0.2, 0.13]) },
            // ("more like pulsars": smaller and paler. Round, as all are: "I don't like elliptical glare".)
            StellarKind::NeutronStar => dead(0.08, Halo { outer: [0.25, 0.4, 1.0], ..Halo::soft([1.1, 0.5, 2.1], [0.78, 0.88, 1.0]) }),
            // ("keep the halo but remove the two rays".)
            StellarKind::Pulsar => dead(0.12, Halo { outer: [0.25, 0.3, 1.0], ..Halo::soft([1.393, 0.712, 2.3], [0.62, 0.76, 1.0]) }),
            // ("a bit more in the blue/violet to differentiate them from neutron and pulsar".)
            StellarKind::Magnetar => dead(0.1, Halo { outer: [0.36, 0.06, 1.0], white: 0.2, ..Halo::soft([1.15, 0.5, 2.2], [0.68, 0.42, 1.0]) }),
            StellarKind::BlackHole => Halo { white: 0.0, left: DEAD_LEFT, ..Halo::soft([0.45, 1.2, 2.1], [1.0, 0.68, 0.38]) },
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
        let l = log(light.max(1e-30));
        // (How much light more it has to give yet, from its world, before it is a disc: a sun some 14 times, a dead star ten thousand million.)
        let to_go = 2.0 * log(A_DISC / wide.max(1e-12)) + l;
        let widest = WIDEST[0] + (WIDEST[1] - WIDEST[0]) * smooth(3.0, 20.0, to_go);
        // (As steep by its world on either side, and never past the most.)
        let slows = |power: f64, most: f64| exp(log(most) * (1.0 - exp(-power * l / log(most))));
        let grows = if l < 0.0 { [exp(BY_LIGHT[0] * l), NARROWEST + (1.0 - NARROWEST) * exp(BY_LIGHT[1] * l / (1.0 - NARROWEST))] } else { [slows(BY_LIGHT[0], STRONGEST), slows(BY_LIGHT[1], widest)] };
        let back = 1.0 + (self.left - 1.0) * comes_near(WARMS, wide);
        [grows[0] * back, grows[1]]
    }
    /// What the card is told of it, `much` of it there (`sunHalo_`, whose lines say what each is). `fire`: its star's colour from close, and how much of it is come to: it is of
    /// that one too, paler by its disc. (None: a dead one's, whose own deepens to its ball's, its white gone as well, or it lay round a blue ball as a ring of cream.)
    pub fn told(&self, much: f64, light: f64, wide: f64, (fire, warm): (Option<V3>, f64)) -> [[f32; 4]; 3] {
        let [strong, reach] = self.by_distance(light, wide);
        let strong = self.strong * much * strong;
        if strong < 1e-3 {
            return [[0.0; 4]; 3];
        }
        let to = |own: V3, power: f64| fire.map_or_else(|| own.map(|c| pow(c, 1.0 + DEEPENS * warm)), |fire| each(|c| own[c] + (pow(fire[c], power) - own[c]) * warm));
        // (From its disc's edge; softer in its own middle, or it lay round a point as a little ball.)
        [four([strong, self.reach * reach, self.steep], wide.to_degrees()), four(to(self.tone, 0.6), self.white * (1.0 - warm)), four(to(self.outer, 1.0), (self.from * reach).max(1e-3))]
    }
}

#[cfg(test)]
mod tests {
    use rules::stars::SpectralClass;

    use super::*;

    /// Flown to from far away, a star's glare is faint, then stronger and stronger until it is a disc, and draws back to an edge as that fills the view; never by a jump.
    #[test]
    fn stronger_as_one_comes_until_it_is_a_disc() {
        let sun = Halo::burning(5800.0);
        let home = 0.27f64.to_radians();
        // (So many times as far as its world is.)
        let at = |far: f64| sun.by_distance(far.powi(-2), (home / far).min(1.5));
        let ways: Vec<f64> = (0..=900).map(|k| 1000.0 * (0.02f64 / 1000.0).powf(f64::from(k) / 900.0)).collect();
        assert!(at(1000.0)[0] < 0.01 && at(40.0)[0] < 0.1 && (at(1.0)[0] - 1.0).abs() < 0.08, "{:?} {:?}", at(1000.0), at(40.0));
        for w in ways.windows(2) {
            let ([a, x], [b, y]) = (at(w[0]), at(w[1]));
            assert!((a / b - 1.0).abs() < 0.03 && y >= x - 1e-9, "{}: {a} {b}, {x} {y}", w[1]);
            assert!(home / w[1] > A_DISC || b > a && y > x, "{}: no growth as it nears", w[1]);
        }
        assert!(at(0.85)[0] > 1.05 * at(1.0)[0] && at(0.02)[0] < 0.4);
        // (As fast just past its world as just before it.)
        let pace = |far: f64| (at(far * 0.99)[0] / at(far)[0]).ln();
        assert!((pace(1.05) / pace(0.95) - 1.0).abs() < 0.2, "{} {}", pace(1.05), pace(0.95));
    }
    /// A dead star, a point almost to its ground, grows all the way there.
    #[test]
    fn a_point_grows_all_the_way() {
        let home = 8e-8f64;
        let mut was = 0.0;
        for k in 0..=40 {
            let far = 1e-5f64.powf(f64::from(k) / 40.0);
            let own = Halo::soft([1.0; 3], [1.0; 3]).by_distance(far.powi(-2), home / far);
            assert!(own[1] > was * 1.004, "{far}: {} after {was}", own[1]);
            was = own[1];
        }
        assert!(was > 2.4, "{was}");
    }
    /// What a star lights is of the colour its glare is, where that is no black body's; a sun like any other, and a giant, as their spectra have it.
    #[test]
    fn what_it_casts_is_of_its_glare() {
        let star = |kind: StellarKind, temperature: f64| Star {
            id: String::new(), kind, spectral: SpectralClass::G, temperature, mass: 1.0, luminosity: 1.0, radius: 1.0, age: 4.5, activity: 1.0, violence: 1.0, cycle_hours: 1.0,
            cycle_offset: 0.0, disc: None, spin: None, view: None,
        };
        let off = |a: V3, b: V3| (0..3).map(|c| (a[c] - b[c]).abs()).fold(0.0, f64::max);
        for s in [star(StellarKind::Main, 5800.0), star(StellarKind::Main, 25_000.0), star(StellarKind::Giant, 4200.0)] {
            assert!(off(cast_color(&s), color_of(&s)) < 1e-12);
        }
        let magnetar = star(StellarKind::Magnetar, 2.7e6);
        let (is, was, seen) = (cast_color(&magnetar), color_of(&magnetar), Halo::of(&magnetar).tone);
        assert!((lum(is) - 1.0).abs() < 1e-9 && is[0] / is[1] > 1.1 * was[0] / was[1] && is[0] / is[1] < seen[0] / seen[1], "{was:?} to {is:?}, seen {seen:?}");
        // (A blue supergiant's is blue, a red one's red.)
        let tone = |kelvin: f64| Halo::of(&star(StellarKind::Supergiant, kelvin)).tone;
        assert!(tone(25_000.0)[2] > tone(25_000.0)[0] && tone(3600.0)[0] > tone(3600.0)[2]);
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
