//! A tile made by Rust alone, from its seed: what it is worked out from against today's lists and numbers (tools/today/answers/tiles.ts), then the tile itself
//! against today's (maps.ts).
#![allow(clippy::unwrap_used)]

use std::time::Instant;

use base::jobs::Pool;
use rules::environment::seeded_planet;
use rules::system::star_system;
use world::map::crew::Crew;
use world::map::{GlobeMap, MapPlan, gate_orbit, globe_plan};
use world::tiles::{Lists, Planes, TileKey, TileNumbers, make, set_up};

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
