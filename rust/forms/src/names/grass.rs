//! The grasses' names (`super`): kin by what it is (a grass, a sedge, a rush), its path and its heads; what one would notice of it from its genes. Pure.
use super::hues::hue_of;
use super::{Family, LEFT, Name, Told, Trait, named, sorted, when, within};
use crate::grass::genes::{Family as Is, Grass, Habit, Head, Section};

/// Its genera's endings: the cool path's grasses, the warm one's, the sedges, the rushes.
pub const ENDINGS: [&str; 4] = ["ochloa", "achne", "ocarex", "ojuncella"];

pub fn names_of(kinds: &[&Grass], world: u32) -> Vec<Name> {
    named(Family::Grass, &kinds.iter().map(|g| told(g)).collect::<Vec<_>>(), world)
}
fn told(g: &Grass) -> Told {
    let (ending, noun) = match (g.family, g.habit) {
        (Is::Sedge, _) => (ENDINGS[2], "sedge"),
        (Is::Rush, _) => (ENDINGS[3], "rush"),
        (_, Habit::Bunch) => (ENDINGS[usize::from(g.c4)], "bunchgrass"),
        (_, Habit::Sod) => (ENDINGS[usize::from(g.c4)], "swardgrass"),
        (_, Habit::Mat) => (ENDINGS[usize::from(g.c4)], "matgrass"),
        (_, Habit::Cushion) => (ENDINGS[usize::from(g.c4)], "cushiongrass"),
    };
    Told { own: g.seed, genus: 32 * g.family as u32 + 16 * u32::from(g.c4) + g.head as u32, ending, noun, traits: traits_of(g) }
}
/// What one would notice of it, the strongest first: its heads, its blades, its stature.
pub fn traits_of(g: &Grass) -> Vec<Trait> {
    let heads = if g.heads > 0.02 { 1.0 } else { 0.0 };
    let head = |is: Head, how: f64| if g.head == is { how * heads } else { 0.0 };
    let (tone, tall) = (hue_of(g.head_tone), within([0.06, 0.9], g.tall));
    let all = [
        ("lanata", "Cotton", head(Head::Cotton, 1.0)),
        ("plumosa", "Plumed", head(Head::Plume, 0.95)),
        ("aristata", "Bearded", if g.awns > 0.3 { (0.6 + 0.3 * g.awns).min(0.9) * heads } else { 0.0 }),
        ("digitata", "Fingered", head(Head::Fingers, 0.85)),
        ("secunda", "Combed", head(Head::OneSided, 0.84)),
        (tone.latin, tone.plain, if matches!(tone.plain, "Fawn" | "Cream" | "Brown") || g.head == Head::None { 0.3 * heads } else { 0.8 * heads }),
        ("spicata", "Spiked", head(Head::Spike, 0.66)),
        ("effusa", "Airy", head(Head::OpenPanicle, 0.6)),
        ("compacta", "Dense", head(Head::TightPanicle, 0.58)),
        when(g.section == Section::Rolled, "convoluta", "Rolled", 0.62),
        when(g.twist > 0.38, "tortilis", "Twisted", 0.64),
        when(g.wide > 1.5, "latifolia", "Broadblade", (0.3 * g.wide).min(0.75)),
        when(g.wide < 0.75, "tenuifolia", "Fineblade", 0.55),
        when(g.lean > 1.4, "cernua", "Nodding", 0.5),
        when(g.lean < 0.6, "stricta", "Upright", 0.45),
        when(g.shade, "umbrosa", "Shade", 0.7),
        when(g.dead > 0.15, "straminea", "Straw", 0.52),
        when(tall > 0.72, "elata", "Tall", 0.8 * tall),
        when(tall < 0.12, "humilis", "Low", 0.56),
        when(g.clumps > 0.6, "caespitosa", "Tufted", 0.4),
    ];
    sorted(all.into_iter().chain(LEFT))
}
