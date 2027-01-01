//! What would grow in each cell of a world's tiles, worked out once and lent to all who read it. A tile's trees stand as those round it leave them room
//! (`patch::stand::storeys`), and what lies big keeps off them: each tile read 6,400 cells for its 4,096, those of its rim over again for every neighbour,
//! and what lies big there all of them once more, until 2026-12-31. Now a cell is always worked out as a cell of its own tile, whoever asks.
use std::sync::{Arc, Mutex, MutexGuard, PoisonError};

use base::held::held;

use crate::given::{Frame, Lattices};
use crate::patch::stand::{Cell, Maker};
use crate::patch::trees::{BORDER, ROUND, TILE, Tile, What};
use crate::tiles::{TileKey, TileNumbers};
use crate::worlds::{Ground, Placed};

/// Cells are worked out by blocks, so many along a side, as wide as a tile's rim is; so many blocks along a tile's.
pub const SIDE: i32 = BORDER;
pub const ACROSS: i32 = TILE / SIDE;
/// So many tiles' cells are kept, 64 KB each: the trees come nearest first, and round an eye with 6.5 km of them the next ring's tiles read the rims of
/// some 130 of the last.
const KEPT: usize = 192;

/// One tile's cells: which of its blocks are there, which somebody is at, a bit each.
struct Blocks {
    cells: Vec<Cell>,
    made: u64,
    asked: u64,
}
struct One {
    of: Tile,
    /// When it was asked for last.
    asked: u64,
    blocks: Arc<Mutex<Blocks>>,
}
#[derive(Default)]
struct Held {
    asks: u64,
    tiles: Vec<One>,
}
/// Only ever what would be worked out again, so any number of threads may read and fill it.
#[derive(Default)]
pub struct Grown(Mutex<Held>);

fn locked<T>(m: &Mutex<T>) -> MutexGuard<'_, T> {
    held(m).unwrap_or_else(PoisonError::into_inner)
}
impl Grown {
    /// A tile's cells, as far as they are there: in the room of the one asked for the longest ago, once so many are kept.
    fn of(&self, t: Tile) -> Arc<Mutex<Blocks>> {
        let mut held = locked(&self.0);
        held.asks += 1;
        let asked = held.asks;
        if let Some(one) = held.tiles.iter_mut().find(|o| o.of == t) {
            one.asked = asked;
            return one.blocks.clone();
        }
        let old = if held.tiles.len() < KEPT { None } else { held.tiles.iter().enumerate().min_by_key(|(_, o)| o.asked).map(|(k, _)| k) };
        let mut blocks = old.map(|k| held.tiles.swap_remove(k).blocks);
        // (Somebody may read it still: then it is let go once they are done.)
        match blocks.as_mut().and_then(Arc::get_mut) {
            Some(room) => {
                let room = room.get_mut().unwrap_or_else(PoisonError::into_inner);
                (room.made, room.asked) = (0, 0);
            }
            None => blocks = None,
        }
        let blocks = blocks.unwrap_or_else(|| Arc::new(Mutex::new(Blocks { cells: vec![Cell::default(); (TILE * TILE) as usize], made: 0, asked: 0 })));
        held.tiles.push(One { of: t, asked, blocks: blocks.clone() });
        blocks
    }
    /// The cells of a tile and of so many round it (`BORDER` at the most), row by row; past its face's edge nothing. Those not there yet are `made`: these
    /// blocks of this tile, among its cells. False: they could not be.
    pub fn round(&self, p: &Placed, t: Tile, round: i32, out: &mut Vec<Cell>, mut made: impl FnMut(Tile, u64, &mut [Cell]) -> bool) -> bool {
        let wide = TILE + 2 * round;
        out.clear();
        out.resize((wide * wide) as usize, Cell::default());
        let along = p.lattice.cells / TILE;
        let mut room = Vec::new();
        // (Its own first.)
        let mut left: Vec<(Tile, [i32; 2], u64)> = [4, 0, 1, 2, 3, 5, 6, 7, 8]
            .into_iter()
            .map(|k| [k % 3 - 1, k / 3 - 1])
            .map(|[a, b]| (Tile { i: t.i + a, j: t.j + b, ..t }, [a, b], read_of([a, b], round)))
            .filter(|(t, _, blocks)| *blocks != 0 && t.i.min(t.j) >= 0 && t.i.max(t.j) < along)
            .collect();
        // (What another is at is left to the last, and by then worked out here if it is still not there: nobody ever waits for anybody.)
        for last in [false, true] {
            for (t, at, wanted) in &mut left {
                let blocks = self.of(*t);
                let mine = {
                    let mut b = locked(&blocks);
                    let there = *wanted & b.made;
                    laid(&b.cells, there, *at, round, out);
                    *wanted &= !there;
                    let mine = if last { *wanted } else { *wanted & !b.asked };
                    b.asked |= mine;
                    mine
                };
                if mine == 0 {
                    continue;
                }
                room.resize((TILE * TILE) as usize, Cell::default());
                let there = made(*t, mine, &mut room);
                let mut b = locked(&blocks);
                if !there {
                    b.asked &= !mine;
                    return false;
                }
                cells_of(mine).for_each(|c| b.cells[c] = room[c]);
                b.made |= mine;
                laid(&b.cells, mine, *at, round, out);
                *wanted &= !mine;
            }
            left.retain(|l| l.2 != 0);
        }
        true
    }
}
/// The blocks a tile so many tiles off reads, a bit each.
fn read_of(at: [i32; 2], round: i32) -> u64 {
    let along = |at: i32, k: i32| (at * TILE + k * SIDE) < TILE + round && (at * TILE + (k + 1) * SIDE) > -round;
    (0..ACROSS * ACROSS).filter(|k| along(at[0], k % ACROSS) && along(at[1], k / ACROSS)).fold(0, |all, k| all | 1 << k)
}
/// The cells of these blocks, among their tile's.
fn cells_of(blocks: u64) -> impl Iterator<Item = usize> {
    (0..TILE * TILE).filter(move |c| blocks >> (c / TILE / SIDE * ACROSS + c % TILE / SIDE) & 1 != 0).map(|c| c as usize)
}
/// These blocks' cells of a tile so far off, put where they are among those of the tile asked for and round it.
fn laid(cells: &[Cell], blocks: u64, at: [i32; 2], round: i32, out: &mut [Cell]) {
    let wide = TILE + 2 * round;
    for c in cells_of(blocks) {
        let [x, y] = [at[0] * TILE + c as i32 % TILE + round, at[1] * TILE + c as i32 / TILE + round];
        if x.min(y) >= 0 && x.max(y) < wide {
            out[(y * wide + x) as usize] = cells[c];
        }
    }
}

/// A tile's numbers and the land's squares it reads, as the card is told them.
pub type Told<'a> = (&'a Frame, &'a Lattices, &'a [TileKey]);
/// One who works out what stands in a tile's cells, in a room of its own.
#[derive(Default)]
pub struct Grower {
    pub maker: Maker,
    keys: Vec<TileKey>,
    /// The squares read last.
    read: Vec<(TileKey, Arc<TileNumbers>)>,
    trees: Vec<Cell>,
}
impl Grower {
    /// The land's squares a tile reads.
    pub fn squares(&mut self, p: &Placed, t: Tile) -> &[(TileKey, Arc<TileNumbers>)] {
        p.lattice.reads(t, &mut self.keys);
        // (Those it read before let go first: their room is another's.)
        self.read.clear();
        self.read.extend(self.keys.iter().map(|key| (*key, p.mapped.square(*key))));
        &self.read
    }
    /// A height near a tile's ground's, m.
    fn high(p: &Placed, t: Tile) -> f64 {
        let wide = f64::from(TILE) / f64::from(t.what.fine());
        let middle = |v: i32| (f64::from(v) + 0.5) * wide;
        p.high(p.globe.from_map(p.lattice.way(t.face, middle(t.i), middle(t.j))))
    }
    /// A tile of trees' numbers worked out, for whoever works out elsewhere what would grow there and `BORDER` cells round it: the card (`told`).
    pub fn tell(&mut self, p: &Placed, t: Tile) {
        let t = Tile { what: What::Trees, ..t };
        p.lattice.reads(t, &mut self.keys);
        self.maker.give(&p.globe, t, Grower::high(p, t));
        let first = &mut self.maker.frame.u_first;
        (first.x, first.y) = (first.x - BORDER, first.y - BORDER);
    }
    /// Those told last, with the land's squares it reads.
    pub fn told(&self) -> (&Frame, &Lattices, &[TileKey]) {
        (&self.maker.frame, &self.maker.lattices, &self.keys)
    }
    /// What stands in each cell of a tile of trees, by what would grow there and `BORDER` cells round it (`told`), as `make`. False: its squares are not there.
    pub fn make_of(&mut self, p: &Placed, t: Tile, trees: &[Cell], out: &mut Vec<Cell>) -> bool {
        let there = self.given(p, Tile { what: What::Trees, ..t }, |maker, ground| maker.trees(ground.read(p), trees, out));
        if there {
            out.retain(|c| c.w != 0);
        }
        there
    }
    /// `work` done with a tile's numbers given and its squares held. False: they are not there.
    fn given(&mut self, p: &Placed, t: Tile, work: impl FnOnce(&mut Maker, &Ground)) -> bool {
        self.squares(p, t);
        let (squares, maker) = (&self.read, &mut self.maker);
        Ground::lent(p, |ground| {
            if !ground.hold_for(p, t, |k| squares.iter().find(|s| s.0 == k).map(|s| &*s.1)) {
                return false;
            }
            maker.give(&p.globe, t, Grower::high(p, t));
            work(maker, ground);
            true
        })
    }
    /// What stands in each of a tile's cells, those with nothing left out. False: its squares are not there.
    pub fn make(&mut self, p: &Placed, t: Tile, out: &mut Vec<Cell>) -> bool {
        let mut trees = std::mem::take(&mut self.trees);
        let round = if t.what == What::Trees { BORDER } else { ROUND };
        let there = (t.what == What::Small || self.trees(p, t, round, &mut trees))
            && self.given(p, t, |maker, ground| match t.what {
                What::Trees => maker.trees(ground.read(p), &trees, out),
                What::Big => maker.big(ground.read(p), &trees, out),
                What::Small => maker.small(ground.read(p), out),
            });
        self.trees = trees;
        if there {
            out.retain(|c| c.w != 0);
        }
        there
    }
    /// What trees would grow in a tile's cells and in so many round it, before any gives way to another.
    pub fn trees(&mut self, p: &Placed, t: Tile, round: i32, out: &mut Vec<Cell>) -> bool {
        p.grown.round(p, Tile { what: What::Trees, ..t }, round, out, |t, blocks, cells| self.given(p, t, |maker, ground| maker.blocks(ground.read(p), blocks, cells)))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A tile reads all of its own blocks, those of its neighbours that touch its rim, and no more.
    #[test]
    fn a_rim_is_its_neighbours_nearest_blocks() {
        let many = |at, round| read_of(at, round).count_ones() as i32;
        for round in [ROUND, BORDER] {
            assert_eq!(many([0, 0], round), ACROSS * ACROSS);
            for (at, blocks) in [([1, 0], ACROSS), ([0, -1], ACROSS), ([-1, 1], 1)] {
                assert_eq!(many(at, round), blocks, "{at:?}");
            }
        }
        assert_eq!(read_of([1, 0], 0), 0);
        assert_eq!(read_of([-1, -1], ROUND), 1 << 63);
        assert_eq!(cells_of(1 | 1 << 63).count() as i32, 2 * SIDE * SIDE);
    }
}
