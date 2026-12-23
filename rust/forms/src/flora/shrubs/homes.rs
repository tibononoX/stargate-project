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
}
pub const HOMES: [Home; 8] = [Home::Mild, Home::Cold, Home::Wet, Home::Savanna, Home::Desert, Home::DrySummer, Home::Heath, Home::Jungle];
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
        }
    }
    /// Which of the two it has first: a heath and a cold land are their low ones'.
    pub(super) fn first(self) -> usize {
        usize::from(matches!(self, Home::Cold | Home::Heath))
    }
}

/// Where a world's bushes may grow: each sort of place it has, by its number in `HOMES`, and how much of its land that is.
pub type Grounds = [Option<(TreePlace, f64)>; HOMES.len()];
