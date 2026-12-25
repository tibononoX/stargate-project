//! The show's P3W-451 (A Matter of Time): one of its two suns has just collapsed into a black hole, which draws the other's gas and the world itself in. What no seed
//! draws, for that world alone: the hole's disc, where it stands, what its light is there. Its seed gives the rest: a yellow sun with a dead companion, a desert with air.
use base::sums::{cos, sqrt};

use crate::RAD;
use crate::canon::canon_of;
use crate::stars::{HoleView, Star};

const WORLD: &str = "P3W-451";
/// How far from its sun it goes round, beside how far the world does; how far behind the world on that way, degrees, always the same: so it stands some 64 degrees east of
/// the sun, with it by day and alone in the evening's sky.
const OUT: f64 = 1.15;
pub const BEHIND: f64 = 65.0;
/// Its light there beside its sun's: enough for its disc to be seen by day, 26 degrees wide; how warm it is.
const SHINES: f64 = 0.015;
const WARM: f64 = 11_000.0;

/// Whether a seed is that world's.
pub fn collapsed(seed: u32) -> bool {
    canon_of(seed).is_some_and(|c| c.name == WORLD)
}
/// How far it goes from its sun where the world is so far from it, and how far it is from the world, one unit for all.
pub fn out_there(distance: f64) -> f64 {
    distance * OUT
}
pub fn from_its_world(distance: f64) -> f64 {
    distance * sqrt(1.0 + OUT * OUT - 2.0 * OUT * cos(BEHIND * RAD))
}
/// The dead companion its seed draws, as it is: with the disc of what it takes from its sun.
pub(crate) fn drawing_in(hole: Star, sun: &Star) -> Star {
    let far = from_its_world(1.0);
    Star { disc: Some(true), view: Some(HoleView::Face), temperature: WARM, luminosity: SHINES * sun.luminosity * far * far, ..hole }
}
