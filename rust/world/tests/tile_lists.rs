//! A tile made by Rust alone, from its seed: what it is worked out from against today's lists and numbers (tools/today/answers/tiles.ts), then the tile itself
//! against today's (maps.ts).
#![allow(clippy::unwrap_used)]

#[path = "common/tile.rs"]
mod given;

use std::time::Instant;

use base::bytemuck::{bytes_of, cast_slice};
use base::jobs::Pool;
use given::numbers;
use rules::environment::seeded_planet;
use rules::system::star_system;
use today::{list, value};
use world::map::crew::Crew;
use world::map::{GlobeMap, MapPlan, gate_orbit, globe_plan};
use world::tiles::{CELLS, Lists, Planes, TileKey, TileNumbers, make, set_up};

const WORLDS: [u32; 8] = [3000, 114, 41, 6, 86, 161, 107, 66];

struct World {
    map: GlobeMap,
    plan: MapPlan,
    planes: Planes,
}
fn world(seed: u32, size: usize, pool: &Pool) -> World {
    let env = seeded_planet(seed);
    let s = star_system(&env, seed);
    let (map, plan) = globe_plan(&env, seed, &s.planet, s.star.age, size, &gate_orbit(&env, seed), Some(pool));
    let from = Instant::now();
    let planes = Planes::new(&map, &plan, Crew(Some(pool)));
    println!("seed {seed} at {size}: its planes {:.1} ms", from.elapsed().as_secs_f64() * 1000.0);
    World { map, plan, planes }
}
/// The tiles of a world the answers hold, by name.
fn told(seed: u32) -> Vec<(String, TileKey)> {
    let mut out = Vec::new();
    for e in std::fs::read_dir(today::folder().unwrap().join(format!("maps/{seed}"))).unwrap().flatten() {
        let name = e.file_name().to_string_lossy().into_owned();
        if let Some(tile) = name.strip_suffix(".numbers.json") {
            let k: Vec<u32> = tile.split('-').skip(1).map(|v| v.parse().unwrap()).collect();
            out.push((format!("maps/{seed}/{tile}"), TileKey { level: k[0], face: k[1], i: k[2], j: k[3] }));
        }
    }
    out
}
/// The first of two lists' numbers that are not the same to the bit, but for a number that is none.
fn other(today: &[f32], ours: &[f32]) -> Option<String> {
    if today.len() != ours.len() {
        return Some(format!("{} numbers today, {} here", today.len(), ours.len()));
    }
    let differs = |(a, b): (&f32, &f32)| a != b && !(a.is_nan() && b.is_nan());
    let k = today.iter().zip(ours).position(differs)?;
    let many = today.iter().zip(ours).filter(|p| differs(*p)).count();
    Some(format!("{many} of {}, the first at {k}: {} today, {} here", today.len(), today[k], ours[k]))
}

#[test]
fn a_tile_s_lists_are_today_s() {
    if today::folder().is_none() {
        return println!("today's answers are not here");
    }
    let (pool, mut wrong, mut lists) = (Pool::for_this_computer(), Vec::new(), Lists::default());
    for seed in WORLDS {
        let w = world(seed, 32, &pool);
        let planes: Vec<f32> = list(&format!("maps/{seed}/planes.f32")).unwrap();
        wrong.extend(other(&planes, cast_slice(&w.planes.cells)).map(|o| format!("{seed}, planes: {o}")));
        for (at, key) in told(seed) {
            let t = set_up(&w.plan, &w.map, &w.planes, key, &mut lists);
            let today = numbers(&value(&format!("{at}.numbers.json")).unwrap());
            wrong.extend(other(cast_slice(bytes_of(&today)), cast_slice(bytes_of(&t))).map(|o| format!("{at}, numbers: {o}")));
            let mut texels = lists.texels.clone();
            if texels.is_empty() {
                texels.push(base::num::V4::all(0.0));
            }
            let today: Vec<f32> = list(&format!("{at}.lists.f32")).unwrap();
            wrong.extend(other(&today, cast_slice(&texels)).map(|o| format!("{at}, lists: {o}")));
        }
    }
    assert!(wrong.is_empty(), "{} of them:\n{}", wrong.len(), wrong.join("\n"));
}
