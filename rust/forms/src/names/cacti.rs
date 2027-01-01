//! The low cacti's names (`super`): kin by their form, a cholla's by its way of growing; what one would notice of one, its flowers, its spines. Pure.
use super::hues::hue_of;
use super::{Family, LEFT, Name, Told, Trait, named, sorted, stature, when, within};
use crate::flora::cacti::{LowCactus, LowForm};

/// By form, in `LowForm`'s order: its genus' ending, its plain noun.
pub const FORMS: [(&str, &str); 4] = [("echinia", "barrel cactus"), ("oglobula", "globe cactus"), ("ocylindra", "joint cactus"), ("opuntia", "pad cactus")];
/// A cholla's ways of growing, in `HABITS`' order.
const WAYS: [Trait; 5] = [("lanata", "Woolly", 0.9), ("saliens", "Jumping", 0.9), ("verticillata", "Candelabrum", 0.9), ("cervicornis", "Staghorn", 0.9), ("tenuis", "Pencil", 0.9)];

pub fn names_of(kinds: &[&LowCactus], world: u32) -> Vec<Name> {
    named(Family::Cacti, &kinds.iter().map(|k| told(k)).collect::<Vec<_>>(), world)
}
fn told(k: &LowCactus) -> Told {
    let (ending, noun) = FORMS[k.form as usize];
    Told { own: k.seed, genus: 8 * k.form as u32 + k.cholla.map_or(0, |c| c.habit as u32), ending, noun, traits: traits_of(k) }
}
/// What one would notice of it, the strongest first.
pub fn traits_of(k: &LowCactus) -> Vec<Trait> {
    let (flower, spine) = (hue_of(k.flower), hue_of(k.spine).spine);
    let way = k.cholla.and_then(|c| WAYS.get(c.habit).copied());
    let ribbed = k.form != LowForm::Cholla && k.form != LowForm::Pads;
    let all = [
        (flower.latin, flower.plain, if k.bloom.is_some() { 0.62 + 0.3 * flower.rare } else { 0.0 }),
        (spine.0, spine.1, if k.spines > 0.15 { 0.5 + 0.4 * k.spines } else { 0.0 }),
        when(k.spines < 0.08, "inermis", "Unarmed", 0.85),
        when(k.spines > 0.5, "ferox", "Fierce", 0.74),
        when(k.lean > 0.3, "inclinata", "Leaning", 0.66),
        when(ribbed && k.ribs > 20, "multicostata", "Many-ribbed", 0.7),
        when(k.form == LowForm::Globes && k.ribs == 0, "tuberculata", "Knobbed", 0.6),
        when(k.form == LowForm::Globes && k.parts > 12, "aggregata", "Crowded", 0.72),
        when(k.form == LowForm::Globes && k.parts == 1, "solitaria", "Lone", 0.72),
        when(k.cold < -18.0, "hiemalis", "Winter", 0.5),
    ];
    let high = within([0.1, if k.form == LowForm::Cholla { 4.0 } else { 1.8 }], k.tall);
    sorted(all.into_iter().chain(way).chain(stature(high)).chain(LEFT))
}
