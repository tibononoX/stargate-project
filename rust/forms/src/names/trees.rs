//! The trees' names (docs/seeded-trees-plan/03-colours-glow-and-names.md, "Names"): what a species tells the namer (`super::named`): its kin,
//! for its genus (one form, one make of leaf), its genus' ending by its form, its plain noun, and what one would notice of it, from its `Whole`
//! alone. The web's tree maker's (web/src/tuner/trees/names.ts). Pure.
use crate::bark::BarkSort;
use crate::builds::FrondMake;
use crate::flora::culms::{BambooForm, Culms};
use crate::leaf::NeedleMake;
use crate::pigment::{Autumn, Guise};
use crate::species::{Build, Form, Whole};
use crate::year::Habit;

use super::{Family, Name, Told, Trait, named};

/// The genera's endings by form (`Form`'s order), all feminine, as Latin's trees are.
pub const ENDINGS: [&str; 10] = ["ora", "essa", "ara", "anda", "ella", "issa", "una", "ossa", "ica", "usa"];
/// What each form is called plainly.
const NOUN: [&str; 10] = ["broadwood", "column", "umbrella", "giant", "dwarfwood", "spire", "palm", "treefern", "spearwood", "bamboo"];

fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    x.clamp(lo, hi)
}
fn share(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}

/// What one would notice of a bamboo: its culms' colour, its form, their nodes and sheaths, then its leaves.
fn traits_of_bamboo(s: &Whole, g: &Culms) -> Vec<Trait> {
    let (c, l, n) = (s.matter.bark.col, &s.matter.leaf, &g.node);
    let is = |form: BambooForm, how: f64| if g.form == form { how } else { 0.0 };
    let bright = 0.3 * c[0] + 0.59 * c[1] + 0.11 * c[2];
    let all = [
        ("striata", "Striped", if n.stripes > 0.0 { 1.2 } else { 0.0 }),
        ("nigra", "Black", if bright < 0.16 { 1.15 } else { 0.0 }),
        ("aurea", "Golden", if n.stripes == 0.0 && c[0] > 1.1 * c[1] && c[1] > 1.4 * c[2] && bright > 0.3 { 1.1 } else { 0.0 }),
        ("glauca", "Blue-grey", if n.ring >= 0.8 { 0.6 } else { 0.0 }),
        ("sanguinea", "Blood", if s.colours.guise == Guise::Red { 1.05 } else { 0.0 }),
        ("spinosa", "Thorny", is(BambooForm::Thorned, 1.0)),
        ("gigantea", "Giant", is(BambooForm::Giant, 0.95)),
        ("nemoralis", "Grove", is(BambooForm::Grove, 0.8)),
        ("pendula", "Weeping", is(BambooForm::Mountain, 0.5) + share((g.arch - 0.3) / 0.4)),
        ("vestita", "Sheathed", 0.7 * n.kept),
        ("nodosa", "Knotted", share((n.ridge - 0.5) / 0.6)),
        ("macrophylla", "Bigleaf", share((l.long - 0.2) / 0.2)),
        ("microphylla", "Smallleaf", share((0.07 - l.long) / 0.04)),
        ("caespitosa", "Clumped", is(BambooForm::Thicket, 0.4)),
        ("excelsa", "Tall", share(g.tall / 60.0)),
        ("communis", "Common", 0.02),
        ("vulgaris", "Plain", 0.01),
    ];
    sorted(all.into())
}
/// Those it has, the strongest first.
fn sorted(all: Vec<Trait>) -> Vec<Trait> {
    let mut kept: Vec<_> = all.into_iter().filter(|t| t.2 > 0.0).collect();
    kept.sort_by(|a, b| b.2.total_cmp(&a.2));
    kept
}

/// What one would notice of it, the strongest first: its Latin and its plain word, how far it is from the usual, 0 to some 1.
pub fn traits_of(s: &Whole) -> Vec<Trait> {
    if let Build::Culms { culms } = &s.build {
        return traits_of_bamboo(s, culms);
    }
    let (g, m, c, l) = (&s.genes, &s.matter, &s.colours, &s.matter.leaf);
    let needles = l.needles.map(|n| n.make);
    let slim = g.foot / (0.0105 * g.tall.powf(1.25));
    let blade = l.long / if l.leaflets > 0.0 { 2.4 } else { 1.0 };
    let bark = m.bark.kind;
    let leafy = needles.is_none();
    let shed = s.habit != Habit::Keeps;
    let spire_hang = match &s.build {
        Build::Spire { spire } => Some(spire.hang),
        _ => None,
    };
    let plume_lean = match &s.build {
        Build::Plume { plume, .. } => Some(plume.lean),
        _ => None,
    };
    let frond = m.frond;
    let all = [
        ("sanguinea", "Blood", if c.guise == Guise::Red { 1.2 } else { 0.0 }),
        ("argentea", "Silver", if c.guise == Guise::Silver { 1.15 } else { 0.0 }),
        ("glauca", "Blue-grey", if c.guise == Guise::Wax { 1.0 } else { 0.0 }),
        ("pendula", "Weeping", if g.rise_side < -0.07 { 1.1 } else { 0.0 }),
        ("multicaulis", "Manystem", if g.stems > 1 { 1.05 } else { 0.0 }),
        ("longifolia", "Longneedle", l.needles.filter(|n| n.make == NeedleMake::Tuft).map_or(0.0, |n| clamp((n.needle - 0.07) / 0.06, 0.0, 1.05))),
        ("mollis", "Softneedle", if needles == Some(NeedleMake::Knot) { 0.95 } else { 0.0 }),
        ("squamata", "Scaly", if needles == Some(NeedleMake::Cord) { 1.02 } else { 0.0 }),
        ("penicillata", "Brush", if needles == Some(NeedleMake::Tuft) { 0.55 } else { 0.0 }),
        ("cristata", "Curtained", spire_hang.map_or(0.0, |h| share((h - 0.45) / 0.45))),
        ("flabellata", "Fan", if frond.is_some_and(|f| f.make == FrondMake::Fan) { 1.04 } else { 0.0 }),
        ("plumosa", "Plumed", frond.filter(|f| f.make == FrondMake::Feather).map_or(0.0, |f| 0.5 + 0.4 * f.droop)),
        ("inclinata", "Leaning", plume_lean.map_or(0.0, |lean| share((lean - 0.12) / 0.14))),
        ("annulata", "Ringed", m.bark.rings.map_or(0.0, |r| 0.35 + 0.3 * r[1])),
        ("vestita", "Skirted", frond.map_or(0.0, |f| share(f.skirt / 12.0))),
        ("ventricosa", "Bottle", if g.bottle > 0.0 { 1.12 } else { 0.0 }),
        ("grallatoria", "Stilted", if g.stilts > 0.0 { 1.08 } else { 0.0 }),
        ("alata", "Plank-rooted", if g.planks > 0.0 { 0.75 } else { 0.0 }),
        ("papyrifera", "Paperbark", if bark == BarkSort::Paper { 0.95 } else { 0.0 }),
        ("decorticans", "Peeling", if bark == BarkSort::Shedding { 0.85 } else { 0.0 }),
        ("tessellata", "Chequered", if bark == BarkSort::Plated { 0.5 + 0.3 * m.bark.furrow } else { 0.0 }),
        ("rimosa", "Furrowed", if bark == BarkSort::Ridged { clamp(m.bark.furrow - 0.35, 0.0, 0.6) } else { 0.0 }),
        ("rutila", "Red-autumn", if s.habit == Habit::Cold && c.autumn == Autumn::Red { 0.9 } else { 0.0 }),
        ("marcescens", "Rustleaf", if c.held > 0.0 { 0.7 } else { 0.0 }),
        ("sempervirens", "Everleaf", if leafy && !shed { 0.35 } else { 0.0 }),
        ("pinnata", "Feather", if l.leaflets > 0.0 { 0.8 } else { 0.0 }),
        ("lobata", "Lobed", if l.lobes > 0.0 { 0.8 } else { 0.0 }),
        ("serrata", "Sawleaf", if l.teeth > 0.0 { 0.4 + 2.0 * l.teeth } else { 0.0 }),
        ("acuminata", "Longtip", if l.tip > 0.7 { l.tip - 0.25 } else { 0.0 }),
        ("macrophylla", "Bigleaf", clamp((blade - 0.09) / 0.12, 0.0, 1.1)),
        ("microphylla", "Smallleaf", if leafy { clamp((0.055 - blade) / 0.035, 0.0, 1.1) } else { 0.0 }),
        ("angustifolia", "Narrowleaf", if leafy { share((0.36 - l.ratio) / 0.2) } else { 0.0 }),
        ("latifolia", "Wideleaf", if l.leaflets > 0.0 { 0.0 } else { share((l.ratio - 0.6) / 0.2) }),
        ("crassifolia", "Thickleaf", if leafy { share((l.mass - 150.0) / 80.0) } else { 0.0 }),
        ("suberosa", "Corky", if bark == BarkSort::Corky { 0.8 } else { 0.0 }),
        ("laevis", "Smooth", if bark == BarkSort::Smooth { 0.6 } else { 0.0 }),
        ("tortuosa", "Twisted", share((g.wander - 0.3) / 0.15 + g.crook - 0.4)),
        ("robusta", "Stout", share((slim - 1.35) / 0.7)),
        ("gracilis", "Slender", 0.7 * share((0.8 - slim) / 0.35)),
        ("patula", "Spreading", if s.form == Form::Flat { 0.0 } else { share((g.wide / g.tall - 0.85) / 0.4) }),
        ("nigra", "Black", share((-c.shade.light - 0.06) / 0.14)),
        ("pallida", "Pale", share((c.shade.light - 0.06) / 0.1)),
        ("flavescens", "Tawny", share((-c.shade.hue - 5.0) / 8.0)),
        ("praecox", "Early", if shed { share((s.early - 0.4) / 0.9) } else { 0.0 }),
        ("tardiva", "Late", if shed { share((-s.early - 0.4) / 0.9) } else { 0.0 }),
        // (Always one left, for a world's plainest.)
        ("excelsa", "Tall", share(g.tall / 60.0)),
        ("communis", "Common", 0.02),
        ("vulgaris", "Plain", 0.01),
    ];
    sorted(all.into())
}

/// Its kin, for its genus: by its fronds, its needles, its leaflets or lobes, or a whole leaf; the bamboos' their own.
fn kin(s: &Whole) -> u32 {
    if matches!(s.build, Build::Culms { .. }) {
        return 11;
    }
    let l = &s.matter.leaf;
    match (s.matter.frond.map(|f| f.make), l.needles.map(|n| n.make)) {
        (Some(FrondMake::Feather), _) => 7,
        (Some(FrondMake::Lace), _) => 8,
        (Some(FrondMake::Fan), _) => 9,
        (Some(FrondMake::Sword), _) => 10,
        (None, Some(NeedleMake::Comb)) => 3,
        (None, Some(NeedleMake::Tuft)) => 4,
        (None, Some(NeedleMake::Knot)) => 5,
        (None, Some(NeedleMake::Cord)) => 6,
        (None, None) if l.leaflets > 0.0 => 2,
        (None, None) if l.lobes > 0.0 => 1,
        (None, None) => 0,
    }
}

/// The names of a world's species, in their order (`super::named`).
pub fn names_of(species: &[&Whole], world: u32) -> Vec<Name> {
    named(Family::Trees, &species.iter().map(|s| told(s)).collect::<Vec<_>>(), world)
}

/// What a species tells the namer: its genus by its kin and its form, its genus' ending, its plain noun (a broad crown of needles, a
/// needlewood), its traits.
fn told(s: &Whole) -> Told {
    let form = s.form as usize;
    let noun = if s.form == Form::Broad && s.matter.leaf.needles.is_some() { "needlewood" } else { NOUN[form] };
    Told { genus: 8 * kin(s) + form as u32, ending: ENDINGS[form], noun, traits: traits_of(s) }
}
