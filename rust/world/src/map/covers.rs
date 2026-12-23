use base::bytemuck::Zeroable;
use base::num::{V2, V4};
use rules::environment::Biome;
use serde::{Deserialize, Serialize};

use super::kit::KitNumbers;
use crate::given::World_;
use crate::mapCover::one::State;

/// What a place is: the sea, its ice, or the cover the land's rules give most of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum QuickBiome {
    Sea,
    #[serde(rename = "sea ice")]
    SeaIce,
    Ice,
    #[serde(rename = "bare rock")]
    BareRock,
    Tundra,
    Taiga,
    Woods,
    Meadows,
    Steppe,
    Savanna,
    Jungle,
    Desert,
    Badlands,
    #[serde(rename = "high ground")]
    HighGround,
    #[serde(rename = "lava plain")]
    LavaPlain,
    #[serde(rename = "frost-broken stone")]
    FrostBrokenStone,
    #[serde(rename = "dried sea bed")]
    DriedSeaBed,
    #[serde(rename = "sand sea")]
    SandSea,
    Beach,
    #[serde(rename = "polar desert")]
    PolarDesert,
    #[serde(rename = "cold desert")]
    ColdDesert,
    #[serde(rename = "tussock moor")]
    TussockMoor,
    #[serde(rename = "evergreen forest")]
    EvergreenForest,
    Mediterranean,
    #[serde(rename = "heath and moor")]
    HeathAndMoor,
    #[serde(rename = "temperate rainforest")]
    TemperateRainforest,
}
use QuickBiome::*;

/// Those of a map, each at its number in the land's table.
const TABLE: [QuickBiome; 24] = [
    Ice,
    BareRock,
    Tundra,
    Taiga,
    Woods,
    Meadows,
    Steppe,
    Savanna,
    Jungle,
    Desert,
    Badlands,
    HighGround,
    LavaPlain,
    FrostBrokenStone,
    DriedSeaBed,
    SandSea,
    Beach,
    PolarDesert,
    ColdDesert,
    TussockMoor,
    EvergreenForest,
    Mediterranean,
    HeathAndMoor,
    TemperateRainforest,
];

/// A place by its map: its height over its sea, m; its year's warmth, °C; its rain, m a year; its climate there (`GlobeMap::climate`); how mountainous.
#[derive(Clone, Copy, Debug)]
pub struct There {
    pub above: f64,
    pub warm: f64,
    pub rain: f64,
    pub climate: [f64; 4],
    pub belts: f64,
}
/// A world's covers by its map: the land's own rule (`rules/mapCover.wgsl`), told what the world can have.
pub struct MapCovers {
    world: World_,
    sealess: bool,
}
impl MapCovers {
    pub fn new(kit: &KitNumbers) -> MapCovers {
        let mut world = World_::zeroed();
        world.kit_ = V4::new(kit.no_water as f32, kit.no_plants as f32, kit.caps as f32, kit.high as f32);
        world.oldSea_ = kit.old_sea as f32;
        MapCovers { world, sealess: kit.no_water > 0.5 }
    }
    /// The cover that has most of a place of its land, no border broken, without what water or fire lays.
    pub fn cover_at(&self, p: &There) -> QuickBiome {
        let [half, term, driest, _] = p.climate.map(|c| c as f32);
        let most = State::new(&self.world).coverMost(p.warm as f32 + half, half, p.rain as f32, V2::new(term, driest), p.belts as f32, p.above as f32);
        TABLE[most as usize % TABLE.len()]
    }
    /// The biome there: its sea, its sea's ice, or its land's cover.
    pub fn biome_at(&self, p: &There) -> QuickBiome {
        match p.above <= 0.0 && !self.sealess {
            true if p.warm + p.climate[0] < 0.5 => SeaIce,
            true => Sea,
            false => self.cover_at(p),
        }
    }
}

/// Whether its summers are dry and its winters mild, Köppen's mediterranean.
pub fn summer_dry(warm: f64, climate: [f64; 4]) -> bool {
    climate[1] < 0.035 && warm - climate[0] > -3.0
}
/// The game's biome for a place: its climate's, a salt flat where its salt lies dry.
pub fn game_biome(quick: QuickBiome, salt: bool, dry: bool) -> Biome {
    match quick {
        Meadows | Steppe | Desert if salt => Biome::Saltflat,
        Woods | Meadows | EvergreenForest if dry => Biome::Mediterranean,
        Sea | Beach => Biome::Beach,
        SeaIce | Ice => Biome::Ice,
        BareRock | HighGround | LavaPlain | FrostBrokenStone => Biome::Rocky,
        Tundra | PolarDesert => Biome::Tundra,
        Taiga => Biome::Taiga,
        Woods | EvergreenForest | TemperateRainforest => Biome::Forest,
        Meadows | Steppe => Biome::Plains,
        Savanna => Biome::Savanna,
        Jungle => Biome::Jungle,
        Desert | Badlands | SandSea | ColdDesert => Biome::Desert,
        DriedSeaBed => Biome::Saltflat,
        TussockMoor | HeathAndMoor => Biome::Heath,
        Mediterranean => Biome::Mediterranean,
    }
}
