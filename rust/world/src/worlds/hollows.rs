//! Where a gate could stand within high land (docs/rust-plan/29-where-gates-stand.md, GP8): on the floors of its valleys, between two walls, looking along them; over its drops, a canyon's rim or a
//! great slope's edge, looking out. Told from one of its finest squares alone, 1.6 km a cell on the Earth: what stands within some 8 km of each of its cells.
use core::f64::consts::PI;

use super::view::rises;
use crate::map::ways::{V3, face_way, laid};
use crate::tiles::{SIDE, TILE, TileKey, TileNumbers, level_size};

/// A place in one, and one it looks towards.
#[derive(Clone, Copy, Debug)]
pub(super) struct Hollow {
    pub at: V3,
    pub to: V3,
    /// How fine a view of its own square it has, told by its cells alone, by a view's measure: how high the land stands over it one way, how far it falls away there.
    pub shows: f64,
}
/// Eight ways round a cell, each square to the one two after it.
const ROUND: [(i32, i32); 8] = [(1, 0), (1, 1), (0, 1), (-1, 1), (-1, 0), (-1, -1), (0, -1), (1, -1)];
/// How far each way is looked, cells; how far a drop must be down by, cells.
const FAR: i32 = 5;
const DOWN: i32 = 2;
/// Both walls of a valley rise so at the least, rise over run; as high as counts, past which they close the view; what a wall across its way takes off, by its own.
const WALLS: [f64; 2] = [0.08, 0.4];
const ACROSS: f64 = 0.7;
/// A drop is so deep at the least, m, and as deep as counts.
const DROP: [f64; 2] = [250.0, 1_000.0];
/// How steep the cell itself lies at the most, rise over run: past it none of it is level.
const LIES: f64 = 0.12;
/// So many of each told, no nearer each other than so many cells.
const VALLEYS: usize = 3;
const DROPS: usize = 2;
const APART: usize = 4;
/// What high land and a fall are worth, as `view::PARTS` has them.
const HIGH: f64 = 4.0;
const FALLS: f64 = 1.5;
/// So far over the water by it, m.
const DRY: f64 = 3.0;

/// A square's, the best first, a valley and a drop in turn.
pub(super) fn hollows(key: TileKey, land: &TileNumbers, radius_km: f64) -> Vec<Hollow> {
    let g = f64::from(level_size(key.level));
    let cell = PI / 2.0 * radius_km * 1000.0 / g;
    let high = |a: i32, b: i32| f64::from(land.land[4 * (b as usize * SIDE + a as usize)]);
    let dry = |a: i32, b: i32| high(a, b) >= DRY.max(f64::from(land.water[4 * (b as usize * SIDE + a as usize)]) + DRY);
    let (mut valleys, mut drops): (Vec<Found>, Vec<Found>) = (Vec::new(), Vec::new());
    for (a, b) in (FAR..SIDE as i32 - FAR).flat_map(|b| (FAR..SIDE as i32 - FAR).map(move |a| (a, b))) {
        let here = high(a, b);
        let leans = (high(a + 1, b) - high(a - 1, b)).hypot(high(a, b + 1) - high(a, b - 1)) / (2.0 * cell);
        if leans > LIES || !dry(a, b) {
            continue;
        }
        let run = ROUND.map(|(x, y)| cell * f64::from(x * x + y * y).sqrt());
        let walls: [f64; 8] = core::array::from_fn(|k| (1..=FAR).map(|n| (high(a + n * ROUND[k].0, b + n * ROUND[k].1) - here) / (f64::from(n) * run[k])).fold(f64::MIN, f64::max));
        let along = |k: usize| walls[(k + 2) % 8].min(walls[(k + 6) % 8]).min(WALLS[1]) - ACROSS * walls[k].max(0.0);
        let falls = |k: usize| (1..=DOWN).map(|n| here - high(a + n * ROUND[k].0, b + n * ROUND[k].1)).fold(f64::MIN, f64::max);
        // (What stands before one a little to either side, as well.)
        let before = |k: usize| walls[(k + 7) % 8].max(walls[k]).max(walls[(k + 1) % 8]);
        let shows = best(|k| HIGH * rises(before(k).atan().to_degrees()) + FALLS * (falls(k) / DROP[0]).clamp(0.0, 1.0)).1;
        let (k, worth) = best(along);
        if walls[(k + 2) % 8].min(walls[(k + 6) % 8]) >= WALLS[0] {
            valleys.push(Found { a, b, k, worth, shows });
        }
        let (k, deep) = best(falls);
        if deep >= DROP[0] {
            drops.push(Found { a, b, k, worth: deep.min(DROP[1]), shows });
        }
    }
    let way = |a: i32, b: i32| laid(face_way(key.face as usize, (f64::from(key.i * TILE) + f64::from(a) - 0.5) / g, (f64::from(key.j * TILE) + f64::from(b) - 0.5) / g), radius_km);
    let (valleys, drops) = (few(valleys, VALLEYS), few(drops, DROPS));
    let turns = (0..VALLEYS.max(DROPS)).flat_map(|k| [valleys.get(k), drops.get(k)]);
    turns.flatten().map(|f| Hollow { at: way(f.a, f.b), to: way(f.a + 3 * ROUND[f.k].0, f.b + 3 * ROUND[f.k].1), shows: f.shows }).collect()
}
/// A cell, which way it looks, how good it is.
#[derive(Clone, Copy)]
struct Found {
    a: i32,
    b: i32,
    k: usize,
    worth: f64,
    shows: f64,
}
/// The best of eight ways, the first of equals.
fn best(of: impl Fn(usize) -> f64) -> (usize, f64) {
    (1..8).fold((0, of(0)), |m, k| if of(k) > m.1 { (k, of(k)) } else { m })
}
/// The best few, apart.
fn few(mut all: Vec<Found>, many: usize) -> Vec<Found> {
    all.sort_by(|x, y| y.worth.total_cmp(&x.worth));
    let mut out: Vec<Found> = Vec::with_capacity(many);
    for f in all {
        if out.len() < many && out.iter().all(|o| (o.a.abs_diff(f.a).max(o.b.abs_diff(f.b)) as usize) >= APART) {
            out.push(f);
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::map::ways::{angle, way_face};
    use crate::tiles::{CELLS, LEVELS};

    const EARTH: f64 = 6_371.0;
    const KEY: TileKey = TileKey { level: LEVELS, face: 2, i: 40, j: 50 };
    /// A square whose land is so high at each cell.
    fn square(high: impl Fn(f64, f64) -> f64) -> TileNumbers {
        let mut land = TileNumbers { land: vec![0.0; 4 * CELLS], water: vec![-30_000.0; 4 * CELLS], ..TileNumbers::default() };
        (0..CELLS).for_each(|c| land.land[4 * c] = high((c % SIDE) as f64, (c / SIDE) as f64) as f32);
        land
    }
    /// Which way it looks on its square, and the column and the row it stands at.
    fn told(h: &Hollow) -> [f64; 4] {
        let on = |d: V3| {
            let ((_, s, t), g) = (way_face(crate::map::ways::aside(d, EARTH)), f64::from(level_size(LEVELS)));
            [s * g - f64::from(KEY.i * TILE) + 0.5, t * g - f64::from(KEY.j * TILE) + 0.5]
        };
        let ([a, b], [x, y]) = (on(h.at), on(h.to));
        [x - a, y - b, a, b]
    }
    /// A valley down a square is stood in, looking along it; a plain has nothing.
    #[test]
    fn a_valley_is_looked_along() {
        let trough = square(|a, _| 500.0 + 700.0 * ((a - 30.0).abs() - 1.0).clamp(0.0, 3.0));
        let found = hollows(KEY, &trough, EARTH);
        let [x, y, a, _] = told(&found[0]);
        assert!(x.abs() < 0.05 && (y.abs() - 3.0).abs() < 0.05 && (a - 30.0).abs() < 1.1, "{x} {y} at {a}");
        assert!(hollows(KEY, &square(|a, b| 300.0 + a + b), EARTH).is_empty());
        assert!(hollows(KEY, &square(|a, _| -900.0 + 700.0 * ((a - 30.0).abs() - 1.0).clamp(0.0, 3.0)), EARTH).iter().all(|h| (told(h)[2] - 30.0).abs() > 1.9), "in the sea");
    }
    /// Over a drop one looks out, from the height by it.
    #[test]
    fn a_drop_is_looked_over() {
        let step = square(|_, b| if b < 30.0 { 1_500.0 } else { 600.0 });
        let found = hollows(KEY, &step, EARTH);
        let [x, y, _, b] = told(&found[0]);
        assert!(!found.is_empty() && y > 2.9 && x.abs() < 3.1 && (28.0..30.0).contains(&b), "{x} {y} at row {b}");
    }
    /// What a map's cell tells is put where its land is drawn.
    #[test]
    fn a_way_is_laid_where_it_is_read() {
        for k in 0..24 {
            let q = face_way(k % 6, 0.1 + 0.03 * k as f64, 0.9 - 0.03 * k as f64);
            assert!(angle(crate::map::ways::aside(laid(q, EARTH), EARTH), q) * EARTH < 0.05);
        }
    }
}
