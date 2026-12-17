use serde::{Deserialize, Serialize};

use super::{Biome::*, Rock, Season, Variant};

/// What kind of place a gate's world is.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Biome {
    Desert,
    Forest,
    Jungle,
    Plains,
    Ice,
    /// (Its first name, 'ocean', is in old saves.)
    #[serde(alias = "ocean")]
    Beach,
    Volcanic,
    Rocky,
    Crystal,
    Swamp,
    Savanna,
    Taiga,
    Tundra,
    Mediterranean,
    Fungal,
    Frond,
    Lantern,
    Heath,
    Saltflat,
    Geothermal,
    Floaters,
    Spires,
    Undersea,
    Cavern,
    Icecave,
}

pub const BIOMES: [Biome; 25] = [
    Desert,
    Forest,
    Jungle,
    Plains,
    Ice,
    Beach,
    Volcanic,
    Rocky,
    Crystal,
    Swamp,
    Savanna,
    Taiga,
    Tundra,
    Mediterranean,
    Fungal,
    Frond,
    Lantern,
    Heath,
    Saltflat,
    Geothermal,
    Floaters,
    Spires,
    Undersea,
    Cavern,
    Icecave,
];
/// Those of no Earth.
pub const ALIEN_BIOMES: [Biome; 5] = [Fungal, Frond, Lantern, Floaters, Spires];

/// Each biome's looks, its classic one first.
pub const fn variants(biome: Biome) -> &'static [Variant] {
    use Variant::*;
    match biome {
        Desert => &[Erg, Canyon],
        Forest => &[Mixed, Spring, Autumn, Winter],
        Jungle => &[Lowland, Cloud],
        Plains => &[Grass, Flowers],
        Ice => &[Glacier, Pack],
        Beach => &[Tropical, Cliffs],
        Volcanic => &[Ash, Lava],
        Rocky => &[Barren, Pillars],
        Crystal => &[Shards, Glass],
        Swamp => &[Cypress, Mangrove],
        Savanna => &[Dry, Green],
        Taiga => &[Spruce, Thaw, Larch, Snowbound],
        Tundra => &[Summer, Lakes, Fall, Polar],
        Mediterranean => &[Maquis, Pines],
        Fungal => &[Columns, Lichen],
        Frond => &[Fronds, Fans],
        Lantern => &[Marsh, Grove],
        Heath => &[Moor, Bog],
        Saltflat => &[Crust, Mirror],
        Geothermal => &[Springs, Geysers],
        Floaters => &[Tethered, Drifting],
        Spires => &[Reef, Towers],
        Undersea => &[Coral, Kelp, Abyss],
        Cavern => &[Crystals, Fungi, Magma, Shaft, Dark],
        Icecave => &[Blue, Moulin, Fumarole, Gloom],
    }
}

/// The season a look shows, if it is one's.
pub const fn variant_season(variant: Variant) -> Option<Season> {
    use Variant::*;
    Some(match variant {
        Mixed | Spruce | Summer => Season::Summer,
        Spring | Thaw | Lakes => Season::Spring,
        Autumn | Larch | Fall => Season::Autumn,
        Winter | Snowbound | Polar => Season::Winter,
        Dry => Season::Dry,
        Green => Season::Wet,
        _ => return None,
    })
}

/// The rocks each biome usually stands on, the likeliest more than once.
pub(super) const fn biome_rocks(biome: Biome) -> &'static [Rock] {
    use Rock::*;
    match biome {
        Desert => &[Sandstone, Sandstone, Granite, Limestone],
        Forest => &[Granite, Slate, Limestone, Sandstone],
        Jungle => &[Limestone, Granite, Basalt],
        Plains => &[Limestone, Granite, Sandstone],
        Ice => &[Granite, Slate, Basalt],
        Beach => &[Limestone, Granite, Basalt, Sandstone],
        Volcanic => &[Basalt],
        Rocky => &[Granite, Sandstone, Slate, Limestone, Basalt],
        Crystal => &[Quartz],
        Swamp => &[Limestone, Slate],
        Savanna => &[Granite, Sandstone, Granite],
        Taiga => &[Granite, Granite, Slate],
        Tundra => &[Granite, Slate, Basalt],
        Mediterranean => &[Limestone, Limestone, Sandstone, Slate],
        Fungal => &[Limestone, Basalt, Slate],
        Frond => &[Sandstone, Limestone, Basalt],
        Lantern => &[Slate, Basalt, Limestone],
        Heath => &[Granite, Granite, Sandstone, Slate],
        Saltflat => &[Limestone, Sandstone, Basalt],
        Undersea => &[Basalt, Limestone, Sandstone],
        Cavern => &[Limestone, Limestone, Basalt, Granite],
        Icecave => &[Granite, Basalt, Slate],
        Geothermal => &[Basalt, Basalt, Granite],
        Floaters => &[Limestone, Sandstone, Basalt],
        Spires => &[Limestone, Sandstone, Quartz],
    }
}

/// How often each biome's gates are sunk in the ground.
pub(super) const fn buried(biome: Biome) -> f64 {
    match biome {
        Beach => 0.2,
        Desert | Saltflat => 0.3,
        Mediterranean | Spires => 0.4,
        Plains => 0.45,
        Volcanic | Rocky | Crystal | Savanna | Taiga | Frond | Geothermal | Undersea => 0.5,
        Forest | Tundra | Floaters => 0.55,
        Jungle | Ice | Heath | Cavern | Icecave => 0.6,
        Fungal => 0.65,
        Swamp | Lantern => 0.7,
    }
}

pub(super) type Range = (f64, f64);
/// How warm a biome's world is (°C), its star (K), how far the gate is from the equator (degrees), the water its air holds.
pub(super) struct Suits {
    pub temperature: Range,
    pub star: Range,
    pub latitude: Range,
    pub humidity: Range,
}
const fn suits(temperature: Range, star: Range, latitude: Range, humidity: Range) -> Suits {
    Suits { temperature, star, latitude, humidity }
}
pub(super) const fn worlds(biome: Biome) -> Suits {
    match biome {
        Jungle => suits((24.0, 30.0), (5200.0, 6600.0), (0.0, 15.0), (0.025, 0.04)),
        Savanna => suits((22.0, 30.0), (5000.0, 6600.0), (5.0, 22.0), (0.008, 0.015)),
        Desert => suits((26.0, 42.0), (5000.0, 7000.0), (15.0, 32.0), (0.001, 0.004)),
        Beach => suits((20.0, 28.0), (4800.0, 6400.0), (0.0, 30.0), (0.015, 0.025)),
        Swamp => suits((16.0, 26.0), (4600.0, 6400.0), (20.0, 40.0), (0.02, 0.035)),
        Mediterranean => suits((15.0, 21.0), (5000.0, 6400.0), (32.0, 44.0), (0.006, 0.012)),
        Forest => suits((8.0, 15.0), (4600.0, 6200.0), (38.0, 55.0), (0.01, 0.018)),
        Plains => suits((10.0, 18.0), (4600.0, 6400.0), (30.0, 50.0), (0.006, 0.012)),
        Taiga => suits((-4.0, 3.0), (3800.0, 6000.0), (50.0, 64.0), (0.004, 0.008)),
        Tundra => suits((-12.0, -5.0), (3400.0, 6000.0), (58.0, 70.0), (0.002, 0.004)),
        Ice => suits((-38.0, -14.0), (5400.0, 8400.0), (55.0, 72.0), (0.0005, 0.002)),
        Volcanic => suits((35.0, 90.0), (3000.0, 9000.0), (0.0, 60.0), (0.02, 0.05)),
        Rocky => suits((-60.0, 15.0), (3000.0, 9500.0), (0.0, 60.0), (0.0, 0.001)),
        Crystal => suits((-10.0, 28.0), (3200.0, 11000.0), (0.0, 60.0), (0.001, 0.006)),
        Fungal => suits((10.0, 22.0), (3000.0, 5400.0), (10.0, 50.0), (0.02, 0.035)),
        Frond => suits((18.0, 28.0), (4200.0, 7600.0), (0.0, 30.0), (0.018, 0.03)),
        Lantern => suits((14.0, 26.0), (3200.0, 6200.0), (10.0, 45.0), (0.025, 0.04)),
        Heath => suits((5.0, 12.0), (4600.0, 6200.0), (45.0, 60.0), (0.008, 0.015)),
        Saltflat => suits((18.0, 36.0), (5000.0, 7000.0), (15.0, 35.0), (0.001, 0.004)),
        Geothermal => suits((2.0, 14.0), (4600.0, 6400.0), (35.0, 66.0), (0.006, 0.014)),
        Floaters => suits((16.0, 26.0), (4400.0, 7000.0), (5.0, 40.0), (0.015, 0.03)),
        Spires => suits((20.0, 31.0), (4800.0, 8000.0), (0.0, 30.0), (0.008, 0.02)),
        Undersea => suits((6.0, 26.0), (4200.0, 7200.0), (0.0, 50.0), (0.012, 0.025)),
        Cavern => suits((-20.0, 30.0), (3000.0, 9000.0), (0.0, 60.0), (0.004, 0.015)),
        Icecave => suits((-40.0, -4.0), (3000.0, 9000.0), (40.0, 80.0), (0.0005, 0.004)),
    }
}
