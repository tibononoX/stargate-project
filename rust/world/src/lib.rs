/// Made from `rules/` as the crate builds (`make::rules`): never by hand. What all the rules are given; then a module a rule's file.
#[allow(unused, clippy::all, non_snake_case, non_camel_case_types)]
pub mod given {
    use base::num::{Pad, Part, V2, V3, V4};
    include!(concat!(env!("OUT_DIR"), "/given.rs"));
}

macro_rules! made {
    ($($name:ident)*) => { $(
        #[allow(unused, clippy::all, clippy::unwrap_used, non_snake_case, non_camel_case_types, non_upper_case_globals)]
        pub mod $name {
            use crate::given::*;
            use base::num::*;
            include!(concat!(env!("OUT_DIR"), "/", stringify!($name), ".rs"));
        }
    )* };
}
made!(land tile places roof under lies ground gateLand mapCover clusters bushPlaces fields stonesUnder winds);
/// (Its rule's own name is taken by its door.)
#[allow(unused, clippy::all, clippy::unwrap_used, non_snake_case, non_camel_case_types, non_upper_case_globals)]
pub mod weatherRule {
    use crate::given::*;
    use base::num::*;
    include!(concat!(env!("OUT_DIR"), "/weather.rs"));
}
pub mod bend;
pub mod glade;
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
pub mod strewn;
pub mod turf;
pub mod weather;
pub mod woods;
pub mod worlds;
