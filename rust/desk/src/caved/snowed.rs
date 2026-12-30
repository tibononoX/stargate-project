//! The season's snow in a cave's mouth (docs/rust-plan/27-caves.md, C5).
use world::moment::Over;
use world::sky::seasons::{SNOWS, Year, warmth};
use world::worlds::{Here, Placed};

/// So many degrees warmer than elsewhere the last of its snow goes.
const LASTS: f64 = 2.5;

/// Where in its year the land under the eye is.
pub(super) fn year_now(place: &Placed, over: &Over) -> Year {
    Year::at(over.light.hour.season, Year::of(place, 0.0).snows)
}
/// How much snow lies on what of a cave's floor is open to the sky, 0 to 1: longer than on level ground, as it does in all that lies low (`ground.wgsl` `snowNow_`).
pub(super) fn snow_in(h: &Here, year: Year) -> f32 {
    if year.snows { ((SNOWS + LASTS - warmth(h, year)) / LASTS).clamp(0.0, 1.0) as f32 } else { 0.0 }
}
