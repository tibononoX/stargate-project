//! What stands in a tile of the lattice, worked out here by the same rules as the card's: what would grow or lie in each cell, then of those none that crowds
//! another that comes before it.
use base::num::{I8, M8, U8, V4, Wide};

use super::Globe;
use super::trees::{BORDER, ROUND, TILE, Tile, What, give};
use crate::given::{Block_, Frame, Lattices, Map_, World_};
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
    trees: Vec<Cell>,
    roofed: Vec<Cell>,
}
impl Default for Maker {
    fn default() -> Maker {
        use base::bytemuck::Zeroable;
        Maker { frame: Box::new(Frame::zeroed()), lattices: Lattices::zeroed(), grown: Vec::new(), trees: Vec::new(), roofed: Vec::new() }
    }
}
impl Maker {
    /// A tile from its world: `high`, a height near its ground's over the sea, m.
    pub fn make(&mut self, globe: &Globe, t: Tile, high: f64, read: Read<'_>, out: &mut Vec<Cell>) {
        if t.what == What::Big {
            // (What may grow there first: what lies big keeps off every tree's place.)
            give(globe, Tile { what: What::Trees, ..t }, 0, high, &mut self.frame, &mut self.lattices);
            globe.give(&mut self.frame);
            globe.look(&mut self.frame);
            grown(&self.frame, &self.lattices, read, ROUND, &mut self.trees);
        }
        give(globe, t, 0, high, &mut self.frame, &mut self.lattices);
        globe.give(&mut self.frame);
        globe.look(&mut self.frame);
        self.stood(t.what, read, out);
    }
    /// The same from what `frame` and `lattices` hold already, the trees round what lies big worked out.
    fn stood(&mut self, what: What, read: Read<'_>, out: &mut Vec<Cell>) {
        match what {
            What::Small => grown(&self.frame, &self.lattices, read, 0, out),
            What::Big => {
                grown(&self.frame, &self.lattices, read, ROUND, &mut self.grown);
                clear(&self.frame, read, [&self.grown, &self.trees], out);
            }
            What::Trees => {
                grown(&self.frame, &self.lattices, read, BORDER, &mut self.grown);
                storeys(&self.frame, read, &self.grown, &mut self.roofed, out);
            }
        }
    }
}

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
