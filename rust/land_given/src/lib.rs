//! What the rules of land are given (their numbers, their map, a tile's block), made from `world/rules` as this crate is built (`build.rs`): never by hand.
#![allow(unused, clippy::all, non_snake_case, non_camel_case_types)]
// (The same world for every player: no clock and no chance here, nor the order of a hash, another at each start: clippy.toml.)
#![cfg_attr(not(test), deny(clippy::disallowed_methods, clippy::disallowed_types, clippy::iter_over_hash_type))]
use base::num::{Pad, Part, V2, V3, V4};

include!(concat!(env!("OUT_DIR"), "/given.rs"));
