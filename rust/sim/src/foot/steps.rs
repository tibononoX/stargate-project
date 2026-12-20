//! What is built on the ground as he stands on it (today's `lib/character/ground.ts` `surfaceAt`, `steepAt`): floors and steps, their tops level
//! or sloping along z, over the land.
use super::{Ground, STEP, Solid};

/// Whether a place is over a solid, its edges counted.
fn over(s: &Solid, x: f64, z: f64) -> bool {
    x >= s.x0 && x <= s.x1 && z >= s.z0 && z <= s.z1
}
impl Ground<'_> {
    /// What is under a place: the highest top there no higher than `reach` (the land, at least).
    pub fn surface_at(&self, x: f64, z: f64, reach: f64) -> f64 {
        let mut y = (self.earth)(x, z);
        for s in self.solids {
            if !over(s, x, z) {
                continue;
            }
            let top = s.top_of(z);
            if top <= reach && top > y {
                y = top;
            }
        }
        y
    }
    /// How steep the steps are there, going `way` (a unit way): 0 a slope or a single step, which he takes as he goes, 1 stairs.
    pub fn steep_at(&self, x: f64, z: f64, y: f64, way: (f64, f64)) -> f64 {
        if self.solids.is_empty() {
            return 0.0;
        }
        let (mut up, mut from) = (y, y);
        for i in 1..=3 {
            let i = f64::from(i);
            let a = self.surface_at(x + way.0 * 0.15 * i, z + way.1 * 0.15 * i, up + STEP);
            let b = self.surface_at(x - way.0 * 0.15 * i, z - way.1 * 0.15 * i, from + STEP);
            if (a - up).abs() <= STEP {
                up = a;
            }
            if (b - from).abs() <= STEP {
                from = b;
            }
        }
        (((up - from).abs() / 0.9 - 0.24) / 0.16).max(0.0).min(1.0)
    }
}
