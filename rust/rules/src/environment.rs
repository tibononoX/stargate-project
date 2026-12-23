mod air;
mod clock;
mod kinds;
mod seeded;

pub use air::*;
use base::stream::Stream;
use base::sums::{cos, sin};
pub use clock::*;
pub use kinds::{ALIEN_BIOMES, BIOMES, Biome, variant_season, variants};
pub use seeded::*;
use serde::{Deserialize, Serialize};

use crate::RAD;
use crate::calendar::Year;
use crate::color::Hex;
use crate::geology::{has_water, rock_possible};
use crate::giant::{GiantKind, RingMaterial};
use crate::stars::StarChoice;
use crate::system::planet_body;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Variant {
    Erg,
    Canyon,
    Mixed,
    Spring,
    Autumn,
    Winter,
    Lowland,
    Cloud,
    Grass,
    Flowers,
    Glacier,
    Pack,
    Tropical,
    Cliffs,
    Ash,
    Lava,
    Barren,
    Pillars,
    Shards,
    Glass,
    Cypress,
    Mangrove,
    Dry,
    Green,
    Spruce,
    Thaw,
    Larch,
    Snowbound,
    Summer,
    Lakes,
    Fall,
    Polar,
    Maquis,
    Pines,
    Columns,
    Lichen,
    Fronds,
    Fans,
    Marsh,
    Grove,
    Moor,
    Bog,
    Crust,
    Mirror,
    Springs,
    Geysers,
    Tethered,
    Drifting,
    Reef,
    Towers,
    Coral,
    Kelp,
    Abyss,
    Crystals,
    Fungi,
    Magma,
    Shaft,
    Dark,
    Blue,
    Moulin,
    Fumarole,
    Gloom,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Season {
    Spring,
    Summer,
    Autumn,
    Winter,
    Dry,
    Wet,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Rock {
    Granite,
    Basalt,
    Sandstone,
    Limestone,
    Slate,
    Quartz,
}

/// What the gate stands on: a platform with steps, or the ground.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Mount {
    #[default]
    Ramp,
    Buried,
}

/// Where a sky's colours come from: its air, or the planet's own colour.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum SkyFrom {
    Atmosphere,
    Painted,
}
/// Who made a world: its seed (none: the same), a hand, or it is Earth.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Made {
    Seed,
    Chosen,
    Earth,
}

#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Light {
    /// K.
    pub temperature: f64,
    /// Earth's = 1.
    pub insolation: f64,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct Day {
    /// Real minutes.
    pub minutes: f64,
    /// Where in its day it was at the epoch, 0 to 1.
    pub offset: f64,
    /// The gate's, degrees.
    pub latitude: f64,
    /// On a world with one face to its star: the gate's longitude from under it, degrees.
    #[serde(default, skip_serializing_if = "Option::is_none")]
    pub locked: Option<f64>,
}

/// 'none', as a choice.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum No {
    None,
}
/// Chosen by hand: not to be there, or so.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(untagged)]
pub enum OrNone<T> {
    No(No),
    So(T),
}
/// A gas giant by hand: what is not told is its seed's.
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct GiantChoice {
    pub kind: Option<GiantKind>,
    /// Its radius in the sky, px of a full-size screen.
    pub size: Option<f64>,
    pub color: Option<Hex>,
    pub tilt: Option<f64>,
    pub storm: Option<bool>,
    pub rings: Option<OrNone<RingChoice>>,
}
#[derive(Clone, Copy, Debug, Default, PartialEq, Serialize, Deserialize)]
#[serde(default)]
pub struct RingChoice {
    pub material: Option<RingMaterial>,
    pub width: Option<f64>,
    pub open: Option<f64>,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct BodyChoice {
    /// Earth's = 1.
    pub radius: f64,
}

/// What a planet is told by; what is missing is its seed's.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct Environment {
    pub biome: Biome,
    pub rock: Option<Rock>,
    pub variant: Option<Variant>,
    pub detail: f64,
    pub sky: SkyFrom,
    pub atmosphere: Atmosphere,
    pub star: Light,
    pub day: Day,
    pub moons: u32,
    #[serde(default)]
    pub mount: Mount,
    pub world: Option<Made>,
    pub giant: Option<OrNone<GiantChoice>>,
    pub year: Option<Year>,
    pub body: Option<BodyChoice>,
    pub stars: Option<StarChoice>,
}

/// The look chosen if it is one of its biome's, else its seed's, the classic one more often.
pub fn variant_of(environment: &Environment, seed: u32) -> Variant {
    let list = variants(environment.biome);
    if let Some(v) = environment.variant.filter(|v| list.contains(v)) {
        return v;
    }
    let roll = Stream::new(seed, 8).share();
    let k = if roll < 0.55 { 0 } else { 1 + (((roll - 0.55) / 0.45) * (list.len() - 1) as f64) as usize };
    list[k.min(list.len() - 1)]
}

pub fn season_of(environment: &Environment, seed: u32) -> Option<Season> {
    variant_season(variant_of(environment, seed))
}

/// The bedrock: the one chosen, else by seed among its biome's those its crust can make.
pub fn rock_of(environment: &Environment, seed: u32) -> Rock {
    if let Some(rock) = environment.rock {
        return rock;
    }
    let regime = planet_body(environment, seed).regime;
    let wet = has_water(environment);
    let possible = |r: &&Rock| rock_possible(**r, regime, wet, environment.atmosphere.pressure, environment.biome);
    let rocks: Vec<Rock> = kinds::biome_rocks(environment.biome).iter().filter(possible).copied().collect();
    let k = (Stream::new(seed, 5).share() * rocks.len() as f64) as usize;
    rocks.get(k).copied().unwrap_or(Rock::Basalt)
}

/// The axis's tilt that a warmth's spread from equator to poles is measured by, degrees.
const EARTH_TILT: f64 = 23.44;
/// The fall from a turning world's equator to its poles, fitted on the Earth's sea's year by latitude ([S221], docs/terrain/4.10, 2026-12-22): so many
/// times steeper than its air alone makes it, and flatter across its tropics by so much of the fourth wave (`P4`, its mean over the sphere none).
const FALL: f64 = 1.12;
const FLAT_TROPICS: f64 = -0.053;

/// The mean where the gate stands, °C: by its latitude and its axis's `tilt` (none: the one told by hand, else Earth's), or by how high a still sun stands.
pub fn gate_temperature(env: &Environment, tilt: Option<f64>) -> f64 {
    let tilt = tilt.or(env.year.map(|y| y.tilt)).unwrap_or(EARTH_TILT);
    let mean = surface_temperature(env);
    let contrast = 60.0 / (1.0 + 0.35 * 0f64.max(env.atmosphere.pressure));
    if let Some(locked) = env.day.locked {
        let sun = 0f64.max(cos(env.day.latitude * RAD) * cos(locked * RAD));
        return mean + 1.6 * contrast * (sun - 0.25);
    }
    let p2 = |x: f64| (3.0 * x * x - 1.0) / 2.0;
    let p4 = |x: f64| (35.0 * x * x * x * x - 30.0 * x * x + 3.0) / 8.0;
    let s = sin(env.day.latitude * RAD);
    let spread = p2(cos(tilt * RAD)) / p2(cos(EARTH_TILT * RAD));
    mean + contrast * spread * FALL * (1.0 / 3.0 - s * s + FLAT_TROPICS * p4(s))
}
