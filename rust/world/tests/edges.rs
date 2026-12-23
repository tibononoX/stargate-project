//! The map's squares meet along their edges, at every level: what one holds of its neighbour, its border, is the neighbour's own (rust-plan/13). Over world
//! 3000's shelf at 0.31 N, 41.01 E, where the owner flew down (2026-12-22): the finest's eight squares by eight, some 230 km a side, four by four of each
//! coarser one.
#![allow(clippy::unwrap_used)]
#[path = "common/frame.rs"]
#[allow(dead_code)]
mod frame;

use base::jobs::Pool;
use world::map::ways::{aside, way_face};
use world::tiles::{LEVELS, Lists, SIDE, TILE, TileKey, TileNumbers, level_size, make};
use world::worlds::Which;

#[test]
fn the_squares_meet_along_their_edges() {
    let p = frame::world(Which::gate(3000), &Pool::for_this_computer()).0;
    let m = &p.mapped;
    let (face, s0, t0) = way_face(aside(world::other_world::way_on_planet(3000, 0.31318, 41.00841), m.plan.ground.radius_km));
    for level in 1..=LEVELS {
        let across = level_size(level) / TILE;
        let n = if level == LEVELS { 8u32 } else { 4 };
        let from = |v: f64| ((v * f64::from(across)) as u32).saturating_sub(n / 2).min(across - n);
        let mut lists = Lists::default();
        let tiles: Vec<TileNumbers> = (0..n * n)
            .map(|k| {
                let mut t = TileNumbers::default();
                make(&m.plan, &m.map, &m.planes, TileKey { level, face: face as u32, i: from(s0) + k % n, j: from(t0) + k / n }, &mut lists, &mut t, true);
                t
            })
            .collect();
        let at = |t: &TileNumbers, x: i32, y: i32| {
            let c = (y + 1) as usize * SIDE + (x + 1) as usize;
            [t.land[4 * c], t.water[4 * c]]
        };
        let (mut worst, mut shelf, mut land) = (0.0f32, 0, 0);
        for k in 0..(n * n) as usize {
            let (col, row) = (k % n as usize, k / n as usize);
            let t = &tiles[k];
            for c in 0..64 * 64 {
                let [h, w] = at(t, c % 64, c / 64);
                (shelf, land) = (shelf + usize::from(w == 0.0 && h < 0.0 && h > -30.0), land + usize::from(h > 0.0));
            }
            // (Its last column and row are its neighbours' first, held as its border; and its first, their last.)
            for y in 0..64 {
                let mut meet = |a: [f32; 2], b: [f32; 2]| worst = worst.max((a[0] - b[0]).abs()).max((a[1] - b[1]).abs());
                if col + 1 < n as usize {
                    meet(at(t, 64, y), at(&tiles[k + 1], 0, y));
                    meet(at(t, 63, y), at(&tiles[k + 1], -1, y));
                }
                if row + 1 < n as usize {
                    meet(at(t, y, 64), at(&tiles[k + n as usize], y, 0));
                    meet(at(t, y, 63), at(&tiles[k + n as usize], y, -1));
                }
            }
        }
        assert!(level < LEVELS || shelf > 64 * 64 && land > 0, "a shelf and a shore among them: {shelf} cells under 30 m of sea, {land} of land");
        assert!(worst == 0.0, "level {level}: a square's border off its neighbour's own by {worst} m");
    }
}
