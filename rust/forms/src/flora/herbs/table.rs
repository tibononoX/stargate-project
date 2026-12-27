//! The small plants' table (`super`): each form's name and its ranges, in one place (docs/plant-maker-plan/10-small-plants.md: F210 to F216 and the
//! flora's own F7, F19, F22, F25, F59, F60, F91, F102, F108, F110, F124, F126; ~ where a figure is ours, drawn to look as its plant does).
use super::{Cut, End, Flowers, Form, Head, Herbs, Law, Ranges};
use crate::flora::V3;

/// The forty-four, by name, as a viewer asks for them.
pub const FORMS: [(&str, Form); 44] = [
    ("vase", Form::Vase),
    ("shuttlecock", Form::Shuttlecock),
    ("tongue", Form::Tongue),
    ("oak fern", Form::OakFern),
    ("horsetail", Form::Horsetail),
    ("bracken", Form::Bracken),
    ("tall herb", Form::TallHerb),
    ("cup", Form::Cup),
    ("daisy", Form::Daisy),
    ("globe", Form::Globe),
    ("thistle", Form::Thistle),
    ("umbel", Form::Umbel),
    ("spire", Form::Spire),
    ("bell", Form::Bell),
    ("lichen", Form::Lichen),
    ("cushion", Form::Cushion),
    ("moss", Form::Moss),
    ("creeper", Form::Creeper),
    ("rosette", Form::Rosette),
    ("paddles", Form::Paddles),
    ("hearts", Form::Hearts),
    ("reed", Form::Reed),
    ("plume grass", Form::Plume),
    ("clubs", Form::Clubs),
    ("mops", Form::Mops),
    ("swords", Form::Swords),
    ("rushes", Form::Rushes),
    ("pads", Form::Pads),
    ("candles", Form::Candles),
    ("pencils", Form::Pencils),
    ("knees", Form::Knees),
    ("tuft", Form::Tuft),
    ("tussock", Form::Tussock),
    ("cotton", Form::Cotton),
    ("feather", Form::Feather),
    ("hummock", Form::Hummock),
    ("lily", Form::Lily),
    ("tulip", Form::Tulip),
    ("coneflower", Form::Coneflower),
    ("marigold", Form::Marigold),
    ("orchid", Form::Orchid),
    ("wand", Form::Wand),
    ("froth", Form::Froth),
    ("torch", Form::Torch),
];

const YELLOW: V3 = [0.92, 0.72, 0.16];
const STRAW_SEED: V3 = [0.58, 0.5, 0.34];
/// What dead leaves are: a fern's russet, a soft herb's pale straw, a reed's.
const RUSSET: V3 = [0.46, 0.26, 0.13];
const PALE: V3 = [0.56, 0.48, 0.3];
const REEDS: V3 = [0.64, 0.56, 0.38];
const WHITES: &[V3] = &[[0.92, 0.92, 0.87], [0.93, 0.91, 0.82], [0.93, 0.84, 0.86], [0.86, 0.82, 0.4], [0.82, 0.62, 0.72]];
const DAISIES: &[V3] = &[[0.94, 0.93, 0.9], [0.94, 0.93, 0.9], [0.94, 0.78, 0.18], [0.66, 0.5, 0.82], [0.9, 0.6, 0.72], [0.9, 0.42, 0.16], [0.6, 0.62, 0.9]];
const ROSES: &[V3] = &[[0.88, 0.5, 0.68], [0.76, 0.42, 0.66], [0.92, 0.9, 0.84], [0.56, 0.5, 0.84], [0.93, 0.8, 0.3]];
const PURPLES: &[V3] = &[[0.66, 0.28, 0.6], [0.56, 0.32, 0.72], [0.8, 0.4, 0.62], [0.9, 0.82, 0.4]];
const SPIRES: &[V3] = &[[0.78, 0.36, 0.62], [0.48, 0.4, 0.82], [0.93, 0.87, 0.6], [0.93, 0.9, 0.86], [0.88, 0.46, 0.4]];
const BLUES: &[V3] = &[[0.46, 0.46, 0.86], [0.56, 0.4, 0.8], [0.38, 0.5, 0.88], [0.9, 0.9, 0.92]];
const LILIES: &[V3] = &[[0.95, 0.52, 0.14], [0.95, 0.93, 0.86], [0.9, 0.42, 0.56], [0.94, 0.82, 0.3], [0.78, 0.16, 0.12], [0.86, 0.6, 0.78]];
const TULIPS: &[V3] = &[[0.84, 0.14, 0.12], [0.95, 0.8, 0.2], [0.94, 0.92, 0.86], [0.62, 0.36, 0.76], [0.92, 0.5, 0.62], [0.44, 0.08, 0.2]];
const CONES: &[V3] = &[[0.82, 0.4, 0.62], [0.95, 0.76, 0.14], [0.9, 0.44, 0.2], [0.93, 0.91, 0.85], [0.62, 0.16, 0.14]];
const MARIGOLDS: &[V3] = &[[0.95, 0.6, 0.1], [0.95, 0.82, 0.2], [0.92, 0.55, 0.7], [0.8, 0.18, 0.2], [0.94, 0.92, 0.87], [0.7, 0.4, 0.72]];
const ORCHIDS: &[V3] = &[[0.8, 0.36, 0.7], [0.93, 0.91, 0.88], [0.92, 0.82, 0.32], [0.62, 0.7, 0.3], [0.56, 0.3, 0.66], [0.9, 0.5, 0.3]];
const WANDS: &[V3] = &[[0.3, 0.3, 0.82], [0.52, 0.34, 0.8], [0.84, 0.42, 0.62], [0.93, 0.91, 0.86], [0.42, 0.56, 0.9], [0.9, 0.46, 0.4]];
const FROTHS: &[V3] = &[[0.93, 0.9, 0.78], [0.92, 0.76, 0.16], [0.88, 0.5, 0.64], [0.72, 0.18, 0.3], [0.74, 0.56, 0.8]];
const TORCHES: &[V3] = &[[0.9, 0.28, 0.1], [0.88, 0.14, 0.14], [0.94, 0.5, 0.12], [0.9, 0.3, 0.42]];
/// A lance, uncut.
const LANCE: Cut = Cut { pairs: [0.0; 2], widest: [0.35, 0.6], foot: [0.3, 0.6], deep: [0.0; 2], stalk: [0.0, 0.2], again: [0.0; 2] };
const NO_FLOWER: Flowers = Flowers { head: Head::None, size: [0.0; 2], many: [1.0; 2], rays: [0.0; 2], heart: 0.0, yolk: YELLOW, hues: &[], at: 0.25, share: 0.0, seeds: 0.0, seed: STRAW_SEED };
/// What a form is where its row says nothing.
const PLAIN: Ranges = Ranges {
    tall: [0.1, 0.5],
    wide: [1.0; 2],
    many: [1.0; 2],
    leaves: [0.0; 2],
    leaf: [0.3; 2],
    slim: [0.1; 2],
    lift: [1.0, 0.3],
    droop: 0.0,
    stems: [0.0; 2],
    cut: LANCE,
    flowers: NO_FLOWER,
    end: End::Falls(PALE),
    straw: [0.06, 0.22],
    silver: [0.0, 0.06],
    skins: &[],
    stands: 1.0,
    law: Law::Part,
    room: None,
    reach: 22.0,
};

pub static RANGES: Herbs = [
    // (Vase: after the male and the lady fern: fronds of 30 to 150 cm, 15 to 35 pairs, widest at 0.58 to 0.64 of the frond, an arching vase.)
    Ranges {
        tall: [0.3, 1.1],
        leaves: [12.0, 22.0],
        leaf: [1.0, 1.25],
        slim: [0.13, 0.19],
        lift: [1.35, 0.75],
        droop: 1.0,
        cut: Cut { pairs: [16.0, 30.0], widest: [0.4, 0.55], foot: [0.3, 0.75], deep: [0.9, 1.0], stalk: [0.12, 0.24], again: [0.2, 1.0] },
        end: End::Falls(RUSSET),
        straw: [0.04, 0.16],
        stands: 0.9,
        ..PLAIN
    },
    // (Shuttlecock: after the ostrich fern: 3 to 12 upright fronds of 60 to 170 cm, tapering to a tenth at their feet.)
    Ranges {
        tall: [0.6, 1.5],
        leaves: [6.0, 12.0],
        leaf: [1.0, 1.1],
        slim: [0.1, 0.14],
        lift: [1.5, 1.22],
        droop: 0.5,
        cut: Cut { pairs: [26.0, 40.0], widest: [0.6, 0.7], foot: [0.08, 0.14], deep: [0.9, 1.0], stalk: [0.04, 0.1], again: [0.2, 0.6] },
        end: End::Falls(RUSSET),
        straw: [0.06, 0.18],
        stands: 0.9,
        ..PLAIN
    },
    // (Tongue: after the hart's tongue: uncut straps of 20 to 60 cm.)
    Ranges {
        tall: [0.15, 0.45],
        leaves: [9.0, 16.0],
        leaf: [1.2, 1.5],
        slim: [0.07, 0.11],
        lift: [1.25, 0.5],
        droop: 0.9,
        cut: Cut { pairs: [0.0; 2], widest: [0.3, 0.6], foot: [0.6, 0.8], deep: [0.0; 2], stalk: [0.1, 0.2], again: [0.0; 2] },
        end: End::Keeps,
        straw: [0.02, 0.1],
        stands: 0.8,
        ..PLAIN
    },
    // (Oak fern: after the oak fern: single fronds of 20 to 40 cm, the lowest pinna the largest, held level on a stipe longer than the blade.)
    Ranges {
        tall: [0.16, 0.34],
        wide: [2.6, 4.0],
        many: [22.0, 34.0],
        leaf: [0.6, 0.85],
        slim: [0.42, 0.52],
        lift: [0.2, 0.1],
        droop: 0.3,
        cut: Cut { pairs: [5.0, 9.0], widest: [0.02, 0.08], foot: [0.85, 1.0], deep: [0.95, 1.0], stalk: [0.0, 0.04], again: [0.6, 1.0] },
        end: End::Falls(PALE),
        straw: [0.1, 0.24],
        ..PLAIN
    },
    // (Horsetail: after the field, the great and the wood horsetail: 10 to 150 cm, whorls of 10 to 40 thin branches.)
    Ranges {
        tall: [0.2, 1.1],
        wide: [0.8, 1.6],
        many: [10.0, 16.0],
        leaves: [12.0, 26.0],
        leaf: [0.16, 0.28],
        end: End::Falls(PALE),
        straw: [0.06, 0.2],
        stands: 0.9,
        ..PLAIN
    },
    // (Bracken: after the bracken: single fronds of 60 to 200 cm a hand to a metre apart, the lowest wings the largest; russet and standing in
    // winter.)
    Ranges {
        tall: [0.6, 1.7],
        wide: [1.3, 2.0],
        many: [9.0, 14.0],
        leaves: [7.0, 9.0],
        leaf: [0.6, 0.8],
        slim: [0.13, 0.18],
        droop: 0.3,
        cut: Cut { pairs: [9.0, 14.0], widest: [0.15, 0.3], foot: [0.8, 1.0], deep: [0.85, 1.0], stalk: [0.0; 2], again: [0.0, 0.6] },
        end: End::Stands(RUSSET),
        straw: [0.08, 0.24],
        stands: 0.9,
        law: Law::Bracken,
        room: Some(0.6),
        ..PLAIN
    },
    // (Tall herb: after the hogweed, the angelica and the cold islands' megaherbs: 1.2 to 3 m, leaves of a metre, plates of flowers.)
    Ranges {
        tall: [1.2, 3.0],
        wide: [0.3, 0.7],
        many: [1.0, 3.0],
        leaves: [5.0, 8.0],
        leaf: [0.3, 0.45],
        slim: [0.34, 0.46],
        lift: [1.0, 0.3],
        droop: 0.8,
        stems: [1.0, 2.0],
        cut: Cut { pairs: [4.0, 7.0], widest: [0.2, 0.4], foot: [0.6, 0.9], deep: [0.45, 0.75], stalk: [0.0, 0.05], again: [0.0; 2] },
        flowers: Flowers { head: Head::Umbel, size: [0.14, 0.34], many: [3.0, 5.0], rays: [12.0, 25.0], heart: 0.0, yolk: YELLOW, hues: WHITES, at: 0.26, share: 0.9, seeds: 0.6, seed: STRAW_SEED },
        end: End::Falls(PALE),
        straw: [0.06, 0.18],
        stands: 0.6,
        law: Law::Deep,
        room: Some(0.4),
        ..PLAIN
    },
    // (Cup: after the buttercup, the poppy and the anemone: cups of 2 to 8 cm.)
    Ranges {
        tall: [0.1, 0.6],
        wide: [1.6, 2.6],
        many: [4.0, 6.0],
        leaves: [5.0, 8.0],
        leaf: [0.3, 0.5],
        slim: [0.14, 0.3],
        lift: [0.9, 0.35],
        droop: 0.6,
        stems: [4.0, 6.0],
        cut: Cut { pairs: [2.0, 5.0], widest: [0.4, 0.7], foot: [0.3, 0.7], deep: [0.3, 0.8], stalk: [0.1, 0.3], again: [0.0; 2] },
        flowers: Flowers { head: Head::Cup, size: [0.025, 0.075], many: [1.0, 1.6], rays: [4.0, 7.0], heart: 0.28, yolk: YELLOW, hues: &[], at: 0.12, share: 0.9, seeds: 0.3, seed: STRAW_SEED },
        reach: 16.0,
        ..PLAIN
    },
    // (Daisy: after the ox-eye daisy and the aster: heads of 2 to 7.5 cm, 15 to 40 rays round a disc.)
    Ranges {
        tall: [0.12, 0.8],
        wide: [1.3, 2.2],
        many: [4.0, 6.0],
        leaves: [6.0, 9.0],
        leaf: [0.22, 0.4],
        slim: [0.1, 0.2],
        lift: [0.8, 0.2],
        droop: 0.6,
        stems: [4.0, 6.0],
        cut: Cut { pairs: [3.0, 7.0], widest: [0.55, 0.75], foot: [0.2, 0.4], deep: [0.1, 0.4], stalk: [0.1, 0.3], again: [0.0; 2] },
        flowers: Flowers { head: Head::Daisy, size: [0.03, 0.075], many: [1.0, 1.5], rays: [13.0, 34.0], heart: 0.36, yolk: YELLOW, hues: DAISIES, at: 0.24, share: 0.9, seeds: 0.3, seed: STRAW_SEED },
        reach: 16.0,
        ..PLAIN
    },
    // (Globe: after the clover, the thrift and the scabious: balls of 1.5 to 6 cm.)
    Ranges {
        tall: [0.1, 0.65],
        wide: [1.6, 2.6],
        many: [4.0, 6.0],
        leaves: [6.0, 9.0],
        leaf: [0.24, 0.42],
        slim: [0.12, 0.26],
        lift: [0.9, 0.25],
        droop: 0.6,
        stems: [4.0, 6.0],
        cut: Cut { pairs: [0.0, 4.0], widest: [0.4, 0.7], foot: [0.3, 0.6], deep: [0.0, 0.5], stalk: [0.05, 0.25], again: [0.0; 2] },
        flowers: Flowers { head: Head::Globe, size: [0.022, 0.055], many: [1.0, 1.4], rays: [0.0, 0.0], heart: 0.0, yolk: YELLOW, hues: ROSES, at: 0.26, share: 0.9, seeds: 0.5, seed: STRAW_SEED },
        reach: 16.0,
        ..PLAIN
    },
    // (Thistle: after the spear thistle: 0.5 to 1.5 m, spiny lobed leaves, purple brushes of 2.5 to 5 cm, downy in seed.)
    Ranges {
        tall: [0.45, 1.5],
        wide: [0.7, 1.1],
        many: [2.0, 4.0],
        leaves: [7.0, 10.0],
        leaf: [0.26, 0.4],
        slim: [0.16, 0.24],
        lift: [0.8, 0.15],
        droop: 0.4,
        stems: [2.0, 3.0],
        cut: Cut { pairs: [6.0, 9.0], widest: [0.4, 0.6], foot: [0.4, 0.6], deep: [0.55, 0.85], stalk: [0.0, 0.05], again: [0.0; 2] },
        flowers: Flowers { head: Head::Thistle, size: [0.03, 0.055], many: [2.0, 4.0], rays: [0.0, 0.0], heart: 0.4, yolk: [0.3, 0.38, 0.2], hues: PURPLES, at: 0.3, share: 0.9, seeds: 0.8, seed: [0.86, 0.84, 0.78] },
        end: End::Stands(PALE),
        silver: [0.0, 0.3],
        ..PLAIN
    },
    // (Umbel: after the cow parsley: 0.6 to 1.7 m, plates of 5 to 12 cm on 4 to 15 rays.)
    Ranges {
        tall: [0.35, 1.4],
        wide: [0.6, 1.0],
        many: [3.0, 4.0],
        leaves: [5.0, 8.0],
        leaf: [0.24, 0.36],
        slim: [0.24, 0.36],
        lift: [1.0, 0.3],
        droop: 0.7,
        stems: [3.0, 4.0],
        cut: Cut { pairs: [6.0, 11.0], widest: [0.1, 0.35], foot: [0.6, 0.95], deep: [0.9, 1.0], stalk: [0.2, 0.35], again: [0.6, 1.0] },
        flowers: Flowers { head: Head::Umbel, size: [0.05, 0.12], many: [2.0, 3.0], rays: [5.0, 12.0], heart: 0.0, yolk: YELLOW, hues: WHITES, at: 0.18, share: 0.9, seeds: 0.6, seed: STRAW_SEED },
        reach: 16.0,
        ..PLAIN
    },
    // (Spire: after the foxglove and the lupin: 0.5 to 2 m, a tall spike over a rosette.)
    Ranges {
        tall: [0.4, 1.8],
        wide: [0.5, 0.9],
        many: [3.0, 4.0],
        leaves: [7.0, 10.0],
        leaf: [0.16, 0.28],
        slim: [0.14, 0.24],
        lift: [0.9, 0.25],
        droop: 0.6,
        stems: [2.0, 4.0],
        flowers: Flowers { head: Head::Spire, size: [0.16, 0.5], many: [1.0, 1.0], rays: [0.0, 0.0], heart: 0.0, yolk: YELLOW, hues: SPIRES, at: 0.22, share: 0.9, seeds: 0.5, seed: STRAW_SEED },
        reach: 16.0,
        ..PLAIN
    },
    // (Bell: after the harebell and the campanula: nodding bells of 12 to 30 mm.)
    Ranges {
        tall: [0.12, 0.6],
        wide: [1.2, 2.2],
        many: [3.0, 5.0],
        leaves: [4.0, 7.0],
        leaf: [0.2, 0.36],
        slim: [0.06, 0.16],
        lift: [1.0, 0.3],
        droop: 0.7,
        stems: [3.0, 4.0],
        flowers: Flowers { head: Head::Bell, size: [0.02, 0.036], many: [3.0, 5.0], rays: [0.0, 0.0], heart: 0.0, yolk: YELLOW, hues: BLUES, at: 0.27, share: 0.9, seeds: 0.3, seed: STRAW_SEED },
        reach: 16.0,
        ..PLAIN
    },
    // (Lichen: after the reindeer lichen: grey sponges on the ground.)
    Ranges {
        tall: [0.05, 0.12],
        wide: [5.0, 7.5],
        many: [6.0, 9.0],
        leaf: [1.8, 2.8],
        end: End::Keeps,
        skins: &[[0.82, 0.84, 0.76], [0.7, 0.72, 0.62], [0.78, 0.78, 0.56], [0.62, 0.66, 0.6]],
        reach: 48.0,
        ..PLAIN
    },
    // (Cushion: after the moss campion and the yareta: tight domes, starred with flowers.)
    Ranges {
        tall: [0.05, 0.22],
        wide: [3.0, 5.0],
        many: [1.0, 3.0],
        leaf: [2.6, 3.8],
        flowers: Flowers { head: Head::Cup, size: [0.01, 0.01], many: [1.0, 1.0], rays: [0.0, 0.0], heart: 0.0, yolk: YELLOW, hues: &[[0.9, 0.5, 0.68], [0.93, 0.9, 0.86], [0.92, 0.8, 0.3], [0.5, 0.55, 0.85]], at: 0.2, share: 0.9, seeds: 0.0, seed: STRAW_SEED },
        end: End::Keeps,
        straw: [0.05, 0.2],
        ..PLAIN
    },
    // (Moss: after the haircap and the cushion mosses: soft heaps of 5 to 15 cm.)
    Ranges {
        tall: [0.05, 0.14],
        wide: [5.0, 8.0],
        many: [4.0, 8.0],
        leaf: [2.4, 3.6],
        end: End::Keeps,
        skins: &[[0.3, 0.42, 0.13], [0.24, 0.36, 0.14], [0.42, 0.5, 0.2]],
        stands: 0.6,
        law: Law::Creeps,
        ..PLAIN
    },
    // (Creeper: after the clover, the thyme and the ivy: mats of 3 to 14 cm on runners.)
    Ranges {
        tall: [0.04, 0.13],
        wide: [6.0, 10.0],
        many: [90.0, 130.0],
        leaf: [1.3, 2.0],
        slim: [0.2, 0.3],
        lift: [0.6, 0.1],
        stems: [6.0, 14.0],
        cut: Cut { pairs: [3.0, 6.0], widest: [0.5, 0.75], foot: [0.6, 0.9], deep: [0.85, 1.0], stalk: [0.0, 0.08], again: [0.0; 2] },
        flowers: Flowers { head: Head::Globe, size: [0.014, 0.024], many: [1.0, 1.0], rays: [0.0, 0.0], heart: 0.0, yolk: YELLOW, hues: ROSES, at: 0.25, share: 0.9, seeds: 0.3, seed: STRAW_SEED },
        stands: 0.5,
        law: Law::Creeps,
        reach: 30.0,
        ..PLAIN
    },
    // (Rosette: after the houseleek, the aloe and the agave: 15 to 60 thick leaves at the golden angle.)
    Ranges {
        tall: [0.1, 0.7],
        leaves: [16.0, 40.0],
        leaf: [0.95, 1.15],
        slim: [0.09, 0.17],
        lift: [1.45, 0.15],
        stems: [0.0, 1.0],
        flowers: Flowers { head: Head::Spire, size: [0.1, 0.3], many: [1.0, 1.0], rays: [0.0, 0.0], heart: 0.0, yolk: YELLOW, hues: &[[0.93, 0.5, 0.2], [0.9, 0.75, 0.25], [0.85, 0.35, 0.35]], at: 0.2, share: 0.9, seeds: 0.6, seed: STRAW_SEED },
        end: End::Keeps,
        straw: [0.05, 0.25],
        silver: [0.1, 0.6],
        stands: 0.5,
        law: Law::Dry,
        ..PLAIN
    },
    // (Paddles: after the banana: a false stem of 1 to 3 m, 6 to 11 leaves of 1 to 2.5 m.)
    Ranges {
        tall: [2.4, 5.6],
        leaves: [7.0, 11.0],
        leaf: [0.48, 0.6],
        slim: [0.12, 0.16],
        lift: [1.42, 0.3],
        droop: 1.2,
        end: End::Keeps,
        straw: [0.04, 0.16],
        room: Some(0.4),
        ..PLAIN
    },
    // (Hearts: after the elephant's ear: hearts of half a metre and more on stalks from the ground.)
    Ranges {
        tall: [0.8, 2.2],
        leaves: [5.0, 9.0],
        leaf: [1.3, 1.6],
        slim: [0.19, 0.25],
        lift: [1.35, 0.9],
        droop: 0.25,
        end: End::Keeps,
        straw: [0.02, 0.14],
        room: Some(0.6),
        ..PLAIN
    },
    // (Reed: after the common reed: 1.5 to 4 m, plumes of 20 to 40 cm.)
    Ranges {
        tall: [1.5, 3.8],
        wide: [0.3, 0.45],
        many: [20.0, 26.0],
        leaves: [6.0, 7.0],
        leaf: [0.15, 0.2],
        flowers: Flowers { head: Head::Spire, size: [0.2, 0.36], many: [1.0, 1.0], rays: [0.0, 0.0], heart: 0.0, yolk: YELLOW, hues: &[[0.42, 0.28, 0.3], [0.5, 0.38, 0.26]], at: 0.42, share: 0.95, seeds: 0.95, seed: [0.74, 0.68, 0.54] },
        end: End::Stands(REEDS),
        straw: [0.1, 0.24],
        reach: 48.0,
        ..PLAIN
    },
    // (Plume grass: after the pampas grass and the kans: a tuft of 2 to 4 m, white plumes.)
    Ranges {
        tall: [1.8, 3.8],
        wide: [0.8, 1.0],
        many: [9.0, 14.0],
        slim: [0.008, 0.012],
        flowers: Flowers { head: Head::Spire, size: [0.45, 0.8], many: [1.0, 1.0], rays: [0.0, 0.0], heart: 0.0, yolk: YELLOW, hues: &[[0.9, 0.87, 0.78], [0.86, 0.72, 0.68]], at: 0.45, share: 0.95, seeds: 0.95, seed: [0.84, 0.8, 0.68] },
        end: End::Stands(REEDS),
        straw: [0.12, 0.3],
        ..PLAIN
    },
    // (Clubs: after the cattail: 1.2 to 2.8 m, brown clubs.)
    Ranges {
        tall: [1.2, 2.7],
        wide: [0.35, 0.5],
        many: [13.0, 18.0],
        flowers: Flowers { head: Head::None, size: [0.14, 0.28], many: [1.0, 1.0], rays: [0.0, 0.0], heart: 0.0, yolk: YELLOW, hues: &[], at: 0.2, share: 0.9, seeds: 0.3, seed: STRAW_SEED },
        end: End::Stands(REEDS),
        straw: [0.04, 0.16],
        reach: 48.0,
        ..PLAIN
    },
    // (Mops: after the papyrus: bare stems of 2 to 4.5 m, a burst of threads on each.)
    Ranges {
        tall: [2.0, 4.4],
        wide: [0.22, 0.32],
        many: [12.0, 16.0],
        end: End::Keeps,
        straw: [0.06, 0.2],
        reach: 48.0,
        ..PLAIN
    },
    // (Swords: after the iris: swords of 40 to 120 cm, a few flowers of 6 to 11 cm.)
    Ranges {
        tall: [0.45, 1.15],
        wide: [0.5, 0.8],
        many: [3.0, 4.0],
        leaves: [9.0, 12.0],
        leaf: [0.8, 0.98],
        slim: [0.022, 0.034],
        lift: [1.5, 1.25],
        droop: 0.3,
        stems: [2.0, 3.0],
        cut: Cut { pairs: [0.0; 2], widest: [0.2, 0.4], foot: [0.8, 1.0], deep: [0.0; 2], stalk: [0.0; 2], again: [0.0; 2] },
        flowers: Flowers { head: Head::Cup, size: [0.06, 0.11], many: [1.0, 1.6], rays: [3.0, 3.0], heart: 0.2, yolk: YELLOW, hues: &[[0.93, 0.82, 0.2], [0.42, 0.36, 0.8], [0.85, 0.85, 0.92]], at: 0.17, share: 0.9, seeds: 0.4, seed: STRAW_SEED },
        reach: 16.0,
        ..PLAIN
    },
    // (Rushes: after the soft rush: round stems of 40 to 110 cm in a bunch, brown clusters.)
    Ranges {
        tall: [0.4, 1.1],
        wide: [0.4, 0.6],
        many: [34.0, 48.0],
        flowers: Flowers { head: Head::Globe, size: [0.03, 0.05], many: [1.0, 1.0], rays: [0.0, 0.0], heart: 0.0, yolk: YELLOW, hues: &[[0.42, 0.3, 0.18]], at: 0.3, share: 0.95, seeds: 0.95, seed: [0.4, 0.28, 0.18] },
        end: End::Keeps,
        straw: [0.05, 0.2],
        reach: 16.0,
        ..PLAIN
    },
    // (Pads: after the water lily: round pads of 10 to 40 cm, cups among them.)
    Ranges {
        tall: [0.04, 0.09],
        wide: [1.4, 2.2],
        many: [20.0, 36.0],
        leaf: [0.14, 0.36],
        stems: [2.0, 5.0],
        flowers: Flowers { head: Head::Cup, size: [0.14, 0.14], many: [1.0, 1.0], rays: [0.0, 0.0], heart: 0.0, yolk: YELLOW, hues: &[[0.94, 0.92, 0.9], [0.93, 0.7, 0.8], [0.93, 0.86, 0.4]], at: 0.28, share: 0.9, seeds: 0.0, seed: STRAW_SEED },
        end: End::Falls(PALE),
        straw: [0.02, 0.12],
        ..PLAIN
    },
    // (Candles: after the glasswort: jointed stems of 10 to 35 cm and a centimetre, branched in pairs, red to purple in autumn.)
    Ranges {
        tall: [0.1, 0.34],
        wide: [1.3, 2.1],
        many: [5.0, 7.0],
        leaves: [4.0, 5.0],
        slim: [0.016, 0.024],
        end: End::Stands([0.55, 0.14, 0.2]),
        straw: [0.02, 0.12],
        ..PLAIN
    },
    // (Pencils: after the black mangrove: 100 to 400 pencils of 10 to 25 cm.)
    Ranges {
        tall: [0.12, 0.28],
        wide: [2.6, 4.0],
        many: [220.0, 330.0],
        end: End::Keeps,
        skins: &[[0.5, 0.48, 0.44], [0.42, 0.38, 0.32]],
        reach: 48.0,
        ..PLAIN
    },
    // (Knees: after the swamp cypress: blunt cones of 20 to 90 cm.)
    Ranges {
        tall: [0.25, 0.9],
        wide: [2.2, 3.4],
        many: [7.0, 14.0],
        slim: [0.14, 0.2],
        end: End::Keeps,
        skins: &[[0.46, 0.36, 0.28], [0.4, 0.34, 0.3]],
        reach: 30.0,
        ..PLAIN
    },
    // (Tuft: a tuft of its place's own grass, higher than the rest.)
    Ranges {
        tall: [0.14, 0.7],
        wide: [1.2, 1.7],
        leaves: [24.0, 32.0],
        leaf: [0.7, 0.8],
        slim: [0.05, 0.08],
        lift: [0.75, 0.75],
        droop: 0.6,
        stems: [2.0, 5.0],
        end: End::Stands(REEDS),
        stands: 0.8,
        reach: 16.0,
        ..PLAIN
    },
    // (Tussock: after the tussock grasses: a fountain of blades over a skirt of dead ones.)
    Ranges {
        tall: [0.3, 1.1],
        wide: [1.3, 1.9],
        leaves: [26.0, 36.0],
        leaf: [0.68, 0.78],
        slim: [0.08, 0.14],
        lift: [0.9, 0.9],
        droop: 0.9,
        stems: [4.0, 8.0],
        end: End::Stands(REEDS),
        ..PLAIN
    },
    // (Cotton: after the cotton grass: white heads of 2 to 4 cm on a sedge.)
    Ranges {
        tall: [0.2, 0.6],
        wide: [1.2, 1.8],
        leaves: [16.0, 24.0],
        leaf: [0.62, 0.72],
        slim: [0.05, 0.08],
        lift: [0.7, 0.7],
        droop: 0.7,
        stems: [9.0, 14.0],
        flowers: Flowers { head: Head::Globe, size: [0.032, 0.05], many: [1.0, 1.0], rays: [0.0, 0.0], heart: 0.0, yolk: YELLOW, hues: &[[0.94, 0.94, 0.9]], at: 0.24, share: 0.95, seeds: 0.4, seed: [0.7, 0.66, 0.54] },
        end: End::Stands(REEDS),
        reach: 16.0,
        ..PLAIN
    },
    // (Feather: after the feather grasses: silver awns over fine blades.)
    Ranges {
        tall: [0.3, 0.8],
        wide: [1.2, 1.8],
        leaves: [20.0, 28.0],
        leaf: [0.6, 0.72],
        slim: [0.05, 0.08],
        lift: [0.85, 0.85],
        droop: 0.8,
        stems: [10.0, 16.0],
        flowers: Flowers { head: Head::Spire, size: [0.14, 0.24], many: [1.0, 1.0], rays: [0.0, 0.0], heart: 0.0, yolk: YELLOW, hues: &[[0.88, 0.86, 0.76], [0.8, 0.78, 0.66]], at: 0.24, share: 0.95, seeds: 0.7, seed: [0.76, 0.7, 0.54] },
        end: End::Stands(REEDS),
        ..PLAIN
    },
    // (Hummock: an earth hummock of cold wet ground under its place's turf: 0.3 to 1 m across.)
    Ranges {
        tall: [0.14, 0.4],
        wide: [2.6, 3.4],
        many: [1.0, 1.0],
        leaf: [2.6, 3.4],
        end: End::Keeps,
        ..PLAIN
    },
    // (Lily: after the Turk's cap, the tiger lily and the daylily: 0.4 to 1.4 m, funnels of six petals, 6 to 14 cm across.)
    Ranges {
        tall: [0.4, 1.3],
        wide: [0.6, 1.0],
        many: [2.0, 4.0],
        leaves: [6.0, 9.0],
        leaf: [0.3, 0.45],
        slim: [0.05, 0.09],
        lift: [1.2, 0.5],
        droop: 0.7,
        stems: [1.0, 3.0],
        flowers: Flowers { head: Head::Petals, size: [0.07, 0.14], many: [1.0, 3.0], rays: [6.0, 6.0], heart: 0.0, yolk: [0.72, 0.3, 0.08], hues: LILIES, at: 0.25, share: 0.9, seeds: 0.3, seed: STRAW_SEED },
        law: Law::Floor,
        reach: 16.0,
        ..PLAIN
    },
    // (Tulip: after the tulip and the crocus: 8 to 50 cm, one closed cup of 3 to 8 cm a stem, early in the year.)
    Ranges {
        tall: [0.08, 0.5],
        wide: [1.0, 1.8],
        many: [5.0, 7.0],
        leaves: [3.0, 5.0],
        leaf: [0.6, 0.85],
        slim: [0.05, 0.1],
        lift: [1.35, 0.8],
        droop: 0.4,
        stems: [2.0, 3.0],
        flowers: Flowers { head: Head::Petals, size: [0.035, 0.08], many: [1.0, 1.0], rays: [6.0, 6.0], heart: 0.0, yolk: YELLOW, hues: TULIPS, at: 0.1, share: 0.9, seeds: 0.2, seed: STRAW_SEED },
        reach: 16.0,
        ..PLAIN
    },
    // (Coneflower: after the purple coneflower and the rudbeckia: 0.4 to 1.2 m, 8 to 14 hanging petals, heads of 5 to 11 cm.)
    Ranges {
        tall: [0.35, 1.2],
        wide: [0.7, 1.2],
        many: [3.0, 4.0],
        leaves: [6.0, 9.0],
        leaf: [0.22, 0.36],
        slim: [0.14, 0.24],
        lift: [0.9, 0.25],
        droop: 0.6,
        stems: [2.0, 3.0],
        flowers: Flowers { head: Head::Petals, size: [0.05, 0.11], many: [1.0, 1.5], rays: [8.0, 13.0], heart: 0.4, yolk: [0.36, 0.17, 0.08], hues: CONES, at: 0.32, share: 0.9, seeds: 0.6, seed: [0.3, 0.2, 0.12] },
        reach: 16.0,
        ..PLAIN
    },
    // (Marigold: after the marigold, the peony and the hawkweeds: 0.15 to 0.9 m, full heads of 3 to 12 cm.)
    Ranges {
        tall: [0.15, 0.85],
        wide: [0.9, 1.6],
        many: [3.0, 5.0],
        leaves: [6.0, 9.0],
        leaf: [0.24, 0.42],
        slim: [0.14, 0.28],
        lift: [0.9, 0.25],
        droop: 0.6,
        stems: [3.0, 4.0],
        cut: Cut { pairs: [3.0, 8.0], widest: [0.4, 0.7], foot: [0.3, 0.7], deep: [0.4, 0.95], stalk: [0.05, 0.3], again: [0.0, 0.5] },
        flowers: Flowers { head: Head::Double, size: [0.035, 0.11], many: [1.0, 1.5], rays: [9.0, 22.0], heart: 0.14, yolk: YELLOW, hues: MARIGOLDS, at: 0.29, share: 0.9, seeds: 0.4, seed: STRAW_SEED },
        reach: 16.0,
        ..PLAIN
    },
    // (Orchid: after the wild orchids and the moth orchid: 0.15 to 0.8 m, 5 to 12 faces of 2 to 7 cm on an arch.)
    Ranges {
        tall: [0.18, 0.8],
        wide: [0.6, 1.0],
        many: [2.0, 4.0],
        leaves: [4.0, 6.0],
        leaf: [0.4, 0.6],
        slim: [0.1, 0.18],
        lift: [1.0, 0.2],
        droop: 0.8,
        stems: [1.0, 3.0],
        flowers: Flowers { head: Head::Face, size: [0.025, 0.07], many: [1.0, 1.0], rays: [5.0, 11.0], heart: 0.0, yolk: YELLOW, hues: ORCHIDS, at: 0.18, share: 0.9, seeds: 0.2, seed: STRAW_SEED },
        law: Law::Floor,
        reach: 16.0,
        ..PLAIN
    },
    // (Wand: after the larkspur, the gladiolus and the willowherb: 0.5 to 2 m, 10 to 20 flowers of 2 to 6 cm round its upper half.)
    Ranges {
        tall: [0.5, 1.9],
        wide: [0.4, 0.8],
        many: [2.0, 4.0],
        leaves: [6.0, 9.0],
        leaf: [0.2, 0.34],
        slim: [0.14, 0.32],
        lift: [1.0, 0.3],
        droop: 0.6,
        stems: [2.0, 3.0],
        cut: Cut { pairs: [0.0, 5.0], widest: [0.3, 0.6], foot: [0.4, 0.8], deep: [0.3, 0.9], stalk: [0.1, 0.3], again: [0.0, 0.4] },
        flowers: Flowers { head: Head::Face, size: [0.03, 0.065], many: [1.0, 1.0], rays: [11.0, 20.0], heart: 0.0, yolk: YELLOW, hues: WANDS, at: 0.27, share: 0.9, seeds: 0.4, seed: STRAW_SEED },
        reach: 16.0,
        ..PLAIN
    },
    // (Froth: after the meadowsweet, the astilbe and the goldenrod: 0.4 to 1.5 m, plumes of 10 to 30 cm.)
    Ranges {
        tall: [0.4, 1.5],
        wide: [0.6, 1.0],
        many: [3.0, 4.0],
        leaves: [5.0, 8.0],
        leaf: [0.24, 0.36],
        slim: [0.2, 0.32],
        lift: [1.0, 0.3],
        droop: 0.7,
        stems: [3.0, 4.0],
        cut: Cut { pairs: [4.0, 8.0], widest: [0.2, 0.45], foot: [0.6, 0.9], deep: [0.8, 1.0], stalk: [0.15, 0.35], again: [0.3, 1.0] },
        flowers: Flowers { head: Head::Froth, size: [0.12, 0.32], many: [1.0, 2.5], rays: [0.0, 0.0], heart: 0.0, yolk: YELLOW, hues: FROTHS, at: 0.3, share: 0.9, seeds: 0.7, seed: [0.6, 0.46, 0.3] },
        reach: 16.0,
        ..PLAIN
    },
    // (Torch: after the torch lily and the torch ginger: 0.5 to 1.8 m, one great spike of 10 to 30 cm a stem, over straps.)
    Ranges {
        tall: [0.5, 1.7],
        wide: [0.5, 0.8],
        many: [2.0, 3.0],
        leaves: [9.0, 13.0],
        leaf: [0.55, 0.75],
        slim: [0.03, 0.06],
        lift: [1.4, 0.8],
        droop: 0.9,
        stems: [2.0, 3.0],
        cut: Cut { pairs: [0.0; 2], widest: [0.2, 0.4], foot: [0.8, 1.0], deep: [0.0; 2], stalk: [0.0; 2], again: [0.0; 2] },
        flowers: Flowers { head: Head::Torch, size: [0.1, 0.28], many: [1.0, 1.0], rays: [0.0, 0.0], heart: 0.0, yolk: YELLOW, hues: TORCHES, at: 0.28, share: 0.9, seeds: 0.3, seed: STRAW_SEED },
        end: End::Keeps,
        law: Law::Floor,
        reach: 16.0,
        ..PLAIN
    },
];
