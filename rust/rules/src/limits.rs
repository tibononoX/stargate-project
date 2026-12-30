use std::f64::consts::PI;

use base::sums::{cos, exp, sin};
use serde::Serialize;

use crate::RAD;
use crate::environment::{Biome, Environment, Gas, gate_temperature, normalized_gases, surface_temperature};
use crate::giant::giant_angular_radius;
use crate::stars::{Star, StarLayout, StellarKind};
use crate::system::{PlanetBody, StarSystem};

/// Under it, no air to speak of, bar.
const AIRLESS: f64 = 0.003;
const GAS_CONSTANT: f64 = 8.314;

/// Clausius and Clapeyron's, from where it is known (K, bar) by its latent heat (J/mol), up to where gas and liquid are one (K).
fn curve(k: f64, latent: f64, k_ref: f64, p_ref: f64, critical: f64) -> f64 {
    if k >= critical { f64::INFINITY } else { p_ref * exp((-latent / GAS_CONSTANT) * (1.0 / k - 1.0 / k_ref)) }
}
/// The most of a gas an air holds before it condenses, bar; without end where it cannot.
pub fn saturation(gas: Gas, kelvin: f64) -> f64 {
    let k = 1f64.max(kelvin);
    match gas {
        Gas::N2 => curve(k, 5_570.0, 77.4, 1.013, 126.2),
        Gas::O2 => curve(k, 6_820.0, 90.2, 1.013, 154.6),
        Gas::Ar => curve(k, 6_430.0, 87.3, 1.013, 150.9),
        Gas::Co2 => curve(k, if k < 216.6 { 25_200.0 } else { 15_300.0 }, 216.6, 5.18, 304.1),
        Gas::Ch4 => curve(k, 8_190.0, 111.7, 1.013, 190.6),
        Gas::So2 => curve(k, 24_900.0, 263.1, 1.013, 430.8),
        Gas::H2o => {
            let c = k - 273.15;
            if c > 100.0 {
                curve(k, 40_700.0, 373.15, 1.041, 647.1)
            } else if c < 0.0 {
                0.0061115 * exp((22.452 * c) / (272.55 + c))
            } else {
                0.0061094 * exp((17.625 * c) / (243.04 + c))
            }
        }
    }
}
/// The same, with an end.
pub fn vapour_held(gas: Gas, kelvin: f64) -> f64 {
    270f64.min(saturation(gas, kelvin))
}

/// Why nobody could live there unprotected, the deadliest first.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum SurvivalProblem {
    Magnetar,
    Pulsar,
    NeutronStar,
    BlackHole,
    WolfRayet,
    Belts,
    NoAir,
    ThinAir,
    CrushingAir,
    LittleOxygen,
    TooMuchOxygen,
    CarbonDioxide,
    Sulphur,
    TooCold,
    TooHot,
    DampHeat,
    Gravity,
    Underwater,
}

/// Where blood boils, bar.
const BLOOD: f64 = 0.063;
const LEAST_OXYGEN: f64 = 0.07;
/// Water's vapour over a wet skin at 35 °C, bar.
const WET_SKIN: f64 = 0.0562;

/// `gravity`: Earth's = 1; `warmth`: °C (none: the mean at the ground).
pub fn survival(env: &Environment, gravity: f64, warmth: Option<f64>) -> Vec<SurvivalProblem> {
    use SurvivalProblem::*;
    let warmth = warmth.unwrap_or_else(|| surface_temperature(env));
    let p = env.atmosphere.pressure;
    let x = normalized_gases(&env.atmosphere);
    let air = p >= AIRLESS;
    let all = [
        (NoAir, !air),
        (ThinAir, air && p < BLOOD),
        (CrushingAir, air && p > 6.0),
        (LittleOxygen, air && (p - BLOOD) * x.o2 < LEAST_OXYGEN),
        (TooMuchOxygen, air && p * x.o2 > 0.6),
        (CarbonDioxide, air && p * x.co2 > 0.03),
        (Sulphur, air && p * x.so2 > 2e-5),
        (TooCold, warmth < -60.0),
        (TooHot, warmth > 50.0),
        (DampHeat, warmth <= 50.0 && warmth > 35.0 && p * x.h2o > WET_SKIN - 6.65e-4 * p * (warmth - 35.0)),
        (Gravity, !(0.15..=2.5).contains(&gravity)),
        (Underwater, env.biome == Biome::Undersea),
    ];
    all.into_iter().filter_map(|(problem, there)| there.then_some(problem)).collect()
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
#[serde(rename_all = "lowercase")]
pub enum Hidden {
    Rock,
    Planet,
}
/// What is between people and their star: a field, an air (Earth's = 1), or all of it.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct RadiationCover {
    pub field: f64,
    pub air: f64,
    pub hidden: Option<Hidden>,
}
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize)]
pub enum Shield {
    #[serde(rename = "rock")]
    Rock,
    #[serde(rename = "planet")]
    Planet,
    #[serde(rename = "field and air")]
    FieldAndAir,
    #[serde(rename = "air")]
    Air,
}

/// As much air as stops X-rays, a fierce wind, a giant's belts.
const STOPS_XRAYS: f64 = 0.1;
/// A field and an air that stop a pulsar's.
const STOPS_PULSAR: (f64, f64) = (0.5, 0.8);

fn danger_of(star: &Star) -> Option<SurvivalProblem> {
    Some(match star.kind {
        StellarKind::Magnetar => SurvivalProblem::Magnetar,
        StellarKind::Pulsar => SurvivalProblem::Pulsar,
        StellarKind::NeutronStar => SurvivalProblem::NeutronStar,
        StellarKind::BlackHole if star.disc == Some(true) => SurvivalProblem::BlackHole,
        StellarKind::WolfRayet => SurvivalProblem::WolfRayet,
        _ => return None,
    })
}
/// Each deadly star once, with what keeps it off.
pub fn star_dangers(stars: &[Star], layout: StarLayout, cover: &RadiationCover) -> Vec<(SurvivalProblem, Option<Shield>)> {
    let near = if layout.paired() { 2 } else { 1 };
    let mut out: Vec<(SurvivalProblem, Option<Shield>)> = Vec::new();
    for (i, star) in stars.iter().enumerate() {
        let Some(danger) = danger_of(star).filter(|d| *d == SurvivalProblem::Magnetar || i < near) else { continue };
        let shield = match (danger, cover.hidden) {
            (SurvivalProblem::Magnetar, _) => None,
            (_, Some(Hidden::Rock)) => Some(Shield::Rock),
            (_, Some(Hidden::Planet)) => Some(Shield::Planet),
            (SurvivalProblem::Pulsar, None) => (cover.field >= STOPS_PULSAR.0 && cover.air >= STOPS_PULSAR.1).then_some(Shield::FieldAndAir),
            _ => (cover.air >= STOPS_XRAYS).then_some(Shield::Air),
        };
        match out.iter_mut().find(|o| o.0 == danger) {
            Some(had) => had.1 = shield,
            None => out.push((danger, shield)),
        }
    }
    out
}
/// Those nothing keeps off.
pub(crate) fn unshielded(stars: &[Star], layout: StarLayout, cover: &RadiationCover) -> Vec<SurvivalProblem> {
    star_dangers(stars, layout, cover).into_iter().filter(|(_, shield)| shield.is_none()).map(|(danger, _)| danger).collect()
}

/// What covers those who step out of a gate: a cave's rock, or the planet where its sun never rises.
pub fn gate_cover(env: &Environment, body: &PlanetBody) -> RadiationCover {
    let night = env.day.locked.is_some_and(|l| cos(env.day.latitude * RAD) * cos(l * RAD) < 0.0);
    let hidden = if matches!(env.biome, Biome::Cavern | Biome::Icecave) { Some(Hidden::Rock) } else { night.then_some(Hidden::Planet) };
    RadiationCover { field: body.magnetic, air: env.atmosphere.pressure / body.gravity, hidden }
}

/// How far a giant's belts reach, its radii.
const BELTS: f64 = 12.0;

/// `survival` where the gate stands, its stars and its giant told of.
pub fn gate_survival(env: &Environment, system: &StarSystem) -> Vec<SurvivalProblem> {
    let cover = gate_cover(env, &system.planet);
    let near = system.giant.as_ref().is_some_and(|g| 1.0 / sin((PI / 2.0).min(giant_angular_radius(g))) < BELTS);
    let belts = near && cover.air < STOPS_XRAYS && cover.hidden != Some(Hidden::Rock);
    let warmth = gate_temperature(env, Some(system.orbit.tilt));
    let mut out = unshielded(&system.stars, system.layout, &cover);
    out.extend(belts.then_some(SurvivalProblem::Belts));
    out.extend(survival(env, system.planet.gravity, Some(warmth)));
    out
}
/// Whether a person can live by its gate with nothing but their clothes, as far as its seed tells: its air breathed, its weight borne, no star nor giant that kills, its year's
/// warmth bearable over the whole of it. (The gate then looks for a kind place there: `world::map::place`.) A game begins on such a world alone (the owner, 2026-12-30:
/// "worlds that can support life as we know it and where a human can live", "it can be in any biomes tho, as long as it's breathable and survivable").
pub fn livable(env: &Environment, system: &StarSystem) -> bool {
    use SurvivalProblem::*;
    let there = gate_survival(env, system);
    survival(env, system.planet.gravity, None).is_empty() && there.iter().all(|p| matches!(p, TooCold | TooHot | DampHeat))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::environment::{BIOMES, derive_environment};
    use crate::system::star_system;

    #[test]
    fn a_game_may_begin_in_any_biome_a_person_can_live_in() {
        let mut found = [[0; 2]; BIOMES.len()];
        for seed in 0..4000 {
            let env = derive_environment(seed);
            let k = BIOMES.iter().position(|o| *o == env.biome).expect("one of them");
            found[k][0] += 1;
            found[k][1] += u32::from(livable(&env, &star_system(&env, seed)));
        }
        let told: Vec<String> = BIOMES.iter().zip(found).map(|(b, [all, good])| format!("{b:?} {good} of {all}")).collect();
        println!("{}", told.join(", "));
        for (b, [all, good]) in BIOMES.iter().zip(found) {
            assert!(all < 40 || good * 6 > all, "{b:?} is hardly ever one: {told:?}");
        }
        // (Those with no air, Mars's, Titan's: never.)
        let env = derive_environment(3000);
        assert!(livable(&env, &star_system(&env, 3000)));
        let bare = Environment { atmosphere: crate::environment::Atmosphere { pressure: 0.0, ..env.atmosphere }, ..env.clone() };
        assert!(!livable(&bare, &star_system(&bare, 3000)));
    }
}
