// (The same world for every player: no clock and no chance here, nor the order of a hash, another at each start: clippy.toml.)
#![cfg_attr(not(test), deny(clippy::disallowed_methods, clippy::disallowed_types, clippy::iter_over_hash_type))]
pub mod age;
pub mod bark;
pub mod flora;
pub mod gate;
pub mod grass;
pub mod builds;
pub mod caves;
pub mod climbers;
pub mod dhd;
pub mod grow;
pub mod jumper;
pub mod leaf;
pub mod mesh;
pub mod person;
pub mod pigment;
pub mod place;
pub mod rocks;
pub mod soft;
pub mod species;
pub mod teltak;
pub mod things;
pub mod year;
pub mod names;
pub mod nooks;
