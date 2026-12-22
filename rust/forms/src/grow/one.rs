// One tree of a species, by its own number: so much taller, broader, more bent or lopsided than its kin; grown again when its check finds a fault.
use base::stream::Stream;
use base::sums::exp;

use super::aged::{aged_by, whole};
use super::crown::grow;
use super::plume::{grow_forked, grow_plume, plume_stands};
use super::sag::sagged;
use super::spire::{grow_spire, spire_stands};
use super::{Skeleton, stands};
use crate::age::Age;
use crate::species::{Build, Genes, Whole};

const TRIES: u32 = 6;
/// What became of it: its skeleton, as its age has left it; how many tries it took.
pub struct Grown {
    pub tree: Skeleton,
    pub tries: u32,
}

/// As today's game grows it.
pub fn grown(species: &Whole, tree: u32, age: Age) -> Grown {
    grown_in(species, tree, age, 0.0)
}
/// The same on a world of so much gravity (g), the Rust game's own: a crown's boughs sag under their weight (`sag`), before age takes any of them; none at 0.
pub fn grown_in(species: &Whole, tree: u32, age: Age, gravity: f64) -> Grown {
    let aged = species.at(age);
    let at = aged.genes;
    let mut best: Option<Skeleton> = None;
    let mut tries = 0;
    while tries < TRIES {
        let seed = whole(f64::from(species.seed.wrapping_mul(7919).cast_signed()) + f64::from(tree) * 101.0 + f64::from(tries) * 100_003.0);
        let mut r = Stream::new(seed, 31);
        let mut bell = || (r.share() + r.share() + r.share()) / 1.5 - 1.0;
        let v = bell();
        // (Tree 0 is the species as it is described.)
        let g = if tree == 0 && tries == 0 {
            at
        } else {
            let wide = at.wide * exp(-0.06 * v + 0.16 * bell());
            let foot = at.foot * exp(0.2 * v + 0.08 * bell());
            let base = at.base * exp(0.15 * bell());
            Genes { tall: at.tall * exp(0.15 * v), wide, foot, base, lop: at.lop * (0.4 + 1.5 * r.share()), crook: at.crook * (0.4 + 1.3 * r.share()), ..at }
        };
        // (A forked species' young has no fork yet, and is grown as a forked tree all the same.)
        let (t, good) = match (aged.build, species.build) {
            (Build::Plume { forked, .. }, Build::Plume { forked: its, .. }) if its.forks > 0.0 => {
                let t = grow_forked(seed, &g, &forked);
                let good = plume_stands(&t, &g);
                (t, good)
            }
            (Build::Plume { plume, .. }, _) => {
                let t = grow_plume(seed, &g, &plume);
                let good = plume_stands(&t, &g);
                (t, good)
            }
            (Build::Spire { spire }, _) => {
                let t = grow_spire(seed, &g, &spire);
                let good = spire_stands(&t, &g);
                (t, good)
            }
            _ => {
                let t = grow(seed, &g);
                let good = stands(&t, &g);
                (t, good)
            }
        };
        tries += 1;
        if best.is_none() || good {
            best = Some(t);
        }
        if good {
            break;
        }
    }
    let salt = f64::from(species.seed) * 31.0 + f64::from(tree);
    let best = best.unwrap_or_else(|| unreachable!("it is grown once at least"));
    // (A spire's boughs, a palm's or a tree fern's fronds hang as their own builders made them.)
    let best = if matches!(aged.build, Build::Crown) { sagged(best, gravity) } else { best };
    let tree = aged_by(best, age, salt);
    Grown { tree, tries }
}
