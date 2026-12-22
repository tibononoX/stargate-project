use base::sums::pow;
use serde::{Serialize, Serializer};

use crate::map::covers::{MapCovers, QuickBiome, QuickBiome as Q, There};
use crate::map::{GlobeMap, WET};

/// What covers a place: one of the map's, or one too narrow for its cells, by water or by fire.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Cover {
    Map(QuickBiome),
    Marsh,
    SwampForest,
    Bog,
    Mangrove,
    SaltMarsh,
    GreenRibbon,
    FreshLava,
    OldLava,
}
/// All of them, each at its number in the rules of land (`cw0_` to `cw31_`, `Ground_`'s cover).
pub const COVERS: [Cover; 32] = [
    Cover::Map(Q::Ice),
    Cover::Map(Q::BareRock),
    Cover::Map(Q::Tundra),
    Cover::Map(Q::Taiga),
    Cover::Map(Q::Woods),
    Cover::Map(Q::Meadows),
    Cover::Map(Q::Steppe),
    Cover::Map(Q::Savanna),
    Cover::Map(Q::Jungle),
    Cover::Map(Q::Desert),
    Cover::Map(Q::Badlands),
    Cover::Map(Q::HighGround),
    Cover::Map(Q::LavaPlain),
    Cover::Map(Q::FrostBrokenStone),
    Cover::Map(Q::DriedSeaBed),
    Cover::Map(Q::SandSea),
    Cover::Map(Q::Beach),
    Cover::Map(Q::PolarDesert),
    Cover::Map(Q::ColdDesert),
    Cover::Map(Q::TussockMoor),
    Cover::Map(Q::EvergreenForest),
    Cover::Map(Q::Mediterranean),
    Cover::Map(Q::HeathAndMoor),
    Cover::Map(Q::TemperateRainforest),
    Cover::Marsh,
    Cover::SwampForest,
    Cover::Bog,
    Cover::Mangrove,
    Cover::SaltMarsh,
    Cover::GreenRibbon,
    Cover::FreshLava,
    Cover::OldLava,
];
impl Cover {
    /// How much of a wood its trees are.
    pub fn wooded(self) -> f64 {
        match self {
            Cover::Map(Q::Taiga | Q::Woods | Q::Jungle | Q::EvergreenForest | Q::TemperateRainforest) | Cover::Mangrove => 1.0,
            Cover::Map(Q::Savanna) => 0.25,
            Cover::Map(Q::Mediterranean) => 0.35,
            Cover::Map(Q::HeathAndMoor) => 0.02,
            Cover::Map(Q::Beach) => 0.1,
            Cover::Marsh => 0.5,
            Cover::SwampForest => 0.7,
            Cover::Bog => 0.12,
            Cover::GreenRibbon => 0.6,
            Cover::OldLava => 0.4,
            _ => 0.0,
        }
    }
    /// How far apart its trees stand: 0 a closed wood, 1 each alone.
    pub fn open(self) -> f64 {
        match self {
            Cover::Map(Q::Savanna) => 0.95,
            Cover::Map(Q::Mediterranean) => 0.75,
            Cover::Map(Q::HeathAndMoor | Q::Beach) => 0.9,
            Cover::Map(Q::Taiga) => 0.35,
            Cover::Map(Q::Woods) => 0.25,
            Cover::Map(Q::Jungle) => 0.08,
            Cover::Map(Q::EvergreenForest) => 0.2,
            Cover::Map(Q::TemperateRainforest) => 0.15,
            Cover::Marsh => 0.8,
            Cover::Bog => 0.85,
            _ => 0.5,
        }
    }
}
impl Serialize for Cover {
    fn serialize<S: Serializer>(&self, to: S) -> Result<S::Ok, S::Error> {
        match self {
            Cover::Map(q) => q.serialize(to),
            other => other_name(*other).serialize(to),
        }
    }
}
const fn other_name(c: Cover) -> &'static str {
    match c {
        Cover::Marsh => "marsh",
        Cover::SwampForest => "swamp forest",
        Cover::Bog => "bog",
        Cover::Mangrove => "mangrove",
        Cover::SaltMarsh => "salt marsh",
        Cover::GreenRibbon => "green ribbon",
        Cover::FreshLava => "fresh lava",
        _ => "old lava",
    }
}

/// Those on no map, with those of the map beside which each lies (none: any wooded one).
const OFF_MAPS: [(Cover, &[QuickBiome]); 9] = [
    (Cover::Map(Q::Beach), &[]),
    (Cover::Marsh, &[Q::Woods, Q::Meadows, Q::Savanna, Q::Jungle, Q::EvergreenForest, Q::Mediterranean, Q::HeathAndMoor, Q::TemperateRainforest, Q::Taiga]),
    (Cover::SwampForest, &[Q::Woods, Q::Jungle, Q::Savanna, Q::EvergreenForest]),
    (Cover::Bog, &[Q::Taiga, Q::Tundra, Q::Woods, Q::HeathAndMoor, Q::TemperateRainforest]),
    (Cover::Mangrove, &[Q::Jungle, Q::Savanna]),
    (Cover::SaltMarsh, &[]),
    (Cover::GreenRibbon, &[Q::Steppe, Q::Desert, Q::ColdDesert, Q::Savanna, Q::SandSea]),
    (Cover::FreshLava, &[]),
    (Cover::OldLava, &[]),
];
/// The map's covers beside which one on no map lies (none: anywhere, as its own rule has it).
pub fn beside(cover: Cover) -> &'static [QuickBiome] {
    OFF_MAPS.iter().find(|(c, _)| *c == cover).map_or(&[], |(_, by)| by)
}
/// Those off the map that this world has, where trees stand; `live`: its volcanoes are.
pub fn off_maps(covers: &[Option<QuickBiome>], live: bool) -> Vec<(Cover, &'static [QuickBiome])> {
    let there = |by: &QuickBiome| covers.contains(&Some(*by));
    let has = |(c, by): &(Cover, &[QuickBiome])| (live || !matches!(c, Cover::FreshLava | Cover::OldLava)) && (by.is_empty() || by.iter().any(there)) && c.wooded() > 0.0;
    OFF_MAPS.into_iter().filter(has).collect()
}

/// Each cell's, the one the land's rules give most of it, no border broken; none: under its sea.
pub fn covers_of(map: &GlobeMap) -> Vec<Option<QuickBiome>> {
    let (dry, by) = (map.kit.no_water > 0.5, MapCovers::new(&map.kit));
    let cell = |c: usize| {
        let o = c * 4;
        let at = |list: &[f32], k: usize| f64::from(list[o + k]);
        // (A hollow lower than its sea is not under it.)
        if at(&map.cells, 0) <= 0.0 && !dry && map.wet[c * WET] >= -0.5 {
            return None;
        }
        // (A beach is narrower than a cell.)
        let above = if dry { at(&map.cells, 0) } else { at(&map.cells, 0).max(1.8) };
        let half = at(&map.climate, 0);
        let (term, driest) = (at(&map.climate, 1), at(&map.climate, 2));
        Some(by.cover_at(&There { above, warm: at(&map.cells, 1), rain: at(&map.cells, 2), climate: [half, term, driest, 0.0], belts: at(&map.cells, 3) }))
    };
    (0..map.cells.len() / 4).map(cell).collect()
}

/// How much of the sphere each cell of a face is, the whole 1 (a face's corners are smaller on it).
pub fn cell_areas(size: usize) -> Vec<f32> {
    let side = |i: usize| (2.0 * (i as f64 + 0.5)) / size as f64 - 1.0;
    let one: Vec<f64> = (0..size * size)
        .map(|k| {
            let (x, y) = (side(k % size), side(k / size));
            1.0 / pow(1.0 + x * x + y * y, 1.5)
        })
        .collect();
    let all = one.iter().fold(0.0, |sum, a| sum + a);
    one.iter().map(|a| (a / (6.0 * all)) as f32).collect()
}
