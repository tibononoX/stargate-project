//! The forms of cold lands, of wet ground and of heaths (`super`).
use super::{BROWN_TWIGS, GREY_TWIGS, GROWS, PLAIN, WHITE, YELLOW};
use crate::flora::mat;
use crate::flora::shrubs::{Blade, Flowers, Grows, Lay, Marked, Ranges, Where};
use crate::leaf::NeedleMake;

/// After the grey willow and the green alder: 1 to 5 m, a wide dome of many stems leaning out from one foot, catkins before its leaves.
pub const THICKET: Ranges = Ranges {
    tall: [1.0, 4.2],
    wide: [1.2, 1.8],
    grows: Grows { outline: [0.5, 2.0, 2.6, 0.0], base: [0.12, 0.22], stems: [12.0, 22.0], feet: 0.26, lean: [4.0, 52.0], bend: -10.0, reach: 0.55, angle: 42.0, rise: 0.14, ..GROWS },
    thick: 0.01,
    leaves: 900,
    spray: 0.13,
    blade: Blade::Own { long: [0.04, 0.09], ratio: [0.35, 0.65], whole: false },
    straw: [0.14, 0.3],
    silver: [0.0, 0.35],
    twigs: &[[0.4, 0.34, 0.2], [0.34, 0.24, 0.2], [0.5, 0.42, 0.2]],
    flowers: Flowers { head: mat::SPIKE, on: Where::Along, many: 120, long: 0.035, hues: &[[0.86, 0.85, 0.78], [0.86, 0.8, 0.45]], at: 0.97, share: 0.9 },
    fruit: 0.15,
    berries: &[[0.85, 0.83, 0.76]],
    room: Some(0.7),
    ..PLAIN
};
/// After the red-osier dogwood: 1 to 3 m and wider, straight runners' stems, its young wood red or yellow in winter, leaves in pairs, flat heads, white fruit.
pub const OSIER: Ranges = Ranges {
    tall: [1.0, 3.0],
    wide: [1.4, 2.1],
    grows: Grows { outline: [0.66, 1.8, 3.0, 0.0], base: [0.14, 0.26], stems: [22.0, 36.0], feet: 0.62, lean: [2.0, 28.0], bend: 10.0, reach: 0.75, angle: 38.0, pairs: true, rise: 0.12, wander: 0.1, orders: 3, ..GROWS },
    thick: 0.007,
    leaves: 850,
    spray: 0.16,
    blade: Blade::Own { long: [0.05, 0.11], ratio: [0.45, 0.6], whole: true },
    twigs: &[[0.56, 0.11, 0.09], [0.6, 0.55, 0.16], [0.64, 0.34, 0.12]],
    rind: 0.55,
    flowers: Flowers { head: mat::UMBEL, on: Where::Ends, many: 70, long: 0.05, hues: &[[0.92, 0.9, 0.82]], at: 0.18, share: 0.75 },
    fruit: 0.5,
    berries: &[[0.86, 0.87, 0.86], [0.12, 0.14, 0.32]],
    shade: 0.45,
    room: Some(0.7),
    ..PLAIN
};
/// After the mountain pine: 1 to 3 m, two or three times as wide, limbs lying out from its foot then turned up, dark brushes of needles of 3 to 8 cm.
pub const DWARF_PINE: Ranges = Ranges {
    tall: [0.9, 2.8],
    wide: [1.9, 2.9],
    grows: Grows { outline: [0.42, 2.2, 2.4, 0.0], base: [0.1, 0.18], stems: [6.0, 12.0], feet: 0.14, lean: [18.0, 76.0], bend: -66.0, reach: 0.72, angle: 48.0, rise: 0.3, wander: 0.2, orders: 4, shed: 0.11, fine: 0.8, ..GROWS },
    thick: 0.026,
    dead: [0.04, 0.12],
    leaves: 900,
    spray: 0.15,
    lay: Lay::Along,
    leafy: 3,
    blade: Blade::Needles { make: NeedleMake::Tuft, needle: [0.035, 0.07], thick: 1.0 },
    keeps: true,
    straw: [0.02, 0.12],
    twigs: GREY_TWIGS,
    flowers: Flowers { head: mat::SPIKE, on: Where::Ends, many: 60, long: 0.035, hues: &[[0.85, 0.66, 0.24], [0.62, 0.2, 0.26]], at: 0.18, share: 0.7 },
    fruit: 0.35,
    berries: &[[0.34, 0.24, 0.16]],
    stands: 0.5,
    shade: 0.1,
    room: Some(0.9),
    ..PLAIN
};
/// After the common juniper: 1.5 to 5 m, a column, a spire or a vase of upright limbs, needles in threes down to the ground, blue berries.
pub const JUNIPER: Ranges = Ranges {
    tall: [1.4, 4.5],
    wide: [0.32, 0.75],
    grows: Grows { outline: [0.42, 3.0, 1.7, 0.0], base: [0.03, 0.08], stems: [3.0, 7.0], feet: 0.2, lean: [1.0, 12.0], bend: -4.0, reach: 0.8, angle: 34.0, rise: 0.26, wander: 0.16, orders: 4, shed: 0.07, fine: 1.1, ..GROWS },
    thick: 0.016,
    dead: [0.0, 0.1],
    leaves: 1050,
    spray: 0.1,
    lay: Lay::Along,
    leafy: 8,
    blade: Blade::Needles { make: NeedleMake::Comb, needle: [0.01, 0.018], thick: 1.0 },
    keeps: true,
    straw: [0.02, 0.14],
    silver: [0.08, 0.36],
    flowers: Flowers { head: mat::BUD, on: Where::Along, many: 90, long: 0.02, hues: &[[0.8, 0.74, 0.36]], at: 0.12, share: 0.3 },
    fruit: 0.6,
    berries: &[[0.16, 0.18, 0.3], [0.3, 0.34, 0.42]],
    stands: 0.4,
    shade: 0.2,
    room: Some(0.4),
    marked: Marked::Blown(0.55),
    ..PLAIN
};
/// After the dwarf birch: 0.3 to 1 m, thin dark twigs leaning out, round toothed leaves of 1 to 2 cm, all orange and red in autumn.
pub const DWARF_BIRCH: Ranges = Ranges {
    tall: [0.3, 1.0],
    wide: [1.3, 2.2],
    grows: Grows { outline: [0.55, 1.8, 2.6, 0.0], base: [0.08, 0.16], stems: [10.0, 20.0], feet: 0.35, lean: [6.0, 58.0], bend: -12.0, reach: 0.5, angle: 46.0, rise: 0.12, wander: 0.3, ..GROWS },
    thick: 0.013,
    leaves: 950,
    spray: 0.16,
    lay: Lay::Level,
    leafy: 6,
    blade: Blade::Own { long: [0.01, 0.02], ratio: [0.85, 1.0], whole: false },
    straw: [0.06, 0.2],
    twigs: &[[0.3, 0.18, 0.14], [0.24, 0.17, 0.15]],
    flowers: Flowers { head: mat::SPIKE, on: Where::Ends, many: 60, long: 0.015, hues: &[[0.72, 0.62, 0.3]], at: 0.12, share: 0.8 },
    fruit: 0.0,
    stands: 0.7,
    shade: 0.3,
    room: None,
    marked: Marked::Blown(0.4),
    ..PLAIN
};
/// After the bilberry: 0.15 to 0.45 m, a patch of upright green angled twigs from runners, leaves of 1 to 3 cm that turn red, dark fruit.
pub const BILBERRY: Ranges = Ranges {
    tall: [0.15, 0.45],
    wide: [2.0, 3.2],
    grows: Grows { outline: [0.62, 6.0, 4.0, 0.0], base: [0.06, 0.14], stems: [28.0, 44.0], feet: 0.92, lean: [4.0, 24.0], bend: 12.0, reach: 0.5, angle: 42.0, rise: 0.14, wander: 0.28, orders: 9, forks: 0.4, ..GROWS },
    thick: 0.011,
    leaves: 1000,
    spray: 0.26,
    leafy: 6,
    blade: Blade::Own { long: [0.01, 0.028], ratio: [0.5, 0.68], whole: true },
    straw: [0.14, 0.28],
    twigs: &[[0.32, 0.4, 0.16], [0.45, 0.26, 0.16]],
    rind: 0.9,
    flowers: Flowers { head: mat::BUD, on: Where::Hung, many: 70, long: 0.012, hues: &[[0.85, 0.5, 0.5], [0.9, 0.82, 0.78]], at: 0.1, share: 0.4 },
    fruit: 0.6,
    berries: &[[0.1, 0.12, 0.26], [0.6, 0.07, 0.07]],
    stands: 0.75,
    shade: 1.0,
    room: None,
    ..PLAIN
};
/// After the heather: 0.2 to 0.6 m, a dome of thin upright shoots in scales, each ended in a spike of bells at its summer's end; old, its middle falls open.
pub const HEATHER: Ranges = Ranges {
    tall: [0.2, 0.6],
    wide: [1.5, 2.6],
    grows: Grows { outline: [0.42, 4.0, 2.4, 0.0], base: [0.03, 0.08], stems: [14.0, 26.0], feet: 0.5, lean: [4.0, 52.0], bend: -24.0, reach: 0.45, angle: 28.0, rise: 0.24, wander: 0.2, shed: 0.06, fine: 1.2, ..GROWS },
    thick: 0.014,
    dead: [0.06, 0.16],
    leaves: 1050,
    spray: 0.24,
    lay: Lay::Along,
    leafy: 6,
    blade: Blade::Needles { make: NeedleMake::Cord, needle: [0.003, 0.005], thick: 1.0 },
    keeps: true,
    straw: [0.3, 0.5],
    silver: [0.0, 0.15],
    flowers: Flowers { head: mat::SPIKE, on: Where::Ends, many: 160, long: 0.07, hues: &[[0.62, 0.3, 0.58], [0.72, 0.42, 0.66], [0.85, 0.72, 0.82], [0.5, 0.26, 0.6]], at: 0.4, share: 0.95 },
    fruit: 0.0,
    stands: 0.8,
    shade: 0.15,
    room: None,
    marked: Marked::Blown(0.35),
    ..PLAIN
};
/// After the dwarf willow and the creeping juniper: 2 to 12 cm, stems along the ground, its leaves flat over them, fluffy catkins.
pub const MAT: Ranges = Ranges {
    tall: [0.04, 0.12],
    wide: [7.0, 12.0],
    grows: Grows { outline: [0.3, 4.0, 4.0, 0.0], base: [0.0, 0.0], stems: [12.0, 22.0], feet: 0.3, lean: [76.0, 86.0], bend: 3.0, reach: 0.8, angle: 52.0, rise: 0.0, wander: 0.24, orders: 3, shed: 0.0, fine: 1.0, ..GROWS },
    thick: 0.05,
    leaves: 1000,
    spray: 0.9,
    lay: Lay::Level,
    leafy: 10,
    blade: Blade::Own { long: [0.008, 0.022], ratio: [0.65, 0.9], whole: true },
    straw: [0.15, 0.3],
    silver: [0.0, 0.25],
    flowers: Flowers { head: mat::SPIKE, on: Where::Ends, many: 60, long: 0.02, hues: &[[0.8, 0.35, 0.3], [0.85, 0.78, 0.4]], at: 0.12, share: 0.8 },
    fruit: 0.2,
    shade: 0.1,
    room: None,
    marked: Marked::Blown(0.3),
    ..PLAIN
};
/// A spruce or a fir at its tree line: 0.4 to 1.4 m, several times as wide, a dense needled mat shorn by the wind, a bare leader or two over it.
pub const KRUMMHOLZ: Ranges = Ranges {
    tall: [0.5, 1.4],
    wide: [2.4, 3.8],
    grows: Grows { outline: [0.36, 3.0, 2.4, 0.0], base: [0.04, 0.1], stems: [9.0, 16.0], feet: 0.4, lean: [14.0, 78.0], bend: -30.0, reach: 0.7, angle: 58.0, rise: 0.06, wander: 0.26, shed: 0.07, ..GROWS },
    thick: 0.035,
    dead: [0.12, 0.25],
    leaves: 1050,
    spray: 0.22,
    lay: Lay::Along,
    leafy: 8,
    blade: Blade::Needles { make: NeedleMake::Comb, needle: [0.012, 0.02], thick: 0.9 },
    keeps: true,
    straw: [0.0, 0.1],
    silver: [0.0, 0.2],
    twigs: GREY_TWIGS,
    flowers: Flowers { head: mat::BUD, on: Where::Ends, many: 0, long: 0.03, hues: WHITE, at: 0.1, share: 0.0 },
    fruit: 0.0,
    stands: 0.4,
    shade: 0.0,
    room: Some(0.9),
    marked: Marked::Blown(0.8),
    ..PLAIN
};
/// After the gorse: 0.8 to 2.4 m, dense, all green spines of 1 to 3 cm, bare and brown inside, yellow pea flowers near its shoots' ends.
pub const GORSE: Ranges = Ranges {
    tall: [0.8, 2.4],
    wide: [1.0, 1.5],
    grows: Grows { outline: [0.48, 2.6, 2.2, 0.0], base: [0.1, 0.2], stems: [6.0, 12.0], feet: 0.18, lean: [4.0, 46.0], bend: -8.0, reach: 0.4, angle: 46.0, rise: 0.14, wander: 0.24, shed: 0.13, fine: 1.2, orders: 9, forks: 0.3, ..GROWS },
    thick: 0.016,
    dead: [0.1, 0.22],
    leaves: 1050,
    spray: 0.15,
    lay: Lay::Along,
    blade: Blade::Needles { make: NeedleMake::Comb, needle: [0.014, 0.026], thick: 1.0 },
    keeps: true,
    straw: [0.04, 0.16],
    silver: [0.0, 0.08],
    thorn: 0.02,
    flowers: Flowers { head: mat::BUD, on: Where::Along, many: 200, long: 0.032, hues: YELLOW, at: 0.06, share: 0.9 },
    fruit: 0.0,
    stands: 0.75,
    shade: 0.05,
    room: Some(0.6),
    marked: Marked::Blown(0.5),
    ..PLAIN
};
/// After the tree heath: 1 to 4 m, upright limbs, each ended in feathery plumes of short needles, white with bells in its spring.
pub const TREE_HEATH: Ranges = Ranges {
    tall: [1.0, 4.0],
    wide: [0.6, 0.95],
    grows: Grows { outline: [0.66, 1.8, 2.0, 0.0], base: [0.14, 0.26], stems: [6.0, 12.0], feet: 0.16, lean: [2.0, 24.0], bend: -6.0, reach: 0.6, angle: 32.0, rise: 0.26, orders: 5, shed: 0.09, fine: 1.1, ..GROWS },
    thick: 0.013,
    dead: [0.06, 0.16],
    leaves: 1000,
    spray: 0.13,
    lay: Lay::Along,
    leafy: 6,
    blade: Blade::Needles { make: NeedleMake::Comb, needle: [0.005, 0.01], thick: 0.9 },
    keeps: true,
    straw: [0.1, 0.24],
    silver: [0.0, 0.12],
    twigs: BROWN_TWIGS,
    flowers: Flowers { head: mat::SPIKE, on: Where::Ends, many: 160, long: 0.12, hues: &[[0.93, 0.91, 0.86], [0.9, 0.78, 0.84]], at: 0.04, share: 0.85 },
    fruit: 0.0,
    stands: 0.7,
    shade: 0.2,
    room: Some(0.4),
    ..PLAIN
};
/// After the shrubby veronicas: 0.4 to 1.4 m, a neat dome, small whole leaves in four close rows up each shoot, spikes of flowers at their ends.
pub const HEBE: Ranges = Ranges {
    tall: [0.35, 1.2],
    wide: [1.2, 1.7],
    grows: Grows { outline: [0.36, 3.0, 2.0, 0.0], base: [0.04, 0.1], stems: [10.0, 18.0], feet: 0.26, lean: [3.0, 62.0], bend: -12.0, reach: 0.4, angle: 34.0, pairs: true, rise: 0.1, wander: 0.08, shed: 0.11, fine: 1.2, ..GROWS },
    thick: 0.018,
    dead: [0.0, 0.08],
    leaves: 1050,
    spray: 0.16,
    lay: Lay::Along,
    blade: Blade::Own { long: [0.01, 0.03], ratio: [0.35, 0.55], whole: true },
    keeps: true,
    straw: [0.08, 0.24],
    silver: [0.0, 0.4],
    flowers: Flowers { head: mat::SPIKE, on: Where::Ends, many: 90, long: 0.05, hues: &[[0.92, 0.91, 0.9], [0.62, 0.5, 0.82], [0.82, 0.4, 0.62]], at: 0.26, share: 0.75 },
    fruit: 0.0,
    shade: 0.2,
    room: None,
    marked: Marked::Blown(0.35),
    ..PLAIN
};
