use base::num::V4;
use today::list;
use world::patch::stand::Cell;

pub const TILE: usize = 64;

pub fn cells_of(name: &str) -> Vec<Cell> {
    list::<[u32; 4]>(name).unwrap().into_iter().map(V4::from).collect()
}

#[derive(Default, Debug)]
pub struct Apart {
    pub today: usize,
    pub here: usize,
    pub missing: usize,
    pub added: usize,
    pub other: usize,
    pub high: f64,
}

/// Today's tile in its block, against ours: what stands in one and not in the other, what is another kind or age, how far apart their feet are.
pub fn compared(what: &str, today: &[Cell], ours: &[Cell], first: [usize; 2], t: &mut Apart) {
    // (A tree's kind, its age and its leaves; a thing's kind and its cover.)
    let mask = if what == "trees" { 0x1ffff } else { 0x7ff };
    for (k, b) in ours.iter().enumerate() {
        let a = today[(first[1] + k / TILE) % 256 * 256 + (first[0] + k % TILE) % 256];
        t.today += usize::from(a.w != 0);
        t.here += usize::from(b.w != 0);
        match (a.w != 0, b.w != 0) {
            (true, false) => t.missing += 1,
            (false, true) => t.added += 1,
            (true, true) => {
                t.other += usize::from(a.x != b.x || (a.z >> 7) & mask != (b.z >> 7) & mask);
                t.high = t.high.max(f64::from((f32::from_bits(a.y) - f32::from_bits(b.y)).abs()));
            }
            _ => {}
        }
    }
}
