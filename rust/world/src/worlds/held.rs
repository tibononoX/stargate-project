//! Gates that stand where the owner wants them, whatever the rules or the land become.
use core::f64::consts::PI;

use super::scenes::off;
use super::trodden::Trodden;
use crate::map::covers::QuickBiome;
use crate::map::place::{Placed as Place, Places, Spot};
use crate::map::ways::V3;

/// One: its world's seed, which way up it stood when it was held, which way it faces, radians, the cover it stands in.
struct Held {
    seed: u32,
    up: V3,
    facing: f64,
    within: QuickBiome,
}
/// World 3000, the one the game is made on, in its jungle by the water (the owner, 2026-12-27: "keep it in jungle like was (and lock world 3000 as a dev world anyway)").
const HELD: [Held; 1] = [Held { seed: 3000, up: [-0.229_613_438_380_276_15, -0.083_377_379_695_566_54, -0.969_704_017_455_990_6], facing: 0.256_230_850_597_699_34, within: QuickBiome::Jungle }];
/// Its land may have moved: the nearest ground there is looked for on so many rounds, so far apart, m, so many places on the first and as many more on each.
const ROUNDS: usize = 24;
const APART: f64 = 4_000.0;
const FIRST: usize = 6;

impl Trodden<'_> {
    /// Where a world's gate is held; none: its seed's to draw, or no such ground is left there.
    pub(super) fn held(&mut self, places: &Places<'_>, seed: u32, cold: &dyn Fn(V3) -> bool) -> Option<Place> {
        let held = HELD.iter().find(|h| h.seed == seed)?;
        let good = |d: V3, s: &Spot| s.able() && places.quick(s) == held.within && cold(d);
        let radius = self.world().globe.radius;
        let round = |k: usize| (0..(k * FIRST).max(1)).map(move |n| off(held.up, 2.0 * PI * n as f64 / (k * FIRST).max(1) as f64, k as f64 * APART, radius));
        (0..ROUNDS).flat_map(round).find_map(|d| places.level_near(d, &|_| held.facing, &good, self)).map(|(up, here, flat)| places.stands_at(up, &here, flat, held.facing))
    }
}
