//! The grass's kinds and the pictures its cards far off are painted with. A world grows kinds of its own (the plant maker's slice 1,
//! docs/plant-maker-plan/02-grasses.md, `genes`): each kind's pictures are painted from its genes and its own seed (`card_pictures`), a patch of
//! it seen from the side, its blades by the near ones' rules; what it is seen as far off is measured on them (`seen_of`). Today's nine grasses
//! (`GRASSES`, today's `camera/grassCards.ts`) stay as a yardstick, and for the desk till each world's own kinds are wired.
pub mod genes;
mod paint;
mod seen;
mod stems;

pub use paint::{EACH, HIGH, KINDS, Kind, PER_KIND, WIDE, card_pictures, card_sizes, smaller};
pub use seen::{SLANTS, seen_of};

use genes::{Family, Grass, Habit, Head, Section};

/// One of today's grasses: how tall its blades stand, m; how thick it grows, a meadow's 1; how much of it stands in bunches; its blades' width
/// and how far they lean, a meadow's 1; a share of its blades seed stems; a share dead, straw.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Row {
    pub name: &'static str,
    pub tall: f64,
    pub thick: f64,
    pub clumps: f64,
    pub wide: f64,
    pub lean: f64,
    pub heads: f64,
    pub dead: f64,
}
const fn row(name: &'static str, [tall, thick, clumps, wide, lean, heads, dead]: [f64; 7]) -> Row {
    Row { name, tall, thick, clumps, wide, lean, heads, dead }
}
/// Today's grass of each grassy cover, in the order the shaders know them by.
pub const GRASSES: [Row; 9] = [
    row("meadow", [0.32, 1.0, 0.0, 1.0, 1.0, 0.08, 0.0]),
    row("alpine", [0.09, 1.5, 0.0, 0.6, 0.7, 0.05, 0.0]),
    row("floor", [0.22, 0.3, 0.5, 0.9, 1.8, 0.0, 0.0]),
    row("woodland", [0.4, 0.85, 0.0, 1.4, 1.2, 0.12, 0.06]),
    row("steppe", [0.3, 0.55, 0.8, 1.1, 1.2, 0.15, 0.15]),
    row("savanna", [0.42, 0.9, 0.2, 2.0, 1.1, 0.12, 0.1]),
    row("tundra", [0.12, 0.6, 0.4, 0.7, 0.7, 0.04, 0.2]),
    row("wet", [0.42, 1.1, 0.2, 1.4, 0.9, 0.03, 0.04]),
    row("salt", [0.36, 1.3, 0.1, 1.1, 0.45, 0.05, 0.06]),
];
/// A tuft's straw and its seed heads' tone, as the near blades have them (`pass_blades_corners.wgsl`).
const STRAW: [f64; 3] = [0.6, 0.55, 0.38];
/// Today's meadow's green, as its blades are painted on the sheets.
const GREEN: [f64; 3] = [0.3, 0.45, 0.16];
const HEAD_TONE: [f64; 3] = [0.78, 0.74, 0.6];

impl Row {
    /// As a kind's genes, `seed` its pictures' draws: its numbers kept; the rest as today's painter drew every grass, tufts loose or in bunches
    /// as `clumps` says (a bunch habit), six blades a tuft, flat and narrowing all along (a taper of 1, past `RANGES`'s), untwisted, open
    /// panicles without awns; its colours today's, the shade's grass the wood's floor.
    pub fn genes(&self, seed: u32) -> Grass {
        Grass {
            seed,
            family: Family::Grass,
            habit: Habit::Bunch,
            c4: self.name == "savanna",
            shade: self.name == "floor",
            tall: self.tall,
            thick: self.thick,
            shown: 6.0,
            clumps: self.clumps,
            wide: self.wide,
            section: Section::Flat,
            rolls: 0.0,
            taper: 1.0,
            twist: 0.0,
            lean: self.lean,
            heads: self.heads,
            head: if self.heads > 0.0 { Head::OpenPanicle } else { Head::None },
            awns: 0.0,
            dead: self.dead,
            tint: [1.0; 3],
            green: GREEN,
            straw: STRAW,
            head_tone: HEAD_TONE,
        }
    }
}
/// Today's nine as genes, their seeds 1 to 9: what the desk draws till each world's own kinds are wired.
pub fn todays() -> Vec<Grass> {
    GRASSES.iter().zip(1..).map(|(r, seed)| r.genes(seed)).collect()
}
