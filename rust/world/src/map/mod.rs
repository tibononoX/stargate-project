//! A planet's map and what it was made from, for its finer levels: worked out once from its world's own data.
pub mod belts;
pub mod climate;
pub mod coasts;
pub mod covers;
pub mod craters;
pub mod crew;
mod currents;
mod edges;
pub mod fire;
pub mod graded;
pub mod grain;
pub mod kit;
mod land;
pub mod lattices;
pub mod lava;
mod making;
pub mod map_craters;
pub mod marks;
pub mod own;
pub mod place;
pub mod plates;
pub mod rock;
pub mod rolling;
mod sea;
pub mod shapes;
pub mod stands;
pub mod valleys;
pub mod volcanoes;
mod warmth;
pub mod water;
pub mod ways;
mod wet;
mod year;

use base::sums;
use rules::history::History;
use serde::Serialize;

use craters::CraterWorld;
use fire::LiveFire;
use kit::KitNumbers;
use lattices::{PlaceFacts, Places, SmallFacts};
pub use making::{MapOrbit, Stages, gate_orbit, gate_orbit_as_today, globe_plan, globe_steps};
use marks::Marks;
use plates::{Finer, Ground};
use shapes::Shapes;
use stands::Standing;
use valleys::Valleys;
use volcanoes::Volcano;
pub use warmth::years_by_latitude;
use water::Water;
use ways::{V3, cell_of, map_at, noise3};
pub use wet::{DRY, LOESS_SHOWS, SEA_OVER, WET};
pub use year::{Climate, ClimateFacts, climate_of, ground_of};

/// Cells along a face's side (some 120 km apart on the trial's world).
pub const FACE: usize = 96;

/// A planet's map, four numbers a cell in each list: `cells`, its height over the sea (m), its year's warmth (°C), its rain (m a year), how mountainous it is;
/// `water`, its standing water's depth, its salt, its flow, whether it reaches no sea; `wet`, its water as it is drawn (`WET`); `climate`, how much warmer its
/// warmest moment is, its rain's season, its driest moment, its belts' rain.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct GlobeMap {
    pub size: usize,
    pub cells: Vec<f32>,
    pub land: rules::geology::GlobeLand,
    pub radius_km: f64,
    pub history: History,
    pub water: Vec<f32>,
    pub wet: Vec<f32>,
    pub climate: Vec<f32>,
    /// The way to its sun, for a world with one face for ever to it.
    pub sunward: Option<V3>,
    pub kit: KitNumbers,
    pub craters: CraterWorld,
    pub fires: Vec<LiveFire>,
}

/// What a world's map is made from, for the whole of it: any place's own numbers come from it alone, at any level of detail.
#[derive(Clone, Debug, Serialize)]
#[serde(rename_all = "camelCase")]
pub struct MapPlan {
    #[serde(flatten)]
    pub ground: Ground,
    pub volcanoes: Vec<Volcano>,
    pub craters: Vec<Volcano>,
    /// Where each cell may hold small volcanoes (`VENTS`, `DEEP`).
    pub volcanic: Vec<u8>,
    pub seed: u32,
    /// Its inner heat, the Earth's 1.
    pub heat: f64,
    pub gravity: f64,
    /// The sea its land was worn down to, in its plates' heights, m; and its sea against that now.
    pub level: f64,
    #[serde(flatten)]
    pub standing: Standing,
    /// Its coasts and its sea's floor, four a cell (`stands::Shelf`); how high each cell stands over its own shore, m.
    pub shelves: Vec<f32>,
    pub shore: Vec<f32>,
    pub tropics: f64,
    pub jets: usize,
    pub retrograde: bool,
    /// The rain its belts bring each cell before its land changes it, m a year.
    pub base_rain: Vec<f32>,
    /// Its warmest season at its sea, °C, every tenth of a degree of latitude from the south pole.
    pub summers: Vec<f32>,
    pub sunward: Option<V3>,
    pub history: History,
    pub water: Water,
    pub valleys: Valleys,
    pub shapes: Shapes,
    /// Which way its mountains lie, a cell.
    #[serde(skip)]
    pub grain: Vec<grain::Across>,
    /// Each cell's ground once its rivers' rock settled, m over the sea, and 1 where it was raised.
    pub settled: Vec<f32>,
    pub raised: Vec<f32>,
    /// How far its land came down to its great rivers, m (`graded`).
    #[serde(skip)]
    pub lowered: Vec<f32>,
    /// Its water's surface, its salt, and 1 where a lake's water stands.
    pub surface: Vec<f32>,
    pub salt: Vec<f32>,
    pub lakes: Vec<f32>,
    pub marks: Marks,
    /// Four a cell: its benches (how much, from which level, to which, one every so many m); its loess (m), its inselbergs, its scablands (how much), how high
    /// its continents' insides stand (m).
    pub benches: Vec<f32>,
    pub mantle: Vec<f32>,
    /// What its weather reads of its climate.
    #[serde(skip)]
    pub weather: crate::weather::Table,
}
/// What a cell may hold of the small volcanoes: an arc's or a rift's, a seamount.
pub const VENTS: u8 = 1;
pub const DEEP: u8 = 2;

/// How fast rock wears where water runs, mm a year, by how mountainous and how young.
pub fn wear_of(mountains: f64, young: bool) -> f64 {
    0.02 + mountains * (if young { 1.5 } else { 0.15 })
}
/// The side of a map of so many cells.
pub fn side_of(cells: usize) -> usize {
    sums::round(sums::sqrt((cells / 6) as f64)) as usize
}

impl Places for MapPlan {
    fn maybe(&self, d: V3) -> u8 {
        self.volcanic[cell_of(d, side_of(self.volcanic.len()))]
    }
    fn noise(&self, d: V3, km: f64, salt: i32) -> f64 {
        let k = self.ground.radius_km / km;
        noise3(d[0] * k + 3.1, d[1] * k + 7.7, d[2] * k + 1.9, salt)
    }
    fn place_at(&self, d: V3) -> PlaceFacts {
        let g = &self.ground;
        let round = (!g.plates.is_empty()).then(|| g.round(g.swerved(d, 0)));
        let deep = f64::from(map_at(&self.shelves, side_of(self.shelves.len() / 4), d)[3]);
        let shape = g.shape(d, round.as_ref(), deep, &Finer::default());
        let s = &self.standing;
        // (Its floor as deep as its water fills it: far from any coast, where its seamounts stand.)
        let below = s.scale * (self.level + s.up - shape.raw) - s.down;
        PlaceFacts { meet: shape.meet as u8, edge: round.map_or(0.0, |r| g.edge(&r)), push: shape.push, crust: shape.crust, below }
    }
}
/// What its small volcanoes need of its map.
pub fn small_facts(plan: &MapPlan) -> SmallFacts<'_, MapPlan> {
    let g = &plan.ground;
    SmallFacts { seed: plan.seed, radius_km: g.radius_km, regime: g.land.regime, heat: plan.heat, gravity: plan.gravity, places: plan }
}
