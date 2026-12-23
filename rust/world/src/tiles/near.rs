//! A world's finest squares as its trees and things read them, a tile at a time on any thread: each made once and shared. One is some 24 km wide on a
//! planet and a tile of trees 358 m, so that the 1,360 tiles within 6.5 km of an eye read one to four of them; until 2026-12-23 each tile made its own,
//! twice: a third of what a tile took, 17 ms of 50.
use std::sync::{Arc, Mutex, PoisonError};

use base::held::held;

use super::{TileKey, TileNumbers};

/// Kept by where they lie, 4 by 4 of them apart, two faces of the cube: more than a tile reads, and than lie within the trees' reach of an eye on any
/// world whose squares are as wide as `READ_KM` says. Some 350 KB each.
const APART: u32 = 4;
const FACES: u32 = 2;

type Slot = Mutex<Option<(TileKey, Arc<TileNumbers>)>>;
/// Only ever what would be worked out again, so any number of threads may read and fill it: who asks for one being made waits for it.
pub struct Near(Vec<Slot>);
impl Near {
    pub(super) fn new() -> Near {
        Near((0..FACES * APART * APART).map(|_| Mutex::default()).collect())
    }
    /// A square, `made` if it is not the one kept in its place: into the room of the one it takes the place of, if nobody reads that any more.
    pub(crate) fn square(&self, key: TileKey, made: impl FnOnce(&mut TileNumbers)) -> Arc<TileNumbers> {
        let k = ((key.face % FACES) * APART + key.j % APART) * APART + key.i % APART;
        let mut slot = held(&self.0[k as usize]).unwrap_or_else(PoisonError::into_inner);
        if let Some((_, square)) = slot.as_ref().filter(|s| s.0 == key) {
            return square.clone();
        }
        // (Taken out while it is made: a making that fails leaves none.)
        let mut square = slot.take().map_or_else(Arc::default, |s| s.1);
        if let Some(room) = Arc::get_mut(&mut square) {
            made(room);
        } else {
            let mut room = TileNumbers::default();
            made(&mut room);
            square = Arc::new(room);
        }
        *slot = Some((key, square.clone()));
        square
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use core::sync::atomic::{AtomicUsize, Ordering::Relaxed};

    #[test]
    fn a_square_is_made_once_whoever_asks() {
        let (near, made) = (Near::new(), AtomicUsize::new(0));
        let ask = |i: u32| {
            near.square(TileKey { level: 4, face: 1, i, j: 7 }, |t| {
                made.fetch_add(1, Relaxed);
                t.land.clear();
                t.land.push(i as f32);
            })
        };
        std::thread::scope(|s| (0..8).for_each(|k| drop(s.spawn(move || assert_eq!(ask(20 + k % 2).land, [(20 + k % 2) as f32])))));
        assert_eq!(made.load(Relaxed), 2, "one each");
        // (Another in its place: what is still read stays as it was, and it is made again when it is asked for again.)
        let was = ask(20);
        assert_eq!((ask(24).land[0], was.land[0], ask(20).land[0]), (24.0, 20.0, 20.0));
        assert_eq!(made.load(Relaxed), 4);
    }
}
