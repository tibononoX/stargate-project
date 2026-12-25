//! Which tiles of trees or of things lie within reach of a place: those of a round on its own face (across a face's edge none is listed yet). Worked
//! out once for a place, then listed, or asked of any tile at once: to ask it of a list of two thousand, a tile at a time, took 1 to 2 ms each time.
use super::trees::{CELL, TILE, Tile, What};
use crate::map::ways::V3;
use crate::worlds::Placed;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Around {
    /// The tile the place is in; where it is from its middle, in its cells.
    tile: Tile,
    from: [f64; 2],
    /// How far it reaches, in its cells; how many tiles a face has a side.
    by: f64,
    tiles: i32,
}
impl Around {
    /// Those within `reach` m of the way `d` (the gate's land's frame).
    pub fn of(p: &Placed, d: V3, reach: f64, what: What) -> Around {
        let (face, i, j) = p.lattice.cell(p.globe.to_map(d));
        let (cells, wide) = (p.lattice.cells * what.fine(), f64::from(what.fine()));
        let of = |v: f64| ((v * wide) as i32).clamp(0, cells - 1) / TILE;
        let tile = Tile { face, i: of(i), j: of(j), what };
        let from = |v: f64, t: i32| v * wide - (f64::from(t) + 0.5) * f64::from(TILE);
        Around { tile, from: [from(i, tile.i), from(j, tile.j)], by: reach / (0.9 * CELL / wide) + 1.0, tiles: cells / TILE }
    }
    /// Whether a tile is one of them.
    pub fn holds(&self, t: Tile) -> bool {
        let inside = |v: i32| (0..self.tiles).contains(&v);
        if t.face != self.tile.face || t.what != self.tile.what || !inside(t.i) || !inside(t.j) {
            return false;
        }
        // (How far its nearest side is, along each of the lattice's ways.)
        let far = |c: f64, d: i32| if d == 0 { 0.0 } else { f64::from((d.abs() - 1) * TILE) + f64::from(TILE) / 2.0 - c * f64::from(d.signum()) };
        let (a, b) = (far(self.from[0], t.i - self.tile.i), far(self.from[1], t.j - self.tile.j));
        a * a + b * b < self.by * self.by
    }
    /// All of them, the nearest first.
    pub fn list(&self, near: &mut Vec<Tile>) {
        near.clear();
        let (at, out) = (self.tile, (self.by / f64::from(TILE)).ceil() as i32);
        for dj in -out..=out {
            near.extend((-out..=out).map(|di| Tile { i: at.i + di, j: at.j + dj, ..at }).filter(|t| self.holds(*t)));
        }
        near.sort_unstable_by_key(|t| (t.i - at.i).pow(2) + (t.j - at.j).pow(2));
    }
}
