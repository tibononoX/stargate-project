//! How much of the sky a weather's clouds cover: its low deck, and what rises from it.
use base::sums::smooth;

use super::{Biome, Environment, Weather};
use crate::clamp;
use crate::environment::normalized_gases;

/// How often fair clouds, towers and storms rise there.
const fn rises(biome: Biome) -> [f64; 3] {
    use Biome::*;
    match biome {
        Forest => [0.9, 0.0, 0.5],
        Jungle => [0.75, 1.0, 1.0],
        Plains | Beach => [1.0, 0.0, 0.5],
        Savanna => [0.75, 0.75, 1.0],
        Desert => [0.25, 0.0, 0.5],
        Swamp | Mediterranean => [0.5, 0.0, 0.5],
        Taiga | Geothermal | Cavern => [0.5, 0.0, 0.0],
        Volcanic => [0.4, 0.0, 0.5],
        Crystal | Lantern => [0.25, 0.0, 0.0],
        Frond => [0.9, 0.75, 0.5],
        Heath => [0.4, 0.0, 0.0],
        Saltflat => [0.15, 0.0, 0.0],
        Floaters => [0.75, 0.0, 0.0],
        Spires => [0.5, 0.25, 0.0],
        Tundra | Ice | Rocky | Fungal | Undersea | Icecave => [0.0; 3],
    }
}
fn one(v: f64) -> f64 {
    clamp(v, 0.0, 1.0)
}
/// Its low deck's, and the share of its cells that hold a cloud that rises; 0 to 1.
pub fn decks_of(w: &Weather, env: &Environment) -> (f64, f64) {
    let air = &env.atmosphere;
    if air.pressure < 0.003 {
        return (0.0, 0.0);
    }
    let falls = one(w.rain + w.snow);
    let (c, storm) = (w.cover, w.layers.convective);
    let fair = one(if c <= 0.55 { (c - 0.08) * 2.2 } else { 0.8 - (c - 0.55) * 1.6 });
    let misty = 1.0 - w.fog * 0.6;
    let cumulus = one(fair.max(storm * 0.9) * (1.0 - falls * 0.8) * misty);
    // (A Titan's: a little of methane under its haze.)
    if normalized_gases(air).ch4 > 0.01 && air.haze > 0.3 {
        return (0.0, 0.3 * (0.25 * cumulus));
    }
    if air.pressure < 0.05 {
        return (0.0, 0.0);
    }
    let [fairs, towers, storms] = rises(env.biome);
    let cu = cumulus * fairs;
    let cg = one(((c - 0.4) * 1.2).max(storm * 1.2 - 0.35) + w.lightning) * misty * towers;
    let cb = one(w.lightning * 1.3 + (storm - 0.8).max(0.0) * 1.5) * storms;
    let low = one(w.layers.low.max(smooth(0.62, 0.95, c)).max(one((w.rain + w.snow) * 1.3)));
    let under = 1.0 - 0.7 * smooth(0.7, 1.0, low);
    let amount = 0.4 + (air.clouds * 1.4).min(1.2);
    (low, one((0.45 * cu * under * (1.0 - 0.7 * cg.max(cb)) + 0.15 * cg + 0.06 * cb) * amount))
}
