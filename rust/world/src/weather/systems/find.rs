//! A finder of moments: when next a world's weather has this or that, for pictures, tests and tools.
use super::{Lows, Made, Systems, apart, latitude_of};
use crate::map::ways::{RAD, V3};
use crate::weather::Table;

/// What is looked for.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum What {
    /// A low so deep, hPa.
    Low(f64),
    Cyclone(f64),
    Block,
    /// A low's middle within so many km of a place.
    Passes(V3, f64),
}
#[derive(Clone, Copy, Debug)]
pub struct Found {
    pub hours: f64,
    pub at: V3,
    pub deep: f64,
}
impl Found {
    pub fn latitude(&self) -> f64 {
        latitude_of(self.at) / RAD
    }
}
impl Made {
    /// The first moment from `from` on, looked at every `step` hours for so many days at most, that has it; where.
    pub fn find(&self, table: &Table, what: What, from: f64, step: f64, days: f64) -> Option<Found> {
        let (mut room, mut all) = (Lows::new(), Systems::new());
        let steps = (days * 24.0 / step) as usize;
        (0..=steps).find_map(|k| {
            let hours = from + step * k as f64;
            self.at(table, hours, &mut room, &mut all);
            let radius = self.tracks.radius;
            let found = |(at, deep): (V3, f64)| Found { hours, at, deep };
            let deepest = |a: &(V3, f64), b: &(V3, f64)| a.1.total_cmp(&b.1);
            match what {
                What::Low(deep) => all.lows.iter().map(|l| (l.at, l.deep)).filter(|l| l.1 >= deep).max_by(deepest),
                What::Cyclone(deep) => all.cyclones.iter().map(|c| (c.at, c.deep * c.shown)).filter(|c| c.1 >= deep).max_by(deepest),
                What::Block => all.blocks.iter().filter(|b| b.shown > 0.99).map(|b| (b.at, b.high)).max_by(deepest),
                What::Passes(at, near) => all.lows.iter().filter(|l| l.deep > 5.0 && apart(l.at, at, radius) < near).map(|l| (l.at, l.deep)).max_by(deepest),
            }
            .map(found)
        })
    }
}
