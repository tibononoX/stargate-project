//! A world's first stages: its facts, its map; where its gate stands on it.
use std::sync::Arc;

use rules::environment::{Environment, seeded_planet};
use rules::system::{StarSystem, star_system};

use crate::given::World_;
use crate::map::crew::Crew;
use crate::map::lava::off_fires;
use crate::map::place::{Placed, Places, dangers_of, placed_environment};
use crate::map::{FACE, GlobeMap, MapPlan, gate_orbit, globe_plan};
use crate::numbers::{self, Whose};
use crate::tiles::finest::Underfoot;
use crate::tiles::{Lists, Planes, TileKey, TileNumbers, make};

/// What a seed is, before its planet has a map.
pub struct Facts {
    pub seed: u32,
    pub env: Environment,
    pub system: StarSystem,
}
impl Facts {
    pub fn new(seed: u32) -> Facts {
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        Facts { seed, env, system }
    }
}

/// Its planet's map, what it was made from, and what all its finer squares read.
pub struct Mapped {
    pub facts: Arc<Facts>,
    pub map: GlobeMap,
    pub plan: MapPlan,
    pub planes: Planes,
}
impl Mapped {
    pub fn new(facts: Arc<Facts>, crew: Crew<'_>) -> Mapped {
        Mapped::sized(facts, FACE, crew)
    }
    /// Of so many cells along a face's side.
    pub fn sized(facts: Arc<Facts>, size: usize, crew: Crew<'_>) -> Mapped {
        let f = &facts;
        let (map, plan) = globe_plan(&f.env, f.seed, &f.system.planet, f.system.star.age, size, &gate_orbit(&f.env, f.seed), crew.0);
        let planes = Planes::new(&map, &plan, crew);
        Mapped { facts, map, plan, planes }
    }
    /// Where its gate could stand.
    pub fn places(&self, crew: Crew<'_>) -> Places<'_> {
        let f = &self.facts;
        Places::new(&self.map, &f.env, f.system.planet.gravity, &dangers_of(&f.env, &f.system), crew)
    }
    /// Its gate's place drawn among them, its finest squares made meanwhile with it.
    pub fn gate(&self, places: &Places<'_>) -> (Gate, Vec<(TileKey, TileNumbers)>) {
        let mut under = Underfoot::new(&self.plan, &self.map, &self.planes);
        let place = places.draw(self.facts.seed, |d| off_fires(&self.map.fires, d, self.map.radius_km * 1000.0), Some(&mut under));
        (Gate { env: placed_environment(&self.facts.env, &place), place }, under.into_tiles())
    }
    /// What its rules are told of it.
    pub fn numbers(&self) -> World_ {
        let f = &self.facts;
        numbers::of(&Whose { seed: f.seed, env: &f.env, system: &f.system, body: &f.system.planet }, &self.map)
    }
    pub fn tile(&self, key: TileKey, lists: &mut Lists, out: &mut TileNumbers) {
        make(&self.plan, &self.map, &self.planes, key, lists, out);
    }
}
/// Where its gate stands, and its environment there.
pub struct Gate {
    pub place: Placed,
    pub env: Environment,
}
