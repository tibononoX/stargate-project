//! The map's finest squares meet along their edges: what one holds of its neighbour, its border, is the neighbour's own (rust-plan/13: before each level
//! is made from the one above, it is held that the finest is one land). Over world 3000's shelf at 0.71 N, 41.05 W, where the owner flew down
//! (2026-12-22): eight squares by eight, some 230 km a side.
#![allow(clippy::unwrap_used)]
#[path = "common/frame.rs"]
#[allow(dead_code)]
mod frame;

use base::jobs::Pool;
use world::tiles::{Lists, TILE, TileKey, TileNumbers, level_size, make};
use world::worlds::Which;

fn face_of([x, y, z]: [f64; 3]) -> (u32, f64, f64) {
    (0..6u32)
        .find_map(|face| {
            let (ma, sc, tc) = match face {
                0 => (x, -z, -y),
                1 => (-x, z, -y),
                2 => (y, x, z),
                3 => (-y, x, -z),
                4 => (z, x, -y),
                _ => (-z, -x, -y),
            };
            (ma > 0.0 && ma >= sc.abs().max(tc.abs())).then(|| (face, (sc / ma + 1.0) / 2.0, (tc / ma + 1.0) / 2.0))
        })
        .unwrap()
}

#[test]
fn the_finest_squares_meet_along_their_edges() {
    let p = frame::world(Which::gate(3000), &Pool::for_this_computer()).0;
    let m = &p.mapped;
    let radius = m.plan.ground.radius_km;
    let (face, s0, t0) = face_of(world::map::ways::aside(world::other_world::way_on_planet(3000, 0.71, 41.05), radius));
    let level = 4;
    let across = level_size(level) / TILE;
    let (i0, j0) = ((s0 * f64::from(across)) as u32, (t0 * f64::from(across)) as u32);
    let n = 8u32;
    let tiles: Vec<TileNumbers> = (0..n * n)
        .map(|k| {
            let key = TileKey { level, face, i: i0 + k % n - n / 2, j: j0 + k / n - n / 2 };
            let mut t = TileNumbers::default();
            make(&m.plan, &m.map, &m.planes, key, &mut Lists::default(), &mut t, true);
            t
        })
        .collect();
    let at = |t: &TileNumbers, x: i32, y: i32| {
        let c = (y + 1) as usize * 66 + (x + 1) as usize;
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
        // (Its last column and row are its neighbours' first, held as its border.)
        for y in 0..64 {
            if col + 1 < n as usize {
                let (a, b) = (at(t, 64, y), at(&tiles[k + 1], 0, y));
                worst = worst.max((a[0] - b[0]).abs()).max((a[1] - b[1]).abs());
            }
            if row + 1 < n as usize {
                let (a, b) = (at(t, y, 64), at(&tiles[k + n as usize], y, 0));
                worst = worst.max((a[0] - b[0]).abs()).max((a[1] - b[1]).abs());
            }
        }
    }
    assert!(shelf > 64 * 64 && land > 0, "a shelf and a shore among them: {shelf} cells under 30 m of sea, {land} of land");
    assert!(worst == 0.0, "a square's border off its neighbour's own by {worst} m");
}
