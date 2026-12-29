//! Where a world's sun stands at an hour of its weather: what the day's own clouds and the cool of its nights go by.
use rules::ephemeris::EARTH_PACE;
use rules::heavens::{Heavens, SkySystem};

use crate::map::ways::V3;
use crate::patch::{on_map, to_map};
use crate::sky::seated;
use crate::worlds::Placed;

/// A world's sun over its map: its system as its own sky has it, from its gate, and how that lies on the map.
#[derive(Clone, Debug)]
pub struct Sunned {
    system: SkySystem,
    /// Its latitude, how its view is turned, its longitude (`SkySystem::at`).
    from: [f64; 3],
    turn: [f64; 9],
    /// How long its day is as its sky has it, h (its winds go by its body's own, `Tracks::day`, which is not always the same).
    pub day: f64,
}
impl Sunned {
    /// None: its system cannot say where it is.
    pub fn of(p: &Placed) -> Option<Sunned> {
        let (system, from) = seated(p)?;
        Some(Sunned { system, from, turn: to_map(&p.gate.place), day: p.gate.env.day.minutes * EARTH_PACE / 60.0 })
    }
    /// The way to it in its map's frame, so many hours since the epoch (`Hours::told`).
    pub fn way(&self, hours: f64) -> V3 {
        let mut sky = Heavens::default();
        let [latitude, facing, longitude] = self.from;
        self.system.at(hours * 3_600_000.0 / EARTH_PACE, latitude, facing, longitude, &mut sky);
        on_map(&self.turn, sky.sun)
    }
}
