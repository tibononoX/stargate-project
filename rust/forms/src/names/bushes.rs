//! The bushes' names (`super`): kin by their form, a genus' ending for each sort of them; what one would notice of one, its flowers, its berries, its
//! leaves, its stature. Pure.
use super::hues::hue_of;
use super::{Family, LEFT, Name, Told, Trait, named, sorted, stature, when, within};
use crate::flora::shrubs::{FORMS as ALL, Form, Shrub};
use crate::pigment::{Autumn, Guise};
use crate::year::Habit;

/// Its genera's endings: the thorned, the needled, the heaths, the catkin-bearers, the leathery, the desert's, the whips, the scented, the bare-stemmed, the broad-leaved.
pub const ENDINGS: [&str; 10] = ["acantha", "opitys", "erica", "itea", "odaphne", "othamnia", "oclada", "osma", "ocalypta", "ophylla"];

/// A form's genus' ending and its plain noun.
pub fn of_form(form: Form) -> (&'static str, &'static str) {
    let [thorned, needled, heath, catkins, leathery, desert, whips, scented, bare, broad] = ENDINGS;
    match form {
        Form::Stool => (catkins, "stoolbush"),
        Form::Hedge => (thorned, "hedgethorn"),
        Form::Canes => (thorned, "bramble"),
        Form::Briar => (thorned, "briar"),
        Form::Elder => (broad, "platebush"),
        Form::Holly => (leathery, "glossbush"),
        Form::Rosebay => (leathery, "crownbush"),
        Form::Thicket => (catkins, "thicketbush"),
        Form::Osier => (catkins, "osier"),
        Form::DwarfPine => (needled, "brushpine"),
        Form::Juniper => (needled, "needlespire"),
        Form::DwarfBirch => (catkins, "coinbush"),
        Form::Bilberry => (heath, "berryheath"),
        Form::Heather => (heath, "heath"),
        Form::Mat => (catkins, "matbush"),
        Form::Krummholz => (needled, "windpine"),
        Form::ThornBush => (thorned, "cagethorn"),
        Form::Umbrella => (thorned, "flat-thorn"),
        Form::Raisin => (desert, "softbush"),
        Form::GreyShrub => (desert, "ashbush"),
        Form::Creosote => (desert, "vasebush"),
        Form::Wands => (thorned, "wandthorn"),
        Form::Saxaul => (whips, "saltwhip"),
        Form::Tamarisk => (whips, "featherbush"),
        Form::Cushion => (thorned, "cushionthorn"),
        Form::Mound => (scented, "moundbush"),
        Form::Mallee => (bare, "polebush"),
        Form::Manzanita => (leathery, "crooklimb"),
        Form::Sugarbush => (leathery, "chalicebush"),
        Form::Broom => (whips, "whipbush"),
        Form::RockRose => (scented, "paperbush"),
        Form::Rosemary => (scented, "needlebush"),
        Form::Lavender => (scented, "spikebush"),
        Form::Gorse => (thorned, "spinebush"),
        Form::TreeHeath => (heath, "plumeheath"),
        Form::Hebe => (scented, "domebush"),
        Form::Understorey => (broad, "shadebush"),
        Form::Melastome => (broad, "pairleaf"),
        Form::Tufts => (bare, "tuftcane"),
        Form::Hibiscus => (broad, "trumpetbush"),
    }
}
/// How many forms there are.
pub const MANY: usize = ALL.len();

pub fn names_of(kinds: &[&Shrub], world: u32) -> Vec<Name> {
    named(Family::Bushes, &kinds.iter().map(|k| told(k)).collect::<Vec<_>>(), world)
}
fn told(k: &Shrub) -> Told {
    let (ending, noun) = of_form(k.form);
    Told { own: k.seed, genus: k.form as u32, ending, noun, traits: traits_of(k) }
}
/// What one would notice of it, the strongest first.
pub fn traits_of(k: &Shrub) -> Vec<Trait> {
    let (g, l, c) = (&k.ranges, &k.leaf, &k.colours);
    let (bloom, berry) = (hue_of(k.bloom), hue_of(k.fruit));
    let leafy = l.needles.is_none() && !matches!(k.form, Form::Broom | Form::Saxaul);
    let blooms = g.flowers.many > 0 && g.flowers.share > 0.0;
    let all = [
        when(c.guise == Guise::Red, "sanguinea", "Blood", 1.0),
        when(c.guise == Guise::Silver, "argentea", "Silver", 0.95),
        when(c.guise == Guise::Wax, "glauca", "Blue-grey", 0.84),
        (bloom.latin, bloom.plain, if blooms { 0.58 + 0.34 * bloom.rare } else { 0.0 }),
        (berry.berry.0, berry.berry.1, if g.fruit > 0.35 { 0.5 + 0.35 * g.fruit } else { 0.0 }),
        when(k.habit == Habit::Cold && c.autumn == Autumn::Red, "rutila", "Red-autumn", 0.8),
        when(leafy && l.leaflets > 0.0, "pinnata", "Featherleaf", 0.66),
        when(leafy && l.lobes > 0.0, "lobata", "Lobed", 0.68),
        when(leafy && l.teeth > 0.2, "serrata", "Sawleaf", 0.6),
        when(leafy && l.tip > 0.75, "acuminata", "Longtip", 0.57),
        when(leafy && l.long > 0.16, "macrophylla", "Bigleaf", 0.7),
        when(leafy && l.long < 0.015, "microphylla", "Tinyleaf", 0.56),
        when(leafy && l.ratio < 0.2, "angustifolia", "Narrowleaf", 0.55),
        when(leafy && l.ratio > 0.8, "rotundifolia", "Roundleaf", 0.58),
        when(g.thorn > 0.02, "spinosissima", "Thorny", 0.54),
        when(k.stems > 9, "multicaulis", "Manystem", 0.5),
        when(within(g.wide, k.wide) > 0.85, "patula", "Spreading", 0.53),
        when(k.habit == Habit::Keeps && leafy, "sempervirens", "Everleaf", 0.3),
    ];
    sorted(all.into_iter().chain(stature(within(g.tall, k.high))).chain(LEFT))
}
