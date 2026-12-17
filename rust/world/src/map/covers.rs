use base::sums;
use rules::environment::Biome;
use serde::Serialize;

use super::climate::wet_enough;
use super::kit::KitNumbers;

/// What a place is: the sea, its ice, or the cover the land's rules give most of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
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

/// The mean warmth of the part of the year warmer than what things grow from, °C: its yearly mean, half its swing.
fn growing_warmth(mean: f64, half: f64) -> f64 {
    const GROWS: f64 = 0.9;
    let a = half.abs().max(0.01);
    match (GROWS - mean) / a {
        c if c <= -1.0 => mean,
        c if c >= 1.0 => GROWS - 5.0,
        c => {
            let t0 = sums::acos(c);
            mean + (a * sums::sin(t0)) / t0
        }
    }
}

/// A place by its map: its height over its sea, m; its year's warmth, °C; its rain, m a year; its climate there (`GlobeMap::climate`); how mountainous.
#[derive(Clone, Copy, Debug)]
pub struct There {
    pub above: f64,
    pub warm: f64,
    pub rain: f64,
    pub climate: [f64; 4],
    pub belts: f64,
}
/// The biome there: the chain of the land's covers, the first that holds, without the field that breaks their borders nor what water or fire lays.
pub fn biome_at(p: &There, kit: &KitNumbers) -> QuickBiome {
    let [half, term, driest, _] = p.climate;
    let summer = p.warm + half;
    if p.above <= 0.0 && kit.no_water < 0.5 {
        return if summer < 0.5 { SeaIce } else { Sea };
    }
    if kit.no_water > 0.5 {
        return match p.above {
            _ if summer <= kit.caps => Ice,
            a if a <= kit.old_sea => DriedSeaBed,
            a if a >= kit.high => HighGround,
            _ => LavaPlain,
        };
    }
    let warm = summer - half;
    Year { summer, warm, winter: warm - half, above: p.above, term, rain: p.rain, belts: p.belts, driest }.cover(kit.no_plants > 0.5)
}
/// What lies where a cover's plants would, on a world that has none.
fn unplanted(cover: QuickBiome) -> QuickBiome {
    match cover {
        Tundra | Taiga | TussockMoor => FrostBrokenStone,
        Woods | Meadows | Steppe | Savanna | Jungle | EvergreenForest | Mediterranean | HeathAndMoor | TemperateRainforest => Badlands,
        bare => bare,
    }
}
/// A place's climate as the choice reads it: its summer's, its year's and its winter's warmth, °C.
struct Year {
    summer: f64,
    warm: f64,
    winter: f64,
    above: f64,
    term: f64,
    rain: f64,
    belts: f64,
    driest: f64,
}
impl Year {
    /// Its rain over its dry edge.
    fn wets(&self) -> f64 {
        self.rain / (0.02 * self.warm + self.term).max(0.02)
    }
    fn cover(&self, bare: bool) -> QuickBiome {
        let dry = if bare { unplanted(self.behind()) } else { self.behind() };
        match () {
            () if self.summer <= -1.0 => Ice,
            () if self.summer <= 3.0 && self.above <= 1100.0 => PolarDesert,
            () if self.summer <= 3.0 => BareRock,
            // (The first metres over the sea: at one metre, half of it, which the covers before the beach in their table have.)
            () if self.above < 1.0 || self.above == 1.0 && dry as u8 > Beach as u8 => Beach,
            () => dry,
        }
    }
    /// Behind its beaches.
    fn behind(&self) -> QuickBiome {
        let wets = self.wets();
        if wets <= 0.5 {
            return match () {
                () if wets <= 0.085 => SandSea,
                () if self.warm <= 12.0 => ColdDesert,
                () => Desert,
            };
        }
        let swing = self.summer - self.warm;
        // Woods where the growing season is warm enough for trees and it rains enough.
        let mass = 0.0065 * 300.0 * self.belts.max(0.0).min(1.0);
        let forest = growing_warmth(self.warm, swing) + mass >= 6.4 && wets >= 1.88;
        let dry_summer = self.term <= 0.07;
        let rain_dry = dry_summer && self.warm >= 3.0 && self.warm <= 13.0 && self.rain >= 0.8;
        let mild = self.winter >= -3.0 && self.winter <= 18.0 && self.summer >= 17.0;
        if dry_summer && mild && wets >= 0.75 && !(forest && rain_dry) {
            return Mediterranean;
        }
        if forest {
            let rain_wet = self.rain >= 1.5 && self.summer <= 23.0 && swing <= 11.0;
            return self.forest(swing, rain_wet || rain_dry);
        }
        match () {
            // (Too cold for trees: tussock moor where it has hardly a season and is wet.)
            () if self.summer <= 8.0 && swing <= 6.0 && wets >= 1.0 => TussockMoor,
            () if self.summer <= 8.0 => Tundra,
            () if (wets <= 1.0 || self.winter >= 18.0) && self.warm >= 18.0 => Savanna,
            () if wets <= 1.0 || self.winter >= 18.0 => Steppe,
            () => Meadows,
        }
    }
    fn forest(&self, swing: f64, soaked: bool) -> QuickBiome {
        // (How much its driest month lacks of being wet enough, mm.)
        let lacks = wet_enough(self.rain * 1000.0) - (self.rain * self.driest * 1000.0) / 12.0;
        match () {
            () if self.warm <= -1.0 => Taiga,
            () if self.winter >= 18.0 && lacks <= 0.0 => Jungle,
            () if self.winter >= 18.0 => Savanna,
            // (A cloud forest's climate stays woods, its mossy trees there.)
            () if swing <= 2.5 && self.warm >= 9.0 && self.above >= 900.0 => Woods,
            () if swing <= 9.0 && self.summer <= 16.5 && self.warm >= 3.0 && self.rain >= 0.9 => HeathAndMoor,
            () if soaked => TemperateRainforest,
            () if self.winter >= 4.0 => EvergreenForest,
            () => Woods,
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
