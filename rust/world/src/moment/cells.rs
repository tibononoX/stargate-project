//! The land as it is drawn, under whoever stands on it: the triangles of the finest pieces, some 2.4 m apart.
use rules::light::V3;

use crate::map::ways::{face_way, way_face};
use crate::pieces::nodes::{GRID, LEAF, across};
use crate::worlds::{Bottom, Ground, Own, Placed, Squares};

/// The land itself at a way, over the gate's ground, m: on the very triangles its finest pieces are drawn by, by a reader of one's own. None: its squares
/// are not there yet.
pub(super) fn drawn(reader: &mut Ground, p: &Placed, way: V3, squares: &Squares) -> Option<f64> {
    if !reader.hold(p, way, |k| squares.get(k)) {
        return None;
    }
    Some(read(reader, p, way))
}
/// The same by a reader on a job's thread, by squares of its own (`Ground::hold_own`).
pub(super) fn drawn_apart(reader: &mut Ground, own: &mut Own, p: &Placed, way: V3) -> Option<f64> {
    reader.hold_own(p, way, own).then(|| read(reader, p, way))
}
/// Its squares held.
fn read(reader: &Ground, p: &Placed, way: V3) -> f64 {
    let (cell, on) = cell_of(p, way);
    on_triangles(on, |a, b| reader.bed(p, corner_of(p, cell, [a, b])))
}
/// The cell of the finest pieces' grid a way is in, and where in it, shares of its sides.
fn cell_of(p: &Placed, way: V3) -> ((usize, [f64; 2]), [f64; 2]) {
    let whole = f64::from(GRID * across(LEAF));
    let (face, s, t) = way_face(p.globe.to_map(way));
    let (x, y) = (s * whole, t * whole);
    ((face, [x.floor(), y.floor()]), [x - x.floor(), y - y.floor()])
}
/// The way of a place in a cell, as `cell_of` has it.
fn corner_of(p: &Placed, (face, [i, j]): (usize, [f64; 2]), [a, b]: [f64; 2]) -> V3 {
    let whole = f64::from(GRID * across(LEAF));
    p.globe.from_map(face_way(face, (i + a) / whole, (j + b) / whole))
}
/// The cells one stands on, walks to or flies low over, kept: a jumper's feet ask for the same some four times a beat, a hundred and twenty beats a second, each time
/// worked out anew (a tenth of a frame, 2026-12-26). Each at its place in a square of `SIDE` by `SIDE`, which the next as far on takes. Of one world.
pub struct Cells {
    held: Box<[Option<Cell>]>,
    /// The north's season they were read in: their waters are ice in it, or not.
    of: Option<f32>,
}
struct Cell {
    at: (usize, [f64; 2]),
    /// Its corners: its first, along its first way, along its second, its last.
    corners: [Bottom; 4],
}
/// So many cells a side, of some 2.4 m.
const SIDE: usize = 32;
/// The cells are read again as the season has gone on so far (-1 to 1 and back in a year): some four minutes of the Earth's.
const SEASON: f32 = 5e-5;
impl Default for Cells {
    fn default() -> Cells {
        Cells { held: (0..SIDE * SIDE).map(|_| None).collect(), of: None }
    }
}
impl Cells {
    /// How high it is at `way`, on the triangles drawn there, each of their points as `by` takes it, m over the gate's ground. None: its squares are not there yet.
    pub fn at(&mut self, (reader, p): (&mut Ground, &Placed), way: V3, squares: &Squares, season: f32, by: impl Fn(&Bottom) -> f64) -> Option<f64> {
        if self.of.is_none_or(|s| (s - season).abs() > SEASON) {
            self.held.iter_mut().for_each(|c| *c = None);
            self.of = Some(season);
        }
        let (cell, on) = cell_of(p, way);
        let place = |v: f64| (v as i64).rem_euclid(SIDE as i64) as usize;
        let held = &mut self.held[place(cell.1[1]) * SIDE + place(cell.1[0])];
        if held.as_ref().is_none_or(|c| c.at != cell) {
            if !reader.hold(p, way, |k| squares.get(k)) {
                return None;
            }
            let ways = [[0.0, 0.0], [1.0, 0.0], [0.0, 1.0], [1.0, 1.0]].map(|c| corner_of(p, cell, c));
            *held = Some(Cell { at: cell, corners: reader.bottoms(p, &ways, season) });
        }
        held.as_ref().map(|c| on_triangles(on, |a, b| by(&c.corners[a as usize + 2 * b as usize])))
    }
}
/// A height on a grid's two triangles a cell, as they are drawn: cut from its first corner to its last.
fn on_triangles([u, v]: [f64; 2], at: impl Fn(f64, f64) -> f64) -> f64 {
    let (first, last) = (at(0.0, 0.0), at(1.0, 1.0));
    if u >= v {
        let beside = at(1.0, 0.0);
        first + (beside - first) * u + (last - beside) * v
    } else {
        let under = at(0.0, 1.0);
        first + (last - under) * u + (under - first) * v
    }
}

#[cfg(test)]
mod tests {
    use super::on_triangles;

    #[test]
    fn a_floor_goes_through_its_points() {
        let at = |a: f64, b: f64| [[1.0, 4.0], [2.0, 9.0]][a as usize][b as usize];
        for (p, h) in [([0.0, 0.0], 1.0), ([1.0, 0.0], 2.0), ([0.0, 1.0], 4.0), ([1.0, 1.0], 9.0), ([0.5, 0.5], 5.0), ([0.5, 0.0], 1.5), ([0.0, 0.5], 2.5)] {
            assert_eq!(on_triangles(p, at), h, "{p:?}");
        }
    }
}
