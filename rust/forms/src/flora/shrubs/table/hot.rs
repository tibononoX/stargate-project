//! The forms of summer-dry hills and of the jungle's floor and edges (`super`).
use super::{BROWN_TWIGS, GREY_TWIGS, GROWS, PLAIN, WHITE};
use crate::flora::mat;
use crate::flora::shrubs::{Blade, Flowers, Grows, Lay, Marked, Ranges, Where};
use crate::leaf::NeedleMake;

/// After the maquis's and the chaparral's (mastic, buckthorns, scrub oaks): 1 to 4 m, a dense mound to the ground, small hard leaves kept.
pub const MOUND: Ranges = Ranges {
    tall: [1.0, 3.6],
    wide: [1.1, 1.6],
    grows: Grows { outline: [0.4, 2.8, 2.4, 0.0], base: [0.05, 0.12], stems: [6.0, 14.0], feet: 0.2, lean: [4.0, 58.0], bend: -8.0, reach: 0.4, angle: 50.0, rise: 0.08, wander: 0.28, orders: 6, shed: 0.14, fine: 1.15, ..GROWS },
    thick: 0.015,
    dead: [0.1, 0.24],
    leaves: 1050,
    spray: 0.12,
    blade: Blade::Own { long: [0.015, 0.045], ratio: [0.35, 0.6], whole: true },
    keeps: true,
    straw: [0.08, 0.26],
    silver: [0.0, 0.25],
    twigs: &[[0.45, 0.2, 0.14], [0.42, 0.36, 0.3]],
    flowers: Flowers { head: mat::BUD, on: Where::Along, many: 110, long: 0.03, hues: &[[0.85, 0.8, 0.5], [0.6, 0.14, 0.12], [0.93, 0.91, 0.86]], at: 0.06, share: 0.5 },
    fruit: 0.45,
    berries: &[[0.6, 0.08, 0.06], [0.08, 0.07, 0.1]],
    stands: 1.0,
    shade: 0.5,
    marked: Marked::Bitten(0.6),
    ..PLAIN
};
/// After the mallees: 2.5 to 7 m, slender bare stems leaning out of one swelling, hanging narrow leaves in tufts at their tops, bark shed in ribbons.
pub const MALLEE: Ranges = Ranges {
    tall: [2.6, 6.5],
    wide: [0.8, 1.15],
    grows: Grows { outline: [0.84, 1.0, 2.8, 0.25], base: [0.48, 0.62], stems: [4.0, 9.0], feet: 0.09, lean: [5.0, 24.0], bend: 6.0, reach: 0.65, angle: 36.0, rise: 0.12, wander: 0.24, orders: 5, shed: 0.18, fine: 0.8, ..GROWS },
    thick: 0.013,
    dead: [0.04, 0.1],
    leaves: 700,
    spray: 0.12,
    lay: Lay::Whorled,
    leafy: 3,
    blade: Blade::Own { long: [0.07, 0.13], ratio: [0.14, 0.26], whole: true },
    keeps: true,
    straw: [0.18, 0.32],
    silver: [0.1, 0.4],
    twigs: &[[0.5, 0.24, 0.16], [0.6, 0.52, 0.4]],
    rind: 0.85,
    flowers: Flowers { head: mat::GLOBE, on: Where::Along, many: 80, long: 0.035, hues: &[[0.92, 0.88, 0.72], [0.85, 0.25, 0.2], [0.92, 0.75, 0.3]], at: 0.3, share: 0.6 },
    fruit: 0.1,
    berries: &[[0.42, 0.32, 0.22]],
    stands: 0.8,
    room: Some(0.35),
    ..PLAIN
};
/// After the manzanita: 1 to 4 m, crooked smooth limbs dark red as polished wood, some grey, stiff leaves held on edge, small pink urns.
pub const MANZANITA: Ranges = Ranges {
    tall: [1.0, 3.6],
    wide: [1.1, 1.6],
    grows: Grows { outline: [0.64, 1.6, 2.6, 0.0], base: [0.2, 0.34], stems: [3.0, 8.0], feet: 0.12, lean: [10.0, 44.0], bend: -8.0, reach: 0.45, angle: 48.0, rise: 0.12, wander: 0.5, shed: 0.17, orders: 9, forks: 0.55, ..GROWS },
    thick: 0.022,
    dead: [0.05, 0.16],
    leaves: 800,
    spray: 0.11,
    leafy: 5,
    blade: Blade::Own { long: [0.025, 0.05], ratio: [0.5, 0.7], whole: true },
    keeps: true,
    straw: [0.14, 0.28],
    silver: [0.12, 0.45],
    twigs: &[[0.3, 0.12, 0.09], [0.34, 0.15, 0.1]],
    rind: 1.0,
    flowers: Flowers { head: mat::GLOBE, on: Where::Ends, many: 90, long: 0.03, hues: &[[0.93, 0.8, 0.82], [0.93, 0.9, 0.87]], at: 0.96, share: 0.8 },
    fruit: 0.4,
    berries: &[[0.5, 0.2, 0.1]],
    stands: 0.8,
    ..PLAIN
};
/// After the sugarbush: 1 to 3.5 m, stout stems forked at each year's flower, stiff leaves pointing up, a cup of coloured bracts 8 to 14 cm wide on top.
pub const SUGARBUSH: Ranges = Ranges {
    tall: [1.0, 3.4],
    wide: [0.9, 1.3],
    grows: Grows { outline: [0.6, 2.0, 2.4, 0.0], base: [0.14, 0.26], stems: [1.0, 4.0], feet: 0.08, lean: [6.0, 34.0], bend: -12.0, reach: 0.3, angle: 40.0, rise: 0.2, wander: 0.16, shed: 0.16, fine: 0.7, orders: 9, forks: 0.7, ..GROWS },
    thick: 0.022,
    dead: [0.0, 0.08],
    leaves: 880,
    spray: 0.13,
    lay: Lay::Whorled,
    leafy: 5,
    blade: Blade::Own { long: [0.06, 0.14], ratio: [0.2, 0.42], whole: true },
    keeps: true,
    straw: [0.14, 0.3],
    silver: [0.05, 0.4],
    twigs: GREY_TWIGS,
    flowers: Flowers { head: mat::CUP, on: Where::Ends, many: 40, long: 0.11, hues: &[[0.86, 0.42, 0.44], [0.9, 0.82, 0.62], [0.72, 0.16, 0.24]], at: 0.75, share: 0.7 },
    fruit: 0.3,
    berries: &[[0.36, 0.24, 0.15]],
    stands: 0.7,
    shade: 0.1,
    ..PLAIN
};
/// After the rock roses: 0.4 to 1.4 m, a low round shrub, soft or sticky leaves in pairs, crumpled flowers 4 to 8 cm wide, a day each.
pub const ROCK_ROSE: Ranges = Ranges {
    tall: [0.4, 1.3],
    wide: [1.1, 1.6],
    grows: Grows { outline: [0.52, 2.2, 2.4, 0.0], base: [0.08, 0.16], stems: [6.0, 12.0], feet: 0.18, lean: [4.0, 48.0], bend: -10.0, reach: 0.45, angle: 42.0, pairs: true, rise: 0.14, orders: 5, ..GROWS },
    thick: 0.016,
    leaves: 900,
    spray: 0.15,
    blade: Blade::Own { long: [0.02, 0.05], ratio: [0.35, 0.55], whole: true },
    keeps: true,
    straw: [0.16, 0.3],
    silver: [0.1, 0.5],
    flowers: Flowers { head: mat::CUP, on: Where::Ends, many: 60, long: 0.055, hues: &[[0.82, 0.45, 0.66], [0.93, 0.92, 0.9]], at: 0.14, share: 0.7 },
    fruit: 0.2,
    berries: &[[0.4, 0.28, 0.18]],
    stands: 0.7,
    shade: 0.1,
    room: None,
    ..PLAIN
};
/// After the rosemary: 0.5 to 1.6 m, upright shoots set all round with needles 2 to 4 cm long, dark over, white under, blue flowers along them.
pub const ROSEMARY: Ranges = Ranges {
    tall: [0.45, 1.5],
    wide: [0.9, 1.4],
    grows: Grows { outline: [0.6, 2.0, 2.2, 0.0], base: [0.08, 0.16], stems: [8.0, 16.0], feet: 0.18, lean: [3.0, 50.0], bend: -24.0, reach: 0.55, angle: 32.0, pairs: true, rise: 0.28, wander: 0.2, orders: 4, shed: 0.07, ..GROWS },
    thick: 0.016,
    leaves: 1000,
    spray: 0.17,
    lay: Lay::Along,
    leafy: 8,
    blade: Blade::Needles { make: NeedleMake::Comb, needle: [0.02, 0.035], thick: 0.9 },
    keeps: true,
    straw: [0.1, 0.24],
    silver: [0.15, 0.4],
    twigs: GREY_TWIGS,
    flowers: Flowers { head: mat::BUD, on: Where::Along, many: 160, long: 0.02, hues: &[[0.5, 0.54, 0.85], [0.66, 0.62, 0.88]], at: 0.0, share: 0.75 },
    fruit: 0.0,
    stands: 0.6,
    shade: 0.1,
    room: None,
    ..PLAIN
};
/// After the lavender: 0.25 to 0.7 m, a round grey tuft of narrow leaves on its last year's shoots, its spikes on bare stalks a hand over it.
pub const LAVENDER: Ranges = Ranges {
    tall: [0.24, 0.65],
    wide: [1.2, 1.8],
    grows: Grows { outline: [0.55, 2.2, 2.6, 0.0], base: [0.1, 0.18], stems: [14.0, 26.0], feet: 0.3, lean: [2.0, 54.0], bend: -14.0, reach: 0.6, angle: 30.0, pairs: true, rise: 0.22, wander: 0.08, orders: 3, shed: 0.03, ..GROWS },
    thick: 0.018,
    leaves: 850,
    spray: 0.26,
    lay: Lay::Along,
    leafy: 3,
    blade: Blade::Needles { make: NeedleMake::Comb, needle: [0.02, 0.04], thick: 0.6 },
    keeps: true,
    straw: [0.15, 0.3],
    silver: [0.35, 0.65],
    twigs: GREY_TWIGS,
    flowers: Flowers { head: mat::SPIKE, on: Where::Ends, many: 150, long: 0.1, hues: &[[0.48, 0.38, 0.78], [0.6, 0.42, 0.72], [0.4, 0.45, 0.82]], at: 0.24, share: 0.95 },
    fruit: 0.0,
    stands: 0.5,
    shade: 0.1,
    room: None,
    ..PLAIN
};
/// After the jungle floor's peppers and coffees: 1 to 3 m, few jointed stems, level shoots in tiers, leaves of 12 to 30 cm that do not cover each other.
pub const UNDERSTOREY: Ranges = Ranges {
    tall: [1.0, 3.0],
    wide: [0.9, 1.35],
    grows: Grows { outline: [0.66, 1.8, 3.0, 0.0], base: [0.24, 0.38], stems: [2.0, 6.0], feet: 0.12, lean: [3.0, 22.0], bend: 8.0, reach: 0.85, angle: 76.0, pairs: true, rise: 0.0, wander: 0.1, orders: 2, shed: 0.22, fine: 0.55, ..GROWS },
    thick: 0.011,
    dead: [0.0, 0.08],
    leaves: 360,
    spray: 0.2,
    lay: Lay::Level,
    leafy: 5,
    blade: Blade::Own { long: [0.12, 0.28], ratio: [0.35, 0.55], whole: true },
    keeps: true,
    straw: [0.0, 0.12],
    silver: [0.0, 0.08],
    twigs: &[[0.32, 0.4, 0.18], [0.4, 0.3, 0.2]],
    rind: 0.7,
    flowers: Flowers { head: mat::SPIKE, on: Where::Along, many: 40, long: 0.09, hues: &[[0.9, 0.88, 0.7], [0.85, 0.3, 0.25], [0.9, 0.55, 0.65]], at: 0.2, share: 0.5 },
    fruit: 0.4,
    berries: &[[0.66, 0.08, 0.06], [0.2, 0.2, 0.5], [0.85, 0.5, 0.08]],
    stands: 0.7,
    shade: 1.0,
    room: Some(0.45),
    ..PLAIN
};
/// After the melastomes: 1 to 4 m, square bristled stems, leaves of 6 to 16 cm in crossed pairs, their veins from end to end, wide purple flowers.
pub const MELASTOME: Ranges = Ranges {
    tall: [1.0, 3.8],
    wide: [0.85, 1.25],
    grows: Grows { outline: [0.56, 2.0, 2.4, 0.0], base: [0.12, 0.22], stems: [3.0, 9.0], feet: 0.14, lean: [3.0, 36.0], bend: 6.0, reach: 0.45, angle: 48.0, pairs: true, rise: 0.12, wander: 0.12, shed: 0.17, fine: 0.8, orders: 9, forks: 0.25, ..GROWS },
    thick: 0.012,
    dead: [0.0, 0.08],
    leaves: 780,
    spray: 0.14,
    blade: Blade::Own { long: [0.06, 0.16], ratio: [0.35, 0.5], whole: true },
    keeps: true,
    straw: [0.06, 0.18],
    silver: [0.0, 0.1],
    twigs: &[[0.42, 0.22, 0.16], [0.4, 0.32, 0.22]],
    flowers: Flowers { head: mat::CUP, on: Where::Ends, many: 70, long: 0.07, hues: &[[0.56, 0.2, 0.62], [0.78, 0.36, 0.66], [0.4, 0.2, 0.66]], at: 0.3, share: 0.7 },
    fruit: 0.3,
    berries: &[[0.14, 0.08, 0.22]],
    shade: 0.85,
    ..PLAIN
};
/// After the *Cordyline* and the *Dracaena*: 1 to 4 m, a few thin ringed canes, hardly forked, a tuft of strap leaves of 30 to 60 cm on each, green to red.
pub const TUFTS: Ranges = Ranges {
    tall: [1.0, 3.6],
    wide: [0.6, 0.95],
    grows: Grows { outline: [0.72, 1.4, 2.8, 0.0], base: [0.3, 0.42], stems: [4.0, 9.0], feet: 0.2, lean: [2.0, 20.0], bend: 6.0, long: 0.86, reach: 0.96, angle: 30.0, rise: 0.2, wander: 0.14, orders: 1, shed: 0.0, fine: 0.35, ..GROWS },
    thick: 0.013,
    dead: [0.0, 0.1],
    leaves: 520,
    spray: 0.27,
    lay: Lay::Whorled,
    leafy: 3,
    blade: Blade::Own { long: [0.3, 0.55], ratio: [0.14, 0.2], whole: true },
    keeps: true,
    straw: [0.02, 0.2],
    twigs: &[[0.5, 0.44, 0.34], [0.42, 0.36, 0.28]],
    flowers: Flowers { head: mat::SPIKE, on: Where::Ends, many: 10, long: 0.3, hues: &[[0.88, 0.76, 0.82], [0.92, 0.9, 0.82]], at: 0.2, share: 0.6 },
    fruit: 0.4,
    berries: &[[0.7, 0.1, 0.06], [0.85, 0.42, 0.08]],
    shade: 0.9,
    room: Some(0.45),
    ..PLAIN
};
/// After the hibiscus: 1.5 to 4 m, many stems, a dense leafy head to the ground, toothed leaves of 5 to 12 cm, a wide flower here and there all year.
pub const HIBISCUS: Ranges = Ranges {
    tall: [1.4, 4.0],
    wide: [0.8, 1.15],
    grows: Grows { outline: [0.52, 2.4, 2.4, 0.0], base: [0.08, 0.16], stems: [6.0, 12.0], feet: 0.16, lean: [3.0, 38.0], bend: 4.0, reach: 0.5, angle: 44.0, rise: 0.12, shed: 0.16, orders: 9, forks: 0.15, ..GROWS },
    thick: 0.013,
    dead: [0.0, 0.08],
    leaves: 1000,
    spray: 0.13,
    blade: Blade::Own { long: [0.05, 0.12], ratio: [0.5, 0.75], whole: false },
    keeps: true,
    straw: [0.02, 0.14],
    silver: [0.0, 0.0],
    twigs: BROWN_TWIGS,
    flowers: Flowers { head: mat::CUP, on: Where::Ends, many: 45, long: 0.12, hues: &[[0.82, 0.1, 0.12], [0.92, 0.5, 0.6], [0.93, 0.72, 0.2], WHITE[0]], at: 0.3, share: 0.65 },
    fruit: 0.0,
    stands: 0.65,
    shade: 0.3,
    marked: Marked::No,
    ..PLAIN
};
