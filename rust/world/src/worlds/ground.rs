//! The ground of a world under whoever asks.
use std::sync::Arc;

use base::bytemuck;
use base::num::V2;

use super::Placed;
use crate::given::{Frame, Lattices};
use crate::ground::one::State;
use crate::map::ways::V3;
use crate::numbers::covers::{COVERS, Cover};
use crate::other_world::Which;
use crate::patch::held::Reader;
use crate::patch::stand::Read;
use crate::patch::trees::{Tile, give, tile_at};
use crate::tiles::{Lists, TileKey, TileNumbers};

/// One who reads a world's ground near a place, alone: its own copy of the squares there, its tile's numbers kept while it stays on it.
pub struct Ground {
    reader: Reader,
    keys: Vec<TileKey>,
    frame: Box<Frame>,
    lattices: Lattices,
    /// Of which world, which tile.
    at: Option<(Which, Tile)>,
    of: Option<Which>,
}
/// The squares a reader on a job's thread asks for itself (`Ground::hold_own`): those of the tile it read last.
#[derive(Default)]
pub struct Own {
    lists: Lists,
    read: Vec<(TileKey, Arc<TileNumbers>)>,
}
/// The ground at a place: `world/rules/ground.wgsl` says what each is; its height and its water's top are over the gate's ground, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Here {
    pub bed: f64,
    /// How deep its water is; under 0, how far under the ground; its salt, its gravel; whether it is the sea's.
    pub water: f64,
    pub salt: f32,
    pub gravel: f32,
    pub sea: bool,
    pub summer: f32,
    pub rain: f32,
    /// Half its year's swing, °C.
    pub half: f32,
    /// How far north on the map, its latitude's sine (`sky::light::north_of`: how much of the north's season it has).
    pub north: f32,
    /// What its rain's season adds to its dry edge.
    pub term: f32,
    /// The cover that has the most of it; how it slopes, rise over run.
    pub cover: Cover,
    pub slope: f32,
    /// How stony its slope is, 0 to 1 (`world/rules/soils.wgsl`).
    pub stony: f32,
    /// Whether a hard layer's cliff stands there, and what fell from one lies there, 0 to 1 (`world/rules/ledges.wgsl`).
    pub cliff: f32,
    pub scree: f32,
    /// The river nearest it, where its map's finest squares know of one (some 2 km off at least); none on a world without water.
    pub river: Option<River>,
}
/// What is so far under an ice's top, m, is under it: it holds that up no more.
const UNDER: f64 = 0.6;
/// A river as a place knows it: how far off the middle of its water is, and half as wide as it runs, m.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct River {
    pub off: f32,
    pub half: f32,
}
impl River {
    /// One of a place's two as its rules keep them (`world/rules/made/rivers.wgsl` `slotPacked`); none where there is none.
    fn kept(slot: u32) -> Option<River> {
        let off = slot & 2047;
        let half = 0.25 * (((slot >> 11) & 63) as f32 * 0.138_087_54).exp();
        (off != 0).then(|| River { off: (((off as f32 - 1024.0) * 0.008_785_139).sinh() * half).abs(), half })
    }
    /// How far off its water's edge is, m: 0 in it.
    pub fn away(&self) -> f32 {
        (self.off - self.half).max(0.0)
    }
    /// What it carries, m³/s, by how wide it runs (`map::valleys::width_of`).
    pub fn flow(&self) -> f32 {
        (2.0 * self.half / 7.2).powi(2)
    }
}
/// A place's covers, as the grass on it reads them: each one's share; the only one where there is but one (-1: none); how far north it is (1 the
/// north's seasons, 0 the south's); how many of its woods' trees are left.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Covered {
    pub shares: [f32; 32],
    pub only: i32,
    pub north: f32,
    pub thin: f32,
}
impl Ground {
    /// For maps of so many cells along a face's side.
    pub fn new(size: usize) -> Ground {
        Ground { reader: Reader::new(size), keys: Vec::with_capacity(8), frame: Box::new(bytemuck::Zeroable::zeroed()), lattices: bytemuck::Zeroable::zeroed(), at: None, of: None }
    }
    /// The squares round the way d (the gate's frame) held, from where they are kept; another world's forgotten. False: one is not there yet, and nothing is to be
    /// read there till it is.
    pub fn hold<'a>(&mut self, p: &Placed, d: V3, of: impl Fn(TileKey) -> Option<&'a TileNumbers>) -> bool {
        let (tile, _) = tile_at(p.lattice, p.globe.to_map(d));
        let which = p.mapped.facts.which;
        if self.at == Some((which, tile)) {
            return true;
        }
        self.fresh(p);
        p.lattice.reads(tile, &mut self.keys);
        if !self.reader.hold(&self.keys, of) {
            self.at = None;
            return false;
        }
        let high = p.high(d);
        p.globe.give(&mut self.frame);
        give(&p.globe, tile, 0, high, &mut self.frame, &mut self.lattices);
        p.globe.look(&mut self.frame);
        self.at = Some((which, tile));
        true
    }
    /// The same for a reader on a job's thread: its squares are those made once for all who read them (`Mapped::square`), so that it waits for none.
    pub fn hold_own(&mut self, p: &Placed, d: V3, own: &mut Own) -> bool {
        let (tile, _) = tile_at(p.lattice, p.globe.to_map(d));
        if self.at != Some((p.mapped.facts.which, tile)) {
            p.lattice.reads(tile, &mut self.keys);
            // (Those of the tile before let go first: their room is another's.)
            own.read.clear();
            own.read.extend(self.keys.iter().map(|k| (*k, p.mapped.square(*k, &mut own.lists))));
        }
        self.hold(p, d, |k| own.read.iter().find(|s| s.0 == k).map(|s| &*s.1))
    }
    /// Its world's gate stands elsewhere: its tile's numbers are to be told again.
    pub(super) fn moved(&mut self) {
        self.at = None;
    }
    /// Another world's squares forgotten.
    fn fresh(&mut self, p: &Placed) {
        let which = p.mapped.facts.which;
        if self.of.replace(which) != Some(which) {
            self.reader.clear();
        }
    }
    /// What the rules read of its world there, its squares held.
    pub fn read<'s>(&'s self, p: &'s Placed) -> Read<'s> {
        let r = &self.reader;
        Read { numbers: &p.numbers, cells: &p.cells, climate: &p.climate, map: &r.map, tiles: &r.tiles, places: &r.places }
    }
    /// The squares a tile of things reads held, as `hold`.
    pub fn hold_for<'a>(&mut self, p: &Placed, t: Tile, of: impl Fn(TileKey) -> Option<&'a TileNumbers>) -> bool {
        self.fresh(p);
        self.at = None;
        p.lattice.reads(t, &mut self.keys);
        self.reader.hold(&self.keys, of)
    }
    fn state<'s>(&'s self, p: &'s Placed) -> State<'s> {
        let r = &self.reader;
        State::new(&self.frame, &p.numbers, &self.lattices, &r.map, &p.cells, &p.climate, &r.tiles, &r.places)
    }
    /// Where the way d is on the tile held, in cells from its middle; how high its level is over the gate's ground, m.
    fn on(&self, p: &Placed, d: V3) -> (V2<f32>, f64) {
        let e = self.at.map_or([0.0; 2], |(_, t)| p.lattice.on(t, p.globe.to_map(d)));
        (V2::new(e[0] as f32, e[1] as f32), f64::from(self.frame.u_high) + p.globe.land[0])
    }
    /// The ground's height alone there, m over the gate's; its squares held (`hold`).
    pub fn bed(&self, p: &Placed, d: V3) -> f64 {
        let (e, level) = self.on(p, d);
        f64::from(self.state(p).bedAt(e)) + level
    }
    /// Whether the water that stands there is ice in the north's `season` (`Year::season`), as it is drawn; its squares held.
    pub fn iced(&self, p: &Placed, d: V3, season: f32) -> bool {
        self.state(p).icedAt(self.on(p, d).0, season) > 0.5
    }
    /// What holds up there what comes down on it from so high (`from`, m over the gate's ground): its water's top where that is ice in the north's `season`, unless
    /// it is under it already; else its bed, as it is drawn to an eye under water: no more than so deep, m, under its top.
    pub fn bottom(&self, p: &Placed, d: V3, deepest: f64, (season, from): (f32, f64)) -> f64 {
        let (e, level) = self.on(p, d);
        let mut s = self.state(p);
        let read = s.bedAt(e);
        let bed = f64::from(read);
        let deep = f64::from(s.lastWater.x);
        let top = bed + deep + level;
        if deep > 0.0 && from > top - UNDER && s.icedOver(e, read, season) > 0.5 { top } else { bed + (deep - deepest).max(0.0) + level }
    }
    /// Its covers there, their borders soft over `wide` m: as the grass on it reads them (`world/rules/ground.wgsl` `groundCovers`).
    pub fn covers(&self, p: &Placed, d: V3, wide: f64) -> Covered {
        let (e, _) = self.on(p, d);
        let mut s = self.state(p);
        s.groundCovers(e, wide as f32);
        let c = s.covered_;
        let fours = [c.s0, c.s1, c.s2, c.s3, c.s4, c.s5, c.s6, c.s7];
        Covered { shares: core::array::from_fn(|k| [fours[k / 4].x, fours[k / 4].y, fours[k / 4].z, fours[k / 4].w][k % 4]), only: c.by.z as i32, north: c.by.x, thin: c.by.y }
    }
    pub fn here(&self, p: &Placed, d: V3) -> Here {
        let (e, level) = self.on(p, d);
        let mut s = self.state(p);
        s.groundHere(e);
        let g = s.ground_;
        let rivers = [s.lastRivers.x, s.lastRivers.y].map(River::kept);
        Here {
            bed: f64::from(g.bed.x) + level,
            water: f64::from(g.bed.y),
            salt: g.bed.z,
            gravel: g.bed.w,
            sea: g.cover.w > 0.5,
            summer: g.climate.x,
            rain: g.climate.y,
            half: g.climate.z,
            north: s.groundGrows_.w,
            term: g.climate.w,
            cover: COVERS[g.cover.x as usize & 31],
            slope: g.cover.z,
            stony: s.stony_,
            cliff: s.cliff_,
            scree: s.scree_,
            river: rivers.into_iter().flatten().min_by(|a, b| a.away().total_cmp(&b.away())),
        }
    }
}
