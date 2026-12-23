//! The forms of savannas and deserts (`super`).
use super::{BROWN_TWIGS, GREY_TWIGS, GROWS, PLAIN, WHITE, YELLOW};
use crate::flora::mat;
use crate::flora::shrubs::{Blade, Flowers, Grows, Lay, Marked, Ranges, Where};
use crate::leaf::NeedleMake;

/// After the savanna's thorns: 1.2 to 4.5 m, a few stems forked wide and often into a cage, white thorns to 5 cm in pairs, leaves of tiny leaflets.
pub const THORN_BUSH: Ranges = Ranges {
    tall: [1.2, 4.2],
    wide: [1.1, 1.6],
    grows: Grows { outline: [0.62, 1.7, 2.4, 0.0], base: [0.18, 0.3], stems: [3.0, 8.0], feet: 0.1, lean: [10.0, 46.0], bend: 4.0, reach: 0.35, angle: 64.0, rise: 0.05, wander: 0.4, orders: 6, shed: 0.09, ..GROWS },
    thick: 0.016,
    dead: [0.08, 0.2],
    leaves: 620,
    spray: 0.1,
    leafy: 6,
    blade: Blade::Own { long: [0.02, 0.05], ratio: [0.35, 0.55], whole: false },
    straw: [0.2, 0.4],
    silver: [0.0, 0.2],
    thorn: 0.05,
    twigs: GREY_TWIGS,
    flowers: Flowers { head: mat::GLOBE, on: Where::Along, many: 120, long: 0.025, hues: &[[0.93, 0.8, 0.3], [0.93, 0.9, 0.78]], at: 0.1, share: 0.7 },
    fruit: 0.15,
    berries: &[[0.5, 0.34, 0.18]],
    stands: 0.45,
    shade: 0.3,
    room: Some(0.6),
    marked: Marked::Bitten(0.6),
    ..PLAIN
};
/// After the umbrella thorn as a bush: 1.5 to 5 m, stems spread as a fan's ribs, all its leaves in one flat layer on top.
pub const UMBRELLA: Ranges = Ranges {
    tall: [1.6, 4.8],
    wide: [1.2, 1.9],
    grows: Grows { outline: [0.88, 1.0, 4.0, 0.72], base: [0.34, 0.5], stems: [2.0, 5.0], feet: 0.06, lean: [12.0, 42.0], bend: 14.0, reach: 0.6, angle: 50.0, rise: 0.05, wander: 0.26, shed: 0.12, ..GROWS },
    thick: 0.018,
    leaves: 760,
    spray: 0.135,
    lay: Lay::Level,
    blade: Blade::Own { long: [0.02, 0.05], ratio: [0.35, 0.5], whole: false },
    straw: [0.15, 0.34],
    silver: [0.0, 0.12],
    thorn: 0.06,
    twigs: GREY_TWIGS,
    flowers: Flowers { head: mat::GLOBE, on: Where::Ends, many: 90, long: 0.025, hues: &[[0.93, 0.9, 0.78], [0.93, 0.84, 0.5]], at: 0.12, share: 0.6 },
    fruit: 0.15,
    berries: &[[0.6, 0.44, 0.24]],
    stands: 0.4,
    shade: 0.2,
    room: Some(0.7),
    ..PLAIN
};
/// After the raisin bushes: 1 to 3.5 m, many slender stems arched outward, no thorn, soft leaves of 2 to 6 cm, yellow stars, brown fruit in twos.
pub const RAISIN: Ranges = Ranges {
    tall: [1.0, 3.4],
    wide: [1.0, 1.5],
    grows: Grows { outline: [0.58, 1.8, 2.4, 0.0], base: [0.1, 0.2], stems: [10.0, 20.0], feet: 0.16, lean: [3.0, 34.0], bend: 38.0, reach: 0.7, angle: 48.0, rise: 0.06, orders: 4, ..GROWS },
    thick: 0.009,
    dead: [0.06, 0.18],
    leaves: 720,
    spray: 0.12,
    lay: Lay::Level,
    blade: Blade::Own { long: [0.02, 0.06], ratio: [0.5, 0.75], whole: false },
    straw: [0.14, 0.32],
    silver: [0.0, 0.3],
    twigs: GREY_TWIGS,
    flowers: Flowers { head: mat::CUP, on: Where::Along, many: 90, long: 0.02, hues: YELLOW, at: 0.1, share: 0.7 },
    fruit: 0.4,
    berries: &[[0.5, 0.24, 0.1], [0.36, 0.14, 0.12]],
    stands: 0.5,
    ..PLAIN
};
/// After the sagebrush and the saltbush: 0.4 to 1.8 m, a short gnarled foot forked low, a round grey head, thin upright flower stalks over it.
pub const GREY_SHRUB: Ranges = Ranges {
    tall: [0.4, 1.7],
    wide: [1.0, 1.5],
    grows: Grows { outline: [0.6, 2.0, 2.6, 0.0], base: [0.12, 0.24], stems: [4.0, 9.0], feet: 0.12, lean: [6.0, 50.0], bend: -14.0, reach: 0.4, angle: 44.0, rise: 0.18, wander: 0.36, orders: 5, shed: 0.14, ..GROWS },
    thick: 0.024,
    dead: [0.1, 0.22],
    leaves: 900,
    spray: 0.13,
    blade: Blade::Own { long: [0.012, 0.035], ratio: [0.22, 0.42], whole: true },
    keeps: true,
    straw: [0.25, 0.45],
    silver: [0.45, 0.8],
    twigs: GREY_TWIGS,
    flowers: Flowers { head: mat::SPIKE, on: Where::Ends, many: 90, long: 0.13, hues: &[[0.8, 0.72, 0.34], [0.75, 0.68, 0.5]], at: 0.45, share: 0.7 },
    fruit: 0.0,
    stands: 0.5,
    shade: 0.2,
    ..PLAIN
};
/// After the creosote bush: 1 to 3 m, slender grey stems out in a vase, bare below, small shining leaves at their ends alone, yellow flowers, white fluff.
pub const CREOSOTE: Ranges = Ranges {
    tall: [0.9, 2.8],
    wide: [1.0, 1.5],
    grows: Grows { outline: [0.8, 1.1, 3.0, 0.0], base: [0.28, 0.42], stems: [8.0, 18.0], feet: 0.14, lean: [6.0, 44.0], bend: -6.0, reach: 0.62, angle: 38.0, rise: 0.12, wander: 0.26, orders: 4, shed: 0.16, ..GROWS },
    thick: 0.009,
    dead: [0.08, 0.2],
    leaves: 600,
    spray: 0.09,
    leafy: 3,
    blade: Blade::Own { long: [0.008, 0.016], ratio: [0.4, 0.55], whole: true },
    keeps: true,
    straw: [0.2, 0.36],
    twigs: GREY_TWIGS,
    flowers: Flowers { head: mat::CUP, on: Where::Ends, many: 90, long: 0.024, hues: YELLOW, at: 0.1, share: 0.7 },
    fruit: 0.4,
    berries: &[[0.84, 0.82, 0.74]],
    stands: 0.45,
    shade: 0.1,
    room: Some(0.7),
    ..PLAIN
};
/// After the ocotillo: 2.5 to 7 m, ten to forty unbranched thorny wands from one foot, small leaves along them after rain, a red flame at each tip.
pub const WANDS: Ranges = Ranges {
    tall: [2.4, 6.0],
    wide: [0.6, 0.95],
    grows: Grows { outline: [0.9, 1.0, 4.0, 0.0], base: [0.12, 0.2], stems: [14.0, 30.0], feet: 0.07, lean: [3.0, 32.0], bend: 5.0, long: 1.05, reach: 1.0, angle: 30.0, rise: 0.1, wander: 0.1, orders: 0, shed: 0.0, ..GROWS },
    thick: 0.007,
    dead: [0.04, 0.12],
    leaves: 900,
    spray: 0.045,
    lay: Lay::Along,
    leafy: 96,
    blade: Blade::Own { long: [0.012, 0.035], ratio: [0.35, 0.5], whole: true },
    straw: [0.08, 0.22],
    thorn: 0.03,
    twigs: &[[0.42, 0.42, 0.32], [0.46, 0.4, 0.32]],
    flowers: Flowers { head: mat::SPIKE, on: Where::Ends, many: 24, long: 0.2, hues: &[[0.85, 0.18, 0.08], [0.88, 0.36, 0.12]], at: 0.08, share: 0.9 },
    fruit: 0.0,
    stands: 0.35,
    shade: 0.0,
    room: Some(0.45),
    ..PLAIN
};
/// After the saxaul: 1.5 to 5 m, one or two gnarled pale trunks bent low, thin jointed green shoots without leaves, hanging in brushes.
pub const SAXAUL: Ranges = Ranges {
    tall: [1.4, 4.8],
    wide: [0.95, 1.4],
    grows: Grows { outline: [0.6, 1.8, 2.2, 0.0], base: [0.16, 0.28], stems: [1.0, 3.0], feet: 0.06, lean: [14.0, 34.0], bend: 8.0, reach: 0.35, angle: 52.0, rise: 0.02, wander: 0.55, orders: 6, shed: 0.07, ..GROWS },
    thick: 0.024,
    dead: [0.05, 0.15],
    leaves: 900,
    spray: 0.16,
    lay: Lay::Along,
    leafy: 5,
    blade: Blade::Whips,
    keeps: true,
    straw: [0.18, 0.34],
    silver: [0.1, 0.35],
    twigs: &[[0.62, 0.58, 0.5], [0.54, 0.48, 0.4]],
    rind: 0.85,
    flowers: Flowers { head: mat::BUD, on: Where::Along, many: 80, long: 0.018, hues: &[[0.86, 0.8, 0.5]], at: 0.08, share: 0.5 },
    fruit: 0.35,
    berries: &[[0.78, 0.66, 0.5], [0.72, 0.42, 0.4]],
    stands: 0.35,
    shade: 0.0,
    room: Some(0.7),
    ..PLAIN
};
/// After the tamarisk: 1.5 to 5 m, long arched wands feathered with scales, blue green, plumes of tiny pink flowers at their ends.
pub const TAMARISK: Ranges = Ranges {
    tall: [1.4, 4.8],
    wide: [0.9, 1.4],
    grows: Grows { outline: [0.62, 1.8, 2.2, 0.0], base: [0.1, 0.22], stems: [5.0, 12.0], feet: 0.14, lean: [4.0, 34.0], bend: 30.0, reach: 0.65, angle: 40.0, rise: 0.0, wander: 0.18, orders: 5, shed: 0.07, fine: 1.1, ..GROWS },
    thick: 0.014,
    leaves: 1000,
    spray: 0.15,
    lay: Lay::Along,
    leafy: 8,
    blade: Blade::Needles { make: NeedleMake::Cord, needle: [0.002, 0.004], thick: 0.9 },
    straw: [0.08, 0.2],
    silver: [0.15, 0.45],
    twigs: &[[0.44, 0.2, 0.15], [0.38, 0.24, 0.18]],
    rind: 0.55,
    flowers: Flowers { head: mat::SPIKE, on: Where::Ends, many: 200, long: 0.1, hues: &[[0.88, 0.62, 0.72], [0.92, 0.82, 0.84]], at: 0.3, share: 0.85 },
    fruit: 0.0,
    stands: 0.55,
    shade: 0.1,
    ..PLAIN
};
/// After the hedgehog broom: 0.2 to 0.6 m, a tight dome of forked spines, blue violet or yellow flowers all over it.
pub const CUSHION: Ranges = Ranges {
    tall: [0.2, 0.55],
    wide: [1.6, 2.6],
    grows: Grows { outline: [0.22, 3.0, 2.0, 0.0], base: [0.04, 0.1], stems: [18.0, 32.0], feet: 0.42, lean: [2.0, 66.0], bend: -6.0, reach: 0.55, angle: 38.0, rise: 0.04, wander: 0.18, orders: 5, shed: 0.0, fine: 1.35, ..GROWS },
    thick: 0.018,
    dead: [0.04, 0.12],
    leaves: 1000,
    spray: 0.2,
    lay: Lay::Along,
    blade: Blade::Needles { make: NeedleMake::Comb, needle: [0.01, 0.02], thick: 1.0 },
    keeps: true,
    straw: [0.2, 0.38],
    silver: [0.1, 0.45],
    thorn: 0.018,
    twigs: BROWN_TWIGS,
    flowers: Flowers { head: mat::BUD, on: Where::Along, many: 150, long: 0.022, hues: &[[0.5, 0.4, 0.82], [0.92, 0.78, 0.2], WHITE[0]], at: 0.08, share: 0.8 },
    fruit: 0.0,
    stands: 0.35,
    shade: 0.0,
    room: None,
    marked: Marked::Blown(0.3),
    ..PLAIN
};
