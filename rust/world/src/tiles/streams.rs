//! The rivers' pieces of a world's cells, worked out once and lent to every square that reads them. A square is told the streams of the cells round its own
//! too (`tiles/lists.rs` `around`): one of the finest has 16 cells of the finest streams and reads some 120. Each worked all of its own out, the half of
//! what a square took, until 2026-12-31.
use std::sync::{Mutex, MutexGuard, PoisonError};

use base::held::held;
use base::num::V4;

use super::twigs::{Spot, TRIBUTARIES};

/// Cells are kept by blocks, so many along a side.
const SIDE: u32 = 8;
/// Blocks are kept by where they lie, so many by so many of them apart, each level's cells for each number of levels a square shows: some 8 KB each, a
/// square's a dozen of them, one of the first level's sixty.
const APART: u32 = 16;
/// The faces of the cube lie so many blocks beside one another there.
const FACES: u32 = 5;
const KINDS: u32 = (TRIBUTARIES + 1) * (TRIBUTARIES + 2) / 2;

#[derive(Default)]
struct Block {
    /// Which it is: its face, along, down, counted from 1.
    of: [u32; 3],
    /// Which of its cells are there, a bit each; where in `pieces` each one's begin and end.
    there: u64,
    spans: Vec<[u32; 2]>,
    pieces: Vec<V4<f32>>,
}
/// Only ever what would be worked out again, so any number of threads may read and fill it: nobody waits for anybody but as long as a copy takes.
pub struct Streams(Vec<Mutex<Block>>);

impl Streams {
    pub(super) fn new() -> Streams {
        Streams((0..KINDS * APART * APART).map(|_| Mutex::default()).collect())
    }
    /// The block a cell is in, for squares that show `most` levels of streams; which it is; the cell's place in it.
    fn block(&self, p: Spot, most: u32) -> (MutexGuard<'_, Block>, [u32; 3], usize) {
        let [i, j] = [p.i / SIDE, p.j / SIDE];
        let kind = most * (most + 1) / 2 + p.level;
        let at = (kind * APART + j % APART) * APART + (i + FACES * p.face) % APART;
        (held(&self.0[at as usize]).unwrap_or_else(PoisonError::into_inner), [p.face + 1, i, j], (p.j % SIDE * SIDE + p.i % SIDE) as usize)
    }
    /// A cell's pieces put after those of `out`, if they are kept.
    pub(super) fn lent(&self, p: Spot, most: u32, out: &mut Vec<V4<f32>>) -> bool {
        let (block, of, k) = self.block(p, most);
        let there = block.of == of && block.there >> k & 1 == 1;
        if there {
            let [from, to] = block.spans[k];
            out.extend_from_slice(&block.pieces[from as usize..to as usize]);
        }
        there
    }
    /// A cell's pieces kept, in the room of the block that was in its place.
    pub(super) fn keep(&self, p: Spot, most: u32, pieces: &[V4<f32>]) {
        let (mut block, of, k) = self.block(p, most);
        if block.of != of {
            (block.of, block.there) = (of, 0);
            block.pieces.clear();
        }
        if block.there >> k & 1 == 0 {
            block.spans.resize((SIDE * SIDE) as usize, [0; 2]);
            let from = block.pieces.len() as u32;
            block.pieces.extend_from_slice(pieces);
            block.spans[k] = [from, block.pieces.len() as u32];
            block.there |= 1 << k;
        }
    }
    /// How much memory it keeps, bytes.
    pub fn held(&self) -> usize {
        let of = |b: &Mutex<Block>| held(b).unwrap_or_else(PoisonError::into_inner).pieces.capacity() * size_of::<V4<f32>>();
        self.0.iter().map(of).sum()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Each cell's own come back, of its own level, of its own number of levels shown; none once another block has taken their place.
    #[test]
    fn a_cell_s_pieces_come_back() {
        let streams = Streams::new();
        let one = |v: f32| vec![V4::new(v, 0.0, 0.0, 0.0); 5];
        let mut n = 0.0;
        let mut all = Vec::new();
        for most in 0..=TRIBUTARIES {
            for level in 0..=most {
                for (face, i, j) in [(0, 0, 0), (0, 7, 7), (0, 8, 7), (3, 90, 61)] {
                    n += 1.0;
                    all.push((Spot { level, face, i, j }, most, one(n)));
                }
            }
        }
        let read = |p: Spot, most: u32| {
            let mut out = Vec::new();
            streams.lent(p, most, &mut out).then_some(out)
        };
        all.iter().for_each(|(p, most, of)| {
            assert!(read(*p, *most).is_none(), "{p:?}");
            streams.keep(*p, *most, of);
        });
        all.iter().for_each(|(p, most, of)| assert!(read(*p, *most).is_some_and(|o| o == *of), "{p:?}, {most} levels shown"));
        // (One with none is known to have none.)
        let bare = Spot { level: 0, face: 0, i: 3, j: 0 };
        streams.keep(bare, 0, &[]);
        assert!(read(bare, 0).is_some_and(|o| o.is_empty()));
        streams.keep(Spot { level: 0, face: 0, i: SIDE * APART, j: 0 }, 0, &one(0.5));
        assert!(read(all[0].0, 0).is_none() && read(all[1].0, 0).is_none() && read(all[2].0, 0).is_some());
    }
}
