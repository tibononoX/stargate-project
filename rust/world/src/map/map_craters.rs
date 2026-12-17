use super::craters::{CRATER_CELLS, CraterWorld, width_of, worn_of};
use super::volcanoes::{Kind, State, Volcano};
use super::ways::{Turns, hash3, long};

/// Their lattices' cells, km, each four times the last.
pub const MAP_CELLS: [f64; 3] = [(CRATER_CELLS[0] / 1000.0) * 4.0, (CRATER_CELLS[0] / 1000.0) * 16.0, (CRATER_CELLS[0] / 1000.0) * 64.0];
// Their draws, each its own, added to the world's salt.
const EXISTS: i32 = 81;
const MID: i32 = 82;
const WIDTH: i32 = 85;
const YOUNG: i32 = 86;
const WORN: i32 = 87;
/// Which of the map's turns their first lattice takes, each the next.
const TURN: usize = 14;

/// A world's big craters, the widest first, as its map lays them (`Volcano::rise`).
pub fn map_craters(w: &CraterWorld, turns: &Turns, radius_km: f64) -> Vec<Volcano> {
    let mut out = Vec::new();
    if w.rate <= 0.0 || w.old <= 0.0 {
        return out;
    }
    for (l, cell_km) in MAP_CELLS.into_iter().enumerate() {
        // (Counted on its old crust: its younger plains are its lowest ground, which the widest fill.)
        let (fill, slope) = w.cells_hold(cell_km, w.old);
        if fill <= 0.0 {
            continue;
        }
        let n = (radius_km / cell_km + 1.0).ceil() as i32;
        for k in 0..8 * n * n * n {
            let cell = [k % (2 * n) - n, k / (2 * n) % (2 * n) - n, k / (4 * n * n) - n];
            let draw = |k: i32| hash3(cell[0], cell[1], cell[2], k + w.salt);
            if draw(EXISTS) < fill {
                out.extend(crater_in(w, turns, cell, (TURN + l, cell_km, slope), radius_km, draw));
            }
        }
    }
    out.sort_by(|a, b| b.crater.total_cmp(&a.crater));
    out
}
/// A lattice cell's crater, where its middle lies within half a cell of the planet's sphere.
fn crater_in(w: &CraterWorld, turns: &Turns, cell: [i32; 3], (turn, cell_km, slope): (usize, f64, f64), radius_km: f64, draw: impl Fn(i32) -> f64) -> Option<Volcano> {
    let p = [f64::from(cell[0]) + draw(MID), f64::from(cell[1]) + draw(MID + 1), f64::from(cell[2]) + draw(MID + 2)];
    let far = long(p);
    if (far - radius_km / cell_km).abs() >= 0.5 {
        return None;
    }
    let at = turns.back(p.map(|v| v / far), turn);
    let width = radius_km.min(width_of(cell_km, slope, draw(WIDTH)));
    let young = draw(YOUNG) < w.seen_young(width, w.old);
    let (deep, high, complex) = w.depths_of(width, if young { 1.0 } else { worn_of(draw(WORN)) });
    let radius = width / 2.0 / radius_km;
    let (kind, age) = (if complex { Kind::Basin } else { Kind::Impact }, if young { 0.0 } else { 1.0 });
    Some(Volcano { at, kind, wide: 2.0 * radius, high, crater: radius, deep, age, state: State::Extinct, chain: -1 })
}
