//! The mushrooms' names (`super`): kin by their form; what one would notice of one, its cap the first. Pure.
use super::hues::hue_of;
use super::{Family, LEFT, Name, Told, Trait, named, sorted, stature, when, within};
use crate::flora::fungi::{Form, Mushroom, Outline, Top};

/// By form, in `Form`'s order: its genus' ending, its plain noun.
pub const FORMS: [(&str, &str); 7] =
    [("amanita", "ringcap"), ("oboleta", "bolete"), ("ocantharella", "funnelcap"), ("olepiota", "parasol"), ("ocoprina", "inkcap"), ("obovista", "puffball"), ("omycena", "tuftcap")];

pub fn names_of(kinds: &[&Mushroom], world: u32) -> Vec<Name> {
    named(Family::Fungi, &kinds.iter().map(|m| told(m)).collect::<Vec<_>>(), world)
}
fn told(m: &Mushroom) -> Told {
    let (ending, noun) = FORMS[m.form as usize];
    Told { own: m.seed, genus: m.form as u32, ending, noun, traits: traits_of(m) }
}
/// What one would notice of it, the strongest first.
pub fn traits_of(m: &Mushroom) -> Vec<Trait> {
    let (cap, g) = (hue_of(m.colour), m.form.ranges());
    let all = [
        (cap.latin, cap.plain, 0.7 + 0.2 * cap.rare),
        when(m.top == Top::Lines, "striata", "Streaked", 0.74),
        when(m.boss > 0.08, "umbonata", "Knobbed", 0.72),
        when(m.opens == Outline::Conical, "conica", "Pointed", 0.76),
        when(m.opens == Outline::Bell && m.form != Form::InkCap, "campanulata", "Bell", 0.73),
        when(m.opens == Outline::Flat && m.form != Form::Parasol, "applanata", "Flat", 0.66),
        when(within(g.high, m.high) > 0.75, "gracilis", "Slender", 0.6),
        when(within(g.thick, m.thick) > 0.75, "robusta", "Stout", 0.58),
        when(m.many > 9, "caespitosa", "Crowded", 0.55),
        when(m.many == 1, "solitaria", "Lone", 0.64),
    ];
    sorted(all.into_iter().chain(stature(within(g.cap, m.cap))).chain(LEFT))
}
