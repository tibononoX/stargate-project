//! A finer level's tile, one cell at a time and eight: the same, and how long each takes.
#![allow(clippy::unwrap_used)]

use std::time::Instant;

use base::num::{F8, I8, M8, V4, Wide};
use base::jobs::Pool;
use rules::environment::seeded_planet;
use rules::system::star_system;
use world::given::Tile_;
use world::map::crew::Crew;
use world::map::{gate_orbit, globe_plan};
use world::tile::{eight, one};
use world::tiles::{Lists, Planes, TILE, TileKey, level_size, set_up};

const SIDE: usize = 66;
const CELLS: usize = SIDE * SIDE;

/// Land, water, and the three rivers beside, a cell after another.
type Made = [Vec<[f32; 4]>; 5];

fn by_one(t: &Tile_, planes: &[V4<f32>], lists: &[V4<f32>], summers: &[f32]) -> Made {
    let mut s = one::State::new(t, planes, lists, summers);
    let mut out: Made = Default::default();
    for k in 0..CELLS {
        s.tileCell((k % SIDE) as i32, (k / SIDE) as i32);
        for (o, v) in out.iter_mut().zip([s.land_, s.water_, s.beside_[0], s.beside_[1], s.beside_[2]]) {
            o.push([v.x, v.y, v.z, v.w]);
        }
    }
    out
}

fn by_eight(t: &Tile_, planes: &[V4<f32>], lists: &[V4<f32>], summers: &[f32]) -> Made {
    let mut s = eight::State::new(t, planes, lists, summers);
    let mut out: Made = core::array::from_fn(|_| vec![[0.0; 4]; CELLS]);
    for b in 0..SIDE {
        for a in (0..SIDE).step_by(8) {
            let lanes = (SIDE - a).min(8);
            s.tileCell(M8::of(core::array::from_fn(|k| k < lanes)), i32::lanes(|k| (a + k.min(lanes - 1)) as i32) as I8, b as i32);
            for (o, v) in out.iter_mut().zip([s.land_, s.water_, s.beside_[0], s.beside_[1], s.beside_[2]]) {
                let parts = [v.x, v.y, v.z, v.w].map(F8::array);
                for k in 0..lanes {
                    o[b * SIDE + a + k] = parts.map(|p| p[k]);
                }
            }
        }
    }
    out
}

/// The rule answers one cell as it does eight, to the bit: tiles spread over each level of eight worlds of every kind.
#[test]
fn a_tile_is_the_same_by_one_and_by_eight() {
    let (pool, mut lists, mut took, mut tiles) = (Pool::for_this_computer(), Lists::default(), [0.0; 2], 0);
    for seed in [3000, 114, 41, 6, 86, 161, 107, 66] {
        let env = seeded_planet(seed);
        let s = star_system(&env, seed);
        let (map, plan) = globe_plan(&env, seed, &s.planet, s.star.age, 32, &gate_orbit(&env, seed), Some(&pool));
        let planes = Planes::new(&map, &plan, Crew(Some(&pool)));
        for level in 1..=4u32 {
            let side = level_size(level) / TILE;
            for k in 0..3 {
                let key = TileKey { level, face: (2 * k + seed) % 6, i: (k + 1) * 7919 % side, j: (k + 1) * 104_729 % side };
                let t = set_up(&plan, &map, &planes, key, &mut lists);
                let from = Instant::now();
                let a = by_one(&t, &planes.cells, &lists.texels, &plan.summers);
                took[0] += from.elapsed().as_secs_f64();
                let from = Instant::now();
                let b = by_eight(&t, &planes.cells, &lists.texels, &plan.summers);
                took[1] += from.elapsed().as_secs_f64();
                tiles += 1;
                assert!(a.iter().flatten().flatten().map(|v| v.to_bits()).eq(b.iter().flatten().flatten().map(|v| v.to_bits())), "world {seed}, {key:?}: eight are not as one");
            }
        }
    }
    println!("{tiles} tiles; by one {:.1} ms, by eight {:.1} ms", took[0] * 1000.0 / f64::from(tiles), took[1] * 1000.0 / f64::from(tiles));
}
