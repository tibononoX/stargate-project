//! What a stone wears (docs/plant-maker-plan/23-rocks-painted-better.md): which of its rock's painted looks, by how it came to lie where it does, so that each
//! look has its reason; by its world's seed where its rock is one body with one grain; and which pictures a world's stones wear between them.
use super::families::Family;
use super::kinds::Way;

/// How a rock is painted: where its looks' files are (draw/shaders/stones/looks), how many it has; which of them has a brown rind, from 1 (0: none); how
/// it lies in layers (0: in none; draw/shaders/stones/faced.wgsl `layers_`); whether it breaks in lumps, round all over, with no flat face.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Painted {
    pub family: Family,
    pub folder: &'static str,
    pub looks: usize,
    pub rind: usize,
    pub beds: usize,
    pub lumps: bool,
}
/// What tells the card a stone is of ice (draw/shaders/stones/ice.wgsl), where a rock tells how it lies in layers.
pub const ICE_BEDS: usize = 6;
const fn painted(family: Family, folder: &'static str, looks: usize, (rind, beds, lumps): (usize, usize, bool)) -> Painted {
    Painted { family, folder, looks, rind, beds, lumps }
}
pub const PAINTED: [Painted; 10] = [
    painted(Family::Plutonic, "granite", 3, (0, 0, false)),
    painted(Family::Volcanic, "basalt", 3, (3, 0, false)),
    painted(Family::Clastic, "sandstone", 2, (0, 1, false)),
    painted(Family::Carbonate, "limestone", 2, (0, 2, false)),
    painted(Family::Foliated, "slate", 2, (0, 3, false)),
    painted(Family::Quartzite, "quartz", 2, (0, 0, false)),
    painted(Family::Pyroclastic, "scoria", 3, (0, 0, true)),
    painted(Family::Gneiss, "gneiss", 2, (0, 4, false)),
    painted(Family::Conglomerate, "conglomerate", 2, (0, 0, true)),
    painted(Family::Ice, "ice", 2, (0, ICE_BEDS, false)),
];
/// A rock's place in `PAINTED`.
pub fn rock_of(family: Family) -> usize {
    PAINTED.iter().position(|p| p.family == family).unwrap_or(0)
}

/// A look of a rock's (its place in `PAINTED`), freshly broken or worn: one picture.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord, Hash)]
pub struct Picture {
    pub rock: usize,
    pub look: usize,
    pub worn: bool,
}
/// What a kind's stones wear: a picture; on some of them, each by its own number, so often, another.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Worn {
    pub own: Picture,
    pub other: Option<(Picture, f64)>,
}

/// How many slates have quartz veins ~.
const VEINED: f64 = 0.35;
/// What a kind wears on the world of a seed: its rock, how it came; how wide it is for its length, whether it is worn; whether its air has the oxygen that reddens rock.
pub fn worn_by(seed: u32, (family, way): (Family, Way), (wide, worn): (f64, bool), oxygen: bool) -> Worn {
    let rock = rock_of(family);
    // (Its world's: one body of rock, one grain.)
    let grain = (seed.wrapping_mul(0x9e37_79b9) >> 13) as usize & 1;
    let picture = |look| Picture { rock, look, worn };
    let long_open = matches!(way, Way::InPlace | Way::Wind) || way.stands();
    let look = match (family, way) {
        (Family::Plutonic, Way::Fallen | Way::Crater) => 0,
        (Family::Plutonic, Way::Frost) => 1,
        (Family::Plutonic, Way::Field | Way::InPlace) => 2,
        // (Its brown rind is rust.)
        (Family::Volcanic, Way::Field | Way::InPlace) if oxygen => 2,
        (Family::Volcanic, Way::Fallen | Way::Frost | Way::Crater) => 0,
        (Family::Volcanic, Way::Lava) => 1,
        (Family::Plutonic | Family::Volcanic | Family::Gneiss, _) => grain,
        (Family::Clastic, w) => usize::from(long_open || w == Way::Shore),
        (Family::Carbonate, _) => usize::from(long_open),
        (Family::Foliated, _) => 0,
        (Family::Quartzite, Way::Fallen | Way::Crater) => 0,
        (Family::Quartzite, Way::Frost) => 1,
        (Family::Quartzite, _) => grain,
        // (A bomb: longer than wide, `Stone::of`.)
        (Family::Pyroclastic, Way::Lava) if wide < 0.6 => 2,
        (Family::Pyroclastic, w) => usize::from(matches!(w, Way::InPlace | Way::Field)),
        (Family::Conglomerate, w) => usize::from(matches!(w, Way::Fallen | Way::Frost)),
        // (Its breaks; where the frost and the sun have eaten it, its other one, on the same stone: draw/shaders/stones/ice.wgsl lays both.)
        (Family::Ice, _) => 0,
    };
    let other = match family {
        Family::Foliated => Some((picture(1), VEINED)),
        Family::Ice => Some((picture(1), 0.0)),
        _ => None,
    };
    Worn { own: picture(look), other }
}
/// One look of a rock's and no other (the Ascended Editor's, side by side).
pub fn wearing(family: Family, look: usize, worn: bool) -> Worn {
    Worn { own: Picture { rock: rock_of(family), look, worn }, other: None }
}
/// The pictures some kinds wear between them, each once, in the order they are laid in.
pub fn pictures(worn: impl IntoIterator<Item = Worn>) -> Vec<Picture> {
    let mut all: Vec<Picture> = worn.into_iter().flat_map(|w| [Some(w.own), w.other.map(|o| o.0)]).flatten().collect();
    all.sort_unstable();
    all.dedup();
    all
}

#[cfg(test)]
mod tests {
    use super::super::families::FAMILIES;
    use super::super::kinds::{Place, Stone, WAYS};
    use super::*;

    const PLACE: Place = Place { mean: 10.0, half: 8.0, wets: 0.6, share: 0.2 };

    /// Every look of every rock is worn somewhere, on some world; each rock is painted once.
    #[test]
    fn every_look_kept_is_worn_somewhere() {
        for (_, f) in FAMILIES {
            assert_eq!(PAINTED.iter().filter(|p| p.family == f).count(), 1, "{f:?}");
        }
        let mut all = std::collections::HashSet::new();
        for seed in 1..60 {
            let kinds = FAMILIES.iter().flat_map(|(_, f)| WAYS.iter().map(|(_, w)| Stone::of(seed, (*f, *w), &PLACE, (true, true)).wears));
            all.extend(pictures(kinds).into_iter().map(|p| (p.rock, p.look)));
        }
        let kept: usize = PAINTED.iter().map(|p| p.looks).sum();
        assert_eq!((all.len(), kept), (23, 23));
        assert!(all.iter().all(|(rock, look)| *look < PAINTED[*rock].looks));
    }
    /// What broke lately wears a broken picture, what water rolled a worn one; a world's gneiss is one body of rock; a kind's look is the same each time.
    #[test]
    fn a_stone_wears_what_became_of_it() {
        for seed in 1..40 {
            let wears = |f, w| Stone::of(seed, (f, w), &PLACE, (true, true)).wears;
            for (_, f) in FAMILIES {
                assert!(!wears(f, Way::Fallen).own.worn && wears(f, Way::River).own.worn && wears(f, Way::Shore).own.worn, "{f:?}");
            }
            let gneiss: Vec<usize> = WAYS.iter().map(|(_, w)| wears(Family::Gneiss, *w).own.look).collect();
            assert!(gneiss.iter().all(|l| *l == gneiss[0]));
            let airless = |w| Stone::of(seed, (Family::Volcanic, w), &PLACE, (true, false)).wears.own.look;
            assert!(wears(Family::Volcanic, Way::Field).own.look == 2 && airless(Way::Field) < 2 && airless(Way::InPlace) < 2, "no rust without oxygen");
            assert_ne!(wears(Family::Plutonic, Way::Fallen).own.look, wears(Family::Plutonic, Way::Frost).own.look);
            assert!(wears(Family::Foliated, Way::Fallen).other.is_some_and(|(p, share)| p.look == 1 && share > 0.0 && share < 1.0));
        }
    }
}
