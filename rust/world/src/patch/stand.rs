//! What stands in a tile of the lattice, worked out here by the same rules as the card's: what would grow or lie in each cell, then of those none that crowds
//! another that comes before it.
use base::num::{I8, M8, U8, V4, Wide};

use super::Globe;
use crate::caves::bare::Bare;
use super::trees::{BORDER, ROUND, TILE, Tile, give};
use crate::grown::{ACROSS, SIDE};
use crate::given::{Block_, Frame, Lattices, Map_, World_};
use crate::numbers::stones::size_of;
use crate::{lies, places, roof, under};

/// A cell, as the rules leave it: its place in its block, its foot's height (a float's bits), its size and kind, how it lies; the last 0 where nothing stands.
pub type Cell = V4<u32>;

/// What a world's rules read of it near a place: its numbers, its map, the map's finest squares there by place (`held::Reader`).
#[derive(Clone, Copy)]
pub struct Read<'a> {
    pub numbers: &'a World_,
    pub cells: &'a [V4<f32>],
    pub climate: &'a [V4<f32>],
    pub map: &'a Map_,
    pub tiles: &'a [V4<f32>],
    pub places: &'a [u32],
}

/// One who works tiles out, in a room of its own: no memory asked once it has made one of each.
pub struct Maker {
    pub frame: Box<Frame>,
    pub lattices: Lattices,
    grown: Vec<Cell>,
    roofed: Vec<Cell>,
    wide: Vec<f64>,
    /// Who keeps its caves' mouths bare.
    pub bare: Bare,
}
impl Default for Maker {
    fn default() -> Maker {
        use base::bytemuck::Zeroable;
        Maker { frame: Box::new(Frame::zeroed()), lattices: Lattices::zeroed(), grown: Vec::new(), roofed: Vec::new(), wide: Vec::new(), bare: Bare::default() }
    }
}
impl Maker {
    /// A tile's numbers, from its world: what is worked out next is its. `high`, a height near its ground's over the sea, m.
    pub fn give(&mut self, globe: &Globe, t: Tile, high: f64) {
        give(globe, t, 0, high, &mut self.frame, &mut self.lattices);
        globe.give(&mut self.frame);
        globe.look(&mut self.frame);
    }
    /// What would grow in these of its blocks (`grown::SIDE` cells along a side, a bit each), each put in its place among a tile's cells.
    pub fn blocks(&self, r: Read<'_>, which: u64, out: &mut [Cell]) {
        let mut s = places::eight::State::new(&self.frame, r.numbers, &self.lattices, r.map, r.cells, r.climate, r.tiles, r.places);
        for k in (0..ACROSS * ACROSS).filter(|k| which >> k & 1 != 0) {
            let (a, from) = (k % ACROSS * SIDE, k / ACROSS * SIDE);
            for b in from..from + SIDE {
                s.grownCell(M8::all(true), i32::lanes(|n| a + n as i32), b);
                let parts = [s.o.x, s.o.y, s.o.z, s.o.w].map(U8::array);
                let row = &mut out[(b * TILE + a) as usize..][..SIDE as usize];
                row.iter_mut().enumerate().for_each(|(n, c)| *c = Cell::from(parts.map(|p| p[n])));
            }
        }
    }
    /// A tile's small things.
    pub fn small(&mut self, read: Read<'_>, out: &mut Vec<Cell>) {
        grown(&self.frame, &self.lattices, read, 0, out);
        apart(&self.frame, read.numbers, &mut self.wide, out);
    }
    /// Its big ones, by the trees that would grow there (`ROUND` round).
    pub fn big(&mut self, read: Read<'_>, trees: &[Cell], out: &mut Vec<Cell>) {
        grown(&self.frame, &self.lattices, read, ROUND, &mut self.grown);
        clear(&self.frame, read, [&self.grown, trees], out);
    }
    /// Its trees, by those that would grow there (`BORDER` round).
    pub fn trees(&mut self, read: Read<'_>, trees: &[Cell], out: &mut Vec<Cell>) {
        storeys(&self.frame, read, trees, &mut self.roofed, out);
    }
}
/// (A block's row is worked out at once.)
const _: () = assert!(SIDE == 8);

/// How many cells round a tile the lower storey looks: the roof is worked out so far out.
const UNDER: i32 = 3;

/// What would grow or lie in each cell of a tile and in so many round it.
pub fn grown(frame: &Frame, lattices: &Lattices, r: Read<'_>, border: i32, out: &mut Vec<Cell>) {
    let frame = from(frame, border);
    let mut s = places::eight::State::new(&frame, r.numbers, lattices, r.map, r.cells, r.climate, r.tiles, r.places);
    square((TILE + 2 * border) as usize, out, |on, a, b| {
        s.grownCell(on, a, b);
        s.o
    });
}
/// Of the trees that would grow (`BORDER` round): the roof's, then under it the lower storey's.
pub fn storeys(frame: &Frame, r: Read<'_>, grown: &[Cell], roofed: &mut Vec<Cell>, out: &mut Vec<Cell>) {
    let f = from(frame, UNDER);
    let block = Block_ { wide: TILE + 2 * BORDER, treesWide: 0, zero: 0, pad: 0 };
    let mut s = roof::eight::State::new(&f, r.numbers, &block, grown);
    square((TILE + 2 * UNDER) as usize, roofed, |on, a, b| {
        s.roofCell(on, a, b);
        s.o
    });
    let block = Block_ { wide: TILE + 2 * UNDER, ..block };
    let mut s = under::eight::State::new(frame, r.numbers, &block, roofed);
    square(TILE as usize, out, |on, a, b| {
        s.underCell(on, a, b);
        s.o
    });
}
/// Of what may lie big (`ROUND` round, and the trees as far): what is clear.
pub fn clear(frame: &Frame, r: Read<'_>, [grown, trees]: [&[Cell]; 2], out: &mut Vec<Cell>) {
    let f = from(frame, ROUND);
    let wide = TILE + 2 * ROUND;
    let block = Block_ { wide, treesWide: wide, zero: 0, pad: 0 };
    let mut s = lies::eight::State::new(&f, r.numbers, &block, grown, trees);
    square(TILE as usize, out, |on, a, b| {
        s.liesCell(on, a, b);
        s.o
    });
}
/// Nearer than so much of half their sizes together, two stones would lie in one another: they are narrower than they are long.
const MEET: f64 = 0.8;
/// Of a tile's small stones, each may lie anywhere in its cell, its edges over it (kept inside, they stood in rows: the owner, 2026-12-24, "Some faint
/// grid-like pattern is still visible"): of two that would lie in one another, the smaller is left out. `wide`: room for their sizes, m. (Across a tile's
/// edge none is looked at: its neighbour's are not at hand.)
fn apart(frame: &Frame, numbers: &World_, wide: &mut Vec<f64>, cells: &mut [Cell]) {
    let (side, m) = (TILE as usize, frame.u_metric);
    // (A big cell's, of which a small one is so much.)
    let [e, f, g] = [m.x, m.y, m.z].map(|v| f64::from(v) * f64::from(frame.u_side * frame.u_side));
    wide.clear();
    wide.extend(cells.iter().map(|c| if c.w == 0 { 0.0 } else { size_of(numbers, ((c.z >> 7) & 63) as usize, c.z).unwrap_or(0.0) }));
    let within = |c: &Cell| [c.x & 255, (c.x >> 16) & 255].map(|v| f64::from(v) / 256.0);
    for k in 0..cells.len() {
        let (a, b) = (k % side, k / side);
        // (Each pair once: the next in its row, the three under it.)
        for (da, db) in [(1i32, 0usize), (-1, 1), (0, 1), (1, 1)] {
            let (Some(to), true) = (a.checked_add_signed(da as isize).filter(|to| *to < side), b + db < side) else { continue };
            let n = (b + db) * side + to;
            if wide[k] <= 0.0 || wide[n] <= 0.0 {
                continue;
            }
            let ([x, y], [u, v]) = (within(&cells[k]), within(&cells[n]));
            let (x, y) = (f64::from(da) + u - x, db as f64 + v - y);
            let near = MEET * (wide[k] + wide[n]) / 2.0;
            if e * x * x + 2.0 * f * x * y + g * y * y < near * near {
                cells[if wide[k] < wide[n] { k } else { n }].w = 0;
            }
        }
    }
}
/// A tile's numbers, its first cell so many before it.
fn from(frame: &Frame, border: i32) -> Frame {
    let mut f = *frame;
    f.u_first.x -= border;
    f.u_first.y -= border;
    f
}
/// Every cell of a square, eight at a time.
fn square(side: usize, out: &mut Vec<Cell>, mut f: impl FnMut(M8, I8, i32) -> V4<U8>) {
    out.clear();
    for b in 0..side {
        for a in (0..side).step_by(8) {
            let lanes = (side - a).min(8);
            let v = f(M8::of(core::array::from_fn(|k| k < lanes)), i32::lanes(|k| (a + k.min(lanes - 1)) as i32), b as i32);
            let parts = [v.x, v.y, v.z, v.w].map(U8::array);
            out.extend((0..lanes).map(|k| Cell::from(parts.map(|p| p[k]))));
        }
    }
}
