//! The lattice what stands on the planet stands on: each face of its cube in cells of equal angles, some 5.6 m; a tile of them as the rules are given it.
use core::f64::consts::PI;

use base::num::{V2, V3 as Three};
use base::sums::{atan, sqrt, tan};

use super::held::under;
use super::read::{RING, exact_of};
use super::{Globe, Middle, three};
use crate::given::{Frame, Lattices};
use crate::map::ways::{V3, aside, dot, face_point, face_way, way_face};
use crate::tiles::{TileKey, finest};

/// A cell's side at its widest, m; a block's and a tile's, in cells.
pub const CELL: f64 = 5.6;
pub const BLOCK: i32 = 256;
pub const TILE: i32 = 64;
/// How many cells round a tile the trees' rule looks; the things' rule.
pub const BORDER: i32 = 8;
pub const ROUND: i32 = 2;
/// Small things' cells are so many times narrower.
pub const FINE: i32 = 4;
/// A tile's map is read exactly from nine places, so many cells round its middle: its border within them.
const READ_AT: f64 = (TILE / 2 + BORDER + 2) as f64;
/// Squares of the finest land along a face's side: what lies on it stands on their triangles.
const LEAVES: f64 = (32 * 3 * (1 << 16)) as f64;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
#[repr(i32)]
pub enum What {
    Trees = 0,
    Big = 1,
    Small = 2,
}
impl What {
    pub fn fine(self) -> i32 {
        if self == What::Small { FINE } else { 1 }
    }
}
/// A tile of cells: its face, its place among its face's tiles, what of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Tile {
    pub face: usize,
    pub i: i32,
    pub j: i32,
    pub what: What,
}

/// A place among the small things' cells, and how they lie round it: by it what is painted on the ground finds the cells its things lie in (frost's rings,
/// world/rules/stonePlaces.wgsl `frostRing_`).
#[derive(Clone, Copy, Debug)]
pub struct Among {
    pub face: usize,
    /// Its cell, and where in it, 0 to 1.
    pub cell: [i32; 2],
    pub within: [f64; 2],
    /// How many cells a metre along each of the two ways goes, by both of a cell's numbers.
    pub a_metre: [[f64; 2]; 2],
}

/// A planet's lattice, by its size.
#[derive(Clone, Copy, Debug)]
pub struct Lattice {
    /// Cells along a face's side.
    pub cells: i32,
    radius: f64,
    /// The finest of the map's levels its world has (`tiles::finest`).
    pub finest: u32,
}
impl Lattice {
    pub fn new(radius: f64) -> Lattice {
        let blocks = (PI / 2.0 * radius / (CELL * f64::from(BLOCK))).ceil();
        Lattice { cells: blocks as i32 * BLOCK, radius, finest: finest(radius / 1000.0) }
    }
    /// The same read by no finer a level of its map.
    pub(crate) fn no_finer(self, level: u32) -> Lattice {
        Lattice { finest: self.finest.min(level), ..self }
    }
    /// A cell's angle, radians.
    pub fn angle(self) -> f64 {
        PI / 2.0 / f64::from(self.cells)
    }
    /// How far along its face a place so many cells in is, from -1 to 1 (the cube's own plane).
    fn along(self, i: f64) -> f64 {
        tan(PI / 4.0 * (2.0 * i / f64::from(self.cells) - 1.0))
    }
    /// The way to a place of a face's cells, the map's frame.
    pub fn way(self, face: usize, i: f64, j: f64) -> V3 {
        face_way(face, (self.along(i) + 1.0) / 2.0, (self.along(j) + 1.0) / 2.0)
    }
    /// And back.
    pub fn cell(self, q: V3) -> (usize, f64, f64) {
        let (face, s, t) = way_face(q);
        let at = |s: f64| (atan(2.0 * s - 1.0) * 4.0 / PI + 1.0) * (f64::from(self.cells) / 2.0);
        (face, at(s), at(t))
    }
    /// How far apart two places so near are, by how many cells apart: √(E di² + 2F di dj + G dj²) m.
    pub fn metric(self, i: f64, j: f64) -> [f64; 3] {
        let (a, b) = (self.along(i), self.along(j));
        let (p, q) = (1.0 + a * a, 1.0 + b * b);
        let (r, s) = (self.radius * self.angle(), p + b * b);
        let k = r * r * p * q / (s * s);
        [k * p, -k * a * b, k * q]
    }
    /// Where a way of the map is among the small things' cells; `ways`: two level ways there, the map's. Right to its distance squared over the planet's
    /// radius, some millimetres 100 m on: asked again farther.
    pub fn among(self, q: V3, ways: [V3; 2]) -> Among {
        let ((face, i, j), fine) = (self.cell(q), f64::from(FINE));
        // (How a step of a cell lies on the ground there, m; past a face's edge as if it went on.)
        let step = |a: f64, b: f64| {
            let (to, from) = (self.way(face, i + a, j + b), self.way(face, i - a, j - b));
            core::array::from_fn(|k| self.radius * (to[k] - from[k]))
        };
        let (u, v) = (step(0.5, 0.0), step(0.0, 0.5));
        let (e, f, g) = (dot(u, u), dot(u, v), dot(v, v));
        let at = [i * fine, j * fine];
        Among {
            face,
            cell: at.map(|v| v.floor() as i32),
            within: at.map(|v| v - v.floor()),
            a_metre: ways.map(|w| [g * dot(w, u) - f * dot(w, v), e * dot(w, v) - f * dot(w, u)].map(|n| fine * n / (e * g - f * f))),
        }
    }
    fn middle(t: Tile) -> [f64; 2] {
        let one = |t: i32, fine: i32| (f64::from(t) + 0.5) * f64::from(TILE) / f64::from(fine);
        [one(t.i, t.what.fine()), one(t.j, t.what.fine())]
    }
    /// Where a way of the map is from a tile's middle, in cells, on its face.
    pub fn on(self, t: Tile, q: V3) -> [f64; 2] {
        let (_, i, j) = self.cell(q);
        let [a, b] = Lattice::middle(t);
        [i - a, j - b]
    }
    /// Which of the map's finest squares a tile's ground is read from, as far round it as its rule looks.
    pub fn reads(self, t: Tile, out: &mut Vec<TileKey>) {
        let (round, side) = (RING / (0.69 * CELL) + 16.0, f64::from(TILE) / f64::from(t.what.fine()));
        let at = |t: i32, k: usize| f64::from(t) * side - round + k as f64 / 4.0 * (side + 2.0 * round);
        under(self.finest, (0..25).map(|k| aside(self.way(t.face, at(t.i, k / 5), at(t.j, k % 5)), self.radius / 1000.0)), out);
    }
    /// The nine places a tile's map is read exactly from.
    pub fn read_at(self, t: Tile) -> [V3; 9] {
        let [i, j] = Lattice::middle(t);
        core::array::from_fn(|k| self.way(t.face, i + (k % 3) as f64 * READ_AT - READ_AT, j + (k / 3) as f64 * READ_AT - READ_AT))
    }
}

/// The tile of trees a way of the map is in, and where in it, in cells from its middle.
pub fn tile_at(lattice: Lattice, q: V3) -> (Tile, [f64; 2]) {
    let (face, i, j) = lattice.cell(q);
    let of = |v: f64| (v as i32).clamp(0, lattice.cells - 1) / TILE;
    let t = Tile { face, i: of(i), j: of(j), what: What::Trees };
    let [a, b] = Lattice::middle(t);
    (t, [i - a, j - b])
}

/// A tile as the rules are given it, its cells from `round` before its first; `high`: a height near its ground's, m.
pub fn give(globe: &Globe, t: Tile, round: i32, high: f64, f: &mut Frame, l: &mut Lattices) {
    let (lattice, fine) = (Lattice::new(globe.radius), t.what.fine());
    let [i, j] = Lattice::middle(t);
    let at = [lattice.along(i), lattice.along(j)];
    let on = |a: f64, b: f64| face_point(t.face, (a + 1.0) / 2.0, (b + 1.0) / 2.0);
    let (zero, one, two) = (on(0.0, 0.0), on(1.0, 0.0), on(0.0, 1.0));
    let less = |p: V3| three(globe.from_map(core::array::from_fn(|k| p[k] - zero[k])));
    let middle = globe.from_map(on(at[0], at[1]));
    let m = lattice.metric(i, j);
    let ways = lattice.read_at(t);
    (f.u_face, f.u_what, f.u_level, f.u_zero) = (t.face as i32, t.what as i32, lattice.finest as i32, 0);
    f.u_first = V2::new(t.i * TILE - round, t.j * TILE - round);
    f.u_tile = V2::new(t.i * TILE + TILE / 2, t.j * TILE + TILE / 2);
    (f.u_side, f.u_cells) = (1.0 / fine as f32, lattice.cells * fine);
    f.u_area = (sqrt(m[0] * m[2] - m[1] * m[1]) / f64::from(fine * fine)) as f32;
    f.u_metric = Three::from(m.map(|v| v as f32));
    f.u_at = V2::new(at[0] as f32, at[1] as f32);
    let in_leaf = at.map(|a| (((a + 1.0) / 2.0 * LEAVES) % 1.0) as f32);
    f.u_inLeaf = V2::new(in_leaf[0], in_leaf[1]);
    (f.u_a, f.u_b) = (less(one), less(two));
    let exact = exact_of(&ways, globe.radius, &globe.turn);
    globe.land_from(f, l, Middle { on: middle, way: ways[4], exact: exact.as_ref(), reach: 3000.0, high });
    globe.look_from(f, middle);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::ways::{cross, unit};

    /// Told once for a place, every place within 100 m of it is found in its own cell, to some millimetres; by an edge between two faces too, on its own side.
    #[test]
    fn places_near_one_are_found_among_the_cells() {
        for radius in [1_200_000.0, 6_371_000.0] {
            let lattice = Lattice::new(radius);
            for q in [[0.3, 0.8, -0.2], [-0.9, 0.1, 0.5], [0.2, -0.3, 0.7], [1.0, 0.999_99, 0.1]].map(unit) {
                let x = unit(cross(q, [0.1, 0.4, 0.9]));
                let ways = [x, cross(q, x)];
                let told = lattice.among(q, ways);
                for n in 0..24 {
                    let (far, round) = (100.0 * f64::from(n % 4 + 1) / 4.0, f64::from(n) * 0.7);
                    let by = [far * base::sums::cos(round), far * base::sums::sin(round)];
                    let (face, i, j) = lattice.cell(unit(core::array::from_fn(|k| q[k] + (by[0] * ways[0][k] + by[1] * ways[1][k]) / radius)));
                    if face != told.face {
                        continue;
                    }
                    for (k, so) in [i, j].map(|v| v * f64::from(FINE)).into_iter().enumerate() {
                        let found = f64::from(told.cell[k]) + told.within[k] + by[0] * told.a_metre[0][k] + by[1] * told.a_metre[1][k];
                        assert!((found - so).abs() < 2.0 * far * far / radius + 0.001, "{radius} {q:?} {by:?}: {found} for {so}");
                    }
                }
            }
        }
    }
}
