//! Where a creeping plant is on its gate and its DHD, told by its leaves: what greens the metal under them (draw/shaders/worn.wgsl).
use base::sums::length;

use crate::grow::V3;

/// So many parts of the way round.
pub const PARTS: usize = 32;
/// The gate's band, m from its middle, with what stands out of it; how deep one looks before and behind it.
const BAND: [f64; 2] = [2.45, 3.75];
const DEEP: f64 = 0.8;
/// How much of its leaves, m², half covers a part of the ring, and the DHD.
const HALF: f64 = 0.3;
const DHD_HALF: f64 = 0.5;

/// How much of it is on each part of the ring, from its top on by its right; on the DHD: 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Traces {
    pub round: [f32; PARTS],
    pub dhd: f32,
}
/// By its leaves, each where it is and how wide, m²; the gate's middle, m over its ground; where the DHD stands.
pub(super) fn traces(leaves: impl Iterator<Item = (V3, f64)>, gate: f64, dhd: V3) -> Traces {
    let (mut round, mut on_dhd) = ([0.0; PARTS], 0.0);
    for (p, wide) in leaves {
        let (x, y) = (p[0], p[1] - gate);
        if p[2].abs() < DEEP && (BAND[0]..BAND[1]).contains(&length([x, y, 0.0])) {
            let turn = (base::sums::atan2(x, y) / std::f64::consts::TAU).rem_euclid(1.0);
            round[(turn * PARTS as f64) as usize % PARTS] += wide;
        } else if length([p[0] - dhd[0], 0.0, p[2] - dhd[2]]) < 0.8 && p[1] > dhd[1] + 0.1 {
            on_dhd += wide;
        }
    }
    let share = |much: f64, half: f64| (much / (much + half)) as f32;
    let soft = |k: usize| 0.5 * round[k] + 0.25 * (round[(k + 1) % PARTS] + round[(k + PARTS - 1) % PARTS]);
    Traces { round: std::array::from_fn(|k| share(soft(k), HALF)), dhd: share(on_dhd, DHD_HALF) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A leaf on the ring's right greens its right, none its left; one in its opening or away from it, nothing; one on the DHD, the DHD alone.
    #[test]
    fn the_metal_is_green_where_its_leaves_are() {
        let (gate, dhd) = (2.1, [1.0, 0.0, 6.0]);
        let on = traces([([3.0, gate, 0.1], 0.6)].into_iter(), gate, dhd);
        assert!(on.round[8] > 0.4 && on.round[24] == 0.0 && on.round[0] == 0.0 && on.dhd == 0.0, "{on:?}");
        let off = traces([([0.5, gate, 0.1], 0.6), ([3.0, gate, 2.0], 0.6)].into_iter(), gate, dhd);
        assert_eq!(off, Traces::default());
        assert!(traces([([1.2, 0.6, 6.1], 0.6)].into_iter(), gate, dhd).dhd > 0.4);
    }
}
