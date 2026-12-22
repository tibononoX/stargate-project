//! A species' names (docs/seeded-trees-plan/03-colours-glow-and-names.md, "Names"): a scientific one, an invented genus and what sets it most apart from
//! its world's others in Latin, and a plain one, the same in English; both true of it, from its seed alone. Kin share a genus: one form, one make of
//! leaf. The web's tree maker's lists (web/src/tuner/trees/names.ts), whose genera were each looked up in the index of the world's real ones (GBIF,
//! 2026-12-16) and read for rude words in some twelve languages; drawn here by the Rust game's own stream. Pure.
use base::stream::Stream;

use crate::bark::BarkSort;
use crate::builds::FrondMake;
use crate::leaf::NeedleMake;
use crate::pigment::{Autumn, Guise};
use crate::species::{Build, Form, Whole};
use crate::year::Habit;

/// The genera's stems; their endings by form (`Form`'s order), all feminine, as Latin's trees are.
pub const STEMS: [&str; 88] = [
    "avel", "brem", "hask", "selv", "lorm", "tarn", "zeph", "gorv", "morv", "vorn", "fenn", "kelv", "orsk", "tolv", "dorv", "jorl", "thalv", "quer", "ister", "velk", "narv",
    "saev", "drav", "ekhel", "fyrl", "galv", "hest", "ilv", "jask", "korv", "lysk", "maern", "nolv", "ostr", "pyrl", "quel", "ravv", "sorn", "tesk", "umbr", "valk", "yelv",
    "zarn", "belv", "corm", "dask", "elv", "farn", "grev", "imr", "jarv", "kesk", "mirv", "neld", "oldr", "pelv", "skarv", "torv", "ulv", "verd", "wisk", "yst", "zorl", "cresk",
    "esk", "gresk", "harl", "ingr", "jeld", "kald", "lisk", "norv", "orl", "silv", "tarv", "undr", "vesk", "ysm", "zeld", "askel", "bolv", "thern", "tilv", "oskel", "dralv",
    "vask", "lorv", "stelv",
];
pub const ENDINGS: [&str; 9] = ["ora", "essa", "ara", "anda", "ella", "issa", "una", "ossa", "ica"];
/// What each form is called plainly.
const NOUN: [&str; 9] = ["broadwood", "column", "umbrella", "giant", "dwarfwood", "spire", "palm", "treefern", "spearwood"];

/// A species' two names.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Name {
    pub latin: String,
    pub plain: String,
}

fn clamp(x: f64, lo: f64, hi: f64) -> f64 {
    x.clamp(lo, hi)
}
fn share(x: f64) -> f64 {
    x.clamp(0.0, 1.0)
}

/// What one would notice of it, the strongest first: its Latin and its plain word, how far it is from the usual, 0 to some 1.
pub fn traits_of(s: &Whole) -> Vec<(&'static str, &'static str, f64)> {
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
    let mut kept: Vec<_> = all.into_iter().filter(|t| t.2 > 0.0).collect();
    kept.sort_by(|a, b| b.2.total_cmp(&a.2));
    kept
}

/// Its kin, for its genus: by its fronds, its needles, its leaflets or lobes, or a whole leaf.
fn kin(s: &Whole) -> u32 {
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

/// The names of a world's species, in their order: the first comer takes a name; the next of its kin, its next trait; its traits all taken,
/// another genus. Each Latin name is one species' alone, and so is each plain one, but where every trait of a genus is taken.
pub fn names_of(species: &[&Whole], world: u32) -> Vec<Name> {
    let mut taken = std::collections::HashSet::new();
    species
        .iter()
        .map(|s| {
            let form = s.form as usize;
            let traits = traits_of(s);
            let noun = if s.form == Form::Broad && s.matter.leaf.needles.is_some() { "needlewood" } else { NOUN[form] };
            for again in 0u32.. {
                let mut r = Stream::new(world.wrapping_add(1).wrapping_mul(7919).wrapping_add(again.wrapping_mul(31)), 17 + 8 * kin(s) + form as u32);
                let stem = STEMS[((r.share() * STEMS.len() as f64) as usize).min(STEMS.len() - 1)];
                let genus = format!("{}{}{}", stem[..1].to_uppercase(), &stem[1..], ENDINGS[form]);
                for (latin, plain, _) in &traits {
                    let name = Name { latin: format!("{genus} {latin}"), plain: format!("{plain} {noun}") };
                    if taken.contains(&name.latin) || (again == 0 && taken.contains(&name.plain)) {
                        continue;
                    }
                    taken.insert(name.latin.clone());
                    taken.insert(name.plain.clone());
                    return name;
                }
            }
            unreachable!("a genus is found: the stems are many")
        })
        .collect()
}
