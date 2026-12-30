//! The other rules of land the processor asks for: made from `world/rules` (`land_given/build.rs`), never by hand; a module a rule's file. `world` has them by the same names.
macro_rules! made {
    ($($name:ident $file:literal)*) => { $(
        #[allow(unused, clippy::all, clippy::unwrap_used, non_snake_case, non_camel_case_types, non_upper_case_globals)]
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
