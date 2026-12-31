//! The ground of a world under whoever asks.
use std::cell::RefCell;
use std::sync::{Arc, Weak};

use base::bytemuck;
use base::num::{F8, M8, V2, Wide};

use super::{Mapped, Placed};
use crate::given::{Frame, Lattices};
use crate::ground::{eight, one::State};
use crate::map::ways::{V3, cross, unit};
use crate::numbers::covers::{COVERS, Cover};
use crate::other_world::Which;
use crate::patch::held::Reader;
use crate::patch::stand::Read;
use crate::patch::trees::{Tile, give, tile_at};
use crate::tiles::{TileKey, TileNumbers};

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
thread_local! {
    /// A thread's own, and the map whose squares it holds (`Ground::lent`).
    static LENT: RefCell<Option<(Weak<Mapped>, Ground)>> = const { RefCell::new(None) };
}
/// The squares a reader on a job's thread asks for itself (`Ground::hold_own`): those of the tile it read last.
#[derive(Default)]
pub struct Own {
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
/// How far apart a river is read to tell its bend, m: as wide as it, between these. Where, in steps so long along two ways square to each other.
const BENDS: [f32; 2] = [12.0, 260.0];
const STENCIL: [[f64; 2]; 7] = [[0.0, 0.0], [1.0, 0.0], [-1.0, 0.0], [0.0, 1.0], [0.0, -1.0], [1.0, 1.0], [-1.0, -1.0]];
/// How a river bends whose middle is so far off these places (`STENCIL`), m, over 0 on its left: how the lines as far off it as the first of them bend, one over the bend's radius,
/// told at the river itself.
fn bend_of(s: [f32; 7], by: f32) -> f32 {
    let (x, y) = ((s[1] - s[2]) / (2.0 * by), (s[3] - s[4]) / (2.0 * by));
    let (xx, yy) = ((s[1] + s[2] - 2.0 * s[0]) / (by * by), (s[3] + s[4] - 2.0 * s[0]) / (by * by));
    let xy = (s[5] + s[6] - s[1] - s[2] - s[3] - s[4] + 2.0 * s[0]) / (2.0 * by * by);
    let steep = x * x + y * y;
    // (By a fork or a source, where nothing tells which way it runs.)
    if steep < 0.04 {
        return 0.0;
    }
    let there = -(xx * y * y - 2.0 * x * y * xy + yy * x * x) / (steep * steep.sqrt());
    // (A bend is tighter nearer its middle, never so far in as that itself.)
    there / (1.0 + there * s[0]).max(0.25)
}
/// What is so far under an ice's top, m, is under it: it holds that up no more.
const UNDER: f64 = 0.6;
/// The land at a place, for what comes down on it: its bed, m over the gate's ground; how deep its water is, m (0 or less: none); whether that is ice.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Bottom {
    pub bed: f64,
    pub deep: f64,
    iced: bool,
}
impl Bottom {
    /// What holds up what comes down from so high (`from`, m over the gate's ground): its water's top where that is ice, unless it is under it already; else its
    /// bed, as it is drawn to an eye under water: no more than so deep, m, under its top.
    pub fn under(&self, deepest: f64, from: f64) -> f64 {
        let top = self.bed + self.deep;
        if self.iced && from > top - UNDER { top } else { self.bed + (self.deep - deepest).max(0.0) }
    }
}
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
/// How a river runs by a place (docs/rust-plan/24, RW3): how far off its middle the place is, m, over 0 on its left, looking downstream; half as wide as it runs, m; how deep it is in its
/// middle, m; its fall, m/m; how fast its middle runs, m a second; how far its water has still to go to its sea or a lake with no way out, m, told round and round (`FAR_ROUND`); how it bends there,
/// one over the bend's radius, 1/m, over 0 where the bend's inside is on its left; which of those near it is.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Runs {
    pub off: f32,
    pub half: f32,
    pub deep: f32,
    pub fall: f32,
    pub speed: f32,
    pub far: f32,
    pub bend: f32,
    pub which: u32,
}
/// How far a river has still to go is told again from nought after so many m (`world/rules/runs.wgsl`).
pub const FAR_ROUND: f64 = 262_144.0;
impl Runs {
    /// How much further its water has to go at another place on the same river, m.
    pub fn further(&self, other: &Runs) -> f64 {
        let by = f64::from(other.far - self.far);
        by - FAR_ROUND * (by / FAR_ROUND).round()
    }
    /// How tight its bend is there: as many of its widths as the bend's radius has, over 0 on its inside, under it on its outside; none where it is straight.
    pub fn inside(&self) -> Option<f32> {
        let turns = 2.0 * self.half * self.bend.abs();
        (turns > 1e-3).then(|| (self.off * self.bend).signum() / turns)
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
    /// The asking thread's own, for whoever works a tile out: lent for as long as that lasts, for one is 8 MB, and each of the 132 makers of what grows and lies
    /// kept one or two (1.1 GB, 2026-12-31). It still holds the squares it read last, if they are this map's; nothing is to be read there till it is asked to `hold`.
    pub fn lent<T>(p: &Placed, f: impl FnOnce(&mut Ground) -> T) -> T {
        let (size, of) = (p.mapped.map.size, Arc::downgrade(&p.mapped));
        // (Lent already on this thread: another for this once.)
        let (was, mut ground) = LENT.take().filter(|(_, g)| g.reader.map.size as usize == size).unwrap_or_else(|| (Weak::new(), Ground::new(size)));
        ground.moved();
        if !was.ptr_eq(&of) {
            // (Another map's squares forgotten, as another world's are: `fresh`.)
            ground.of = None;
        }
        let done = f(&mut ground);
        LENT.set(Some((of, ground)));
        done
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
            own.read.extend(self.keys.iter().map(|k| (*k, p.mapped.square(*k))));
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
    /// The same and how deep its water is there, m (0 or less: none).
    pub fn wet(&self, p: &Placed, d: V3) -> (f64, f64) {
        let (e, level) = self.on(p, d);
        let mut s = self.state(p);
        (f64::from(s.bedAt(e)) + level, f64::from(s.lastWater.x))
    }
    /// Whether the water that stands there is ice in the north's `season` (`Year::season`), as it is drawn; its squares held.
    pub fn iced(&self, p: &Placed, d: V3, season: f32) -> bool {
        self.state(p).icedAt(self.on(p, d).0, season) > 0.5
    }
    /// The same at many ways, eight at a time: one by one they were a fifth of a frame flown low (2026-12-26). They are read off the tile held, so near its edge as
    /// they lie (a cell or two of the drawn land past it).
    pub fn beds(&self, p: &Placed, ways: &[V3], out: &mut [f64]) {
        for (ways, out) in ways.chunks(8).zip(out.chunks_mut(8)) {
            let (e, level) = self.eight(p, ways);
            let read = self.states(p).bedAt(M8::all(true), e).array();
            out.iter_mut().zip(read).for_each(|(o, h)| *o = f64::from(h) + level);
        }
    }
    /// What holds up at each of up to eight ways what comes down on it, in the north's `season`.
    pub fn bottoms<const N: usize>(&self, p: &Placed, ways: &[V3; N], season: f32) -> [Bottom; N] {
        const { assert!(N <= 8) };
        let (e, level) = self.eight(p, ways);
        let (mut s, all) = (self.states(p), M8::all(true));
        let read = s.bedAt(all, e);
        let deep = s.lastWater.x;
        let iced = if F8::all(0.0).lt(deep).any() { s.icedOver(all, e, read, season).array() } else { [0.0; 8] };
        let (read, deep) = (read.array(), deep.array());
        core::array::from_fn(|k| Bottom { bed: f64::from(read[k]) + level, deep: f64::from(deep[k]), iced: deep[k] > 0.0 && iced[k] > 0.5 })
    }
    /// Whether all these are on one tile, so that one `hold` is enough for them.
    pub fn one_tile(p: &Placed, ways: &[V3]) -> bool {
        let of = |w: &V3| tile_at(p.lattice, p.globe.to_map(*w)).0;
        ways.split_first().is_none_or(|(first, rest)| rest.iter().all(|w| of(w) == of(first)))
    }
    /// Up to eight ways on the tile held, as `on`.
    fn eight(&self, p: &Placed, ways: &[V3]) -> (V2<F8>, f64) {
        let mut e = [[0f32; 8]; 2];
        let mut level = 0.0;
        for k in 0..8 {
            let (at, l) = self.on(p, ways[k.min(ways.len() - 1)]);
            (e[0][k], e[1][k], level) = (at.x, at.y, l);
        }
        (V2::new(f32::lanes(|k| e[0][k]), f32::lanes(|k| e[1][k])), level)
    }
    fn states<'s>(&'s self, p: &'s Placed) -> eight::State<'s> {
        let r = &self.reader;
        eight::State::new(&self.frame, &p.numbers, &self.lattices, &r.map, &p.cells, &p.climate, &r.tiles, &r.places)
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
    /// The river nearest it, and which of those near it is: a number of 31, the same all along it; none where the water of a lake or of the sea stands.
    pub fn river(&self, p: &Placed, d: V3) -> Option<(River, u32)> {
        let mut s = self.state(p);
        s.bedAt(self.on(p, d).0);
        let r = s.lastRivers;
        let one = |slot: u32, rest: u32| River::kept(slot).map(|v| (v, (slot >> 17 & 7) | (rest & 3) << 3));
        let near = [one(r.x, r.z >> 14), one(r.y, r.z >> 16)].into_iter().flatten().min_by(|a, b| a.0.away().total_cmp(&b.0.away()));
        near.filter(|_| !s.seaHere_)
    }
    /// How the river nearest it runs there; none where its map's finest squares know of none by it. Its bend is read off the river as it is drawn, at seven places some of its width apart.
    pub fn runs(&self, p: &Placed, d: V3) -> Option<Runs> {
        let pull = p.mapped.facts.body.gravity as f32;
        let one = {
            let mut s = self.state(p);
            s.riverRuns(self.on(p, d).0, pull, 0);
            s.river_
        };
        if one.half <= 0.0 {
            return None;
        }
        let by = f64::from((2.0 * one.half).clamp(BENDS[0], BENDS[1]));
        // (Two ways square to each other along the ground; then the place, one step each way along both, and the two corners between.)
        let u = unit(cross(d, if d[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }));
        let v = cross(d, u);
        let ways: [V3; 7] = STENCIL.map(|[a, b]| unit(core::array::from_fn(|i| d[i] + by * (a * u[i] + b * v[i]) / f64::from(p.numbers.R_))));
        let mut s = self.states(p);
        s.riverRuns(M8::all(true), self.eight(p, &ways).0, pull, one.which);
        let (off, half) = (s.river_.off.array(), s.river_.half.array());
        let bend = if half[..7].iter().all(|w| *w > 0.0) { bend_of(core::array::from_fn(|k| off[k]), by as f32) } else { 0.0 };
        Some(Runs { off: one.off, half: one.half, deep: one.deep, fall: one.fall, speed: one.speed, far: one.far, bend, which: one.which as u32 })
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
