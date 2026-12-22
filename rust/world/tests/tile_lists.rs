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
    let (mut many, mut longest) = (0, 0);
    for seed in WORLDS {
        let w = world(seed, 32, &pool);
        let planes: Vec<f32> = list(&format!("maps/{seed}/planes.f32")).unwrap();
        wrong.extend(other(&planes, cast_slice(&w.planes.cells)).map(|o| format!("{seed}, planes: {o}")));
        for (at, key) in told(seed) {
            let t = set_up(&w.plan, &w.map, &w.planes, key, &mut lists);
            let today = numbers(&value(&format!("{at}.numbers.json")).unwrap());
            wrong.extend(other(cast_slice(bytes_of(&today)), cast_slice(bytes_of(&t))).map(|o| format!("{at}, numbers: {o}")));
            (many, longest) = (many + 1, longest.max(lists.texels.len()));
            let mut texels = lists.texels.clone();
            if texels.is_empty() {
                texels.push(base::num::V4::all(0.0));
            }
            let today: Vec<f32> = list(&format!("{at}.lists.f32")).unwrap();
            wrong.extend(other(&today, cast_slice(&texels)).map(|o| format!("{at}, lists: {o}")));
        }
    }
    assert!(many >= 76 && longest > 1000, "{many} tiles, the longest list of {longest}");
    assert!(wrong.is_empty(), "{} of them:\n{}", wrong.len(), wrong.join("\n"));
}

/// What each of a cell's eight numbers is, how far apart is a little, and the same for the rivers beside it.
const NAMES: [(&str, f32); 8] = [("height, m", 1.0), ("warmth", 0.15), ("rain", 0.01), ("mountains", 0.01), ("surface, m", 1.0), ("river", 0.01), ("salt", 0.01), ("gravel", 0.01)];

#[test]
fn a_tile_made_here_is_today_s() {
    if today::folder().is_none() {
        return println!("today's answers are not here");
    }
    let (pool, mut lists, mut made) = (Pool::for_this_computer(), Lists::default(), TileNumbers::default());
    let (mut cells, mut over, mut most, mut beside) = (0, [0usize; 8], [0f32; 8], 0);
    for seed in WORLDS {
        let w = world(seed, 32, &pool);
        for (at, key) in told(seed) {
            make(&w.plan, &w.map, &w.planes, key, &mut lists, &mut made, false);
            let (land, water): (Vec<f32>, Vec<f32>) = (list(&format!("{at}.land.f32")).unwrap(), list(&format!("{at}.water.f32")).unwrap());
            assert!(land.len() == made.land.len() && water.len() == made.water.len(), "{at}: as many numbers");
            cells += CELLS;
            for c in 0..4 * CELLS {
                for (k, a, b) in [(c % 4, land[c], made.land[c]), (4 + c % 4, water[c], made.water[c])] {
                    let d = (a - b).abs();
                    over[k] += usize::from(!(d <= NAMES[k].1));
                    most[k] = most[k].max(d);
                }
            }
            let rivers = water[4 * CELLS..].chunks_exact(4).zip(made.water[4 * CELLS..].chunks_exact(4));
            beside += rivers.filter(|(a, b)| (a[0] - b[0]).abs() > 1.0 || a[3] != b[3]).count();
        }
    }
    for (k, (name, little)) in NAMES.iter().enumerate() {
        println!("  {name}: {:.1e} at most, {} of {cells} over {little}", most[k], over[k]);
        assert!(over[k] * 200 < cells, "{name}: {} cells off", over[k]);
    }
    println!("  rivers beside: {beside} of {} elsewhere", 3 * cells);
    assert!(beside * 500 < 3 * cells, "rivers beside");
}

/// How long a tile takes on one core, its lists apart from its rule, on the game's own map: tiles spread over each level.
#[test]
fn how_long_a_tile_takes() {
    let (pool, mut lists, mut made) = (Pool::for_this_computer(), Lists::default(), TileNumbers::default());
    let w = world(3000, 96, &pool);
    for level in 1..=4u32 {
        let side = world::tiles::level_size(level) / world::tiles::TILE;
        let keys: Vec<TileKey> = (0..60).map(|k| TileKey { level, face: k % 6, i: k * 7919 % side, j: k * 104_729 % side }).collect();
        let time = |f: &mut dyn FnMut(TileKey)| {
            keys.iter().for_each(|k| f(*k));
            let from = Instant::now();
            keys.iter().for_each(|k| f(*k));
            from.elapsed().as_secs_f64() * 1000.0 / keys.len() as f64
        };
        let mut texels = 0;
        let listed = time(&mut |k| {
            set_up(&w.plan, &w.map, &w.planes, k, &mut lists);
            texels = texels.max(lists.texels.len());
        });
        let whole = time(&mut |k| make(&w.plan, &w.map, &w.planes, k, &mut lists, &mut made, false));
        println!("level {level}: lists {listed:.2} ms, rule {:.2} ms; {texels} texels at most", whole - listed);
    }
}
