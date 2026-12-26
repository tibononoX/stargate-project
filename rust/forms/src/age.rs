// A species' numbers at an age: the young slender, leafy low and pointed; the old broader than taller, stout, its crown open; the ancient higher and vast, its
// trunk three times as thick and more, gnarled; the dead as they died, grown or ancient (`Relic`).
use base::sums::{pow, round};
use serde::Serialize;

use crate::bark::{Bark, DARK, mix, times};
use crate::builds::{Forked, Frond, Plume, Spire};
use crate::species::{Build, Genes, Matter, Whole};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Age {
    Young,
    Half,
    Grown,
    Old,
    Ancient,
    Dead,
    Relic,
}
pub const AGES: [Age; 7] = [Age::Young, Age::Half, Age::Grown, Age::Old, Age::Ancient, Age::Dead, Age::Relic];
impl Age {
    pub fn dead(self) -> bool {
        matches!(self, Age::Dead | Age::Relic)
    }
    fn ancient(self) -> bool {
        matches!(self, Age::Ancient | Age::Relic)
    }
}

impl Genes {
    /// (A straight stem gains two joints a year at most: years enough to reach its top.)
    fn to_top(self) -> Genes {
        if self.lead > 0.52 { Genes { years: self.years.max(round(self.tall / self.step() / 2.0 + 5.0)), ..self } } else { self }
    }
    /// A crown's. `young`: how much stouter its young are for their world; `most`: no higher, m.
    pub fn at(&self, age: Age, young: f64, most: f64) -> Genes {
        let g = *self;
        let led = g.lead > 0.52;
        match age {
            Age::Grown | Age::Dead => g,
            Age::Half => Genes {
                tall: g.tall * 0.7,
                wide: g.wide * 0.64,
                base: g.base * 0.8,
                foot: g.foot * pow(0.7, 1.45) * (1.0 + 0.5 * (young - 1.0)),
                lead: if led { g.lead } else { 0.5 * g.lead + 0.5 * 0.525 },
                over: g.over.min(1.75),
                widest: g.widest.min(0.42),
                flat: g.flat * 0.7,
                rise: 0.5 * g.rise + 0.12,
                rise_side: g.rise_side.max(0.5 * g.rise_side + 0.05),
                crook: g.crook * 0.75,
                shed: 0.5 * g.shed + 0.07,
                years: 24f64.max(round(0.8 * g.years)),
                ..g
            }
            .to_top(),
            Age::Young => Genes {
                // (One stem of what is leafy from the ground: several fork a few joints up, all of a height so small, and its leaves hung over a bare foot.)
                stems: if g.base <= 0.05 { 1 } else { g.stems },
                tall: g.tall * 0.42,
                wide: g.wide * 0.36,
                base: g.base * 0.55,
                foot: g.foot * pow(0.42, 1.35) * young,
                lead: g.lead.max(0.535),
                over: g.over.min(1.5),
                widest: 0.35,
                flat: g.flat * 0.35,
                angle: g.angle.min(0.9),
                space: 0.25,
                rise: 0.3,
                rise_side: 0.1f64.max(g.rise_side),
                crook: g.crook * 0.5,
                shed: 0.12,
                years: 16.0,
                ..g
            }
            .to_top(),
            Age::Ancient | Age::Relic => {
                let tall = most.min(g.tall * 1.32);
                Genes {
                    tall,
                    wide: g.wide * 1.7,
                    base: g.base * 0.75,
                    foot: if g.bottle > 0.0 { 1.5 * g.foot } else { (3.0 * g.foot).max(0.042 * tall) },
                    lead: g.lead - if led { 0.025 } else { 0.012 },
                    shed: g.shed * 1.1,
                    wander: 0.5f64.min(g.wander * 1.25),
                    crook: 0.3f64.min(g.crook * 1.5 + 0.03),
                    lop: 1.1f64.min(g.lop * 1.8),
                    years: g.years + 5.0,
                    vigour: g.vigour * 1.1,
                    ..g
                }
                .to_top()
            }
            Age::Old => Genes {
                tall: g.tall * 1.16,
                wide: g.wide * 1.32,
                foot: g.foot * 1.65,
                lead: g.lead - if led { 0.02 } else { 0.006 },
                shed: g.shed * 0.9,
                crook: g.crook * 1.3,
                lop: g.lop * 1.7,
                years: g.years + 4.0,
                vigour: g.vigour * 1.1,
                ..g
            }
            .to_top(),
        }
    }
    /// A spire's: young, a child's drawing of a fir, green to the ground; old, bare below.
    pub fn of_spire_at(&self, age: Age, young: f64, most: f64) -> Genes {
        let g = *self;
        match age {
            Age::Young => Genes { tall: 0.34 * g.tall, wide: 0.46 * g.wide, base: 0.03, foot: g.foot * pow(0.34, 1.3) * young, crook: 0.5 * g.crook, ..g },
            Age::Half => Genes { tall: 0.67 * g.tall, wide: 0.74 * g.wide, base: 0.45 * g.base, foot: g.foot * pow(0.67, 1.4) * (1.0 + 0.5 * (young - 1.0)), ..g },
            Age::Grown | Age::Dead => g,
            Age::Ancient | Age::Relic => {
                Genes { tall: most.min(1.28 * g.tall), wide: 1.3 * g.wide, base: 0.06 + 0.9 * g.base, foot: (2.3 * g.foot).max(0.03 * g.tall), crook: 1.6 * g.crook + 0.02, ..g }
            }
            Age::Old => Genes { tall: most.min(1.13 * g.tall), wide: 1.14 * g.wide, base: 0.04 + 1.1 * g.base, foot: 1.42 * g.foot, ..g },
        }
    }
}
impl Spire {
    /// Young, its boughs rising, its twigs flat; old, ragged, its twigs hanging long.
    pub fn at(&self, age: Age) -> Spire {
        let s = *self;
        match age {
            Age::Young => Spire {
                gap: 0.62 * s.gap,
                low: 0.25f64.max(s.low + 0.4),
                high: 0.8f64.max(s.high),
                sag: 0.3 * s.sag,
                hang: 0.2 * s.hang,
                ragged: 0.2 * s.ragged,
                between: 0.6 * s.between,
                ..s
            },
            Age::Half => Spire { gap: 0.85 * s.gap, low: s.low + 0.18, sag: 0.7 * s.sag, hang: 0.65 * s.hang, ragged: 0.5 * s.ragged, ..s },
            Age::Old => Spire { low: s.low - 0.08, hang: 1f64.min(1.15 * s.hang), ragged: 0.8f64.min(s.ragged + 0.14), taper: 0.88 * s.taper, ..s },
            Age::Ancient | Age::Relic => {
                Spire { gap: 1.12 * s.gap, low: s.low - 0.14, hang: 1f64.min(1.2 * s.hang), ragged: 0.9f64.min(s.ragged + 0.3), taper: 0.75 * s.taper, ..s }
            }
            _ => s,
        }
    }
}
impl Bark {
    /// Hardly furrowed yet; deeper, broader, mossier; the dead's fallen off it in patches, its wood under it grey and cracked along.
    pub fn at(&self, age: Age) -> Bark {
        let b = *self;
        match age {
            Age::Half => Bark { furrow: 0.7 * b.furrow, wide: 0.8 * b.wide, peel: 0.8 * b.peel, moss: 0.7 * b.moss, lichen: 0.6 * b.lichen, ..b },
            Age::Young => Bark { furrow: 0.35 * b.furrow, wide: 0.6 * b.wide, peel: 0.5 * b.peel, moss: 0.4 * b.moss, lichen: 0.3 * b.lichen, ..b },
            Age::Old => Bark { furrow: 1f64.min(1.15 * b.furrow), wide: 1.25 * b.wide, moss: 1f64.min(1.2 * b.moss + 0.05), ..b },
            Age::Ancient => {
                Bark { furrow: 1f64.min(1.3 * b.furrow + 0.12), wide: 1.7 * b.wide, long: 0.8 * b.long, moss: 1f64.min(1.4 * b.moss + 0.2), lichen: 1f64.min(b.lichen + 0.15), ..b }
            }
            Age::Relic => Bark { furrow: 0.4, wide: 0.1, long: 22.0, peel: 0.22, ..b.at(Age::Dead) },
            Age::Dead => Bark {
                col: mix(b.col, [0.46, 0.43, 0.39], 0.78),
                under: times(mix(b.col, DARK, 0.4), 0.9),
                furrow: 0.3,
                wide: 0.06,
                long: 18.0,
                peel: 0.32,
                dashes: 0.0,
                moss: 1f64.min(b.moss + 0.1),
                lichen: 1f64.min(b.lichen + 0.2),
                ..b
            },
            Age::Grown => b,
        }
    }
}

/// A tufted species' parts at an age: a palm has its whole tuft before it has a stem, and never thickens; a forked tree divides again at each.
fn tuft_at(g: &Genes, frond: &Frond, plume: &Plume, forked: &Forked, age: Age) -> (Genes, Frond, Plume, Forked) {
    if forked.forks > 0.0 {
        let (tall, foot, forks, long) = match age {
            Age::Young => (0.24, 0.42, 0.0, 1.1),
            Age::Half => (0.56, 0.66, 1f64.max(forked.forks - 2.0), 1.0),
            Age::Old => (1.13, 1.4, forked.forks + 1.0, 0.95),
            Age::Ancient | Age::Relic => (1.24, 2.5, forked.forks + 2.0, 0.85),
            _ => (1.0, 1.0, forked.forks, 1.0),
        };
        let aged = Frond { long: long * frond.long, skirt: if age == Age::Young { 0.0 } else { frond.skirt }, ..*frond };
        return (Genes { tall: tall * g.tall, foot: foot * g.foot, ..*g }, aged, *plume, Forked { forks, ..*forked });
    }
    let (tall, many, long, skirt, lean, low) = match age {
        Age::Young => (1.0, 0.55, 0.7, 0.0, 0.0, 0.5),
        Age::Half => (0.45, 0.85, 0.95, 0.3, 0.5 * plume.lean, 0.15),
        Age::Old => (1.18, 0.85, 1.0, 1.3, plume.lean + 0.02, 0.0),
        Age::Ancient | Age::Relic => (1.4, 0.62, 0.88, 1.8, plume.lean + 0.06, -0.1),
        _ => (1.0, 1.0, 1.0, 1.0, plume.lean, 0.0),
    };
    let aged = Frond { many: 5f64.max(round(many * frond.many)), long: long * frond.long, low: frond.low + low, skirt: round(skirt * frond.skirt), ..*frond };
    let genes = match age {
        Age::Young => Genes { tall: 0.25f64.max(0.05 * g.tall), ..*g },
        _ => Genes { tall: tall * g.tall, foot: g.foot * if age.ancient() { 1.2 } else { 1.0 }, ..*g },
    };
    (genes, aged, Plume { lean, ..*plume }, *forked)
}

/// What one age of a species is grown and meshed by.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Aged {
    pub genes: Genes,
    pub build: Build,
    pub matter: Matter,
}
impl Whole {
    pub fn at(&self, age: Age) -> Aged {
        let m = &self.matter;
        // (A dead one's twigs weathered as its wood.)
        let twig_col = if age.dead() { mix(m.twig_col, [0.4, 0.37, 0.33], 0.7) } else { m.twig_col };
        let matter = Matter { bark: m.bark.at(age), twig_col, ..*m };
        match (self.build, m.frond) {
            (Build::Plume { plume, forked }, Some(frond)) => {
                let (genes, frond, plume, forked) = tuft_at(&self.genes, &frond, &plume, &forked, age);
                Aged { genes, build: Build::Plume { plume, forked }, matter: Matter { frond: Some(frond), ..matter } }
            }
            (Build::Spire { spire }, _) => Aged { genes: self.genes.of_spire_at(age, self.young, self.most), build: Build::Spire { spire: spire.at(age) }, matter },
            _ => Aged { genes: self.genes.at(age, self.young, self.most), build: self.build, matter },
        }
    }
}

/// A tree's look at one moment of its year: its leaves' colours, as so many times those it is painted in (the first for a leaf whose own number is 0, the
/// second for 1), and how many of its leaves are on it (0 to 1: those whose number is under it).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Look {
    pub tone: [crate::bark::V3; 2],
    pub leaves: f64,
}
impl Whole {
    /// As its year has it at `phase` (0 its spring's equinox, a quarter its summer's middle); a dead one, no leaf, ever.
    pub fn look(&self, phase: f64, age: Age) -> Look {
        if age.dead() {
            return Look { tone: self.colours.dead, leaves: 0.0 };
        }
        look_of(&self.colours, &self.year, self.habit, phase)
    }
}
/// A living plant's look at `phase` of its year, by its colours, its leaves' year and what it does with them: a tree's, a bush's (`flora::shrubs`).
pub(crate) fn look_of(c: &crate::pigment::Colours, y: &crate::year::LeafYear, habit: crate::year::Habit, phase: f64) -> Look {
    let at = |v: &[f64]| crate::year::LeafYear::at(v, phase);
    let (leaves, fresh, turned) = (at(&y.leaves), at(&y.fresh), at(&y.turned));
    let blend = |a: crate::bark::V3, b: crate::bark::V3, t: f64| mix(a, b, t.clamp(0.0, 1.0));
    let white = [1.0; 3];
    if habit == crate::year::Habit::Keeps {
        // (A little darker in the cold is the light's part: the crown's newest shoots alone show here.)
        return Look { tone: [blend(white, c.fresh[0], 0.6 * fresh), blend(white, c.fresh[1], fresh)], leaves: 1.0 };
    }
    if leaves < c.held.max(0.03) {
        return Look { tone: c.dead, leaves: c.held };
    }
    // (Those still on it when most have gone are dead already.)
    let gone = if turned > 0.9 { 1.0 - leaves / 0.5 } else { 0.0 };
    let tone = |k: usize| blend(blend(blend(white, c.fresh[k], fresh), c.turns[k], turned), c.dead[k], gone);
    Look { tone: [tone(0), tone(1)], leaves }
}
