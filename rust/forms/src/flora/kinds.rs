//! Each plant among the things: its maker, its seed and its numbers at its grown age, and how many times smaller it is drawn than it is made
//! (today's `camera/things.ts` `PLANTS`, `scaleOf`; `trees/kinds.ts`). Written by `tools/today/answers/plants.ts` from today's own text: not by hand.
// (Each is told the rest as it is when not said, whether or not it leaves any out.)
#![allow(clippy::needless_update)]
use super::makers::{Bush, Cap, Domes, Flower, Head, Mushrooms, Palm, Stump, Tuft, bush, domes, flower, mushrooms, palm, stump, tuft};
use super::more::{Beads, Bracken, Lilies, Log, Mound, Pencils, Stalks, Twiggy, beads, bracken, lilies, log, mound, pencils, stalks, twiggy};
use super::parts::Rosette;
use super::{Plant, plant_of};

/// What a plant is made by, with its numbers.
#[derive(Clone, Debug)]
pub enum Made {
    Bush(Bush),
    Palm(Palm),
    Flower(Flower),
    Mushrooms(Mushrooms),
    Stump(Stump),
    Tuft(Tuft),
    Domes(Domes),
    Twiggy(Twiggy),
    Mound(Mound),
    Log(Log),
    Bracken(Bracken),
    Beads(Beads),
    Lilies(Lilies),
    Stalks(Stalks),
    Pencils(Pencils),
}
/// A plant: its name among the things, its maker's seed, how many times smaller it is drawn, what it is made by.
#[derive(Clone, Debug)]
pub struct Kind {
    pub name: &'static str,
    pub seed: f64,
    pub scale: f64,
    pub made: Made,
}
impl Kind {
    /// Its model, in full and at its middle level.
    pub fn plant(&self) -> Plant {
        plant_of(|l| match &self.made {
            Made::Bush(o) => bush(self.seed, o, l),
            Made::Palm(o) => palm(self.seed, o, l),
            Made::Flower(o) => flower(self.seed, o, l),
            Made::Mushrooms(o) => mushrooms(self.seed, o, l),
            Made::Stump(o) => stump(self.seed, o, l),
            Made::Tuft(o) => tuft(self.seed, o, l),
            Made::Domes(o) => domes(self.seed, o, l),
            Made::Twiggy(o) => twiggy(self.seed, o, l),
            Made::Mound(o) => mound(self.seed, o, l),
            Made::Log(o) => log(self.seed, o, l),
            Made::Bracken(o) => bracken(self.seed, o, l),
            Made::Beads(o) => beads(self.seed, o, l),
            Made::Lilies(o) => lilies(self.seed, o, l),
            Made::Stalks(o) => stalks(self.seed, o, l),
            Made::Pencils(o) => pencils(self.seed, o, l),
        })
    }
}

/// All of them, in the things' own order.
#[rustfmt::skip]
pub fn kinds() -> Vec<Kind> {
    vec![
        Kind { name: "bush", seed: 421.0, scale: 0.4113525964997031, made: Made::Bush(Bush { stems: 10.0, open: 0.5, long: 2.05, thick: 0.035, heaps: 6.0, heap: 0.55, cards: 40.0, leaf_long: 0.26, leaf_mat: 12.0, cols: [[0.3, 0.44, 0.17], [0.23, 0.35, 0.13]], bark: [0.4, 0.33, 0.27], ..Default::default() }) },
        Kind { name: "stump", seed: 541.0, scale: 0.8571428912026542, made: Made::Stump(Stump { high: 0.42, r: 0.28, roots: 5.0, bark: [0.38, 0.32, 0.26], ..Default::default() }) },
        Kind { name: "fern", seed: 441.0, scale: 0.7290614109772902, made: Made::Palm(Palm { tall: 0.03, r0: 0.04, r1: 0.04, bark: [0.3, 0.25, 0.18], crown: Rosette { n: 14.0, up: 1.2, low: 0.35, bend: 1.1, long: 1.0, wide: 0.22, segs: 5.0, mat: 25.0, cols: [[0.32, 0.5, 0.18], [0.24, 0.4, 0.14]], ..Default::default() }, skirt: Some(Rosette { n: 5.0, up: 0.15, low: -0.15, bend: 0.4, long: 0.8, wide: 0.22, segs: 5.0, mat: 25.0, cols: [[0.44, 0.33, 0.2], [0.33, 0.24, 0.15]], ..Default::default() }), ..Default::default() }) },
        Kind { name: "yellow", seed: 451.0, scale: 2.920311859675816, made: Made::Flower(Flower { form: Head::Cup, clumps: 5.0, drift: 0.7, stems: 6.0, high: 0.3, head: 0.04, leaves: 6.0, leaf_long: 0.1, cols: [[0.3, 0.45, 0.17], [0.23, 0.36, 0.13]], ..Default::default() }) },
        Kind { name: "orange", seed: 481.0, scale: 2.3748746514320374, made: Made::Flower(Flower { form: Head::Globe, clumps: 5.0, drift: 0.7, stems: 5.0, high: 0.35, head: 0.035, leaves: 6.0, leaf_long: 0.12, cols: [[0.3, 0.45, 0.17], [0.23, 0.36, 0.13]], ..Default::default() }) },
        Kind { name: "white", seed: 471.0, scale: 0.8515883575786243, made: Made::Flower(Flower { form: Head::Umbel, clumps: 3.0, drift: 0.7, stems: 5.0, high: 1.0, head: 0.1, leaves: 7.0, leaf_long: 0.26, cols: [[0.3, 0.45, 0.17], [0.23, 0.36, 0.13]], ..Default::default() }) },
        Kind { name: "mushroom", seed: 521.0, scale: 7.285714149475097, made: Made::Mushrooms(Mushrooms { n: 5.0, size: 0.1, spread: 0.15, cap: [0.75, 0.12, 0.08], foot: [0.92, 0.9, 0.85], form: Cap::Dome, ..Default::default() }) },
        Kind { name: "berry", seed: 431.0, scale: 3.3333333333333335, made: Made::Tuft(Tuft { patch: Some(0.7), blades: 160.0, high: 0.24, foot: 0.0, spread: 0.25, arch: 0.2, wide: 0.05, cols: [[0.25, 0.38, 0.14], [0.18, 0.3, 0.1]], mat: Some(17.0), stems: Some(30.0), stem_high: Some(0.22), head_long: Some(0.035), ..Default::default() }) },
        Kind { name: "lichen", seed: 511.0, scale: 10.0, made: Made::Domes(Domes { domes: 10.0, wide: 0.2, high: 0.085, spread: 0.35, lump: 0.25, skin: [0.82, 0.84, 0.76], mat: 45.0, ..Default::default() }) },
        Kind { name: "cushion", seed: 501.0, scale: 11.11111111111111, made: Made::Domes(Domes { domes: 1.0, wide: 0.3, high: 0.08, spread: 0.0, lump: 0.08, skin: [0.32, 0.46, 0.16], mat: 44.0, ..Default::default() }) },
        Kind { name: "spike", seed: 461.0, scale: 0.8333333333333334, made: Made::Flower(Flower { form: Head::Spike, clumps: 3.0, drift: 0.6, stems: 4.0, high: 1.1, head: 0.38, leaves: 7.0, leaf_long: 0.22, cols: [[0.3, 0.45, 0.17], [0.23, 0.36, 0.13]], ..Default::default() }) },
        Kind { name: "thorn", seed: 311.0, scale: 0.3846153846153846, made: Made::Twiggy(Twiggy { bark: [0.45, 0.42, 0.38], twig_col: [0.43, 0.4, 0.36], cols: [[0.36, 0.45, 0.2], [0.28, 0.36, 0.16]], leaf_mat: Some(21.0), stems: 7.0, open: 0.5, long: 0.72, thick: 0.045, depth: 3.0, spread: 1.7, twigs: 4.0, twig_long: 0.4, leaves: Some(7.0), leaf_long: Some(0.18), ..Default::default() }) },
        Kind { name: "mound", seed: 411.0, scale: 0.3846153846153846, made: Made::Mound(Mound { high: 2.6, wide: 2.2, lobes: 5.0, spires: 1.0, earth: [0.62, 0.36, 0.22], ..Default::default() }) },
        Kind { name: "greyShrub", seed: 321.0, scale: 0.7142857142857143, made: Made::Twiggy(Twiggy { bark: [0.4, 0.37, 0.33], twig_col: [0.38, 0.35, 0.31], cols: [[0.47, 0.52, 0.4], [0.37, 0.42, 0.32]], leaf_mat: Some(17.0), stems: 9.0, open: 0.5, long: 0.46, thick: 0.018, depth: 2.0, spread: 1.0, twigs: 1.0, twig_long: 0.16, leaves: Some(6.0), leaf_long: Some(0.12), straight: true, ..Default::default() }) },
        Kind { name: "tussock", seed: 391.0, scale: 1.5384615384615383, made: Made::Tuft(Tuft { blades: 26.0, high: 0.45, foot: 0.1, spread: 0.85, arch: 0.8, wide: 0.08, cols: [[0.38, 0.46, 0.2], [0.3, 0.38, 0.16]], dead: Some(0.2), dead_col: Some([0.6, 0.55, 0.38]), stems: Some(6.0), stem_high: Some(0.62), ..Default::default() }) },
        Kind { name: "paddle", seed: 571.0, scale: 0.2631578947368421, made: Made::Palm(Palm { tall: 2.2, r0: 0.15, r1: 0.12, bark: [0.42, 0.45, 0.25], bark_mat: Some(7.0), crown: Rosette { n: 9.0, up: 1.4, low: 0.25, bend: 1.3, long: 2.5, wide: 0.32, segs: 7.0, mat: 49.0, cols: [[0.36, 0.55, 0.2], [0.28, 0.45, 0.16]], ..Default::default() }, skirt: Some(Rosette { n: 3.0, up: -0.5, low: -1.1, bend: 0.6, long: 1.8, wide: 0.32, segs: 7.0, mat: 49.0, cols: [[0.44, 0.33, 0.2], [0.33, 0.24, 0.15]], ..Default::default() }), ..Default::default() }) },
        Kind { name: "heart", seed: 581.0, scale: 0.7142857142857143, made: Made::Palm(Palm { tall: 0.05, r0: 0.08, r1: 0.08, bark: [0.3, 0.4, 0.2], crown: Rosette { n: 7.0, up: 1.35, low: 0.6, bend: 0.3, long: 2.0, wide: 0.42, segs: 3.0, mat: 50.0, stalk: Some(0.6), thick: Some(0.025), hang: Some(0.65), cols: [[0.3, 0.5, 0.2], [0.24, 0.42, 0.16]], ..Default::default() }, ..Default::default() }) },
        Kind { name: "drift", seed: 601.0, scale: 1.0, made: Made::Log(Log { long: 5.0, r: 0.2, bark: [0.72, 0.7, 0.66], stubs: 3.0, plate: 0.0, mossy: false, bark_mat: Some(29.0), antlers: Some(5.0), ..Default::default() }) },
        Kind { name: "cotton", seed: 621.0, scale: 2.2222222222222223, made: Made::Tuft(Tuft { blades: 18.0, high: 0.3, foot: 0.09, spread: 0.7, arch: 0.7, wide: 0.035, cols: [[0.36, 0.48, 0.2], [0.28, 0.4, 0.16]], dead: Some(0.2), dead_col: Some([0.55, 0.5, 0.38]), stems: Some(11.0), stem_high: Some(0.42), head: Some(43.0), head_long: Some(0.045), ..Default::default() }) },
        Kind { name: "feather", seed: 631.0, scale: 2.0, made: Made::Tuft(Tuft { blades: 24.0, high: 0.36, foot: 0.1, spread: 0.85, arch: 0.8, wide: 0.06, cols: [[0.38, 0.46, 0.2], [0.3, 0.38, 0.16]], dead: Some(0.2), dead_col: Some([0.6, 0.55, 0.38]), stems: Some(14.0), stem_high: Some(0.5), head: Some(41.0), head_long: Some(0.18), head_wide: Some(0.12), ..Default::default() }) },
        Kind { name: "hummock", seed: 521.0, scale: 3.3333333333333335, made: Made::Domes(Domes { domes: 1.0, wide: 1.0, high: 0.3, spread: 0.0, lump: 0.06, skin: [0.4, 0.41, 0.22], mat: 33.0, ..Default::default() }) },
        Kind { name: "tipMound", seed: 531.0, scale: 1.25, made: Made::Domes(Domes { domes: 2.0, wide: 2.0, high: 0.8, spread: 0.3, lump: 0.1, skin: [0.3, 0.36, 0.16], mat: 33.0, ..Default::default() }) },
        Kind { name: "bracken", seed: 751.0, scale: 0.8333333333333334, made: Made::Bracken(Bracken { fronds: 14.0, high: 1.05, wide: 0.8, wings: 7.0, patch: 2.0, cols: [[0.34, 0.52, 0.18], [0.26, 0.42, 0.14]], ..Default::default() }) },
        Kind { name: "heather", seed: 731.0, scale: 2.857142857142857, made: Made::Tuft(Tuft { patch: Some(0.45), blades: 160.0, high: 0.3, foot: 0.0, spread: 0.5, arch: 0.3, wide: 0.04, cols: [[0.25, 0.32, 0.15], [0.19, 0.25, 0.12]], mat: Some(18.0), stems: Some(60.0), stem_high: Some(0.33), head: Some(41.0), head_long: Some(0.07), head_wide: Some(0.25), ..Default::default() }) },
        Kind { name: "gorse", seed: 741.0, scale: 0.6896551724137931, made: Made::Bush(Bush { stems: 12.0, open: 0.7, long: 1.4, thick: 0.03, heaps: 6.0, heap: 0.5, cards: 50.0, leaf_long: 0.24, leaf_mat: 13.0, cols: [[0.2, 0.32, 0.12], [0.15, 0.25, 0.1]], bark: [0.36, 0.3, 0.24], ..Default::default() }) },
        Kind { name: "glasswort", seed: 561.0, scale: 5.2631578947368425, made: Made::Beads(Beads { candles: 10.0, joints: 4.0, high: 0.19, r: 0.016, patch: 0.5, cols: [[0.38, 0.58, 0.22], [0.3, 0.48, 0.18]], ..Default::default() }) },
        Kind { name: "lily", seed: 811.0, scale: 13.333333333333334, made: Made::Lilies(Lilies { pads: 30.0, size: 0.3, spread: 0.8, flowers: 3.0, cols: [[0.28, 0.46, 0.18], [0.22, 0.38, 0.14]], ..Default::default() }) },
        Kind { name: "reed", seed: 821.0, scale: 0.3846153846153846, made: Made::Stalks(Stalks { stalks: 28.0, high: 2.4, patch: 0.9, leaves: 8.0, leaf_long: 0.45, head: Some(41.0), head_long: Some(0.3), head_wide: Some(0.25), cols: [[0.34, 0.47, 0.3], [0.27, 0.39, 0.24]], straw: Some([0.6, 0.55, 0.38]), ..Default::default() }) },
        Kind { name: "cattail", seed: 831.0, scale: 0.5, made: Made::Stalks(Stalks { stalks: 15.0, high: 1.85, patch: 0.8, leaves: 0.0, leaf_long: 0.0, blades: Some(30.0), every: Some(3.0), club: Some([0.3, 0.19, 0.11]), head_long: Some(0.2), cols: [[0.32, 0.46, 0.2], [0.25, 0.38, 0.16]], straw: Some([0.6, 0.55, 0.38]), ..Default::default() }) },
        Kind { name: "papyrus", seed: 841.0, scale: 0.25, made: Made::Stalks(Stalks { stalks: 14.0, high: 3.7, patch: 0.8, leaves: 0.0, leaf_long: 0.0, mop: Some(16.0), cols: [[0.38, 0.56, 0.2], [0.3, 0.47, 0.16]], ..Default::default() }) },
        Kind { name: "iris", seed: 861.0, scale: 0.9090909090909091, made: Made::Flower(Flower { form: Head::Cup, clumps: 3.0, drift: 0.5, stems: 3.0, high: 1.0, head: 0.09, leaves: 10.0, leaf_long: 0.9, cols: [[0.3, 0.46, 0.22], [0.24, 0.38, 0.18]], upright: Some(1.0), ..Default::default() }) },
        Kind { name: "pencils", seed: 871.0, scale: 5.2631578947368425, made: Made::Pencils(Pencils { n: 300.0, high: 0.17, inner: 0.6, outer: 2.0, bark: [0.5, 0.48, 0.44], ..Default::default() }) },
    ]
}
