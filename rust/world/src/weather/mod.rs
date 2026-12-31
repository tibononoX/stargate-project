//! The weather of a world (docs/systems/weather-and-ground.md): a function of its seed, the shared moment and the place.
mod at_eye;
pub mod cells;
mod clock;
mod day;
pub mod flashes;
mod of_a_world;
pub mod round;
mod shares;
pub mod systems;
mod table;
mod wind;

pub use at_eye::AtEye;
pub use clock::{Clock, Hours};
pub use day::Sunned;
pub use shares::{Coming, Ground, Grounds};
pub use table::{Belts, Coasted, LATE, Table, falls_in, in_season};
pub use wind::{Wind, pushes, wind_at, wind_over_sea};
