//! Patches of the world's own woods near its gate, for the Nature Viewer's view (as the web's tree maker shows "a patch of forest"; the Rust game
//! stands its woods on the world's map, so a patch is one of its own, stood by the game's rule): its trees counted on its tiles round the gate,
//! the thickest places first, each far enough from the others. Pure, for the pool.
use world::moment::Chart;
use world::woods::Woods;
use world::worlds::Placed;

/// How far from the gate they are looked for, m; the cells counted, m across; none nearer the gate than so far, m; each so far from the others, m.
const REACH: f64 = 1200.0;
const CELL: f64 = 40.0;
const OFF_GATE: f64 = 80.0;
const APART: f64 = 160.0;
/// The most patches kept.
const MOST: usize = 24;

/// The patches: where each is on the gate's chart, m east and south of the gate, and how many trees stand in its cell; the thickest first.
pub fn patches(p: &Placed) -> Vec<([f64; 2], usize)> {
    let chart = Chart::default();
    let mut tiles = Vec::new();
    Woods::round(p, chart.way([0.0, 0.0], p.globe.radius), REACH, &mut tiles);
    let mut woods = Woods::new(p.mapped.map.size);
    let mut cells: std::collections::HashMap<(i64, i64), usize> = Default::default();
    for t in tiles {
        for s in woods.tile(p, t) {
            let ([x, z], _) = s.on(p, &chart);
            if x.hypot(z) < REACH && x.hypot(z) > OFF_GATE {
                *cells.entry(((x / CELL).floor() as i64, (z / CELL).floor() as i64)).or_default() += 1;
            }
        }
    }
    let mut all: Vec<([f64; 2], usize)> = cells.into_iter().map(|((i, j), n)| ([(i as f64 + 0.5) * CELL, (j as f64 + 0.5) * CELL], n)).collect();
    // (The thickest first; even ones by their place, so that it is the same each time.)
    all.sort_by(|a, b| b.1.cmp(&a.1).then(a.0[0].total_cmp(&b.0[0])).then(a.0[1].total_cmp(&b.0[1])));
    let mut kept: Vec<([f64; 2], usize)> = Vec::new();
    for c in all {
        if kept.len() == MOST {
            break;
        }
        if kept.iter().all(|k| (k.0[0] - c.0[0]).hypot(k.0[1] - c.0[1]) >= APART) {
            kept.push(c);
        }
    }
    kept
}
