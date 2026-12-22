//! A kind of grass a world grows (the plant maker's slice 1, docs/plant-maker-plan/02-grasses.md): its genes, which its places set first and its
//! own seed draws within what they allow; their ranges in one table; the eight rows of the world's block it is told to the card by.

/// Grass proper, a sedge (three-edged solid stems, three ranks), a rush (round leafless stems).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Family {
    Grass,
    Sedge,
    Rush,
}
/// How it spreads: in bunches with bare ground between, a sod by runners under the ground, a mat by runners over it, tight cushions.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Habit {
    Bunch,
    Sod,
    Mat,
    Cushion,
}
/// A blade across: flat, folded on a keel, rolled into a bristle, three-edged (a sedge's), round (a rush's).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Section {
    Flat,
    Keeled,
    Rolled,
    ThreeEdged,
    Round,
}
/// Its seed heads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Head {
    None,
    OpenPanicle,
    TightPanicle,
    Spike,
    /// Spikes set off at the top, two to six (big bluestem's "turkey foot").
    Fingers,
    /// Spikes on one side, at an angle (blue grama's; a salt marsh's cordgrass).
    OneSided,
    Plume,
    /// A sedge's dark spike.
    SedgeSpike,
    /// A rush's brown cluster some way under its tip.
    RushCluster,
    Cotton,
}

/// A kind of grass: its family and habit, its path (C4 or C3), whether it is the shade's under trees; its blades' usual height (m), how thick it
/// grows (a meadow's 32 tufts a m² its 1), how many of a tuft's six blades show, how much of it stands in bunches; its blades' width (today's drawn
/// blade its 1), section, how much they roll when dry, the share of their length that narrows, their twist (turns), how far they lean (today's
/// meadow its 1); the share of its blades seed stems, their heads, how much they are awned; the share dead, straw; its tint (what its cover's plants'
/// tone is times on it: its green over its home cover's grass), its own green under its star in its summer (docs/plant-maker-plan/14-colours.md),
/// its straw cured, its heads' colour; its own seed, its pictures' draws.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Grass {
    pub seed: u32,
    pub family: Family,
    pub habit: Habit,
    pub c4: bool,
    pub shade: bool,
    pub tall: f64,
    pub thick: f64,
    pub shown: f64,
    pub clumps: f64,
    pub wide: f64,
    pub section: Section,
    pub rolls: f64,
    pub taper: f64,
    pub twist: f64,
    pub lean: f64,
    pub heads: f64,
    pub head: Head,
    pub awns: f64,
    pub dead: f64,
    pub tint: [f64; 3],
    pub green: [f64; 3],
    pub straw: [f64; 3],
    pub head_tone: [f64; 3],
}

/// The most a kind's tint is on its cover's plants: its green over its home cover's grass, which other kinds share.
pub const TINTED: f64 = 8.0;
/// The tallest a kind's blades stand on the whole, m: with its seed stems (some 2.0 times it) its plumes 4 m up, as elephant grass's and pampas's
/// on the Earth, no world's taller whatever its gravity (the owner, 2026-12-22: "make grass as tall as it could get in real life, and depending on
/// the conditions of the planet"; it was the thigh's 0.45 m).
pub const TALLEST: f64 = 2.0;
/// The most kinds a world has, and a kind's rows in its block.
pub const MOST: usize = 16;
pub const ROWS: usize = 8;

/// Each gene's range, lowest and highest (docs/plant-maker-plan/02-grasses.md, "Genes"): what the places set and the seed draws stay within.
pub struct Ranges {
    /// By habit (bunch, sod, mat, cushion): blades' usual height, m, before rain and gravity.
    pub tall: [[f64; 2]; 4],
    pub thick: [f64; 2],
    pub shown: [f64; 2],
    pub clumps: [f64; 2],
    pub wide: [f64; 2],
    pub rolls: [f64; 2],
    pub taper: [f64; 2],
    pub twist: [f64; 2],
    pub lean: [f64; 2],
    pub heads: [f64; 2],
    pub awns: [f64; 2],
    pub dead: [f64; 2],
}
pub const RANGES: Ranges = Ranges {
    tall: [[0.05, TALLEST], [0.03, TALLEST], [0.01, 0.06], [0.01, 0.08]],
    thick: [0.15, 1.5],
    shown: [3.0, 6.0],
    clumps: [0.0, 0.9],
    wide: [0.4, 2.0],
    rolls: [0.0, 1.0],
    taper: [0.15, 0.5],
    twist: [0.0, 0.5],
    lean: [0.45, 1.8],
    heads: [0.0, 0.6],
    awns: [0.0, 1.0],
    dead: [0.0, 0.2],
};

impl Grass {
    /// Its eight rows of the world's block (`world/rules/world.wgsl` `grassKinds_`), as the card reads them; `seen`: how much of its ground's colour and
    /// of straw it is seen as from far off at three slants (shallow, middle, from above), measured on its pictures.
    ///
    /// 0: tall, thick, clumps, wide; 1: lean, heads, dead, shown; 2: tint, taper; 3: straw, twist; 4: heads' colour, head; 5: section, rolls,
    /// awns, family; 6: seen shallow, seen middle; 7: seen from above, shade, habit.
    pub fn rows(&self, seen: [[f32; 2]; 3]) -> [[f32; 4]; ROWS] {
        let n = |v: f64| v as f32;
        let three = |c: [f64; 3], w: f64| [n(c[0]), n(c[1]), n(c[2]), n(w)];
        [
            [n(self.tall), n(self.thick), n(self.clumps), n(self.wide)],
            [n(self.lean), n(self.heads), n(self.dead), n(self.shown)],
            three(self.tint, self.taper),
            three(self.straw, self.twist),
            three(self.head_tone, self.head as u8 as f64),
            [self.section as u8 as f32, n(self.rolls), n(self.awns), self.family as u8 as f32],
            [seen[0][0], seen[0][1], seen[1][0], seen[1][1]],
            [seen[2][0], seen[2][1], f32::from(u8::from(self.shade)), self.habit as u8 as f32],
        ]
    }
    /// Within its ranges, every one.
    pub fn within(&self) -> bool {
        let r = &RANGES;
        let inside = |v: f64, [lo, hi]: [f64; 2]| (lo..=hi).contains(&v);
        inside(self.tall, [0.0, TALLEST])
            && inside(self.tall, r.tall[self.habit as usize])
            && inside(self.thick, r.thick)
            && inside(self.shown, r.shown)
            && inside(self.clumps, r.clumps)
            && inside(self.wide, r.wide)
            && inside(self.rolls, r.rolls)
            && inside(self.taper, r.taper)
            && inside(self.twist, r.twist)
            && inside(self.lean, r.lean)
            && inside(self.heads, r.heads)
            && inside(self.awns, r.awns)
            && inside(self.dead, r.dead)
            && self.tint.iter().all(|c| (0.0..=TINTED).contains(c))
            && self.green.iter().chain(&self.straw).chain(&self.head_tone).all(|c| (0.0..=1.0).contains(c))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Its rows hold its numbers in their places.
    #[test]
    fn a_kind_s_rows_hold_its_genes() {
        let g = Grass {
            seed: 7,
            family: Family::Sedge,
            habit: Habit::Bunch,
            c4: false,
            shade: true,
            tall: 0.3,
            thick: 0.9,
            shown: 5.0,
            clumps: 0.4,
            wide: 1.1,
            section: Section::ThreeEdged,
            rolls: 0.2,
            taper: 0.3,
            twist: 0.1,
            lean: 1.0,
            heads: 0.05,
            head: Head::SedgeSpike,
            awns: 0.0,
            dead: 0.05,
            tint: [0.9, 1.1, 0.8],
            green: [0.3, 0.42, 0.18],
            straw: [0.6, 0.55, 0.38],
            head_tone: [0.2, 0.15, 0.1],
        };
        assert!(g.within());
        let r = g.rows([[0.6, 0.4], [0.5, 0.5], [0.7, 0.3]]);
        assert_eq!(r[0], [0.3, 0.9, 0.4, 1.1]);
        assert_eq!((r[4][3], r[5][0], r[5][3], r[7][2], r[7][3]), (7.0, 3.0, 1.0, 1.0, 0.0));
        assert!(!Grass { tall: 2.1, ..g }.within(), "over elephant grass");
    }
}
