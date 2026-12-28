//! The ground at a point, all of it: `world::ground`, made from `world/rules` (`land_given/build.rs`), never by hand. A crate of its own: its 43,000 lines are compiled beside the others.
#![allow(unused, clippy::all, clippy::unwrap_used, non_snake_case, non_camel_case_types, non_upper_case_globals)]
use base::num::*;
use land_given::*;

include!(concat!(env!("MADE"), "/ground.rs"));
