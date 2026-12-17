use core::f64::consts::PI;

use super::marks::Marks;
use super::valleys::width_of;
use super::water::{WATER, Water};
use super::ways::{CHANNELS, Grid, beside};

/// Numbers a cell of `GlobeMap::wet`: the surface of its sea or its lake there (m over the sea; far under any ground where there is none, `DRY`, but next to
/// the sea its level, next to a lake a little under its own ground); how much of it a river covers; whether it is salt, or under 0 how much its ground is
/// loess; its bare gravel, none at the first level.
pub const WET: usize = 4;
pub const DRY: f32 = -30_000.0;
/// Loess so thick (m) and more colours its ground wholly.
pub const LOESS_SHOWS: f64 = 60.0;
/// Its land over its sea where that ends before a hollow lower than it, m, past what its low coasts rise and fall by.
pub const SEA_OVER: f64 = 6.0;
/// Next to a lake, its surface so far under its own ground, m.
const SHORE: f64 = 50.0;
/// How far inland its finer levels' sea may come past where the first has its coast, its cells.
const INLETS: usize = 4;

/// Its water as it is drawn.
pub fn wet_of(w: &Water, cells: &[f32], marks: &Marks, grid: &Grid, radius_km: f64) -> Vec<f32> {
    let cell_m = ((PI / 2.0) * radius_km * 1000.0) / grid.size as f64;
    let of = |c: usize| {
        let next = || beside(&grid.neighbours, c);
        let surface = match w.lake_of(c) {
            _ if w.is_ocean(c) || next().any(|b| w.is_ocean(b)) => 0.0,
            Some(l) if w.stands(c) => l.level as f32,
            _ if next().any(|b| w.stands(b)) => (f64::from(cells[c * CHANNELS]) - SHORE) as f32,
            _ => DRY,
        };
        let river = if w.is_ocean(c) { 0.0 } else { (width_of(f64::from(w.flow[c])) / cell_m).min(1.0) };
        let loess = f64::from(marks.loess[c]);
        let salt = match () {
            () if w.channels[c * WATER + 1] > 0.0 => 1.0,
            () if loess > 0.0 => -(loess / LOESS_SHOWS).min(1.0),
            () => 0.0,
        };
        [surface, river as f32, salt as f32, 0.0]
    };
    (0..grid.len()).flat_map(of).collect()
}
/// Its water's surface as its finer levels read it: the first level's, its sea's level so much further in; not in a hollow of its own under its sea's level,
/// which stays dry.
pub fn inlets_of(drawn: &[f32], cells: &[f32], grid: &Grid) -> Vec<f32> {
    let mut out: Vec<f32> = drawn.iter().step_by(WET).copied().collect();
    let mut seen = vec![false; out.len()];
    let mut from: Vec<usize> = (0..out.len()).filter(|c| out[*c] == 0.0).collect();
    for _ in 0..INLETS {
        let mut reached = Vec::new();
        for b in from.iter().flat_map(|c| beside(&grid.neighbours, *c)) {
            if seen[b] || out[b] != DRY {
                continue;
            }
            seen[b] = true;
            if cells[b * CHANNELS] >= 0.0 {
                reached.push(b);
            }
        }
        reached.iter().for_each(|c| out[*c] = 0.0);
        from = reached;
    }
    out
}
