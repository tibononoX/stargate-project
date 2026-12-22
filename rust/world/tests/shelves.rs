//! A coarser level's shelves as its finest level has them (`world/src/tiles/shelves.rs`): on world 3000's shelf at 1.157 N, 41.196 W, where the owner
//! flew down (2026-12-22) and the third level put its banks some 10 km from where the second had them.
#![allow(clippy::unwrap_used)]
#[path = "common/frame.rs"]
#[allow(dead_code)]
mod frame;

use std::collections::HashMap;
use std::time::Instant;

use base::jobs::Pool;
use world::tiles::{Lists, TILE, TileKey, TileNumbers, level_size, make};
use world::worlds::{Mapped, Which};

/// The face of the cube a way lies on, and where on it (0 to 1 each way).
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

type Tiles = HashMap<(u32, bool, TileKey), TileNumbers>;

/// Its sea floor in cell (x, y) of `level`, m (0 on its land or a lake).
fn cell(m: &Mapped, level: u32, shelves: bool, tiles: &mut Tiles, face: u32, (x, y): (u32, u32)) -> f32 {
    let key = TileKey { level, face, i: x / TILE, j: y / TILE };
    let tile = tiles.entry((level, shelves, key)).or_insert_with(|| {
        let mut n = TileNumbers::default();
        make(&m.plan, &m.map, &m.planes, key, &mut Lists::default(), &mut n, shelves);
        n
    });
    let c = (y - key.j * TILE + 1) as usize * 66 + (x - key.i * TILE + 1) as usize;
    if tile.water[4 * c] == 0.0 { tile.land[4 * c].min(0.0) } else { 0.0 }
}

#[test]
fn a_coarser_level_s_shelf_is_its_finest_level_s() {
    let p = frame::world(Which::gate(3000), &Pool::for_this_computer()).0;
    let m = &p.mapped;
    let radius = m.plan.ground.radius_km;
    let (face, s0, t0) = face_of(world::map::ways::aside(world::other_world::way_on_planet(3000, 1.157, 41.196), radius));
    let km = std::f64::consts::PI / 2.0 * radius;
    let mut tiles = Tiles::new();
    for level in [2, 3] {
        let (g, n) = (level_size(level), 4u32.pow(4 - level));
        // (Its cells over some 60 km by 60 of the shelf, each to the finest level's mean over it, as deep as 300 m at most: what a shelf's colour goes by.)
        let (x0, y0) = (((s0 - 40.0 / km) * f64::from(g)) as u32, ((t0 - 45.0 / km) * f64::from(g)) as u32);
        let side = (60.0 * f64::from(g) / km) as u32 + 1;
        let (mut off, mut on, mut cells) = (0.0, 0.0, 0);
        for y in y0..y0 + side {
            for x in x0..x0 + side {
                let fine: Vec<f32> = (0..n * n).map(|k| cell(m, 4, false, &mut tiles, face, (x * n + k % n, y * n + k / n))).collect();
                let mean = fine.iter().map(|h| h.max(-300.0)).sum::<f32>() / fine.len() as f32;
                if fine.iter().any(|h| *h >= 0.0) || mean <= -300.0 {
                    continue;
                }
                off += (cell(m, level, false, &mut tiles, face, (x, y)).max(-300.0) - mean).abs();
                on += (cell(m, level, true, &mut tiles, face, (x, y)).max(-300.0) - mean).abs();
                cells += 1;
            }
        }
        let (off, on) = (off / cells as f32, on / cells as f32);
        println!("level {level}: off the finest level's mean by {off:.1} m on average over {cells} cells of shelf on its own, {on:.1} m with its shelves");
        assert!(cells > 20, "level {level}: the shelf is there");
        assert!(on < 0.5 * off, "level {level}: nearer the finest level's shelf");
    }
}

/// How much longer a coarser level's tile takes with its shelves: on world 3000's own map, anywhere.
#[test]
#[ignore]
fn how_long_shelves_take() {
    let p = frame::world(Which::gate(3000), &Pool::for_this_computer()).0;
    let m = &p.mapped;
    let (mut lists, mut n) = (Lists::default(), TileNumbers::default());
    for level in 1..=3u32 {
        let side = level_size(level) / TILE;
        let keys: Vec<TileKey> = (0..60).map(|k| TileKey { level, face: k % 6, i: k * 7919 % side, j: k * 104_729 % side }).collect();
        let mut time = |shelves| {
            let from = Instant::now();
            keys.iter().for_each(|k| make(&m.plan, &m.map, &m.planes, *k, &mut lists, &mut n, shelves));
            from.elapsed().as_secs_f64() * 1000.0 / keys.len() as f64
        };
        let (off, on) = (time(false), time(true));
        println!("level {level}: {off:.2} ms a tile, {on:.2} ms with its shelves");
    }
}
