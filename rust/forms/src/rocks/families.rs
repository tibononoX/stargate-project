//! The rocks a world's stones are of (docs/plant-maker-plan/06, "Rocks"): nine rocks and ice, each a range of ways to break and of looks; a world's rock of a
//! family is its own within them. The table is the one place their numbers are written.
use rules::environment::Rock;

use super::V3;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Family {
    /// Granite and its like: big blocks, corestones.
    Plutonic,
    /// Basalt: columns, blocks.
    Volcanic,
    /// Scoria, tuff, bombs: lumps.
    Pyroclastic,
    /// Sandstone: slabs in beds.
    Clastic,
    /// Pebbles held in sand: rounded boulders.
    Conglomerate,
    /// Limestone: blocks in beds, dissolved by rain.
    Carbonate,
    /// Slate, schist: plates.
    Foliated,
    /// Gneiss: blocks, banded.
    Gneiss,
    /// Quartzite: splinters, curved breaks.
    Quartzite,
    /// Ice that stands on ice (docs/rust-plan/20, part 15, I5): blocks. No crust's, never brought from elsewhere.
    Ice,
}
/// How a rock comes apart.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Breaks {
    Blocks,
    Columns,
    Lumps,
    Beds,
    Plates,
    Splinters,
}
/// A family's ranges. `wide`, `thick`: its broken pieces' other two lengths for the longest; `askew`: how far off square its cracks run, radians; `bed`:
/// how thick its beds are, of a block's length (0: none to see); `rim`: how wide the soft rim of a broken edge; `chips`, `corners`: how many of its
/// edges and corners broke off; `rough`: how uneven weather leaves it; `rounds`: how fast it wears round, 0 to 1. Painted: its sheen; its colours as written, freshly broken, and whether each needs an air
/// with oxygen; whether its lichens are lime's.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Ranges {
    pub breaks: Breaks,
    pub wide: [f64; 2],
    pub thick: [f64; 2],
    pub askew: [f64; 2],
    pub bed: [f64; 2],
    pub rim: f64,
    pub chips: [f64; 2],
    pub corners: [f64; 2],
    pub rough: f64,
    pub rounds: f64,
    pub sheen: f64,
    pub colours: &'static [(V3, bool)],
    pub lime: bool,
}
/// Every family, by name, as a viewer asks for them, in their order.
pub const FAMILIES: [(&str, Family); 10] = [
    ("granite", Family::Plutonic),
    ("basalt", Family::Volcanic),
    ("scoria", Family::Pyroclastic),
    ("sandstone", Family::Clastic),
    ("conglomerate", Family::Conglomerate),
    ("limestone", Family::Carbonate),
    ("slate", Family::Foliated),
    ("gneiss", Family::Gneiss),
    ("quartzite", Family::Quartzite),
    ("ice", Family::Ice),
];
impl Family {
    pub fn name(self) -> &'static str {
        FAMILIES[self as usize].0
    }
    pub fn ranges(self) -> &'static Ranges {
        &RANGES[self as usize]
    }
    /// The one a world's bedrock is of.
    pub fn of(rock: Rock) -> Family {
        match rock {
            Rock::Granite => Family::Plutonic,
            Rock::Basalt => Family::Volcanic,
            Rock::Sandstone => Family::Clastic,
            Rock::Limestone => Family::Carbonate,
            Rock::Slate => Family::Foliated,
            Rock::Quartz => Family::Quartzite,
        }
    }
    /// The rock a crust must be able to make for it to be there (`rules::geology::rock_possible`); none: anywhere.
    pub fn needs(self) -> Option<Rock> {
        match self {
            Family::Plutonic | Family::Quartzite => Some(Rock::Granite),
            Family::Gneiss | Family::Foliated => Some(Rock::Slate),
            Family::Clastic | Family::Conglomerate => Some(Rock::Sandstone),
            Family::Carbonate => Some(Rock::Limestone),
            Family::Volcanic | Family::Pyroclastic | Family::Ice => None,
        }
    }
}

/// A table of the families' ranges, in `FAMILIES`' order: the code's (`RANGES`), or as the Ascended Editor saved them (`world::saved`).
pub type Rocks = [Ranges; 10];
pub const RANGES: Rocks = [
    Ranges { breaks: Breaks::Blocks, wide: [0.66, 0.95], thick: [0.52, 0.82], askew: [0.12, 0.24], bed: [0.0, 0.0], rim: 0.03, chips: [5.0, 9.0], corners: [4.0, 7.0], rough: 0.05, rounds: 0.6, sheen: 0.0, colours: &[([0.61, 0.585, 0.553], false), ([0.69, 0.6, 0.55], false), ([0.655, 0.61, 0.51], false)], lime: false },
    Ranges { breaks: Breaks::Columns, wide: [0.7, 0.95], thick: [0.55, 0.85], askew: [0.1, 0.18], bed: [0.0, 0.0], rim: 0.026, chips: [4.0, 7.0], corners: [3.0, 5.0], rough: 0.035, rounds: 0.5, sheen: 0.0, colours: &[([0.27, 0.26, 0.25], false), ([0.235, 0.235, 0.245], false), ([0.33, 0.31, 0.29], false)], lime: false },
    Ranges { breaks: Breaks::Lumps, wide: [0.62, 0.92], thick: [0.5, 0.82], askew: [0.2, 0.3], bed: [0.0, 0.0], rim: 0.02, chips: [2.0, 4.0], corners: [3.0, 5.0], rough: 0.1, rounds: 0.9, sheen: 0.0, colours: &[([0.35, 0.215, 0.18], true), ([0.215, 0.195, 0.185], false), ([0.52, 0.45, 0.32], false)], lime: false },
    Ranges { breaks: Breaks::Beds, wide: [0.55, 0.88], thick: [0.22, 0.42], askew: [0.08, 0.18], bed: [0.1, 0.18], rim: 0.034, chips: [3.0, 6.0], corners: [3.0, 5.0], rough: 0.04, rounds: 0.95, sheen: 0.0, colours: &[([0.69, 0.478, 0.322], true), ([0.66, 0.59, 0.48], false), ([0.6, 0.585, 0.54], false)], lime: false },
    Ranges { breaks: Breaks::Lumps, wide: [0.7, 0.95], thick: [0.6, 0.85], askew: [0.12, 0.22], bed: [0.0, 0.0], rim: 0.034, chips: [2.0, 4.0], corners: [3.0, 5.0], rough: 0.075, rounds: 0.8, sheen: 0.0, colours: &[([0.6, 0.54, 0.45], false), ([0.62, 0.46, 0.36], true)], lime: false },
    Ranges { breaks: Breaks::Beds, wide: [0.55, 0.88], thick: [0.34, 0.66], askew: [0.12, 0.2], bed: [0.2, 0.3], rim: 0.036, chips: [6.0, 9.0], corners: [4.0, 6.0], rough: 0.07, rounds: 0.75, sheen: 0.0, colours: &[([0.805, 0.775, 0.71], false), ([0.725, 0.715, 0.675], false)], lime: true },
    Ranges { breaks: Breaks::Plates, wide: [0.45, 0.88], thick: [0.08, 0.2], askew: [0.16, 0.3], bed: [0.06, 0.1], rim: 0.014, chips: [4.0, 6.0], corners: [3.0, 5.0], rough: 0.015, rounds: 0.6, sheen: 0.7, colours: &[([0.365, 0.385, 0.405], false), ([0.385, 0.42, 0.375], false), ([0.4, 0.36, 0.42], false)], lime: false },
    Ranges { breaks: Breaks::Blocks, wide: [0.62, 0.92], thick: [0.46, 0.76], askew: [0.12, 0.24], bed: [0.0, 0.0], rim: 0.03, chips: [5.0, 8.0], corners: [4.0, 6.0], rough: 0.045, rounds: 0.5, sheen: 0.25, colours: &[([0.56, 0.55, 0.535], false), ([0.6, 0.53, 0.49], false)], lime: false },
    Ranges { breaks: Breaks::Splinters, wide: [0.42, 0.78], thick: [0.32, 0.62], askew: [0.28, 0.4], bed: [0.0, 0.0], rim: 0.02, chips: [5.0, 8.0], corners: [4.0, 7.0], rough: 0.025, rounds: 0.15, sheen: 0.35, colours: &[([0.83, 0.81, 0.775], false), ([0.79, 0.7, 0.66], false), ([0.7, 0.695, 0.7], false)], lime: false },
    Ranges { breaks: Breaks::Blocks, wide: [0.5, 0.86], thick: [0.38, 0.74], askew: [0.16, 0.34], bed: [0.0, 0.0], rim: 0.018, chips: [5.0, 9.0], corners: [4.0, 7.0], rough: 0.02, rounds: 0.4, sheen: 0.0, colours: &[([0.78, 0.85, 0.9], false), ([0.74, 0.84, 0.88], false)], lime: false },
];
