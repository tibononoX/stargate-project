//! The sorts of places bushes grow in (`super`), each its covers' (world/src/numbers/bushes.rs `covers`), and the forms each calls for.
use super::Form;
use crate::place::TreePlace;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Home {
    Mild,
    Cold,
    Wet,
    Savanna,
    Desert,
    DrySummer,
    Heath,
    Jungle,
    /// Dry grass; a desert with a winter; a dry land's green ribbons; a cold island's and a tropical height's moor.
    Steppe,
    ColdDesert,
    Ribbon,
    Moor,
}
pub const HOMES: [Home; 12] = [
    Home::Mild,
    Home::Cold,
    Home::Wet,
    Home::Savanna,
    Home::Desert,
    Home::DrySummer,
    Home::Heath,
    Home::Jungle,
    Home::Steppe,
    Home::ColdDesert,
    Home::Ribbon,
    Home::Moor,
];
impl Home {
    /// The tall forms it calls for, and the low ones.
    pub fn forms(self) -> [&'static [Form]; 2] {
        use Form as F;
        match self {
            Home::Mild => [&[F::Stool, F::Hedge, F::Canes, F::Briar, F::Elder, F::Holly, F::Rosebay], &[F::Bilberry, F::Hebe]],
            Home::Cold => [&[F::Thicket, F::DwarfPine, F::Juniper, F::Krummholz], &[F::Bilberry, F::Mat, F::Heather, F::DwarfBirch]],
            Home::Wet => [&[F::Thicket, F::Osier, F::Elder], &[F::Heather, F::Bilberry, F::DwarfBirch]],
            Home::Savanna => [&[F::ThornBush, F::Umbrella, F::Raisin], &[]],
            Home::Desert => [&[F::GreyShrub, F::Creosote, F::Wands, F::Saxaul, F::Tamarisk], &[F::Cushion]],
            Home::DrySummer => [&[F::Mound, F::Mallee, F::Manzanita, F::Sugarbush, F::Broom, F::TreeHeath], &[F::Lavender, F::Rosemary, F::RockRose, F::Cushion]],
            Home::Heath => [&[F::Gorse, F::Broom, F::TreeHeath, F::Juniper], &[F::Heather, F::Hebe]],
            Home::Jungle => [&[F::Understorey, F::Melastome, F::Tufts, F::Hibiscus], &[]],
            Home::Steppe => [&[F::Hedge, F::Briar, F::Broom, F::GreyShrub], &[]],
            Home::ColdDesert => [&[F::GreyShrub, F::Saxaul, F::Tamarisk], &[F::Cushion]],
            Home::Ribbon => [&[F::Tamarisk, F::Thicket, F::Osier], &[]],
            Home::Moor => [&[F::TreeHeath, F::Broom, F::Thicket], &[F::Heather, F::Hebe, F::Mat]],
        }
    }
    /// Whether one of its forms lives in its place on this world, by its year's mean and its coldest season's, °C (docs/flora/21-sources.md, F84, F172, F220; an
    /// ocotillo bears some −12 at its coldest hour, a creosote bush −16, a holly no January under −2); there is always one that does.
    pub(super) fn bears(self, form: Form, place: &TreePlace) -> bool {
        match (self, form) {
            (Home::Ribbon, Form::Tamarisk) => place.mean() > 14.0,
            (Home::Ribbon, _) => place.mean() <= 14.0,
            (_, Form::Wands) => place.coldest() > 1.0,
            (_, Form::Creosote) => place.coldest() > -3.0,
            (_, Form::Holly) => place.coldest() > -2.0,
            _ => true,
        }
    }
    /// Whether it takes one its world has already before one of its own: eight are the most.
    pub(super) fn kin(self) -> bool {
        matches!(self, Home::Steppe | Home::ColdDesert | Home::Ribbon | Home::Moor)
    }
    /// Which of the two it has first: a heath, a moor and a cold land are their low ones'.
    pub(super) fn first(self) -> usize {
        usize::from(matches!(self, Home::Cold | Home::Heath | Home::Moor))
    }
}

/// Where a world's bushes may grow: each sort of place it has, by its number in `HOMES`, and how much of its land that is.
pub type Grounds = [Option<(TreePlace, f64)>; HOMES.len()];
