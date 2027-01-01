//! A world's second stage: its map; where its gate stands on it.
use std::sync::Arc;

use rules::environment::{Environment, rock_of};

use super::facts::Facts;
use super::ground::Ground;
use super::trodden::Trodden;
use crate::given::World_;
use crate::map::crew::Crew;
use crate::map::own::Carved;
use crate::map::place::{Placed, Places, placed_environment};
use crate::map::{FACE, GlobeMap, MapPlan, globe_plan};
use crate::numbers::{self, Whose};
use crate::other_world::way_on_planet;
use crate::tiles::near::Spare;
use crate::tiles::{Lists, Planes, TileKey, TileNumbers, make};

/// So many readers of a map's ground are kept for whoever asks next: 8 MB each, as many as work at once while one plays.
const READERS: usize = 6;
/// Its planet's map, what it was made from, and what all its finer squares read.
pub struct Mapped {
    pub facts: Arc<Facts>,
    pub map: GlobeMap,
    pub plan: MapPlan,
    pub planes: Planes,
    /// Those who read its ground (`reads`), while nobody does.
    readers: Spare<Ground>,
    /// The frame's own (`frame_reads`).
    frames: Spare<Ground>,
}
impl Mapped {
    /// What its ground is painted of: its stone (rules' `Rock`, in its order: `u_paint_rock`); whether things grow on it, 1 or 0 (`u_paint_life`).
    pub fn stuff(&self) -> (i32, f32) {
        (rock_of(&self.facts.env, self.facts.seed) as i32, f32::from(u8::from(self.map.kit.no_plants < 0.5)))
    }
    pub fn new(facts: Arc<Facts>, crew: Crew<'_>) -> Mapped {
        Mapped::sized(facts, FACE, crew)
    }
    /// Of so many cells along a face's side.
    pub fn sized(facts: Arc<Facts>, size: usize, crew: Crew<'_>) -> Mapped {
        let f = &facts;
        let (map, plan) = globe_plan(&f.env, f.seed, &f.body, f.system.star.age, size, &f.orbit, crew.0);
        let planes = Planes::new(&map, &plan, crew);
        Mapped { facts, map, plan, planes, readers: Spare::default(), frames: Spare::default() }
    }
    /// A reader of its ground, for as long as `f` lasts: none kept but by the map, so they go with it.
    pub(super) fn reads<T>(&self, f: impl FnOnce(&mut Ground) -> T) -> T {
        self.readers.lent((READERS, |_| true), || Ground::new(self.map.size), f)
    }
    /// The same for the frame, one thread: one of its own, or with all of them at work for jobs it would have another made, 8 MB, in the middle of a frame.
    pub(super) fn frame_reads<T>(&self, f: impl FnOnce(&mut Ground) -> T) -> T {
        self.frames.lent((1, |_| true), || Ground::new(self.map.size), f)
    }
    /// How its land is carved: none of it where it is held to today's.
    pub fn carved(&self) -> Carved {
        Carved::of(&self.map, self.facts.ranges, self.facts.seed)
    }
    /// Where its gate could stand.
    pub fn places(&self, crew: Crew<'_>) -> Places<'_> {
        let f = &self.facts;
        Places::new(&self.map, &f.env, f.body.gravity, &f.dangers(), self.carved(), crew)
    }
    /// Its gate's place drawn among them, its finest squares made meanwhile with it.
    pub fn gate(self: &Arc<Self>, places: &Places<'_>) -> (Gate, Vec<(TileKey, TileNumbers)>) {
        let drawn = Trodden::drawn(self, places, true, Crew(None));
        (drawn.gate, drawn.first)
    }
    /// Its gate where it is said to stand (the way to it, how it faces, radians), whatever its ground.
    pub fn stated(&self, places: &Places<'_>, up: [f64; 3], facing: f64) -> Gate {
        let place = places.place_at(up, facing);
        Gate { env: placed_environment(&self.facts.env, &place), place, glade: 0.0 }
    }
    /// The place one comes down at: its latitude and its longitude, degrees, whatever its ground.
    pub fn landing(&self, places: &Places<'_>, [latitude, longitude]: [f64; 2]) -> Gate {
        let place = places.place_at(way_on_planet(self.facts.seed, latitude, longitude), 0.0);
        Gate { env: placed_environment(&self.facts.env, &place), place, glade: 0.0 }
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
    /// What is left on its ground: stumps and driftwood of its own trees, uprooted mounds, its termites' (none where nothing grows).
    pub fn remains(&self) -> Vec<(usize, numbers::remains::Remains)> {
        let f = &self.facts;
        numbers::remains::of_map(&self.map, &Whose { seed: f.seed, env: &f.env, system: &f.system, body: &f.body, saved: &f.saved }, self.trees().as_ref(), self.grass().as_ref())
    }
    /// What of what grows on it glows by night (none on most worlds).
    pub fn glows(&self) -> Option<numbers::glows::Glows> {
        let f = &self.facts;
        numbers::glows::Glows::of(&self.map, f.seed, (f.env.day.minutes, f.env.day.locked.is_some(), rules::environment::ALIEN_BIOMES.contains(&f.env.biome)))
    }
    /// The patches of what creeps over its woods' ground (none where nothing does).
    pub fn creepers(&self) -> Option<forms::climbers::creep::patch::Patch> {
        numbers::creeping::patches(self.facts.seed, self.trees().as_ref())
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
        self.plan.weather.belts.give(&mut n);
        if !f.ranges {
            n.ranges_ = 0.0;
            n.glaciers_ = 0.0;
            n.shallows_ = 0.0;
            n.meres_ = 0.0;
            n.gullies_ = 0.0;
            n.spurs_ = 0.0;
            n.ownForms_ = 0.0;
        }
        n
    }
    /// Its own trees: the species of each kind it grows (none where nothing grows).
    pub fn trees(&self) -> Option<numbers::trees::WorldTrees> {
        let f = &self.facts;
        numbers::trees(&Whose { seed: f.seed, env: &f.env, system: &f.system, body: &f.body, saved: &f.saved }, &self.map)
    }
    /// What all that grows and lies on it is called (some milliseconds: on a job).
    pub fn names(&self) -> numbers::names::Names {
        let f = &self.facts;
        numbers::names::names_of(&self.map, &Whose { seed: f.seed, env: &f.env, system: &f.system, body: &f.body, saved: &f.saved })
    }
    pub fn tile(&self, key: TileKey, lists: &mut Lists, out: &mut TileNumbers) {
        make(&self.plan, &self.map, &self.planes, key, lists, out, self.facts.ranges);
    }
    /// The same, made once for all who read it (`tiles::near`): what its trees and its things stand on, tile after tile.
    pub fn square(&self, key: TileKey) -> Arc<TileNumbers> {
        self.planes.near.square(key, |out| self.tile_into(key, out))
    }
    /// A tile, in lists lent for as long as it is made.
    pub(super) fn tile_into(&self, key: TileKey, out: &mut TileNumbers) {
        self.planes.near.lent(|lists| self.tile(key, lists, out));
    }
}
/// Where one stands on a world: where its seed draws its gate; where one comes down (latitude and longitude, degrees); or where its gate is said to be (the
/// way to it from its middle, how it faces, radians), as a comparison with today's game says where today's stood.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum Stand {
    #[default]
    Drawn,
    /// The same, but facing as its seed drew it, turned to nothing: what turning it is held against (`examples/gates`).
    Unturned,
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
    /// How long the glade before it is, m (`crate::glade`); 0: none.
    pub glade: f64,
}
