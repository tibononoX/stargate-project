//! A place told by its planet, `planet:lat,lon`, as the game and `examples/walls.rs` tell them, not by its map; its world's gate is then where it stands.
use std::error::Error;
use world::map::ways::V3;
use world::other_world::way_on_planet;
use world::worlds::Placed;

const PLANET: &str = "planet:";

pub fn by_planet(at: &str) -> bool {
    at.starts_with(PLANET)
}
/// The way to its middle from the world's: the place told by its planet, or its own place up.
pub fn middle(at: &str, seed: u32, p: &Placed) -> Result<V3, Box<dyn Error>> {
    Ok(match at.strip_prefix(PLANET).and_then(|at| at.split_once(',')) {
        Some((lat, lon)) => p.globe.from_map(way_on_planet(seed, lat.parse()?, lon.parse()?)),
        None => [0.0, 1.0, 0.0],
    })
}
