//! The figures a point of origin is a picture of, as one cut in stone long ago would be: the sky and the land (`sky`), what lives (`life`), what is made
//! (`built`), and signs of no one thing (`signs`). Each draws itself about the middle of its square, by its run of numbers.
use super::Chance;
use super::pen::{Mark, Pen};
use super::{built, life, signs, sky};

/// What stands over, in or under a figure, as a sun or a moon: and the smaller ones.
pub(super) const BODY: [Mark; 9] = [Mark::Disc, Mark::Disc, Mark::Ring, Mark::Moon, Mark::Half, Mark::Gem, Mark::Wedge, Mark::DotRing, Mark::Peak];
pub(super) const SMALL: [Mark; 7] = [Mark::Disc, Mark::Disc, Mark::Wedge, Mark::Peak, Mark::Gem, Mark::Block, Mark::Ring];

type Draw = fn(&mut Pen, &mut Chance);
/// Each figure, by its name, and how often it is drawn beside the others: seldom those whose every drawing is much the same, oftener the most varied.
pub(super) const FIGURES: [(&str, Draw, usize); 44] = [
    ("horizon", sky::horizon, 3),
    ("sun", sky::sun, 2),
    ("crescent", sky::crescent, 1),
    ("orbit", sky::orbit, 2),
    ("planet", sky::planet, 1),
    ("arms", signs::arms, 2),
    ("spiral", signs::spiral, 2),
    ("eye", life::eye, 1),
    ("bird", life::bird, 2),
    ("horns", life::horns, 2),
    ("figure", life::person, 2),
    ("comb", built::comb, 2),
    ("gate", built::gate, 2),
    ("ladder", built::ladder, 2),
    ("scales", built::scales, 2),
    ("glass", signs::glass, 2),
    ("fork", built::fork, 2),
    ("cup", built::cup, 1),
    ("staff", signs::staff, 2),
    ("plant", life::plant, 1),
    ("crystal", signs::crystal, 2),
    ("claws", life::claws, 2),
    ("chart", sky::chart, 2),
    ("facing", signs::facing, 2),
    ("steps", built::steps, 2),
    ("tree", life::tree, 2),
    ("comet", sky::comet, 2),
    ("axe", built::axe, 1),
    ("peak", sky::peak, 3),
    ("stack", signs::stack, 3),
    ("world", sky::world, 3),
    ("serpent", life::serpent, 2),
    ("waves", sky::waves, 1),
    ("scarab", life::scarab, 1),
    ("nails", signs::nails, 3),
    ("plates", signs::plates, 3),
    ("fan", life::fan, 2),
    ("beast", life::beast, 3),
    ("stones", built::stones, 1),
    ("tally", signs::tally, 2),
    ("seal", signs::seal, 2),
    ("hand", life::hand, 1),
    ("sign", signs::sign, 5),
    ("pairs", signs::pairs, 8),
];

/// Which figure this chance draws.
pub(super) fn picked(r: &mut Chance) -> usize {
    let mut n = r.whole(FIGURES.iter().map(|f| f.2).sum());
    let here = |f: &(&str, Draw, usize)| {
        let found = n < f.2;
        n = n.saturating_sub(f.2);
        found
    };
    FIGURES.iter().position(here).unwrap_or(0)
}
