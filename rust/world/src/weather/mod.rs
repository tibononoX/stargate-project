//! The weather of a world (docs/systems/weather-and-ground.md): a function of its seed, the shared moment and the place.
mod clock;
mod of_a_world;
pub mod systems;
mod table;
mod wind;

pub use clock::{Clock, Hours};
pub use table::{Belts, Coasted, LATE, Table, in_season};
pub use wind::{Wind, pushes, wind_at};
