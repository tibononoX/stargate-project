//! The Planet Viewer's relief lit by a low star (rust-plan/13, step 4: the land from high up lit and shaded by its own shape; the owner, 2026-12-22: "Make sure
//! the planet viewer will be updated to visualize those new changes"): each place by how its ground faces a star set by hand, and what stands in that star's way.
use world::map::WET;
use world::map::ways::{V3, cell_of, map_at};
use world::tiles::cell_km;
use world::worlds::Mapped;

use super::mix;
use super::near::{Kept, key_of, read};

/// Where its star stands: how high over the ground, and on which side, from its north by its east, degrees; the least and the most it is raised to.
pub type Star = [f64; 2];
pub const STAR: Star = [12.0, 300.0];
pub const HEIGHTS: [f64; 2] = [2.0, 60.0];
/// Its land and its sea in full light; what is in the shade, by how much its own colour goes to it.
const LAND: [u8; 3] = [232, 214, 178];
const SEA: [u8; 3] = [70, 110, 150];
const DARK: [u8; 3] = [18, 24, 44];
pub(crate) const KEY: [([u8; 3], &str); 4] =
    [(LAND, "facing its star"), ([110, 104, 98], "turned from it"), ([40, 42, 56], "in the shade another throws"), (SEA, "its sea")];
/// How far what stands in the star's way is looked for, cells, each look so many times as far as the last.
const FAR: f64 = 80.0;
const FARTHER: f64 = 1.25;

/// How many times higher than it is its land is drawn at a level: none at the finest, more where its cells are too wide to hold its slopes.
pub fn raised(level: u32, radius_km: f64) -> f64 {
    (cell_km(level, radius_km) / cell_km(world::tiles::finest(radius_km), radius_km)).sqrt()
}
/// Its land there, m, its sea level: between a level's cells where its tile is at hand, else the map's own.
fn high(mapped: &Mapped, tiles: &Kept, level: u32, d: V3) -> f64 {
    let own = (level > 0).then(|| key_of(d, level, mapped.map.radius_km)).and_then(|(key, x, y)| tiles.get(&key).map(|t| read(&key, (x, y), &t.land, 0)));
    own.unwrap_or_else(|| f64::from(map_at(&mapped.map.cells, mapped.map.size, d)[0])).max(0.0)
}
/// How much of the star's light the ground takes there (0: turned from it; 1: facing it), none if another ground stands in its way.
pub fn taken(mapped: &Mapped, tiles: &Kept, level: u32, d: V3, [up, side]: Star) -> Option<f64> {
    let radius = mapped.map.radius_km;
    let (cell, times) = (cell_km(level, radius), raised(level, radius));
    let across = d[0].hypot(d[2]).max(1e-6);
    let east = [d[2] / across, 0.0, -d[0] / across];
    let north = [d[1] * east[2], d[2] * east[0] - d[0] * east[2], -d[1] * east[0]];
    let at = |way: V3, km: f64| {
        let p: V3 = std::array::from_fn(|k| d[k] + way[k] * km / radius);
        let l = (p[0] * p[0] + p[1] * p[1] + p[2] * p[2]).sqrt();
        high(mapped, tiles, level, p.map(|v| v / l)) * times
    };
    let slope = |way: V3| (at(way, cell) - at(way, -cell)) / (2000.0 * cell);
    let ((s, c), (sin, cos)) = (side.to_radians().sin_cos(), up.to_radians().sin_cos());
    let (e, n) = (slope(east), slope(north));
    let faces = (sin - cos * (e * s + n * c)) / (1.0 + e * e + n * n).sqrt();
    let (sunward, own): (V3, f64) = (std::array::from_fn(|k| east[k] * s + north[k] * c), at(east, 0.0));
    let mut far = 1.5;
    while faces > 0.0 && far < FAR {
        let km = far * cell;
        if at(sunward, km) > own + 1000.0 * km * (sin / cos + km / (2.0 * radius)) {
            return None;
        }
        far *= FARTHER;
    }
    Some(faces.max(0.0))
}
/// Its colour there.
pub fn coloured(mapped: &Mapped, tiles: &Kept, level: u32, d: V3, star: Star) -> [u8; 3] {
    let wet = mapped.map.wet[cell_of(d, mapped.map.size) * WET] >= -0.5;
    let ground = if wet && high(mapped, tiles, level, d) <= 0.0 { SEA } else { LAND };
    // (As bright as the eye opened to that star has level ground: two thirds.)
    let lit = taken(mapped, tiles, level, d, star).map_or(0.0, |t| 0.2 + 0.47 * t / star[0].to_radians().sin());
    mix(DARK, ground, (0.12 + lit).min(1.0))
}
/// The whole planet so, as `painted` has its steps.
pub fn whole(mapped: &Mapped, star: Star) -> Vec<u8> {
    let none = Kept::new();
    let of = |p: usize| coloured(mapped, &none, 0, super::way_at(mapped.facts.seed, [p % super::WIDE, p / super::WIDE]), star);
    (0..super::WIDE * super::HIGH).map(of).flat_map(|[r, g, b]| [r, g, b, 255]).collect()
}
