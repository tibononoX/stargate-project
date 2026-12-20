//! The trees standing near an eye, tile by tile, by the processor's own rules: those drawn by their corners, and what one bumps into. Each as its rule
//! leaves it, read apart: where it is, how big, which of the pool, how its ground lies.
use std::f64::consts::PI;

use crate::map::ways::V3;
use crate::moment::Chart;
use crate::patch::stand::{Cell, Maker};
use crate::patch::trees::{BLOCK, CELL, TILE, Tile, What, tile_at};
use crate::tiles::{Lists, TileKey, TileNumbers};
use crate::worlds::{Ground, Placed};

/// A tree's ages, as the pool has them: which of the pool it is is its kind times this and its age.
pub const AGES: usize = 7;
/// Sizes are kept in steps of so much; a climb in steps of one over so many, level at so much.
const SIZE_STEP: f64 = 0.01;
const CLIMB: (f64, f64) = (64.0, 128.0);
/// How many tiles are kept: those round the eye, and a few it has just left.
const KEPT: usize = 12;

/// A tree standing: its first number (its place in its block, what its chances are drawn from); where it is among its face's cells; its foot over the gate's
/// ground, m; its size, its model's times this; which of the pool; whether it keeps the south's seasons; how its ground climbs along its face's two ways, m a
/// metre; its turn, radians, and how light it is.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Standing {
    pub place: u32,
    pub face: usize,
    pub cell: [f64; 2],
    pub foot: f64,
    pub size: f64,
    pub tree: usize,
    pub south: bool,
    pub climb: [f64; 2],
    pub turn: f64,
    pub light: f64,
}
/// One of a tree's own draws, by its first number (today's `drawOf`).
pub fn draw_of(h: u32, k: u32) -> u32 {
    let mut v = h.wrapping_add(k.wrapping_mul(0x9e37_79b9));
    v = (v ^ (v >> 16)).wrapping_mul(0x85eb_ca6b);
    v = (v ^ (v >> 13)).wrapping_mul(0xc2b2_ae35);
    v ^ (v >> 16)
}
impl Standing {
    fn of(c: &Cell, t: Tile) -> Standing {
        let across = |w: u32, tile: i32| (f64::from(tile.div_euclid(BLOCK / TILE)) + ((f64::from(w) + 0.5) / 32768.0 - 1.0 + 1.0) / 2.0) * f64::from(BLOCK);
        let h = draw_of(c.x, 1);
        let climb = |b: u32| (f64::from(b & 255) - CLIMB.1) / CLIMB.0;
        Standing {
            place: c.x,
            face: t.face,
            cell: [across(c.x & 65535, t.i), across(c.x >> 16, t.j)],
            foot: f64::from(f32::from_bits(c.y)),
            size: f64::from(c.z & 127) * SIZE_STEP,
            tree: ((c.z >> 7) & 511) as usize,
            south: (c.z >> 19) & 1 == 1,
            climb: [climb(c.w >> 8), climb(c.w >> 16)],
            turn: f64::from(h & 1023) / 1024.0 * 2.0 * PI,
            light: 0.82 + 0.34 * f64::from((h >> 10) & 1023) / 1023.0,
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
        // (Its face's two ways as they lie on the chart there, each a unit long.)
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

/// The trees of the tiles round an eye, kept as the eye goes.
pub struct Woods {
    ground: Ground,
    maker: Maker,
    lists: Lists,
    keys: Vec<TileKey>,
    cells: Vec<Cell>,
    held: Vec<(Tile, Vec<Standing>)>,
    /// The tiles asked for last.
    near: Vec<Tile>,
}
impl Woods {
    /// For maps of so many cells along a face's side.
    pub fn new(size: usize) -> Woods {
        Woods { ground: Ground::new(size), maker: Maker::default(), lists: Lists::default(), keys: Vec::new(), cells: Vec::new(), held: Vec::new(), near: Vec::new() }
    }
    /// Another world's forgotten.
    pub fn clear(&mut self) {
        self.held.clear();
        self.near.clear();
    }
    /// The tiles within `reach` m of the way `d` (the gate's land's frame): so many of those not there yet made (a tile is some 15 ms of one thread).
    /// True: all are there.
    pub fn hold(&mut self, p: &Placed, d: V3, reach: f64, most: usize) -> bool {
        let (tile, [ci, cj]) = tile_at(p.lattice, p.globe.to_map(d));
        let (half, by, tiles) = (f64::from(TILE) / 2.0, reach / (0.9 * CELL) + 1.0, p.lattice.cells / TILE);
        self.near.clear();
        // (Its own face's alone: across a face's edge none is listed yet.)
        for dj in -1..=1 {
            for di in -1..=1 {
                let far = |c: f64, d: i32| if d == 0 { 0.0 } else { half - c * f64::from(d) };
                let t = Tile { i: tile.i + di, j: tile.j + dj, ..tile };
                if far(ci, di) < by && far(cj, dj) < by && (0..tiles).contains(&t.i) && (0..tiles).contains(&t.j) {
                    self.near.push(t);
                }
            }
        }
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
            let trees = self.made(p, t);
            if self.held.len() >= KEPT {
                let near = &self.near;
                if let Some(old) = self.held.iter().position(|h| !near.contains(&h.0)) {
                    self.held.swap_remove(old);
                }
            }
            self.held.push((t, trees));
        }
        true
    }
    fn made(&mut self, p: &Placed, t: Tile) -> Vec<Standing> {
        p.lattice.reads(t, &mut self.keys);
        let squares: Vec<(TileKey, TileNumbers)> = self
            .keys
            .iter()
            .map(|key| {
                let mut n = TileNumbers::default();
                p.mapped.tile(*key, &mut self.lists, &mut n);
                (*key, n)
            })
            .collect();
        if !self.ground.hold_for(p, t, |k| squares.iter().find(|s| s.0 == k).map(|s| &s.1)) {
            return Vec::new();
        }
        let middle = |v: i32| (f64::from(v) + 0.5) * f64::from(TILE);
        let high = p.high(p.globe.from_map(p.lattice.way(t.face, middle(t.i), middle(t.j))));
        self.maker.make(&p.globe, Tile { what: What::Trees, ..t }, high, self.ground.read(p), &mut self.cells);
        self.cells.iter().filter(|c| c.w != 0).map(|c| Standing::of(c, t)).collect()
    }
    /// Those of the tiles asked for last.
    pub fn standing(&self) -> impl Iterator<Item = &Standing> {
        self.held.iter().filter(|h| self.near.contains(&h.0)).flat_map(|h| h.1.iter())
    }
}
