//! The galaxy's sectors (the regions of docs/PLANET_NAMES.md, "So", 2): 24, one round its middle, then rings of 5, 8 and 10, each with a near-equal share of
//! the stars, their borders winding with the arms, along squares of a thousand light years. A star's number begins with its own (`names`).
use base::sums::{atan2, length, sin};
use std::f64::consts::PI;

use super::place::{Galaxy, arm_angle, arm_share};
use crate::light::V3;

/// So many regions a ring, from the middle out.
const RINGS: [usize; 4] = [1, 5, 8, 10];
/// The squares their borders go along, light years.
const SQUARE: f64 = 1000.0;

/// How many there are.
const ALL: usize = 24;
/// A sector as the star map tells it, by its place from 0: which part of the galaxy's disc, its number.
pub fn sector_named(k: usize) -> String {
    let part = match k {
        0 => "Galactic Centre",
        1..=5 => "Inner Disc",
        6..=13 => "Middle Disc",
        _ => "Outer Disc",
    };
    format!("{part}, sector {}", k + 1)
}

impl Galaxy {
    /// Which of its regions a place is in (light years), the whole thickness of its disc through.
    pub fn region(&self, [x, y, _]: V3) -> usize {
        let [x, y] = [x, y].map(|v| ((v / SQUARE).floor() + 0.5) * SQUARE);
        let r = length([x, y]);
        // (From the arms, so many stars on: thick where an arm is, a piece is narrower there.)
        let from = atan2(y, x) - arm_angle(r);
        let from = from + arm_share(r) / 4.0 * sin(4.0 * from);
        let mut first = 0;
        for many in RINGS {
            if self.share_within(r) < (first + many) as f64 / ALL as f64 {
                return first + piece(from, many);
            }
            first += many;
        }
        ALL - RINGS[3] + piece(from, RINGS[3])
    }
}
/// Which of so many equal pieces of a round an angle is in.
fn piece(angle: f64, many: usize) -> usize {
    (((angle / (2.0 * PI)).rem_euclid(1.0) * many as f64) as usize).min(many - 1)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each holds a near-equal share of the worlds, a twenty-fourth: none so many that a thousand numbers a distance would not do (docs/PLANET_NAMES.md).
    #[test]
    fn each_region_has_its_share_of_the_worlds() {
        let g = Galaxy::new();
        let mut many = [0u32; 24];
        for seed in 0..20_000 {
            if let Some(at) = g.place_of_seed(seed) {
                many[g.region(at)] += 1;
            }
        }
        println!("{many:?}");
        assert!(many.iter().all(|n| (650..1050).contains(n)), "{many:?}");
        assert_eq!(
            [0, 5, 6, 13, 23].map(sector_named),
            ["Galactic Centre, sector 1", "Inner Disc, sector 6", "Middle Disc, sector 7", "Middle Disc, sector 14", "Outer Disc, sector 24"]
        );
        assert_eq!(RINGS.iter().sum::<usize>(), ALL);
    }
}
