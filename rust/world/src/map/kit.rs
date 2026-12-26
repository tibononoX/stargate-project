use base::stream::Stream;
use rules::collapsed::collapsed;
use rules::environment::{ALIEN_BIOMES, Biome, Environment, surface_temperature};
use rules::geology::{Regime, has_water};
use rules::system::{Life, PlanetBody};
use serde::Serialize;

use super::ways::CHANNELS;

/// What a world can have: liquid water, plants on its land, life of no Earth's.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Kit {
    pub water: bool,
    pub plants: bool,
    pub alien: bool,
}
/// So much oxygen in its air, and liquid water, and it has plants (the owner's decision B1).
pub const OXYGEN_FOR_PLANTS: f64 = 0.1;
/// What bare ground is made of, where the Earth's it is not.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GroundKind {
    Airless,
    Titan,
    Mars,
}
pub fn ground_kind(env: &Environment) -> Option<GroundKind> {
    let air = &env.atmosphere;
    if air.pressure < 0.003 {
        return Some(GroundKind::Airless);
    }
    if surface_temperature(env) < -120.0 {
        return Some(GroundKind::Titan);
    }
    if air.pressure < 0.1 && air.gases.co2 > 0.5 { Some(GroundKind::Mars) } else { None }
}
/// How red its weathered ground is, 0 to 1.
pub fn rust_of(env: &Environment) -> f64 {
    if ground_kind(env) == Some(GroundKind::Mars) {
        return 1.0;
    }
    let t = ((env.atmosphere.gases.o2 - 0.0005) / 0.0045).max(0.0).min(1.0);
    t * t * (3.0 - 2.0 * t)
}
/// Its kit as the land's rules read it: 1 where it has no liquid water, no plants; the summer under which its ice lies, °C; the height over which its old
/// high ground lies, m; how red its ground is; under what height its old seas' floors lie.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct KitNumbers {
    pub no_water: f64,
    pub no_plants: f64,
    pub caps: f64,
    pub high: f64,
    pub rust: f64,
    pub old_sea: f64,
}
pub const NO_SEA: f64 = -99_999.0;
pub const EARTHLIKE: KitNumbers = KitNumbers { no_water: 0.0, no_plants: 0.0, caps: -999.0, high: 0.0, rust: 1.0, old_sea: NO_SEA };
/// Shares of a dry world's cells: its coldest, its caps; its lowest, under its old high ground, under its old seas. And the summer under which caps lie.
const CAPS: f64 = 0.02;
const LOW: f64 = 1.0 / 3.0;
const OLD_SEA: f64 = 0.1;
const FROST: f64 = -40.0;
/// Ice lies on so much at least of an airless world of ice.
const ICY_LEAST: f64 = 0.3;

/// Its numbers, from its map's first level: its heights and its summers.
pub fn kit_numbers(kit: Kit, cells: &[f32], climate: &[f32], env: &Environment, seed: u32) -> KitNumbers {
    let rust = rust_of(env);
    if kit.water {
        return KitNumbers { no_plants: if kit.plants { 0.0 } else { 1.0 }, rust, ..EARTHLIKE };
    }
    let sorted = |of: &dyn Fn(&[f32], &[f32]) -> f32| {
        let mut v: Vec<f32> = cells.chunks_exact(CHANNELS).zip(climate.chunks_exact(CHANNELS)).map(|(c, s)| of(c, s)).collect();
        v.sort_by(f32::total_cmp);
        v
    };
    let heights = sorted(&|c, _| c[0]);
    let summers = sorted(&|c, s| (f64::from(c[1]) + f64::from(s[0])) as f32);
    let at = |v: &[f32], share: f64| f64::from(v[(share * (v.len() - 1) as f64) as usize]);
    let kind = ground_kind(env);
    let airless = kind == Some(GroundKind::Airless);
    let low = if airless { 0.12 + 0.2 * Stream::new(seed, 61).share() } else { LOW };
    let old_sea = if airless || kind == Some(GroundKind::Titan) { NO_SEA } else { at(&heights, OLD_SEA) };
    let icy = ICY_LEAST + (1.0 - ICY_LEAST) * Stream::new(seed, 62).share();
    let caps = match kind {
        Some(GroundKind::Mars) => FROST.min(at(&summers, CAPS)),
        Some(GroundKind::Airless) if env.biome == Biome::Ice && icy > 0.99 => 999.0,
        Some(GroundKind::Airless) if env.biome == Biome::Ice => at(&summers, icy),
        _ => -999.0,
    };
    KitNumbers { no_water: 1.0, no_plants: 1.0, caps, high: at(&heights, low), rust, old_sea }
}
pub fn kit_of(env: &Environment, seed: u32, body: &PlanetBody) -> Kit {
    let water = has_water(env) && body.regime != Regime::Heatpipe;
    // (The show's world beside its black hole has air still, and nothing alive.)
    let grows = env.biome != Biome::Crystal && !collapsed(seed) && (body.life == Life::Complex || env.atmosphere.gases.o2 >= OXYGEN_FOR_PLANTS);
    Kit { water, plants: water && grows, alien: ALIEN_BIOMES.contains(&env.biome) }
}

#[cfg(test)]
mod tests {
    /// Where its ice lies goes by its warmth (`caps`), near as from afar: what a point of the near land keeps of it goes down to the coldest there is. (From
    /// -200 degC on, a moon whose ice begins colder than that had none of it near.)
    #[test]
    fn a_point_keeps_the_warmth_of_the_coldest_moon() {
        let rules = include_str!("../../rules/made/pieces.wgsl");
        let from = rules.lines().find_map(|l| l.strip_prefix("const KEPT_COLDEST_: f32 = ")?.strip_suffix(';')?.parse::<f64>().ok()).expect("where it begins");
        // (All a point keeps: 20 bits, 2048 of them a degree.)
        let to = from + f64::from((1u32 << 20) - 1) / 2048.0;
        assert!(from <= -273.0 && to > 200.0, "{from} to {to} degC");
        for told in ["/ 2048.0 + KEPT_COLDEST_", "(warmth - KEPT_COLDEST_) * 2048.0"] {
            assert!(rules.contains(told), "pieces.wgsl lacks: {told}");
        }
    }
}
