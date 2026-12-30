//! A placed world's weather: its clock, its wind, its systems made.
use super::systems::{Evened, Made, Tracks, WarmSea};
use super::{Clock, Sunned, Wind, wind_at};
use crate::map::climate::{Winds, jet_count, tropics_of};
use crate::map::ways::V3;
use crate::worlds::Placed;

impl Placed {
    /// Its year, as its weather reads it.
    pub fn clock(&self) -> Clock {
        Clock::new(&self.gate.env, self.mapped.facts.seed)
    }
    /// Its wind the way `d` (its map's frame), its sun leaning so far north (`Clock::lean`).
    pub fn wind(&self, d: V3, lean: f64) -> Wind {
        wind_at(&self.numbers, &self.mapped.plan.weather, d, lean)
    }
    /// Its weather's systems, and what they bring made even: on a thread, not in a frame.
    pub fn weather(&self) -> Made {
        let f = &self.mapped.facts;
        self.weather_of(self.mapped.map.radius_km, f.body.day_hours, f.env.atmosphere.pressure)
    }
    /// The same were it so large (km), did it turn in so many hours, its air so thick (the Earth's 1): for what is held to the Earth's figures.
    pub fn weather_of(&self, radius_km: f64, day: f64, air: f64) -> Made {
        let plan = &self.mapped.plan;
        let tropics = tropics_of(day, radius_km / 6371.0);
        let jets = if plan.sunward.is_some() { 0 } else { jet_count(tropics, day, radius_km / 6371.0) };
        let winds = Winds { tropics, jets, retrograde: plan.retrograde, sunward: plan.sunward };
        let tracks = Tracks::new(self.mapped.facts.seed, &plan.weather, self.clock(), winds, (radius_km, day, air));
        let sea = WarmSea::of(&plan.weather, &tracks);
        let mut made = Made { tracks, sea, evened: Evened::default(), sun: None };
        made.evened = Evened::of(&self.numbers, &plan.weather, &made);
        made.sun = if plan.sunward.is_some() { None } else { Sunned::of(self) };
        made
    }
}
