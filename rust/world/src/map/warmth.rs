use rules::calendar::year_of;
use rules::environment::{Environment, gate_temperature, surface_temperature};

use super::climate::{Locked, SWINGS, Zonal, day_side, latitude_of, sunward_of, swings_in};
use super::making::World;
use super::stands::summer_over;
use super::ways::{Grid, V3};

/// Its year's mean warmth at its sea by latitude, or by how high its sun stands where that never moves: worked out, then kept every tenth of a degree.
pub struct Warmths {
    /// The way to its sun, on a world with one face for ever to it.
    pub sunward: Option<V3>,
    by: By,
    /// Its axis's tilt, degrees; how much of Earth's seasons its land has for its year's length; its mean, °C.
    pub tilt: f64,
    seasons: f64,
    pub mean: f64,
    /// Each cell's latitude, degrees.
    pub lats: Vec<f64>,
    /// Its year and its warmest season at its sea, °C, every tenth of a degree from the south pole.
    pub years: Vec<f32>,
    pub summers: Vec<f32>,
}
enum By {
    Turning(Zonal, Box<Environment>),
    Locked(Locked),
}
impl Warmths {
    /// `sea`: which cells its sea covers; `share`: how much of it all.
    pub fn new(w: &World<'_>, grid: &Grid, sea: impl Fn(usize) -> bool, share: f64) -> Warmths {
        let (env, body) = (w.env, w.body);
        let (tilt, mean) = (year_of(env, w.seed).tilt, surface_temperature(env));
        let sunward = env.day.locked.map(|_| sunward_of(w.seed));
        let by = if let Some(s) = sunward {
            By::Locked(Locked::new(mean, env.atmosphere.pressure / body.gravity, day_side(grid, sea, s).0))
        } else {
            let (zonal, upright) = turning(env, (tilt, mean), (body.day_hours, share), w.orbit.round.0, w.kit.water);
            By::Turning(zonal, upright)
        };
        let seasons = if sunward.is_some() { 0.0 } else { swings_in(2.0 * SWINGS.coast, w.orbit.year_days).0 / (2.0 * SWINGS.coast) };
        let lats = grid.ways.iter().map(|d| latitude_of(*d, sunward)).collect();
        let mut out = Warmths { sunward, by, tilt, seasons, mean, lats, years: Vec::new(), summers: Vec::new() };
        let table = |of: &dyn Fn(f64) -> f64| (0..1801).map(|k| of(-90.0 + f64::from(k) / 10.0) as f32).collect();
        (out.years, out.summers) = (table(&|lat| out.at(lat)), table(&|lat| out.summer_at(lat)));
        out
    }
    pub fn at(&self, lat: f64) -> f64 {
        match &self.by {
            By::Turning(zonal, env) => zonal.at(by_air(env, self.tilt, lat)),
            By::Locked(locked) => locked.at(lat),
        }
    }
    pub fn summer_at(&self, lat: f64) -> f64 {
        self.at(lat) + summer_over(lat, self.seasons)
    }
    /// A cell's year and its warmest season at its sea, off their tables.
    pub fn year(&self, c: usize) -> f64 {
        f64::from(self.years[self.row(c)])
    }
    pub fn summer(&self, c: usize) -> f64 {
        f64::from(self.summers[self.row(c)])
    }
    fn row(&self, c: usize) -> usize {
        base::sums::round((self.lats[c] + 90.0) * 10.0) as usize
    }
    /// How far into its cold a cell is, degrees: its latitude, either way; on a world locked to its sun, how far past its noon.
    pub fn cold(&self, c: usize) -> f64 {
        if self.sunward.is_some() { 90.0 - self.lats[c] } else { self.lats[c].abs() }
    }
}
/// A world that turns: its year's warmth by latitude from what its air makes it, its spin and its sea.
fn turning(env: &Environment, (tilt, mean): (f64, f64), (day_hours, share): (f64, f64), e: f64, water: bool) -> (Zonal, Box<Environment>) {
    let mut upright = Box::new(env.clone());
    upright.day.locked = None;
    let apart = by_air(&upright, tilt, 0.0) - by_air(&upright, tilt, 90.0);
    (Zonal::new(mean, apart, day_hours, share, e, water), upright)
}
/// A turning world's year's warmth at its sea by latitude, °C, every tenth of a degree from the south pole, as its map has it: for a land given whole (the
/// Earth's check), with its spin, hours, its share of sea, its orbit's eccentricity, whether it has water.
pub fn years_by_latitude(env: &Environment, seed: u32, (day_hours, share): (f64, f64), e: f64, water: bool) -> Vec<f32> {
    let (tilt, mean) = (year_of(env, seed).tilt, surface_temperature(env));
    let (zonal, upright) = turning(env, (tilt, mean), (day_hours, share), e, water);
    (0..1801).map(|k| zonal.at(by_air(&upright, tilt, -90.0 + f64::from(k) / 10.0)) as f32).collect()
}
/// What its air alone makes a latitude, °C.
fn by_air(env: &Environment, tilt: f64, latitude: f64) -> f64 {
    let mut there = env.clone();
    there.day.latitude = latitude;
    gate_temperature(&there, Some(tilt))
}
