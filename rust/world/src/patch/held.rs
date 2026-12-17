//! The map's finest squares round a place, as the rules read them: a few, copied beside one another for one who reads them alone (a thread, the feet).
use base::num::V4;

use super::read::{LEVELS, level_size};
use crate::given::Map_;
use crate::map::ways::{V3, way_face};

/// Cells along a square's side; with one more all round; the numbers of one: its land, its water, three rivers beside, four a cell each.
pub const TILE: usize = 64;
pub const SIDE: usize = TILE + 2;
pub const KINDS: usize = 5;
pub const NUMBERS: usize = KINDS * SIDE * SIDE;
/// Squares along a face's side at the finest level.
const ACROSS: usize = level_size(LEVELS) / TILE;
/// How many a reader holds: a place by a corner of the cube reads six at most.
pub const SLOTS: usize = 8;

/// A square of a finer level: its level (1 on), its face, which along it and down it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
pub struct TileKey {
    pub level: u32,
    pub face: u32,
    pub i: u32,
    pub j: u32,
}
/// Which squares of the finest level hold these ways (as the map is read: aside) and a cell round them.
pub fn under(ways: impl Iterator<Item = V3>, out: &mut Vec<TileKey>) {
    out.clear();
    let mut boxes: [Option<[f64; 4]>; 6] = [None; 6];
    let cells = level_size(LEVELS) as f64;
    for q in ways {
        let (face, s, t) = way_face(q);
        let (x, y) = (s * cells - 0.5, t * cells - 0.5);
        let b = boxes[face].get_or_insert([x, x, y, y]);
        *b = [b[0].min(x), b[1].max(x), b[2].min(y), b[3].max(y)];
    }
    let at = |v: f64| ((v / TILE as f64).floor().max(0.0) as usize).min(ACROSS - 1) as u32;
    for (face, b) in boxes.into_iter().enumerate() {
        let Some([x0, x1, y0, y1]) = b else { continue };
        for i in at(x0 - 1.0)..=at(x1 + 1.0) {
            out.extend((at(y0 - 1.0)..=at(y1 + 1.0)).map(|j| TileKey { level: LEVELS, face: face as u32, i, j }));
        }
    }
}

pub struct Reader {
    pub map: Map_,
    pub tiles: Vec<V4<f32>>,
    /// By place, a byte each: its square's slot, counted from 1.
    pub places: Vec<u32>,
    held: [Option<TileKey>; SLOTS],
}
impl Reader {
    /// `size`: cells along a side of a face of the whole map.
    pub fn new(size: usize) -> Reader {
        let map = Map_ { size: size as i32, side: SIDE as i32, whereSide: ACROSS as i32, slots: SLOTS as i32 };
        Reader { map, tiles: vec![V4::all(0.0); SLOTS * NUMBERS], places: vec![0; (6 * LEVELS as usize * ACROSS * ACROSS).div_ceil(4)], held: [None; SLOTS] }
    }
    fn tell(&mut self, k: TileKey, slot: u32) {
        let at = (((k.level as usize - 1) * 6 + k.face as usize) * ACROSS + k.j as usize) * ACROSS + k.i as usize;
        let (word, by) = (&mut self.places[at / 4], 8 * (at % 4));
        *word = (*word & !(255 << by)) | (slot << by);
    }
    /// These and no others, each copied if it was not there. False: one is missing, or they are too many; it then holds what it could.
    pub fn hold<'a>(&mut self, keys: &[TileKey], of: impl Fn(TileKey) -> Option<&'a [V4<f32>]>) -> bool {
        for slot in 0..SLOTS {
            if let Some(k) = self.held[slot].filter(|k| !keys.contains(k)) {
                self.held[slot] = None;
                self.tell(k, 0);
            }
        }
        let mut all = true;
        for key in keys {
            if self.held.contains(&Some(*key)) {
                continue;
            }
            let (Some(slot), Some(from)) = (self.held.iter().position(Option::is_none), of(*key)) else {
                all = false;
                continue;
            };
            for (kind, from) in from.chunks_exact(SIDE * SIDE).enumerate() {
                self.tiles[(kind * SLOTS + slot) * SIDE * SIDE..][..SIDE * SIDE].copy_from_slice(from);
            }
            self.held[slot] = Some(*key);
            self.tell(*key, slot as u32 + 1);
        }
        all
    }
    /// Nothing held any more: another world's are to come.
    pub fn clear(&mut self) {
        self.hold(&[], |_| None);
    }
}
