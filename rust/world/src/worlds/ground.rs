//! The ground of a world under whoever asks.
use base::bytemuck;
use base::num::V2;

use super::Placed;
use crate::given::{Frame, Lattices};
use crate::ground::one::State;
use crate::map::ways::{V3, aside, map_at};
use crate::patch::held::Reader;
use crate::patch::trees::{Tile, give, tile_at};
use crate::tiles::{TileKey, TileNumbers};

/// One who reads a world's ground near a place, alone: its own copy of the squares there, its tile's numbers kept while it stays on it.
pub struct Ground {
    reader: Reader,
    keys: Vec<TileKey>,
    frame: Box<Frame>,
    lattices: Lattices,
    at: Option<Tile>,
}
/// The ground at a place: `world/rules/ground.wgsl` says what each is; its height and its water's top are over the gate's ground, m.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Here {
    pub bed: f64,
    /// How deep its water is; under 0, how far under the ground; its salt, its gravel; whether it is the sea's.
    pub water: f64,
    pub salt: f32,
    pub gravel: f32,
    pub sea: bool,
    pub summer: f32,
    pub rain: f32,
    pub half: f32,
    /// The cover that has the most of it; how it slopes, rise over run.
    pub cover: usize,
    pub slope: f32,
}
impl Ground {
    /// For maps of so many cells along a face's side.
    pub fn new(size: usize) -> Ground {
        Ground { reader: Reader::new(size), keys: Vec::with_capacity(8), frame: Box::new(bytemuck::Zeroable::zeroed()), lattices: bytemuck::Zeroable::zeroed(), at: None }
    }
    /// Another world's is to be read: what it holds is forgotten.
    pub fn clear(&mut self) {
        self.reader.clear();
        self.at = None;
    }
    /// The squares round the way d (the gate's frame) held, from where they are kept. False: one is not there yet.
    pub fn hold<'a>(&mut self, p: &Placed, d: V3, of: impl Fn(TileKey) -> Option<&'a TileNumbers>) -> bool {
        let (tile, _) = tile_at(p.lattice, p.globe.to_map(d));
        if self.at == Some(tile) {
            return true;
        }
        p.lattice.reads(tile, &mut self.keys);
        if !self.reader.hold(&self.keys, of) {
            self.at = None;
            return false;
        }
        let way = aside(p.globe.to_map(d), p.globe.radius / 1000.0);
        let high = f64::from(map_at(&p.mapped.map.cells, p.mapped.map.size, way)[0]);
        p.globe.give(&mut self.frame);
        give(&p.globe, tile, 0, high, &mut self.frame, &mut self.lattices);
        self.at = Some(tile);
        true
    }
    fn state<'s>(&'s self, p: &'s Placed) -> State<'s> {
        let r = &self.reader;
        State::new(&self.frame, &p.numbers, &self.lattices, &r.map, &p.cells, &p.climate, &r.tiles, &r.places)
    }
    /// Where the way d is on the tile held, in cells from its middle; how high its level is over the gate's ground, m.
    fn on(&self, p: &Placed, d: V3) -> (V2<f32>, f64) {
        let e = self.at.map_or([0.0; 2], |t| p.lattice.on(t, p.globe.to_map(d)));
        (V2::new(e[0] as f32, e[1] as f32), f64::from(self.frame.u_high) + p.globe.land[0])
    }
    /// The ground's height alone there, m over the gate's; its squares held (`hold`).
    pub fn bed(&self, p: &Placed, d: V3) -> f64 {
        let (e, level) = self.on(p, d);
        f64::from(self.state(p).bedAt(e)) + level
    }
    pub fn here(&self, p: &Placed, d: V3) -> Here {
        let (e, level) = self.on(p, d);
        let mut s = self.state(p);
        s.groundHere(e);
        let g = s.ground_;
        Here {
            bed: f64::from(g.bed.x) + level,
            water: f64::from(g.bed.y),
            salt: g.bed.z,
            gravel: g.bed.w,
            sea: g.cover.w > 0.5,
            summer: g.climate.x,
            rain: g.climate.y,
            half: g.climate.z,
            cover: g.cover.x as usize,
            slope: g.cover.z,
        }
    }
}
