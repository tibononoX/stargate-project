//! The Planet Viewer's map level by level (rust-plan/13, step 1: every level one land, each cell the mean of its sixteen of the next one,
//! `world::tiles::levels`; the owner, 2026-12-22: "Make sure the planet viewer will be updated to visualize those new changes"): what a level adds to the
//! land of the one before, read smoothly between its cells; its coast and its shelves, each level's cells as they are, and how much of the view they are at
//! each.
use world::map::WET;
use world::map::ways::{V3, aside, cell_of};
use world::tiles::{SIDE, TILE, TileKey};
use world::worlds::Mapped;

use super::near::{Kept, key_of, read};
use super::{Step, scaled};

/// What a level adds, m: under its parent's land, over it.
pub(crate) const ADDED: [(f64, [u8; 3]); 5] = [(-400.0, [20, 60, 150]), (-40.0, [130, 180, 225]), (0.0, [240, 238, 232]), (40.0, [240, 180, 110]), (400.0, [165, 60, 20])];
pub(crate) const COAST: [([u8; 3], &str); 4] =
    [([170, 160, 120], "land"), ([100, 225, 210], "its sea under 25 m deep"), ([50, 130, 190], "25 to 200 m: its shelves"), ([15, 35, 80], "deeper")];
/// How deep the first two of its sea's kinds go, m.
const DEEP: [f64; 2] = [25.0, 200.0];

/// Which levels' tiles a step reads besides the one it shows.
pub fn also(step: Step, level: u32) -> std::ops::Range<u32> {
    match step {
        Step::Added => level.max(2) - 1..level,
        Step::Coast => 1..level,
        _ => 0..0,
    }
}
/// The height of a level's cell a way is in (0: its map's), m over its sea; none where its tile is not at hand.
pub fn high(mapped: &Mapped, tiles: &Kept, level: u32, d: V3) -> Option<f64> {
    if level == 0 {
        return Some(f64::from(mapped.map.cells[4 * under(mapped, d)]));
    }
    let (key, x, y) = key_of(d, level, mapped.map.radius_km);
    let on = |v: f64, tile: u32| ((v - f64::from(tile * TILE)) as usize).min(TILE as usize - 1) + 1;
    tiles.get(&key).map(|t| f64::from(t.land[4 * (on(y, key.j) * SIDE + on(x, key.i))]))
}
/// The map's cell its finer levels' lie in there.
fn under(mapped: &Mapped, d: V3) -> usize {
    cell_of(aside(d, mapped.map.radius_km), mapped.map.size)
}
/// Which of `COAST` a height is there, its map's cell in its sea or not.
fn kind(mapped: &Mapped, d: V3, high: f64) -> usize {
    if high > 0.0 || mapped.map.wet[under(mapped, d) * WET] < -0.5 { 0 } else { 1 + DEEP.iter().filter(|m| -high >= **m).count() }
}
/// The land of the level before under the cell of a level a way is in (0: the map's own), m, between its cells: against the cell alone, a slope would show as
/// steps up and down in each. None where its tile is not at hand.
fn before(mapped: &Mapped, tiles: &Kept, level: u32, d: V3) -> Option<f64> {
    let (key, x, y) = key_of(d, level, mapped.map.radius_km);
    let (x, y) = ((x.floor() + 0.5) / 4.0, (y.floor() + 0.5) / 4.0);
    if level > 1 {
        let up = TileKey { level: level - 1, i: key.i / 4, j: key.j / 4, ..key };
        return tiles.get(&up).map(|t| read(&up, (x, y), &t.land, 0));
    }
    let size = mapped.map.size;
    Some(between(size, (x, y), |i, j| f64::from(mapped.map.cells[4 * (key.face as usize * size * size + j * size + i)])))
}
/// A number of a square's cells there, between them, `size` a side (their last at its edges).
fn between(size: usize, (x, y): (f64, f64), of: impl Fn(usize, usize) -> f64) -> f64 {
    let on = |v: f64| (v - 0.5).clamp(0.0, size as f64 - 1.001);
    let (u, v) = (on(x), on(y));
    let (a, b, fu, fv) = (u as usize, v as usize, u.fract(), v.fract());
    (of(a, b) * (1.0 - fu) + of(a + 1, b) * fu) * (1.0 - fv) + (of(a, b + 1) * (1.0 - fu) + of(a + 1, b + 1) * fu) * fv
}
/// A step's colour there from a level's cells.
pub fn coloured(step: Step, mapped: &Mapped, tiles: &Kept, level: u32, d: V3) -> Option<[u8; 3]> {
    let own = high(mapped, tiles, level, d)?;
    Some(match step {
        Step::Added => scaled(&ADDED, own - before(mapped, tiles, level, d)?),
        _ => COAST[kind(mapped, d, own)].0,
    })
}
/// The same of the whole planet, from its map's own cells: what each adds to its land four times coarser (each four by four's mean), read
/// between; its coast as they have it.
pub fn whole(step: Step, mapped: &Mapped, d: V3) -> [u8; 3] {
    let (size, c) = (mapped.map.size, cell_of(d, mapped.map.size));
    let at = |c: usize| f64::from(mapped.map.cells[4 * c]);
    if step == Step::Coast {
        return COAST[kind(mapped, d, at(c))].0;
    }
    let first = c / (size * size) * size * size;
    let mean = |i: usize, j: usize| (0..16).map(|k| at(first + (4 * j + k / 4) * size + 4 * i + k % 4)).sum::<f64>() / 16.0;
    let (x, y) = ((c % size) as f64 + 0.5, (c / size % size) as f64 + 0.5);
    scaled(&ADDED, at(c) - between(size / 4, (x / 4.0, y / 4.0), mean))
}
/// How much of the view is each of `COAST` (0 to 1), at each level to the one shown.
pub fn shares(mapped: &Mapped, tiles: &Kept, level: u32, ways: &[Option<V3>]) -> Vec<[f64; 4]> {
    let of = |level: u32| {
        let mut many = [0usize; 4];
        for d in ways.iter().step_by(3).flatten() {
            if let Some(high) = high(mapped, tiles, level, *d) {
                many[kind(mapped, *d, high)] += 1;
            }
        }
        many.map(|n| n as f64 / many.iter().sum::<usize>().max(1) as f64)
    };
    (1..=level).map(of).collect()
}
/// What is told of a place level by level, of those whose tiles are at hand: its cell's height there, and what that adds to its parent's.
pub fn told(mapped: &Mapped, tiles: &Kept, d: V3) -> Vec<(String, String)> {
    let mut out = Vec::new();
    for level in 0..=world::tiles::finest(mapped.map.radius_km) {
        let Some(own) = high(mapped, tiles, level, d) else { continue };
        let adds = level.checked_sub(1).and_then(|up| high(mapped, tiles, up, d)).map_or(String::new(), |up| format!(" · {:+.0} on its parent's", own - up));
        out.push((if level == 0 { "Its map".to_string() } else { format!("Its level {level}") }, format!("{own:.0} m{adds}")));
    }
    out
}
