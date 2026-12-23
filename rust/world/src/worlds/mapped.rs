//! A world's second stage: its map; where its gate stands on it.
use std::sync::Arc;

use base::bytemuck;
use rules::environment::Environment;

use super::facts::Facts;
use crate::given::World_;
use crate::map::crew::Crew;
use crate::map::lava::off_fires;
use crate::map::place::{Placed, Places, placed_environment};
use crate::map::{FACE, GlobeMap, MapPlan, globe_plan};
use crate::numbers::{self, Whose};
use crate::other_world::way_on_planet;
use crate::saved::Saved;
use crate::tiles::finest::Underfoot;
use crate::tiles::{Lists, Planes, TileKey, TileNumbers, make};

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
        let (map, plan) = globe_plan(&f.env, f.seed, &f.body, f.system.star.age, size, &f.orbit, crew.0);
        let planes = Planes::new(&map, &plan, crew);
        Mapped { facts, map, plan, planes }
    }
    /// Where its gate could stand.
    pub fn places(&self, crew: Crew<'_>) -> Places<'_> {
        let f = &self.facts;
        Places::new(&self.map, &f.env, f.body.gravity, &f.dangers(), crew)
    }
    /// Its gate's place drawn among them, its finest squares made meanwhile with it.
    pub fn stand(&self, places: &Places<'_>, at: Stand) -> (Gate, Vec<(TileKey, TileNumbers)>) {
        match at {
            Stand::Drawn => self.gate(places),
            Stand::Landing(at) => (self.landing(places, at), Vec::new()),
            Stand::At(up, facing) => (self.stated(places, up, facing), Vec::new()),
        }
    }
    pub fn gate(&self, places: &Places<'_>) -> (Gate, Vec<(TileKey, TileNumbers)>) {
        let mut under = Underfoot::new(&self.plan, &self.map, &self.planes, self.facts.ranges);
        let place = places.draw(self.facts.seed, |d| off_fires(&self.map.fires, d, self.map.radius_km * 1000.0), Some(&mut under));
        (Gate { env: placed_environment(&self.facts.env, &place), place }, under.into_tiles())
    }
    /// Its gate where it is said to stand (the way to it, how it faces, radians), whatever its ground.
    pub fn stated(&self, places: &Places<'_>, up: [f64; 3], facing: f64) -> Gate {
        let place = places.place_at(up, facing);
        Gate { env: placed_environment(&self.facts.env, &place), place }
    }
    /// The place one comes down at: its latitude and its longitude, degrees, whatever its ground.
    pub fn landing(&self, places: &Places<'_>, [latitude, longitude]: [f64; 2]) -> Gate {
        let place = places.place_at(way_on_planet(self.facts.seed, latitude, longitude), 0.0);
        Gate { env: placed_environment(&self.facts.env, &place), place }
    }
    /// Its grass's own kinds (none where nothing grows), as its block's grass rows are made from them (some milliseconds): what its far cards'
    /// pictures are painted by.
    pub fn grass(&self) -> Option<numbers::grass::WorldGrass> {
        let f = &self.facts;
        numbers::grass(&Whose { seed: f.seed, env: &f.env, system: &f.system, body: &f.body, saved: &f.saved }, &self.map)
    }
    /// Its own mushrooms (none where neither woods nor moist meadows are).
    pub fn mushrooms(&self) -> Vec<numbers::fungi::Mushroom> {
        let f = &self.facts;
        numbers::fungi::of_map(&self.map, &Whose { seed: f.seed, env: &f.env, system: &f.system, body: &f.body, saved: &f.saved })
    }
    /// Its own bushes (none where nothing grows).
    pub fn bushes(&self) -> Vec<numbers::bushes::Shrub> {
        let f = &self.facts;
        numbers::bushes::of_map(&self.map, &Whose { seed: f.seed, env: &f.env, system: &f.system, body: &f.body, saved: &f.saved })
    }
    /// Its own small plants, each with the things' kind it is (none where nothing grows).
    pub fn herbs(&self) -> Vec<(usize, numbers::herbs::Herb)> {
        let f = &self.facts;
        numbers::herbs::of_map(&self.map, &Whose { seed: f.seed, env: &f.env, system: &f.system, body: &f.body, saved: &f.saved })
    }
    /// Its own stones (its bedrock's, a river's, those of its ice, of its wind...).
    pub fn stones(&self) -> Vec<numbers::stones::Stone> {
        let f = &self.facts;
        numbers::stones::of_map(&self.map, &Whose { seed: f.seed, env: &f.env, system: &f.system, body: &f.body, saved: &f.saved })
    }
    /// What its rules are told of it.
    pub fn numbers(&self) -> World_ {
        let f = &self.facts;
        let mut n = numbers::of(&Whose { seed: f.seed, env: &f.env, system: &f.system, body: &f.body, saved: &f.saved }, &self.map);
        if !f.ranges {
            n.ranges_ = 0.0;
            n.glaciers_ = 0.0;
            n.shallows_ = 0.0;
            n.meres_ = 0.0;
            n.gullies_ = 0.0;
        }
        n
    }
    /// Its own trees: the species of each kind it grows (none where nothing grows).
    pub fn trees(&self) -> Option<numbers::trees::WorldTrees> {
        let f = &self.facts;
        numbers::trees(&Whose { seed: f.seed, env: &f.env, system: &f.system, body: &f.body, saved: &f.saved }, &self.map)
    }
    /// Whether all of it but its grass would be the same, were `saved` what the Ascended Editor saved: its trees and what climbs them, its cacti,
    /// its bamboo, its bushes, its small plants, its mushrooms, its stones. (Its grass a running copy makes again by itself: `desk::remade`.)
    pub fn grows_the_same(&self, saved: &Saved) -> bool {
        let f = &self.facts;
        let but = Saved { grass: f.saved.grass, ..saved.clone() };
        let [now, then] = [&*f.saved, &but].map(|saved| Whose { seed: f.seed, env: &f.env, system: &f.system, body: &f.body, saved });
        let (map, trees) = (&self.map, |w: &Whose<'_>| numbers::trees(w, &self.map).map(|t| (t.species, t.wholes, t.low)));
        trees(&now) == trees(&then)
            && numbers::bushes::of_map(map, &now) == numbers::bushes::of_map(map, &then)
            && numbers::herbs::of_map(map, &now) == numbers::herbs::of_map(map, &then)
            && numbers::fungi::of_map(map, &now) == numbers::fungi::of_map(map, &then)
            && numbers::stones::of_map(map, &now) == numbers::stones::of_map(map, &then)
            && bytemuck::bytes_of(&numbers::of(&now, map)) == bytemuck::bytes_of(&numbers::of(&then, map))
    }
    pub fn tile(&self, key: TileKey, lists: &mut Lists, out: &mut TileNumbers) {
        make(&self.plan, &self.map, &self.planes, key, lists, out, self.facts.ranges);
    }
    /// The same, made once for all who read it (`tiles::near`): what its trees and its things stand on, tile after tile.
    pub fn square(&self, key: TileKey, lists: &mut Lists) -> Arc<TileNumbers> {
        self.planes.near.square(key, |out| self.tile(key, lists, out))
    }
}
/// Where one stands on a world: where its seed draws its gate; where one comes down (latitude and longitude, degrees); or where its gate is said to be (the
/// way to it from its middle, how it faces, radians), as a comparison with today's game says where today's stood.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Stand {
    #[default]
    Drawn,
    Landing([f64; 2]),
    At([f64; 3], f64),
}
impl Stand {
    /// Where a gate is said to stand; nothing said: drawn.
    pub fn said(at: Option<([f64; 3], f64)>) -> Stand {
        at.map_or(Stand::Drawn, |(up, facing)| Stand::At(up, facing))
    }
}
/// Where its gate stands (on a world without one, where one comes down), and its environment there.
pub struct Gate {
    pub place: Placed,
    pub env: Environment,
}
