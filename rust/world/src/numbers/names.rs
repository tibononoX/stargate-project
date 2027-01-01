//! The names of all that grows and lies on a world, as a reader of it tells them (docs/rust-plan/35-the-first-loop/08-names.md; `forms::names`): each
//! by what it is where it stands, its tree's kind, its thing's number, its grass' place among its kinds, its climber's seed. The roots a tree breathes
//! by or lets down, its stump, its driftwood bear their tree's. Worked out from its seed, kept nowhere.
use ::forms::climbers::{Climber, Form as Climbs};
use ::forms::flora::herbs::Form as Small;
use ::forms::flora::remains::Form as Left;
use ::forms::names::{Name, bushes, cacti, climbers, fungi, grass, herbs, stones, trees};

use super::creeping;
use super::kinds::Kind;
use super::trees::{LOW_AT, WorldTrees};
use super::{Whose, remains};
use crate::map::GlobeMap;

/// What is named: a kind of tree; a kind of thing, by its number (a bush, a small plant, a mushroom, a low cactus, a stone, what is left of a tree, what
/// creeps); a grass, by its place among its world's; what climbs or hangs on its trees, by its seed; the roots a kind of tree lets down.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Called {
    Tree(Kind),
    Thing(usize),
    Grass(usize),
    Climber(u32),
    Roots(Kind),
}
/// A world's names, all that grows first, then its stones.
#[derive(Clone, Debug, Default)]
pub struct Names {
    pub all: Vec<(Called, Name)>,
}
impl Names {
    /// What one is called; none for what has no name of its own (a termites' mound).
    pub fn of(&self, what: Called) -> Option<&Name> {
        self.all.iter().find(|n| n.0 == what).map(|n| &n.1)
    }
}

/// A world's names, from its map and its seed.
pub fn names_of(map: &GlobeMap, world: &Whose) -> Names {
    let mut all: Vec<(Called, Name)> = Vec::new();
    let seed = world.seed;
    let grown = super::trees(world, map);
    let turf = super::grass(world, map);
    if let Some(t) = &grown {
        let named = trees::names_of(&t.wholes.iter().collect::<Vec<_>>(), seed);
        all.extend(t.species.iter().zip(named).map(|((kind, _), n)| (Called::Tree(*kind), n)));
        all.extend(cacti::names_of(&t.low.iter().collect::<Vec<_>>(), seed).into_iter().enumerate().map(|(i, n)| (Called::Thing(LOW_AT + i), n)));
        all.extend(climbing(t, seed, &all));
    }
    if let Some(g) = &turf {
        all.extend(grass::names_of(&g.kinds.iter().collect::<Vec<_>>(), seed).into_iter().enumerate().map(|(i, n)| (Called::Grass(i), n)));
    }
    let shrubs = super::bushes::of_map(map, world);
    all.extend(super::bushes::KINDS.iter().zip(bushes::names_of(&shrubs.iter().collect::<Vec<_>>(), seed)).map(|(k, n)| (Called::Thing(*k), n)));
    let small = super::herbs::of_map(map, world);
    let named = herbs::names_of(&small.iter().map(|k| &k.1).collect::<Vec<_>>(), seed);
    for ((kind, h), name) in small.iter().zip(named) {
        // (None of its own: a tree's roots, which come up to breathe; where its own kind has too few trees to be one of its world's, the other's, else its woods'.)
        let mut hosts = [Kind::SwampCypress, Kind::Mangrove];
        if h.form != Small::Knees {
            hosts.reverse();
        }
        let its = || hosts.into_iter().chain(grown.as_ref().and_then(remains::wood_of)).find_map(|k| part_of(&all, k, "Breathing roots"));
        let called = name.or_else(its);
        all.extend(called.map(|n| (Called::Thing(*kind), n)));
    }
    let caps = super::fungi::of_map(map, world);
    all.extend(super::fungi::KINDS.iter().zip(fungi::names_of(&caps.iter().collect::<Vec<_>>(), seed)).map(|(k, n)| (Called::Thing(*k), n)));
    if let Some(wood) = grown.as_ref().and_then(remains::wood_of) {
        for (kind, r) in remains::of_map(map, world, grown.as_ref(), turf.as_ref()) {
            let what = match r.form {
                Left::Stump => "Stump",
                Left::Drift => "Driftwood",
                Left::Uprooted => "Uprooted foot",
                Left::Nest | Left::SmallNest => continue,
            };
            all.extend(part_of(&all, wood, what).map(|n| (Called::Thing(kind), n)));
        }
    }
    let bedrock = crate::sky::rock_of(world.env, seed);
    all.extend(super::stones::KINDS.iter().zip(super::stones::of_map(map, world)).map(|(k, s)| (Called::Thing(*k), stones::name_of(&s, bedrock, seed))));
    Names { all }
}
/// A part of a tree as it is called: its tree's Latin, what it is.
fn part_of(all: &[(Called, Name)], tree: Kind, what: &str) -> Option<Name> {
    let its = all.iter().find(|n| n.0 == Called::Tree(tree))?;
    Some(Name { latin: its.1.latin.clone(), plain: what.into() })
}
/// What climbs its trees and hangs from them, by its seed: a form is one kind on every tree of its world, told by the first tree that carries it, by the
/// trees' numbers; none for the roots a tree lets down.
pub fn climbers_of(t: &WorldTrees, seed: u32) -> Vec<(Climber, Option<Name>)> {
    let mut on: Vec<(usize, Climber)> = t.species.iter().zip(&t.wholes).flat_map(|(s, w)| w.matter.climbers.iter().flat_map(|c| c.all).flatten().map(|c| (s.0 as usize, c))).collect();
    on.sort_by_key(|c| (c.1.seed, c.0));
    on.dedup_by_key(|c| c.1.seed);
    let named = climbers::names_of(&on.iter().map(|c| &c.1).collect::<Vec<_>>(), seed);
    on.into_iter().map(|c| c.1).zip(named).collect()
}
/// The same as they are told; a tree's roots, which are that tree's; what of them creeps over its woods' ground.
fn climbing(t: &WorldTrees, seed: u32, trees: &[(Called, Name)]) -> Vec<(Called, Name)> {
    let mut all: Vec<(Called, Name)> = climbers_of(t, seed).into_iter().filter_map(|(c, n)| Some((Called::Climber(c.seed), n?))).collect();
    for ((kind, _), w) in t.species.iter().zip(&t.wholes) {
        if w.matter.climbers.iter().flat_map(|c| c.all).flatten().any(|c| c.form == Climbs::Cords) {
            all.extend(part_of(trees, *kind, "Aerial roots").map(|n| (Called::Roots(*kind), n)));
        }
    }
    if let Some(p) = creeping::patches(seed, Some(t))
        && let Some((_, n)) = all.iter().find(|n| n.0 == Called::Climber(p.its.seed))
    {
        all.push((Called::Thing(creeping::KIND), n.clone()));
    }
    all
}
