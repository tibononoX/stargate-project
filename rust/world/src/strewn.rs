//! What lies and grows among the trees near an eye, tile by tile, by the processor's own rules: the big ones (rocks, bushes, stumps, shrubs), clear of
//! the trees and of one another, and the small ones (ferns, stones, tufts, flowers), on cells four times narrower. Each as its rule leaves it, read
//! apart: where it is, which kind, how big, how its ground lies, its cover, its year's warmth.
use std::f64::consts::PI;
use std::sync::Arc;

use crate::given::World_;
use crate::kept::kept;
use crate::map::ways::V3;
use crate::moment::Chart;
use crate::numbers::cacti;
use crate::patch::stand::{Cell, Maker};
use crate::patch::trees::{BLOCK, CELL, TILE, Tile, What};
use crate::tiles::{Lists, TileKey, TileNumbers};
use crate::woods::{clear_by, draw_of};
use crate::worlds::{Ground, Placed};

/// A climb is kept in steps of one over so many, level at so much; a year's warmth in eighths of a degree from so low.
const CLIMB: (f64, f64) = (64.0, 128.0);
const WARMTH: (f64, f64) = (-64.0, 8.0);
/// How many tiles are kept: those round the eye, and a few it has just left.
/// How many tiles are kept: those within reach are a dozen at the most (a big thing's model is seen 420 m off, a tile of them is 358 m wide; a
/// small one's 60 m off, its tile 90 m wide).
pub const KEPT: usize = 16;
/// How many things a tile's list has room for from the first: one a cell, the most there can be, so that none ever grows.
const ROOM: usize = (TILE * TILE) as usize;
/// One's own room at the gate: nothing small in its ring, at its DHD or where the kawoosh comes out.
const SMALL_ROOM: f64 = 0.15;

/// A thing lying: its first number (its place in its block, what its chances are drawn from); where it is among its face's cells; its foot over the
/// gate's ground, m; its kind and its size, its model's times this; its cover, by number, and whether it keeps the south's seasons; its year's mean
/// warmth and half its swing, °C; how snow lies there (0 by the season, 1 never, 2 always); how its ground climbs along its face's two ways, m a
/// metre; how wooded it is there, 0 to 1; its turn, radians, how light it is, a chance of its own.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Lying {
    pub place: u32,
    pub face: usize,
    pub cell: [f64; 2],
    pub foot: f64,
    pub kind: usize,
    pub size: f64,
    pub cover: u8,
    pub south: bool,
    pub warm: [f64; 2],
    pub snow: u8,
    pub climb: [f64; 2],
    pub wooded: f64,
    pub turn: f64,
    pub light: f64,
    pub chance: f64,
}
impl Lying {
    /// Its world's own kinds' sizes from its block (`numbers::cacti`), today's others by their tables.
    fn of(c: &Cell, t: Tile, block: &World_) -> Lying {
        // (Its place across its block of cells, a tree's way: of its own lattice's, the small ones' four times finer.)
        let fine = f64::from(t.what.fine());
        let across = |w: u32, tile: i32| (f64::from(tile.div_euclid(BLOCK / TILE)) + ((f64::from(w) + 0.5) / 32768.0 - 1.0 + 1.0) / 2.0) * f64::from(BLOCK) / fine;
        let h = draw_of(c.x, 1);
        let climb = |b: u32| (f64::from(b & 255) - CLIMB.1) / CLIMB.0;
        let (own, more) = (c.z, c.w);
        let kind = ((own >> 7) & 63) as usize;
        // (Its year: its mean in ten bits, half its swing in eight, three of them with its mean and five with how its ground lies.)
        let half = (own >> 29) | (((more >> 1) & 31) << 3);
        Lying {
            place: c.x,
            face: t.face,
            cell: [across(c.x & 65535, t.i), across(c.x >> 16, t.j)],
            foot: f64::from(f32::from_bits(c.y)),
            kind,
            size: cacti::size_of(block, kind, own),
            cover: ((own >> 13) & 31) as u8,
            south: (own >> 18) & 1 == 1,
            warm: [f64::from((own >> 19) & 1023) / WARMTH.1 + WARMTH.0, f64::from(half) / WARMTH.1],
            snow: ((more >> 6) & 3) as u8,
            climb: [climb(more >> 8), climb(more >> 16)],
            wooded: f64::from(more >> 24) / 255.0,
            turn: f64::from(h & 1023) / 1024.0 * 2.0 * PI,
            light: 0.82 + 0.34 * f64::from((h >> 10) & 1023) / 1023.0,
            chance: f64::from(h >> 20) / 4096.0,
        }
    }
    /// The way to it from its world's middle, the gate's land's frame.
    pub fn way(&self, p: &Placed) -> V3 {
        p.globe.from_map(p.lattice.way(self.face, self.cell[0], self.cell[1]))
    }
    /// Where it is on a chart, m, and how its ground slopes along the chart's x and z there, m a metre.
    pub fn on(&self, p: &Placed, chart: &Chart) -> ([f64; 2], [f64; 2]) {
        let r = p.globe.radius;
        let flat = |i: f64, j: f64| chart.flat(p.globe.from_map(p.lattice.way(self.face, i, j)), r);
        let [i, j] = self.cell;
        let at = flat(i, j);
        let along = |to: [f64; 2]| {
            let d = [to[0] - at[0], to[1] - at[1]];
            let l = (d[0] * d[0] + d[1] * d[1]).sqrt().max(1e-12);
            [d[0] / l, d[1] / l]
        };
        let ([sx, sz], [tx, tz]) = (along(flat(i + 1.0, j)), along(flat(i, j + 1.0)));
        let k = 1.0 / (sx * tz - sz * tx);
        let [a, b] = self.climb;
        (at, [(a * tz - b * sz) * k, (b * sx - a * tx) * k])
    }
}

/// The things of the tiles round an eye, big or small, kept as the eye goes.
pub struct Strewn {
    what: What,
    ground: Ground,
    maker: Maker,
    lists: Lists,
    keys: Vec<TileKey>,
    cells: Vec<Cell>,
    held: Vec<(Tile, Vec<Lying>)>,
    /// The land's squares a tile is read from, and the lists of tiles let go: kept, so that a tile made asks for no memory once these are large enough.
    squares: Vec<(TileKey, Arc<TileNumbers>)>,
    spare: Vec<Vec<Lying>>,
    /// The tiles asked for last.
    near: Vec<Tile>,
}
impl Strewn {
    pub fn new(size: usize, what: What) -> Strewn {
        Strewn { what, ground: Ground::new(size), maker: Maker::default(), lists: Lists::default(), keys: Vec::new(), cells: Vec::new(), held: Vec::with_capacity(KEPT + 1), squares: Vec::new(), spare: (0..KEPT).map(|_| Vec::with_capacity(ROOM)).collect(), near: Vec::with_capacity(KEPT) }
    }
    /// The tiles within `reach` of a place, the nearest first: of big things or of small ones.
    pub fn round(p: &Placed, d: V3, reach: f64, what: What, near: &mut Vec<Tile>) {
        let (face, i, j) = p.lattice.cell(p.globe.to_map(d));
        let fine = what.fine();
        let (cells, wide) = (p.lattice.cells * fine, f64::from(fine));
        // (Its own tile, and where it is in it, in its lattice's cells from its middle.)
        let of = |v: f64| ((v * wide) as i32).clamp(0, cells - 1) / TILE;
        let tile = Tile { face, i: of(i), j: of(j), what };
        let from = |v: f64, t: i32| v * wide - (f64::from(t) + 0.5) * f64::from(TILE);
        let (ci, cj) = (from(i, tile.i), from(j, tile.j));
        let (half, by, tiles) = (f64::from(TILE) / 2.0, reach / (0.9 * CELL / wide) + 1.0, cells / TILE);
        near.clear();
        let out = (by / f64::from(TILE)).ceil() as i32;
        for dj in -out..=out {
            for di in -out..=out {
                let far = |c: f64, d: i32| if d == 0 { 0.0 } else { f64::from((d.abs() - 1) * TILE) + half - c * f64::from(d.signum()) };
                let t = Tile { i: tile.i + di, j: tile.j + dj, ..tile };
                let (a, b) = (far(ci, di), far(cj, dj));
                if a * a + b * b < by * by && (0..tiles).contains(&t.i) && (0..tiles).contains(&t.j) {
                    near.push(t);
                }
            }
        }
        near.sort_unstable_by_key(|t| (t.i - tile.i).pow(2) + (t.j - tile.j).pow(2));
    }
    /// The tiles within `reach` (m) of the way d held: at most `most` made this time, the nearest first. False: more are to be made.
    pub fn hold(&mut self, p: &Placed, d: V3, reach: f64, most: usize) -> bool {
        let mut near = std::mem::take(&mut self.near);
        Strewn::round(p, d, reach, self.what, &mut near);
        self.near = near;
        let mut made = 0;
        for k in 0..self.near.len() {
            let t = self.near[k];
            if self.held.iter().any(|h| h.0 == t) {
                continue;
            }
            if made == most {
                return false;
            }
            made += 1;
            if self.held.len() >= KEPT {
                let near = &self.near;
                if let Some(old) = self.held.iter().position(|h| !near.contains(&h.0)) {
                    let (_, room) = self.held.swap_remove(old);
                    self.spare.push(room);
                }
            }
            let mut lying = self.spare.pop().unwrap_or_default();
            self.tile_into(p, t, &mut lying);
            self.held.push((t, lying));
        }
        true
    }
    /// The tiles within `reach` m of the way `d` listed, and the nearest of them not held yet: for whoever has it made elsewhere (`tile_into`),
    /// then held (`put`), so that a beat makes none itself.
    pub fn wants(&mut self, p: &Placed, d: V3, reach: f64) -> Option<Tile> {
        let mut near = std::mem::take(&mut self.near);
        Strewn::round(p, d, reach, self.what, &mut near);
        self.near = near;
        self.near.iter().copied().find(|t| !self.held.iter().any(|h| h.0 == *t))
    }
    /// None asked for any more, the eye being farther than any reaches: none listed by `lying` (those held kept, for when it nears again).
    pub fn away(&mut self) {
        self.near.clear();
    }
    /// A tile's things, made elsewhere, held from now on: one no longer asked for let go once too many are kept. A list's room given back for the
    /// next, so that none is asked of memory once there are enough.
    pub fn put(&mut self, t: Tile, lying: Vec<Lying>) -> Vec<Lying> {
        if self.held.iter().any(|h| h.0 == t) {
            return lying;
        }
        if self.held.len() >= KEPT {
            let near = &self.near;
            if let Some(old) = self.held.iter().position(|h| !near.contains(&h.0)) {
                let (_, room) = self.held.swap_remove(old);
                self.spare.push(room);
            }
        }
        self.held.push((t, lying));
        self.spare.pop().unwrap_or_default()
    }
    /// One tile's things: with the gate's own room kept clear, on its world.
    pub fn tile(&mut self, p: &Placed, t: Tile) -> Vec<Lying> {
        let mut lying = Vec::new();
        self.tile_into(p, t, &mut lying);
        lying
    }
    /// The same into a list given, emptied first.
    pub fn tile_into(&mut self, p: &Placed, t: Tile, lying: &mut Vec<Lying>) {
        lying.clear();
        let mut cells = std::mem::take(&mut self.cells);
        let there = kept(p.kept.get(), (t.what as usize, false, &format!("lies-{}-{}-{}-{}", t.what as usize, t.face, t.i, t.j)), &mut cells, |cells| self.make(p, t, cells));
        self.cells = cells;
        if !there {
            return;
        }
        let gated = p.mapped.facts.which.body == crate::other_world::Body::Gate;
        let (r, small) = (p.globe.radius, t.what == What::Small);
        let keeps = |l: &Lying| {
            let d = l.way(p);
            let room = if small { SMALL_ROOM } else { cacti::room_of(&p.numbers, l.kind).unwrap_or(0.5) * l.size };
            !gated || d[1] <= 0.0 || clear_by(d[0] * r, d[2] * r, room)
        };
        lying.extend(self.cells.iter().map(|c| Lying::of(c, t, &p.numbers)).filter(keeps));
    }
    /// What lies in each of a tile's cells, by the rules. False: its squares are not there.
    fn make(&mut self, p: &Placed, t: Tile, cells: &mut Vec<Cell>) -> bool {
        p.lattice.reads(t, &mut self.keys);
        // (Those it read before let go first: their room is another's.)
        self.squares.clear();
        self.squares.extend(self.keys.iter().map(|key| (*key, p.mapped.square(*key, &mut self.lists))));
        let squares = &self.squares;
        if !self.ground.hold_for(p, t, |k| squares.iter().find(|s| s.0 == k).map(|s| &*s.1)) {
            return false;
        }
        let wide = f64::from(TILE) / f64::from(t.what.fine());
        let middle = |v: i32| (f64::from(v) + 0.5) * wide;
        let high = p.high(p.globe.from_map(p.lattice.way(t.face, middle(t.i), middle(t.j))));
        self.maker.make(&p.globe, t, high, self.ground.read(p), cells);
        cells.retain(|c| c.w != 0);
        true
    }
    /// How many tiles are held, and which is the last: a number that changes as they are made.
    pub fn held(&self) -> (usize, Option<Tile>) {
        (self.held.len(), self.held.last().map(|h| h.0))
    }
    /// Those of the tiles asked for last.
    pub fn lying(&self) -> impl Iterator<Item = &Lying> {
        self.tiles().flat_map(|(_, l)| l.iter())
    }
    /// The same by the tile.
    pub fn tiles(&self) -> impl Iterator<Item = (Tile, &[Lying])> {
        self.held.iter().filter(|h| self.near.contains(&h.0)).map(|h| (h.0, &h.1[..]))
    }
}
