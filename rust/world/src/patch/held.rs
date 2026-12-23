//! The map's finest squares round a place, as the rules read them: a few, copied beside one another for one who reads them alone (a thread, the feet).
use base::bytemuck;
use base::num::V4;

use crate::given::Map_;
use crate::map::ways::{V3, way_face};
use crate::tiles::{CELLS, LEVELS, RIVERS_KEPT, SIDE, TileKey, TileNumbers, level_size};

/// The numbers of a square: its land, its water, three rivers beside, four a cell each.
const KINDS: usize = 2 + RIVERS_KEPT;
const NUMBERS: usize = KINDS * CELLS;
const TILE: usize = crate::tiles::TILE as usize;
/// Squares along a face's side at the finest level.
const ACROSS: usize = level_size(LEVELS) as usize / TILE;
/// How many a reader holds: a place by a corner of the cube reads six at most.
pub const SLOTS: usize = 8;

/// Which squares of a world's finest level hold these ways (as the map is read: aside) and a cell round them; none if it has no finer levels.
pub fn under(finest: u32, ways: impl Iterator<Item = V3>, out: &mut Vec<TileKey>) {
    out.clear();
    if finest > 0 {
        under_at(finest, ways, out);
    }
}
/// The same of a level, added to the list.
pub fn under_at(level: u32, ways: impl Iterator<Item = V3>, out: &mut Vec<TileKey>) {
    let mut boxes: [Option<[f64; 4]>; 6] = [None; 6];
    let cells = f64::from(level_size(level));
    let across = level_size(level) as usize / TILE;
    for q in ways {
        let (face, s, t) = way_face(q);
        let (x, y) = (s * cells - 0.5, t * cells - 0.5);
        let b = boxes[face].get_or_insert([x, x, y, y]);
        *b = [b[0].min(x), b[1].max(x), b[2].min(y), b[3].max(y)];
    }
    let at = |v: f64| ((v / TILE as f64).floor().max(0.0) as usize).min(across - 1) as u32;
    for (face, b) in boxes.into_iter().enumerate() {
        let Some([x0, x1, y0, y1]) = b else { continue };
        for i in at(x0 - 1.0)..=at(x1 + 1.0) {
            out.extend((at(y0 - 1.0)..=at(y1 + 1.0)).map(|j| TileKey { level, face: face as u32, i, j }));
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
    pub fn hold<'a>(&mut self, keys: &[TileKey], of: impl Fn(TileKey) -> Option<&'a TileNumbers>) -> bool {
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
            let kinds = from.land.chunks_exact(4 * CELLS).chain(from.water.chunks_exact(4 * CELLS));
            for (kind, from) in kinds.take(KINDS).enumerate() {
                bytemuck::cast_slice_mut(&mut self.tiles[(kind * SLOTS + slot) * CELLS..][..CELLS]).copy_from_slice(from);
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
