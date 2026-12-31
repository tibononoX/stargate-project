// (The same world for every player: no clock and no chance here, nor the order of a hash, another at each start: clippy.toml.)
#![cfg_attr(not(test), deny(clippy::disallowed_methods, clippy::disallowed_types, clippy::iter_over_hash_type))]
// Made from `rules/` as the crates they are in are built (`land_given/build.rs`): never by hand. What all the rules are given; then a module a rule's file.
pub use land_given as given;
pub use land_ground as ground;
pub use land_places as places;
#[allow(non_snake_case)]
pub use land_rest::{bushPlaces, clusters, fields, gateLand, land, lies, mapCover, roof, stonesUnder, tile, under, weatherRule, winds};

pub mod bend;
pub mod caves;
pub mod glade;
pub mod grown;
pub mod kept;
pub mod map;
pub mod moment;
pub mod numbers;
pub mod other_world;
pub mod patch;
pub mod pieces;
pub mod saved;
pub mod sky;
pub mod tiles;
pub mod tried;
pub mod strewn;
pub mod turf;
pub mod weather;
pub mod woods;
pub mod worlds;
