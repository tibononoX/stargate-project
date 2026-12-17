/// Made from `rules/` as the crate builds (`make::rules`): never by hand.
#[allow(unused, clippy::all, clippy::unwrap_used, non_snake_case, non_camel_case_types, non_upper_case_globals)]
pub mod land {
    use base::num::*;
    include!(concat!(env!("OUT_DIR"), "/land.rs"));
}
#[allow(unused, clippy::all, clippy::unwrap_used, non_snake_case, non_camel_case_types, non_upper_case_globals)]
pub mod tile {
    use base::num::*;
    include!(concat!(env!("OUT_DIR"), "/tile.rs"));
}
pub mod map;
pub mod numbers;
