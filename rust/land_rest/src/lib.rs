//! The other rules of land the processor asks for: made from `world/rules` (`land_given/build.rs`), never by hand; a module a rule's file. `world` has them by the same names.
// (The same world for every player: no clock and no chance here, nor the order of a hash, another at each start: clippy.toml.)
#![cfg_attr(not(test), deny(clippy::disallowed_methods, clippy::disallowed_types, clippy::iter_over_hash_type))]
macro_rules! made {
    ($($name:ident $file:literal)*) => { $(
        #[allow(unused, clippy::all, clippy::unwrap_used, non_snake_case, non_camel_case_types, non_upper_case_globals)]
        #[cfg_attr(not(test), deny(clippy::disallowed_methods, clippy::disallowed_types))]
        pub mod $name {
            use base::num::*;
            use land_given::*;
            include!(concat!(env!("MADE"), "/", $file, ".rs"));
        }
    )* };
}
made!(land "land" tile "tile" roof "roof" under "under" lies "lies" gateLand "gateLand" mapCover "mapCover" clusters "clusters" bushPlaces "bushPlaces" fields "fields"
    stonesUnder "stonesUnder" winds "winds");
// (Its rule's own name is taken by its door, in `world`.)
made!(weatherRule "weather");
