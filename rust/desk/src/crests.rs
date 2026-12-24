//! How high a world's woods stand (rust/docs/systems/flying-low.md): the top of the highest tree on each square of its lattice, some 22 m a side, kept with the far
//! tiles of its trees (`afield.rs`), so some kilometres round the eye, by the lattice's own places: whatever chart the eye is on, they stay. For the jumper,
//! which flies low over the treetops (the owner, 2026-12-24).
use std::collections::HashMap;

use world::map::ways::V3;
use world::patch::trees::{Lattice, TILE};

/// So many of the trees' cells a side of a square; so many squares a side of a tile.
const SQUARE: i32 = 4;
const SIDE: usize = (TILE / SQUARE) as usize;
/// A tree counts as on the way within so many cells of it (5 m: half the jumper, and a trunk).
const ASIDE: f64 = 0.9;
/// A line is looked along at places no farther apart, m: closer than a square is wide.
const APART: f64 = 12.0;

/// A tile's squares: the top of the highest tree on each, m over the gate's ground; none: minus infinity.
pub struct Heights([f32; SIDE * SIDE]);
impl Default for Heights {
    fn default() -> Heights {
        Heights([f32::NEG_INFINITY; SIDE * SIDE])
    }
}
impl Heights {
    /// A tree of the tile that begins at the cell `first`: its cell, and how high its top is, m over the gate's ground.
    pub fn stands(&mut self, first: [i32; 2], cell: [f64; 2], top: f64) {
        let [i, j] = [0, 1].map(|k| (((cell[k] - f64::from(first[k])) / f64::from(SQUARE)).max(0.0) as usize).min(SIDE - 1));
        let square = &mut self.0[j * SIDE + i];
        *square = square.max(top as f32);
    }
}

/// The squares of each tile there, by its number (`afield::key`).
#[derive(Default)]
pub struct Crests {
    tiles: HashMap<u64, Box<Heights>>,
}
impl Crests {
    /// With room for so many tiles: none asks for memory as it comes.
    pub fn with_room(tiles: usize) -> Crests {
        Crests { tiles: HashMap::with_capacity(tiles) }
    }
    pub fn put(&mut self, tile: u64, heights: Box<Heights>) {
        self.tiles.insert(tile, heights);
    }
    pub fn gone(&mut self, tile: u64) {
        self.tiles.remove(&tile);
    }
    /// The top of the highest tree along the line from one place of a chart to another, m over the gate's ground (`way`: a place's way from the planet's middle,
    /// the map's); minus infinity where none stands, or where its trees have not come yet.
    pub fn along(&self, lattice: Lattice, way: impl Fn([f64; 2]) -> V3, from: [f64; 2], to: [f64; 2]) -> f64 {
        let mut top = f32::NEG_INFINITY;
        if self.tiles.is_empty() {
            return f64::NEG_INFINITY;
        }
        let [x, z] = [to[0] - from[0], to[1] - from[1]];
        let n = (x.hypot(z) / APART).ceil().max(1.0) as u32;
        // (One place alone where it begins and ends at the same.)
        for k in 0..=(if from == to { 0 } else { n }) {
            let s = f64::from(k) / f64::from(n);
            let (face, i, j) = lattice.cell(way([from[0] + x * s, from[1] + z * s]));
            let square = |v: f64| (v / f64::from(SQUARE)).floor() as i32;
            let ([i0, i1], [j0, j1]) = ([i - ASIDE, i + ASIDE].map(square), [j - ASIDE, j + ASIDE].map(square));
            for a in i0..=i1 {
                for b in j0..=j1 {
                    let side = SIDE as i32;
                    let tile = crate::afield::key_of(face, a.div_euclid(side), b.div_euclid(side));
                    if let Some(h) = self.tiles.get(&tile) {
                        top = top.max(h.0[b.rem_euclid(side) as usize * SIDE + a.rem_euclid(side) as usize]);
                    }
                }
            }
        }
        f64::from(top)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tree is found along a line that passes within some metres of it, whichever tile it is in, not by one that passes farther than its square; the highest of
    /// several; and none once its tile is gone.
    #[test]
    fn the_highest_tree_on_the_way_is_found() {
        let lattice = Lattice::new(6.0e6);
        // (By a corner of four tiles, on a face's plain, cells laid along x and z.)
        let (face, corner) = (2, [20 * TILE, 31 * TILE]);
        let cell = world::patch::trees::CELL;
        let [e, f, g] = lattice.metric(f64::from(corner[0]), f64::from(corner[1]));
        assert!(f.abs() < 0.5 * e.min(g), "a plain there");
        let way = |[x, z]: [f64; 2]| lattice.way(face, f64::from(corner[0]) + x / cell, f64::from(corner[1]) + z / cell);
        let mut crests = Crests::with_room(4);
        let mut stand = |[x, z]: [f64; 2], top: f64| {
            let c = [f64::from(corner[0]) + x / cell, f64::from(corner[1]) + z / cell];
            let [i, j] = c.map(|v| (v / f64::from(TILE)).floor() as i32);
            let mut h = Box::<Heights>::default();
            h.stands([i * TILE, j * TILE], c, top);
            crests.put(crate::afield::key_of(face, i, j), h);
        };
        stand([10.0, 60.0], 24.0);
        stand([-10.0, 200.0], 31.0);
        let along = |from: [f64; 2], to: [f64; 2]| crests.along(lattice, way, from, to);
        assert_eq!(along([0.0, -100.0], [0.0, 100.0]), 24.0, "beside it, over the tiles' edge");
        assert_eq!(along([0.0, -100.0], [0.0, 400.0]), 31.0, "the higher of the two, each side of the line");
        assert_eq!(along([12.0, 58.0], [12.0, 58.0]), 24.0, "at one place");
        assert_eq!(along([60.0, -100.0], [60.0, 400.0]), f64::NEG_INFINITY, "far beside them");
        crests.gone(crate::afield::key_of(face, 20, 31));
        assert_eq!(crests.along(lattice, way, [0.0, -100.0], [0.0, 100.0]), f64::NEG_INFINITY, "its tile gone");
    }
}
