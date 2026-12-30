//! The one wind: `world/rules/winds.wgsl` `windOver`, which the card runs for the sea's glint, as Rust made from it for what grows and what is heard.
use base::num::V3 as Three;

use super::Table;
use crate::given::World_;
use crate::map::ways::V3;
use crate::winds::one::State;

/// A wind 10 m over open ground: the way it blows to, a unit along the ground in its map's own frame; m/s.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Wind {
    pub to: V3,
    pub speed: f64,
}
/// At the way `d` from its world's middle (its map's frame), its sun leaning so far north now (`Clock::lean`), 1 its tilt.
pub fn wind_at(world: &World_, table: &Table, d: V3, lean: f64) -> Wind {
    let at = Three::from(d.map(|c| c as f32));
    let w = State::new(world).windOver(at, table.land_at(d) as f32, lean as f32);
    Wind { to: [w.x, w.y, w.z].map(f64::from), speed: f64::from(w.w) }
}
/// The same over the open sea.
pub fn wind_over_sea(world: &World_, d: V3, lean: f64) -> Wind {
    let w = State::new(world).windOver(Three::from(d.map(|c| c as f32)), 0.0, lean as f32);
    Wind { to: [w.x, w.y, w.z].map(f64::from), speed: f64::from(w.w) }
}
/// How hard that pushes what grows, as its shaders are told it (`u_wind`'s third): 0.2 in the breeze of 6 m/s the game had everywhere, 0.9 in a gale of 20.
pub fn pushes(speed: f64) -> f64 {
    let by = speed.max(0.0) / 6.0;
    (0.2 * by * (1.0 + 0.15 * (by - 1.0).max(0.0))).min(0.9)
}
