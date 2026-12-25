//! Where a star's dark spots lie on its ball: the same for all that draws it (the sky; the star map's program, `draw/shaders/map/made/star.wgsl`, whose rule
//! this is). In pairs along its turn, on both sides of its equator: the more of it they cover, the more there are, the bigger and the nearer its poles.
use base::sums::{cos, sin};

use crate::face::{SPOTS_MOST, Spots};
use crate::vec3::Vec3;
use crate::{TURN, clamp};

/// So many at most.
pub const SPOTS: usize = 14;
/// The most spotted star the rule is told of (1: a spot past the pole, which is nowhere).
const SPOTTED: f64 = 0.9;

/// One of them: the way to its middle (toward the star's zero meridian; a quarter turn on; its north) and its radius, in the star's radii. The second of a
/// pair comes after it as the star turns, smaller.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Spot {
    pub way: Vec3,
    pub wide: f64,
}

/// How spotted a star is, as the rule takes it: 0 to 0.9.
pub fn spotted(s: &Spots) -> f64 {
    SPOTTED * clamp(s.cover / SPOTS_MOST, 0.0, 1.0).sqrt()
}
fn hash(x: u32, y: u32, z: u32) -> f64 {
    let h = x.wrapping_mul(374_761_393).wrapping_add(y.wrapping_mul(668_265_263)).wrapping_add(z.wrapping_mul(1_440_662_683));
    let h = (h ^ (h >> 13)).wrapping_mul(1_274_126_177);
    f64::from((h ^ (h >> 16)) & 65535) / 65535.0
}
/// Its spots, `own` its own number (`Face::own`): put into `out`; how many.
pub fn spots_on(s: &Spots, own: f64, out: &mut [Spot; SPOTS]) -> usize {
    let (much, own) = (spotted(s), own as u32);
    let mut n = 0;
    for k in 0..SPOTS as u32 {
        let pair = (k / 2) * 5;
        let share = |i: u32| hash(pair + i, own, 11);
        if much <= 0.0 || share(0) > 0.18 + 0.82 * much {
            continue;
        }
        let second = f64::from(k & 1);
        let side = if share(3) < 0.5 { -1.0 } else { 1.0 };
        let high = (0.1 + (0.32 + 0.5 * much) * share(2)) * side * (1.0 + 0.14 * second);
        let wide = (0.026 + 0.085 * much) * (0.55 + 0.9 * share(4)) * (1.0 - 0.38 * second);
        let flat = (1.0 - high * high).max(1e-6).sqrt();
        let round = share(1) * TURN + second * (2.1 * wide + 0.05) / flat;
        out[n] = Spot { way: [flat * cos(round), flat * sin(round), high], wide };
        n += 1;
    }
    n
}

#[cfg(test)]
mod tests {
    use super::*;

    fn covering(cover: f64) -> Spots {
        Spots { cover, left: [0.3; 3], belts: [0.1, 0.5] }
    }
    /// The star map's program holds the same rule, number for number.
    #[test]
    fn the_map_lays_them_so() {
        let text = include_str!("../../draw/shaders/map/made/star.wgsl");
        for line in [
            "for (var k: i32 = 0; k < 14 + mp.u_zero; k++)",
            "let h: vec3i = vec3i((k / 2) * 5, i32(mp.u_face.w), 11);",
            "if (hash3(h) > 0.18 + 0.82 * mp.u_face.x)",
            "var a: f32 = hash3(h + vec3i(1, 0, 0)) * 6.2831853;",
            "(0.1 + (0.32 + 0.5 * mp.u_face.x) * hash3(h + vec3i(2, 0, 0))) * select(1.0, -1.0, hash3(h + vec3i(3, 0, 0)) < 0.5)",
            "(0.026 + 0.085 * mp.u_face.x) * (0.55 + 0.9 * hash3(h + vec3i(4, 0, 0))) * (1.0 - 0.38 * second)",
            "z *= 1.0 + 0.14 * second;",
            "a += second * (2.1 * rad + 0.05) / sqrt(1.0 - z * z);",
        ] {
            assert!(text.contains(line), "star.wgsl no longer has: {line}");
        }
    }
    /// The more of a star they cover, the more there are and the bigger; none on a bare one; all on its ball.
    #[test]
    fn a_stormier_star_has_more_and_bigger() {
        let mean = |cover: f64| {
            let (mut many, mut all) = (0, 0.0);
            for own in 0..200 {
                let mut out = [Spot::default(); SPOTS];
                let n = spots_on(&covering(cover), f64::from(own), &mut out);
                many += n;
                for s in &out[..n] {
                    let l: f64 = s.way.iter().map(|c| c * c).sum();
                    assert!((l - 1.0).abs() < 1e-9 && s.wide > 0.0 && s.wide < 0.2, "{s:?}");
                    all += s.wide * s.wide / 4.0;
                }
            }
            (many as f64 / 200.0, all / 200.0)
        };
        assert_eq!(mean(0.0), (0.0, 0.0));
        let (few, much) = (mean(0.004), mean(SPOTS_MOST));
        assert!(few.0 > 1.0 && few.0 < much.0 && much.0 <= 14.0, "{few:?} {much:?}");
        assert!(few.1 < 0.005 && much.1 > 0.015 && much.1 < SPOTS_MOST, "{few:?} {much:?}");
    }
}
