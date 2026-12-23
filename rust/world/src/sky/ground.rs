//! What a planet's ground reflects on the whole, by what its environment says of it: an estimate, for one whose map is not made.
use base::sums::cos;
use rules::environment::{Environment, gate_temperature};
use rules::geology::{globe_land, has_water};
use rules::heavens::{ICE_REFLECTS, SEA_REFLECTS};
use rules::light::{V3, each, reflects};
use rules::palette::{Cover, land_cover};
use rules::system::{Life, PlanetBody};
use std::f64::consts::PI;

use super::colors::{in_summer, of};
use crate::map::climate::{SWINGS, swings_in};
use crate::map::stands::summer_over;

/// What its ground reflects on the whole: its open sea, its ice, its land by its covers' colours.
pub(super) fn ground_of(env: &Environment, seed: u32, body: &PlanetBody, age: f64, year_days: f64) -> V3 {
    let sea = globe_land(env, seed, body, age, None).sea;
    let ice = if has_water(env) { ice_share(env, year_days) } else { 0.0 };
    let c = land_cover(&in_summer(env), seed);
    let main = match c.cover {
        Cover::Forest => c.forest,
        Cover::Grass => c.grass,
        Cover::Soil => c.soil,
        Cover::Rock => c.rock,
        Cover::Snow => c.snow,
    };
    let (soil, rock, main) = (of(c.soil, 1.0), of(c.rock, 1.0), of(main, 1.0));
    let plants = (body.life == Life::Complex).then(|| [of(c.grass, 1.0), of(c.forest, 1.02)]);
    let open = sea * (1.0 - ice);
    each(|k| {
        let bare = reflects(soil[k]) + reflects(rock[k]);
        let (land, many) = plants.map_or((bare, 3.0), |[grass, trees]| (bare + reflects(grass[k]) + reflects(trees[k]), 5.0));
        open * SEA_REFLECTS + ice * ICE_REFLECTS + (1.0 - open - ice).max(0.0) * ((land + reflects(main[k])) / many)
    })
}
/// The share of its face whose summer stays under freezing.
fn ice_share(env: &Environment, year_days: f64) -> f64 {
    let tilt = env.year.map_or(0.0, |y| y.tilt);
    let seasons = swings_in(2.0 * SWINGS.coast, year_days.max(1.0)).0 / (2.0 * SWINGS.coast);
    let (mut ice, mut all, mut there) = (0.0, 0.0, env.clone());
    there.day.locked = None;
    for k in 0..180 {
        let lat = f64::from(k) - 89.5;
        let w = cos(lat * (PI / 180.0));
        all += w;
        there.day.latitude = lat;
        if gate_temperature(&there, Some(tilt)) + summer_over(lat, seasons) < -1.0 {
            ice += w;
        }
    }
    ice / all
}
