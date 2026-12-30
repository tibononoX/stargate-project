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

#[cfg(test)]
mod tests {
    use super::*;

    /// What is asked before a place's covers are (`bogMay_`, `draw/shaders/made/near_kept.wgsl`) never says no where they have some of a bog flat enough for
    /// pools: the pools went as one came near (2026-12-26). And says no in a warm country, where they were asked for nothing.
    #[test]
    fn no_bog_is_missed_before_its_covers_are_asked() {
        let world = World_::zeroed();
        let mut chance = 0x9e37_79b9u32;
        let mut any = |from: f32, to: f32| {
            chance = (chance ^ (chance << 13)).wrapping_mul(0x5bd1_e995) ^ (chance >> 15);
            from + (to - from) * (chance >> 8) as f32 / (1u32 << 24) as f32
        };
        let (mut bogs, mut asked) = (0, 0);
        for _ in 0..400_000 {
            let (summer, half, rain, term, field) = (any(-4.0, 32.0), any(0.0, 25.0), any(0.05, 3.5), any(0.0, 0.28), any(-1.8, 1.8));
            let (warm, floor, tan) = (summer - half, any(0.0, 1.0), any(0.0, 0.08));
            let low = if any(0.0, 1.0) < 0.5 { 1000.0 } else { any(-1.0, 6.0) };
            let mut s = State::new(&world);
            (s.wetTan_, s.wetFloor_, s.wetLow_, s.wetRun_, s.wetSoft_) = (tan, floor, low, 0.0, 0.05);
            let (growing, dry, wets) = (s.growingWarmth(warm, half), s.dryOf(rain, 0.5), rain / (0.02 * warm + term).max(0.02));
            s.coverWeights(summer, warm, warm - half, wets, growing, dry, term, 0.0, field, 0.1, 40.0);
            let (bog, may) = (s.cw26_, s.bogMay_(summer, rain, half, term, floor, 1.0 / tan.hypot(1.0), low));
            bogs += usize::from(bog > 0.0);
            asked += usize::from(may);
            assert!(may || bog <= 0.001, "{bog} of a bog missed: summer {summer}, warm {warm}, rain {rain}, wets {wets}, term {term}, field {field}, floor {floor}, tan {tan}, low {low}");
            assert!(!may || warm < 15.0);
        }
        assert!(bogs > 10_000, "bogs among them: {bogs}, asked {asked}");
    }

    /// A pixel between a cut's floor and its bare side lets go of its low share; nothing is ever given one it had not: every dry top was told as bare clay by it (2026-12-30).
    #[test]
    fn what_is_told_high_alone_is_never_told_low() {
        let world = World_::zeroed();
        let mut s = State::new(&world);
        for i in 0..=20 {
            for j in 0..=20 {
                let (low, high) = (i as f32 / 20.0, j as f32 / 20.0);
                for rock in [0.0, 1.0] {
                    (s.pieceForm_, s.pieceRock_) = (V2::new(low, high), rock);
                    s.formSettled_();
                    let now = s.pieceForm_;
                    assert!(now.y == high && now.x <= low, "{low} low and {high} high is told {} and {}", now.x, now.y);
                    // (As low as it is high, a bare side; or both together short of a wall's.)
                    assert!(if rock > 0.0 || low <= high { now.x == low } else { now.x <= high.max(0.83 - high) + 1e-6 }, "{low} low and {high} high, rock {rock}: {}", now.x);
                }
            }
        }
    }
}
