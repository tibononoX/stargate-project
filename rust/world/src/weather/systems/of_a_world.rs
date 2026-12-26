//! A placed world's weather, made.
use super::{Made, Tracks, WarmSea};
use crate::map::climate::{Winds, jet_count, tropics_of};
use crate::worlds::Placed;

impl Placed {
    /// Its weather's systems, made (some milliseconds): for the tools; the game does not have them yet (docs/rust-weather-plan/12, weather 4).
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
        let tracks = Tracks::new(self.mapped.facts.seed, &plan.weather, self.clock, winds, (radius_km, day, air));
        let sea = WarmSea::of(&plan.weather, &tracks);
        Made { tracks, sea }
    }
}
