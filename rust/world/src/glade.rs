//! The glade a gate may have before it in a wood (docs/rust-plan/29-where-gates-stand.md, GP4): an open place that begins at the gate and goes out the way it faces, so that
//! one comes out of it before a meadow with the wood round it, and what stands far off over its end. No tree stands in it; its ground is painted as that of any gap
//! in a wood (`rules/glade.wgsl`, the same shape). The land under it is as it was.
use base::sums;

/// How long one is that opens towards something far, m, and one that is but a clearing in its wood: from so much to so much, by its world's seed.
const LONG: [f64; 2] = [300.0, 340.0];
const SHORT: [f64; 2] = [100.0, 140.0];
/// Its middle is so much of its length before the gate; it is so long each way from there, and so wide each side.
const MIDDLE: f64 = 0.46;
const REACH: f64 = 0.54;
const WIDE: f64 = 0.34;
/// How far its edge strays, in two waves of so many radians a metre, by its measure.
const STRAYS: f64 = 0.2;
/// Its trees come back from here to there of its measure, one after another by a chance of their own.
const THINS: [f64; 2] = [0.8, 1.15];

/// How long a world's own is, m, by a share of its seed's.
pub fn long(share: f64) -> f64 {
    sums::mix(LONG[0], LONG[1], share)
}
pub fn short(share: f64) -> f64 {
    sums::mix(SHORT[0], SHORT[1], share)
}
/// Its measure at a place of its gate's chart (x to its right, z the way it faces, m), so long: 0 at its middle, 1 at its edge, more outside it.
fn measure(length: f64, x: f64, z: f64) -> f64 {
    let (u, v) = ((z - MIDDLE * length) / (REACH * length), x / (WIDE * length));
    let strays = sums::sin_cos(0.047 * x + 0.031 * z + length).0 + 0.6 * sums::sin_cos(0.089 * z - 0.071 * x + 2.0 * length).0;
    u * u + v * v + STRAYS * strays
}
/// Whether a place is in it. None is so long: nowhere.
pub fn within(length: f64, x: f64, z: f64) -> bool {
    length > 0.0 && measure(length, x, z) < 1.0
}
/// Whether a tree there is left out of the wood, by a chance of its own, 0 to 1.
pub fn clears(length: f64, [x, z]: [f64; 2], chance: f64) -> bool {
    // (Far from any: most trees.)
    length > 0.0 && x.abs() < length && z.abs() < 1.5 * length && measure(length, x, z) < sums::mix(THINS[0], THINS[1], chance)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It begins at the gate, is open most of the way out, and closed behind it, beside it and past its end, whatever its length.
    #[test]
    fn a_glade_opens_before_its_gate_alone() {
        for length in [short(0.0), short(1.0), long(0.0), long(0.5), long(1.0)] {
            for far in [0.15, 0.3, 0.5, 0.7] {
                assert!(within(length, 0.0, far * length), "{length}: closed {far} of the way");
            }
            for [x, z] in [[0.0, -0.3], [0.0, 1.3], [0.6, 0.4], [-0.6, 0.4]] {
                assert!(!within(length, x * length, z * length) && !clears(length, [x * length, z * length], 1.0), "{length}: open at {x}, {z}");
            }
        }
        assert!(!within(0.0, 0.0, 10.0) && !clears(0.0, [0.0, 10.0], 1.0), "none asked for, none there");
    }
    /// Its trees and its ground's paint have one shape.
    #[test]
    fn its_ground_is_painted_by_the_same_shape() {
        let text = include_str!("../rules/glade.wgsl");
        for (name, value) in [("MIDDLE", MIDDLE), ("REACH", REACH), ("WIDE", WIDE), ("STRAYS", STRAYS)] {
            assert!(text.contains(&format!("const GLADE_{name}_: f32 = {value:?};")), "{name}");
        }
        for waves in ["sin(0.047 * g.x + 0.031 * g.y + l)", "0.6 * sin(0.089 * g.y - 0.071 * g.x + 2.0 * l)"] {
            assert!(text.contains(waves), "{waves}");
        }
    }
}
