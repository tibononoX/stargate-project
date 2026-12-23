//! The forms of mild lands' woods and their edges (`super`).
use super::{BROWN_TWIGS, GREY_TWIGS, GROWS, PLAIN, RED_BERRY, WHITE, YELLOW};
use crate::flora::mat;
use crate::flora::shrubs::{Blade, Flowers, Grows, Lay, Marked, Ranges, Where};

/// After the hazel: 3 to 8 m, many near straight stems from one stool, the later ones rods; round leaves of 6 to 12 cm in two near level ranks.
pub const STOOL: Ranges = Ranges {
    tall: [2.4, 5.5],
    wide: [0.75, 1.1],
    grows: Grows { outline: [0.72, 1.4, 2.4, 0.0], base: [0.16, 0.28], stems: [10.0, 18.0], feet: 0.2, lean: [2.0, 24.0], bend: 14.0, reach: 0.6, angle: 50.0, rise: 0.06, orders: 9, forks: 0.25, ..GROWS },
    thick: 0.011,
    dead: [0.06, 0.16],
    leaves: 820,
    spray: 0.13,
    lay: Lay::Level,
    blade: Blade::Own { long: [0.06, 0.12], ratio: [0.7, 0.9], whole: false },
    flowers: Flowers { head: mat::SPIKE, on: Where::Hung, many: 60, long: 0.07, hues: &[[0.82, 0.72, 0.3], [0.7, 0.62, 0.35]], at: 0.92, share: 0.9 },
    fruit: 0.2,
    berries: &[[0.5, 0.36, 0.18]],
    shade: 0.5,
    room: Some(0.4),
    ..PLAIN
};
/// After the hawthorn and the blackthorn: 1.5 to 5 m, a dense round head of zigzag shoots, thorns of 1 to 2.5 cm, lobed leaves of 2 to 6 cm; bitten, it
/// is a table with one leader away.
pub const HEDGE: Ranges = Ranges {
    tall: [1.6, 4.5],
    wide: [0.9, 1.3],
    grows: Grows { outline: [0.5, 2.6, 2.4, 0.0], base: [0.1, 0.2], stems: [2.0, 6.0], feet: 0.12, lean: [6.0, 32.0], bend: 6.0, reach: 0.3, angle: 62.0, rise: 0.04, wander: 0.42, orders: 7, shed: 0.11, fine: 1.2, ..GROWS },
    thick: 0.02,
    dead: [0.04, 0.12],
    leaves: 1000,
    spray: 0.1,
    leafy: 6,
    blade: Blade::Own { long: [0.02, 0.05], ratio: [0.6, 0.9], whole: false },
    thorn: 0.022,
    twigs: GREY_TWIGS,
    flowers: Flowers { head: mat::UMBEL, on: Where::Along, many: 130, long: 0.055, hues: WHITE, at: 0.1, share: 0.92 },
    fruit: 0.6,
    berries: &[[0.55, 0.06, 0.05], [0.1, 0.1, 0.24]],
    shade: 0.15,
    marked: Marked::Bitten(0.55),
    ..PLAIN
};
/// After the bramble: canes of 3 to 7 m arched to 1 or 2 m, their tips back on the ground; leaves of three or five leaflets.
pub const CANES: Ranges = Ranges {
    tall: [0.8, 2.0],
    wide: [2.0, 3.0],
    grows: Grows { outline: [0.3, 2.5, 2.5, 0.0], base: [0.08, 0.14], stems: [14.0, 24.0], feet: 0.3, lean: [6.0, 34.0], bend: 118.0, long: 2.1, reach: 1.0, angle: 60.0, rise: 0.08, wander: 0.12, orders: 1, shed: 0.0, fine: 1.4, ..GROWS },
    thick: 0.008,
    dead: [0.18, 0.3],
    leaves: 880,
    spray: 0.19,
    leafy: 64,
    blade: Blade::Own { long: [0.05, 0.09], ratio: [0.55, 0.75], whole: false },
    silver: [0.0, 0.08],
    thorn: 0.01,
    twigs: &[[0.42, 0.16, 0.18], [0.36, 0.3, 0.16], [0.5, 0.4, 0.45]],
    rind: 0.9,
    flowers: Flowers { head: mat::CUP, on: Where::Along, many: 80, long: 0.035, hues: WHITE, at: 0.24, share: 0.8 },
    fruit: 0.65,
    berries: &[[0.07, 0.05, 0.1], [0.45, 0.05, 0.08]],
    stands: 0.55,
    shade: 0.3,
    room: Some(0.7),
    ..PLAIN
};
/// After the dog rose: 1 to 3.5 m, stems straight up then arched over, wide pink flowers, red hips of 1.5 to 2 cm that stay into its winter.
pub const BRIAR: Ranges = Ranges {
    tall: [1.2, 3.2],
    wide: [1.1, 1.7],
    grows: Grows { outline: [0.6, 1.6, 2.4, 0.0], base: [0.14, 0.24], stems: [8.0, 16.0], feet: 0.16, lean: [4.0, 24.0], bend: 82.0, long: 1.45, reach: 0.9, angle: 50.0, rise: 0.04, orders: 2, shed: 0.06, ..GROWS },
    thick: 0.007,
    dead: [0.1, 0.2],
    leaves: 700,
    spray: 0.13,
    leafy: 10,
    blade: Blade::Own { long: [0.03, 0.05], ratio: [0.5, 0.7], whole: false },
    thorn: 0.01,
    twigs: &[[0.34, 0.38, 0.18], [0.42, 0.24, 0.16]],
    rind: 0.6,
    flowers: Flowers { head: mat::CUP, on: Where::Along, many: 80, long: 0.055, hues: &[[0.93, 0.74, 0.8], [0.93, 0.88, 0.86], [0.86, 0.4, 0.56]], at: 0.22, share: 0.85 },
    fruit: 0.7,
    berries: RED_BERRY,
    shade: 0.15,
    ..PLAIN
};
/// After the elder: 2 to 6 m, a few stems arched outward and stout shoots, leaves of five to seven leaflets, flat plates of flowers 10 to 25 cm across.
pub const ELDER: Ranges = Ranges {
    tall: [2.2, 5.0],
    wide: [0.9, 1.25],
    grows: Grows { outline: [0.62, 1.8, 2.6, 0.0], base: [0.14, 0.26], stems: [3.0, 7.0], feet: 0.12, lean: [6.0, 26.0], bend: 34.0, reach: 0.55, angle: 48.0, pairs: true, rise: 0.12, fine: 0.8, orders: 9, forks: 0.5, ..GROWS },
    thick: 0.018,
    leaves: 620,
    spray: 0.17,
    leafy: 3,
    blade: Blade::Own { long: [0.08, 0.14], ratio: [0.4, 0.55], whole: false },
    twigs: &[[0.52, 0.46, 0.36], [0.44, 0.38, 0.3]],
    flowers: Flowers { head: mat::UMBEL, on: Where::Ends, many: 60, long: 0.17, hues: &[[0.93, 0.91, 0.78], [0.92, 0.88, 0.7]], at: 0.2, share: 0.75 },
    fruit: 0.6,
    berries: &[[0.08, 0.05, 0.1], [0.66, 0.08, 0.05]],
    shade: 0.5,
    ..PLAIN
};
/// After the holly: 2 to 7 m, one trunk branched from low down into a spire or a dome, dark shining leaves kept, berries in clusters along its shoots.
pub const HOLLY: Ranges = Ranges {
    tall: [2.0, 6.0],
    wide: [0.5, 0.75],
    grows: Grows { outline: [0.25, 3.0, 1.3, 0.0], base: [0.05, 0.12], stems: [1.0, 1.0], feet: 0.0, lean: [2.0, 2.0], bend: 0.0, reach: 0.96, angle: 68.0, lead: 0.56, rise: 0.06, wander: 0.14, orders: 5, shed: 0.09, fine: 1.15, years: 18, ..GROWS },
    thick: 0.02,
    dead: [0.0, 0.0],
    leaves: 1100,
    spray: 0.11,
    leafy: 6,
    blade: Blade::Own { long: [0.05, 0.1], ratio: [0.45, 0.6], whole: false },
    keeps: true,
    straw: [0.0, 0.08],
    silver: [0.0, 0.0],
    twigs: GREY_TWIGS,
    flowers: Flowers { head: mat::BUD, on: Where::Along, many: 110, long: 0.035, hues: WHITE, at: 0.15, share: 0.3 },
    fruit: 0.7,
    berries: RED_BERRY,
    stands: 0.4,
    shade: 1.0,
    room: Some(0.35),
    ..PLAIN
};
/// After the rhododendron: 1.5 to 5 m and wider, crooked limbs from low down, long leaves kept in whorls at its shoots' ends, a dome of flowers in each.
pub const ROSEBAY: Ranges = Ranges {
    tall: [1.4, 4.2],
    wide: [1.1, 1.7],
    grows: Grows { outline: [0.42, 2.8, 2.6, 0.0], base: [0.06, 0.14], stems: [3.0, 7.0], feet: 0.16, lean: [10.0, 48.0], bend: -20.0, reach: 0.35, angle: 58.0, rise: 0.1, wander: 0.34, shed: 0.18, fine: 0.8, orders: 9, forks: 0.45, ..GROWS },
    thick: 0.02,
    dead: [0.0, 0.1],
    leaves: 950,
    spray: 0.12,
    lay: Lay::Whorled,
    leafy: 2,
    blade: Blade::Own { long: [0.09, 0.18], ratio: [0.28, 0.4], whole: true },
    keeps: true,
    straw: [0.02, 0.12],
    twigs: BROWN_TWIGS,
    flowers: Flowers { head: mat::GLOBE, on: Where::Ends, many: 100, long: 0.12, hues: &[[0.68, 0.36, 0.66], [0.86, 0.34, 0.46], [0.93, 0.86, 0.88], [0.75, 0.14, 0.18]], at: 0.18, share: 0.75 },
    fruit: 0.0,
    shade: 0.9,
    ..PLAIN
};
/// After the brooms: 1 to 3 m, green ridged whips in upright sheaves, a leaf here and there, yellow pea flowers along them.
pub const BROOM: Ranges = Ranges {
    tall: [1.0, 2.8],
    wide: [0.8, 1.2],
    grows: Grows { outline: [0.78, 1.2, 3.0, 0.0], base: [0.16, 0.28], stems: [6.0, 12.0], feet: 0.1, lean: [3.0, 34.0], bend: 6.0, reach: 0.4, angle: 24.0, rise: 0.14, wander: 0.08, orders: 6, shed: 0.0, fine: 1.35, ..GROWS },
    thick: 0.012,
    dead: [0.06, 0.18],
    leaves: 1000,
    spray: 0.24,
    lay: Lay::Along,
    leafy: 8,
    blade: Blade::Whips,
    keeps: true,
    straw: [0.12, 0.28],
    silver: [0.0, 0.15],
    twigs: GREY_TWIGS,
    flowers: Flowers { head: mat::BUD, on: Where::Along, many: 190, long: 0.03, hues: YELLOW, at: 0.12, share: 0.9 },
    fruit: 0.1,
    berries: &[[0.12, 0.1, 0.08]],
    stands: 0.7,
    shade: 0.1,
    room: Some(0.45),
    ..PLAIN
};
