//! A system's night sky: its stars and the Milky Way's light in one picture, how the galaxy is turned round it, the galaxies it sees.
use base::sums::{log2, round};

use super::milky::{MILKY, MILKY_LOG, milky_from};
use super::stars::{GalaxyStar, STAR_CELLS, galaxy_turn, star_cells, stars_from, sun_seen, turned};
use super::{Galaxy, GalaxySeen, galaxies_from};
use crate::light::lum;

/// So many of them the sky draws, the brightest.
pub const GALAXY_MOST: usize = 8;
#[derive(Clone, Debug)]
pub struct GalaxySky {
    /// Four bytes a place, `6 * STAR_CELLS` wide: the stars' cells, then the Milky Way's rows, its colour and its light.
    pub picture: Vec<u8>,
    /// From the galaxy's ways to the system's, by columns.
    pub turn: [f64; 9],
    /// In the system's ways, the brightest first.
    pub galaxies: Vec<GalaxySeen>,
}
/// None where its address is nowhere. Some half a second's work.
pub fn galaxy_sky(galaxy: &Galaxy, seed: u32) -> Option<GalaxySky> {
    let place = galaxy.place_of_seed(seed)?;
    let turn = galaxy_turn(seed);
    let named = galaxy.suns.iter().filter(|s| s.seed != seed).filter_map(|s| sun_seen(place, s.at, s.luminosity, s.temperature));
    let stars = stars_from(galaxy, place).into_iter().chain(named);
    let mut picture = star_cells(stars.map(|s| GalaxyStar { way: turned(&turn, s.way), ..s }));
    milky_rows(&milky_from(galaxy, place), &mut picture);
    let mut galaxies: Vec<GalaxySeen> = galaxies_from(place).into_iter().map(|g| GalaxySeen { way: turned(&turn, g.way), axis: turned(&turn, g.axis), ..g }).collect();
    galaxies.sort_by(|a, b| a.mag.total_cmp(&b.mag));
    Some(GalaxySky { picture, turn, galaxies })
}
fn milky_rows(milky: &[[f32; 3]], picture: &mut Vec<u8>) {
    let (wide, [across, high], [low, top]) = (6 * STAR_CELLS * 4, MILKY, MILKY_LOG);
    let from = picture.len();
    picture.resize(from + wide * high, 0);
    for (k, light) in milky.iter().enumerate() {
        let c = light.map(f64::from);
        let l = lum(c);
        if l > 0.0 {
            let most = c[0].max(c[1]).max(c[2]);
            let at = from + k / (across + 1) * wide + k % (across + 1) * 4;
            let [r, g, b] = c.map(|v| round((v / most) * 255.0) as u8);
            picture[at..at + 4].copy_from_slice(&[r, g, b, round(((log2(l) - low) / (top - low)).max(0.0).min(1.0) * 255.0) as u8]);
        }
    }
}
