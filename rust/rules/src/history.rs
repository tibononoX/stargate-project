use base::stream::Stream;
use base::sums::{pow, precise, round};
use serde::{Deserialize, Serialize};

use crate::bodies::{BodyOrbit, Role, SystemBodies, system_bodies};
use crate::environment::{Environment, surface_temperature};
use crate::geology::{Regime, has_water, water_layer};
use crate::moons::{AU_KM, World};
use crate::system::star_system;

/// A moon of this share of its world's mass steadies its axis.
pub const BIG_MOON: f64 = 0.01;
/// The Sun's mass, Earths.
const SUN_EARTHS: f64 = 332_946.0;

/// What raises tides: Earths, km.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct TideRaiser {
    pub mass: f64,
    pub distance_km: f64,
}

/// Against Earth's, on a world of so many Earths and km.
pub fn tides_of(mass: f64, radius_km: f64, raisers: &[TideRaiser]) -> f64 {
    let moon = (0.0123 * pow(6371.0, 4.0)) / pow(384_400.0, 3.0);
    let earths = moon + (SUN_EARTHS * pow(6371.0, 4.0)) / pow(AU_KM, 3.0);
    let raised = raisers.iter().fold(0.0, |sum, r| sum + (r.mass * pow(radius_km, 4.0)) / pow(r.distance_km, 3.0)) / 0.01f64.max(mass);
    precise(raised / earths, 3)
}

/// The gate's world's moons, then its sun (not one it always faces); whether one of them steadies its axis.
#[derive(Clone, Debug, PartialEq, Serialize)]
pub struct Raisers {
    pub raisers: Vec<TideRaiser>,
    pub steadied: bool,
}
pub fn raisers_of(env: &Environment, seed: u32) -> Raisers {
    raisers_in(&system_bodies(&star_system(env, seed), env, seed))
}
/// The same, its system's bodies known.
pub fn raisers_in(map: &SystemBodies) -> Raisers {
    let (system, gate) = (&map.system, map.gate());
    let of_gate = map.bodies.iter().filter(|b| b.role == Role::Moon && b.parent.as_ref() == Some(&gate.id));
    let raiser = |(world, orbit): (&World, &BodyOrbit)| TideRaiser { mass: world.mass, distance_km: orbit.distance * AU_KM };
    let mut raisers: Vec<TideRaiser> = of_gate.filter_map(|b| b.world().zip(b.orbit.as_ref())).map(raiser).collect();
    let steadied = raisers.iter().any(|m| m.mass >= BIG_MOON * system.planet.mass);
    if map.env.day.locked.is_none() {
        raisers.push(TideRaiser { mass: system.star.mass * SUN_EARTHS, distance_km: system.orbit.distance * AU_KM });
    }
    Raisers { raisers, steadied }
}

/// No ice at its poles; ice there, and ice ages; frozen for good; no water.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum ClimateAge {
    Greenhouse,
    Icehouse,
    Frozen,
    Dry,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum IceAges {
    None,
    Mild,
    Strong,
}
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct History {
    pub climate: ClimateAge,
    pub ice_ages: IceAges,
    /// How much nearer the equator its ice came at the last, degrees; how far its sea fell, m.
    pub ice_reach: f64,
    pub sea_fall: f64,
    /// How far over its mean its sea long stood, m.
    pub long_sea: f64,
    pub may_have_dried: bool,
    pub steadied: bool,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum LongSea {
    High,
    Low,
    Level,
}
/// What it comes of; the last four by hand, else its seed's.
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct HistoryFacts {
    pub regime: Regime,
    pub gravity: f64,
    /// Land near a pole, or ranges over the snow line.
    pub cold_land: bool,
    /// The share of it that is.
    pub sea: f64,
    pub steadied: bool,
    /// °C; km.
    pub warmth: Option<f64>,
    pub water: Option<f64>,
    pub ice_ages: Option<IceAges>,
    pub long_sea: Option<LongSea>,
}

pub fn history_of(env: &Environment, seed: u32, facts: &HistoryFacts) -> History {
    let mut ice = Stream::new(seed, 2012);
    let (draw, reach) = (ice.share(), ice.share());
    let mut long = Stream::new(seed, 2013);
    let (phase, depth, dried) = (long.share(), long.share(), long.share());
    let wet = has_water(env);
    let sea = facts.long_sea.unwrap_or(match phase {
        p if p < 0.3 => LongSea::High,
        p if p > 0.7 => LongSea::Low,
        _ => LongSea::Level,
    });
    let plates = wet && facts.regime == Regime::Plates;
    let long_sea = match sea {
        LongSea::High if plates => round(100.0 + 150.0 * depth),
        LongSea::Low if plates => -round(40.0 + 60.0 * depth),
        _ => 0.0,
    };
    let made = |climate: ClimateAge| History {
        climate,
        ice_ages: IceAges::None,
        ice_reach: 0.0,
        sea_fall: 0.0,
        long_sea,
        may_have_dried: plates && dried < 0.05,
        steadied: facts.steadied,
    };
    if !wet {
        return made(ClimateAge::Dry);
    }
    // (Told to have ice ages, it has them whatever its climate.)
    let told = facts.ice_ages.is_some_and(|i| i != IceAges::None);
    let warmth = facts.warmth.unwrap_or_else(|| surface_temperature(env));
    if !told && warmth < -5.0 {
        return made(ClimateAge::Frozen);
    }
    if !told && (warmth > 20.0 || !facts.cold_land) {
        return made(ClimateAge::Greenhouse);
    }
    let drawn = usize::from(draw >= 0.3) + usize::from(draw >= 0.7) + usize::from(!facts.steadied);
    let ice_ages = facts.ice_ages.unwrap_or([IceAges::None, IceAges::Mild, IceAges::Strong][drawn.min(2)]);
    if ice_ages == IceAges::None {
        return made(ClimateAge::Icehouse);
    }
    let strong = ice_ages == IceAges::Strong;
    let land = 1.5f64.min(0.25f64.max((1.0 - facts.sea) / 0.05f64.max(facts.sea) / (0.29 / 0.71)));
    let fall = 150f64.min(30f64.max(if strong { 125.0 } else { 60.0 } * land));
    let water = facts.water.unwrap_or_else(|| water_layer(env, seed, facts.regime, facts.gravity));
    History { ice_ages, ice_reach: round(if strong { 15.0 } else { 10.0 } + 5.0 * reach), sea_fall: round(fall.min(50.0 * water)), ..made(ClimateAge::Icehouse) }
}
