//! The climbers' names (`super`): kin by their form; what one would notice of one, its leaves, its stem, its colour. Pure.
use super::hues::hue_of;
use super::{Family, LEFT, Name, Told, Trait, named, sorted, when, within};
use crate::climbers::{Climber, Form, Leaf, RANGES, Section};

/// By form, in `FORMS`' order: its genus' ending, its plain noun; none for the roots a tree lets down itself, which are that tree's.
pub const FORMS: [Option<(&str, &str)>; 9] = [
    Some(("oliana", "liana")),
    Some(("oconvolva", "twiner")),
    Some(("ohedera", "ivy")),
    Some(("oscindapsa", "shinglevine")),
    Some(("usnea", "beard-lichen")),
    Some(("oneckera", "hanging-moss")),
    Some(("olandsia", "perchplant")),
    Some(("oporia", "shelf-fungus")),
    None,
];

/// The names of a world's climbers; a tree's own roots, none.
pub fn names_of(kinds: &[&Climber], world: u32) -> Vec<Option<Name>> {
    let (at, all): (Vec<usize>, Vec<Told>) = kinds.iter().enumerate().filter_map(|(i, c)| Some((i, told(c)?))).unzip();
    let mut names = vec![None; kinds.len()];
    at.into_iter().zip(named(Family::Climbers, &all, world)).for_each(|(i, n)| names[i] = Some(n));
    names
}
fn told(c: &Climber) -> Option<Told> {
    FORMS[c.form as usize].map(|(ending, noun)| Told { own: c.seed, genus: c.form as u32, ending, noun, traits: traits_of(c) })
}
/// What one would notice of it, the strongest first.
pub fn traits_of(c: &Climber) -> Vec<Trait> {
    let (g, hue) = (&RANGES[c.form as usize], hue_of(c.cols[0]));
    let leafy = matches!(c.form, Form::Liana | Form::Twiner | Form::Ivy | Form::Shingles | Form::Nest);
    let leaf = |is: Leaf, how: f64| if leafy && c.leaf == is { how } else { 0.0 };
    let (girth, long, high) = (within(g.girth, c.girth), within(g.long, c.long), within(g.high, c.high));
    // (A leaf a form always has comes last: it tells none from another.)
    let all = [
        ("lobata", "Lobed", leaf(Leaf::Lobed, if c.form == Form::Ivy { 0.4 } else { 0.75 })),
        ("cordata", "Heartleaf", leaf(Leaf::Heart, 0.74)),
        ("ovata", "Ovalleaf", leaf(Leaf::Oval, 0.66)),
        ("velaris", "Sailleaf", leaf(Leaf::Sail, 0.4)),
        ("loriformis", "Strapleaf", leaf(Leaf::Strap, 0.4)),
        when(c.form == Form::Liana && c.section == Section::Ribbon, "taeniata", "Ribbon", 0.9),
        when(c.form == Form::Liana && c.section == Section::Cable, "funalis", "Cable", 0.88),
        when(c.falls && leafy, "decidua", "Shedding", 0.6),
        when(!leafy, hue.latin, hue.plain, 0.7),
        when(c.girth > 0.0 && girth > 0.75, "crassa", "Thick", 0.7 * girth),
        when(c.girth > 0.0 && girth < 0.25, "filiformis", "Thread", 0.7 * (1.0 - girth)),
        when(long > 0.75, "longissima", "Long", 0.72 * long),
        when(c.long > 0.0 && long < 0.25, "brevis", "Short", 0.64 * (1.0 - long)),
        when(high > 0.8, "scandens", "High-climbing", 0.5),
        when(c.cover > 0.0 && within(g.cover, c.cover) > 0.7, "obtegens", "Mantling", 0.62),
    ];
    sorted(all.into_iter().chain(LEFT))
}
