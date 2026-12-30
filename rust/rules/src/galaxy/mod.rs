//! The galaxy round a system: where an address puts it, the stars its sky has, the Milky Way's light, the other galaxies.
mod galaxies;
mod milky;
mod place;
mod region;
mod seen;
mod sky;
mod stars;

pub use galaxies::{GalaxySeen, SMUDGE_BULGE, SMUDGE_FALL, galaxies_from};
pub use milky::{MILKY, MILKY_LOG, milky_from};
pub use place::{Galaxy, Sun};
pub use region::sector_named;
pub use seen::constellation;
pub use sky::{GALAXY_MOST, GalaxySky, galaxy_sky};
pub use stars::{BRIGHTEST, FAINTEST, GalaxyStar, STAR_CELLS, dust_between, galaxy_turn, star_cells, stars_from, sun_seen, turned};

use crate::light::V3;

/// Light years in ten parsecs.
const TEN_PC: f64 = 32.6156;
/// The Sun's place: light years, the galaxy's disc in x and y.
pub const SUN: V3 = [-26_700.0, 0.0, 60.0];
