//! A world with its gate placed: the last of its stages.
use std::sync::{Arc, OnceLock};

use base::bytemuck;
use base::num::V4;

use super::ground::Ground;
use super::mapped::{Gate, Mapped, Stand};
use super::trodden::Trodden;
use crate::given::World_;
use crate::kept::Kept;
use crate::map::crew::Crew;
use crate::map::ways::{V3, aside, map_at};
use crate::patch::trees::{Lattice, tile_at};
use crate::patch::{Globe, to_map};
use crate::tiles::{Lists, TileKey, TileNumbers};
use crate::map::climate::{Winds, jet_count, tropics_of};
use crate::weather::systems::{Made, Tracks, WarmSea};
use crate::weather::{Clock, Wind, wind_at};

/// Its gate placed: all that its rules are given of it, which never changes.
pub struct Placed {
    pub mapped: Arc<Mapped>,
    pub gate: Gate,
    pub globe: Globe,
    pub numbers: World_,
    pub lattice: Lattice,
    /// Its year, as its weather reads it.
    pub clock: Clock,
    pub(super) cells: Vec<V4<f32>>,
    pub(super) climate: Vec<V4<f32>>,
    /// The finest squares its gate's own ground is read from.
    pub around: Vec<TileKey>,
    /// Those made to place it, till they are taken.
    pub(super) first: Vec<(TileKey, TileNumbers)>,
    /// Where what stands on it is kept (`crate::kept`), told as it is placed, if at all.
    pub kept: OnceLock<Kept>,
}
impl Placed {
    /// Its gate drawn where one can stand; or where `at` says.
    pub fn new(mapped: Arc<Mapped>, at: Stand, crew: Crew<'_>) -> Placed {
        let m = &*mapped;
        let places = m.places(crew);
        let mut p = match at {
            Stand::Drawn => Trodden::drawn(&mapped, &places),
            Stand::Landing(at) => Placed::standing(mapped.clone(), m.landing(&places, at)),
            Stand::At(up, facing) => Placed::standing(mapped.clone(), m.stated(&places, up, facing)),
        };
        drop(places);
        p.lattice.reads(tile_at(p.lattice, p.globe.to_map(UP)).0, &mut p.around);
        let mut lists = Lists::default();
        for key in &p.around {
            if !p.first.iter().any(|t| t.0 == *key) {
                let mut tile = TileNumbers::default();
                m.tile(*key, &mut lists, &mut tile);
                p.first.push((*key, tile));
            }
        }
        // Its sea as far under the gate as the gate's own ground is over it: the gate stands where its land is, nothing made for it.
        let mut ground = Ground::new(p.mapped.map.size);
        if ground.hold(&p, UP, |k| p.first.iter().find(|t| t.0 == k).map(|t| &t.1)) {
            p.globe.land[0] = -ground.bed(&p, UP);
        }
        p
    }
    /// The same before its squares are made and its sea is told: its gate there.
    pub(super) fn standing(mapped: Arc<Mapped>, gate: Gate) -> Placed {
        let m = &*mapped;
        let fours = |v: &[f32]| bytemuck::cast_slice(v).to_vec();
        let (cells, climate) = (fours(&m.map.cells), fours(&m.map.climate));
        let globe = Globe::new(&m.map, to_map(&gate.place), 0.0, m.carved());
        let (numbers, lattice) = (m.numbers(), Lattice::new(globe.radius));
        let clock = Clock::new(&gate.env, m.facts.seed);
        Placed { gate, globe, numbers, lattice, clock, cells, climate, around: Vec::new(), first: Vec::new(), kept: OnceLock::new(), mapped }
    }
}
impl Placed {
    /// Its wind the way `d` (its map's frame), its sun leaning so far north (`Clock::lean`).
    pub fn wind(&self, d: V3, lean: f64) -> Wind {
        wind_at(&self.numbers, &self.mapped.plan.weather, d, lean)
    }
    /// Its weather's systems, made (some milliseconds): for the tools; the game does not have them yet (docs/rust-weather-plan/12, weather 4).
    pub fn weather(&self) -> Made {
        let f = &self.mapped.facts;
        self.weather_of(self.mapped.map.radius_km, f.body.day_hours, f.env.atmosphere.pressure)
    }
    /// The same were it so large (km), did it turn in so many hours, its air so thick (the Earth's 1): for what is held to the Earth's figures.
    pub fn weather_of(&self, radius_km: f64, day: f64, air: f64) -> Made {
        let (f, m) = (&self.mapped.facts, &self.mapped);
        let tropics = tropics_of(day, radius_km / 6371.0);
        let sunward = m.plan.sunward;
        let jets = if sunward.is_some() { 0 } else { jet_count(tropics, day, radius_km / 6371.0) };
        let winds = Winds { tropics, jets, retrograde: m.plan.retrograde, sunward };
        let table = &m.plan.weather;
        let tracks = Tracks::new(f.seed, table, self.clock, winds, (radius_km, day, air));
        let sea = WarmSea::of(table, &tracks);
        Made { tracks, sea }
    }
    /// Its gate elsewhere.
    pub(super) fn stands(&mut self, gate: Gate) {
        self.globe = Globe::new(&self.mapped.map, to_map(&gate.place), 0.0, self.mapped.carved());
        self.gate = gate;
    }
    /// What lays its ground on its ball in the star map (today's groundFrame.ts): its prime meridian (the gate's), its east and its north
    /// (`gate_basis`) on its map's frame, by columns.
    pub fn ground_frame(&self) -> [f64; 9] {
        let g = &self.gate.place;
        let b = rules::heavens::gate_basis(g.latitude, g.facing).map(|v| self.globe.to_map(v));
        core::array::from_fn(|k| b[k / 3][k % 3])
    }
    /// A height over its sea near the ground's the way d, m: its whole map's.
    pub fn high(&self, d: V3) -> f64 {
        let m = &self.mapped.map;
        f64::from(map_at(&m.cells, m.size, aside(self.globe.to_map(d), m.radius_km))[0])
    }
    /// Its year's warmth there, °C, so high over its sea, m: its whole map's, colder with its height as its air is.
    pub fn warmth(&self, d: V3, high: f64) -> f64 {
        let m = &self.mapped.map;
        let at = map_at(&m.cells, m.size, aside(self.globe.to_map(d), m.radius_km));
        f64::from(at[1]) - m.land.lapse * (high - f64::from(at[0]).max(0.0)) / 1000.0
    }
}
const UP: V3 = [0.0, 1.0, 0.0];
