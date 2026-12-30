//! Seas to look at and to time from high up, by how warm their water is over its year: of each band of two degrees, the two whose sea is the deepest all round. No game, no card:
//! `cold_seas <threads> <seed>`.
use std::error::Error;
use std::time::Duration;

use base::jobs::{Need, Pool};
use world::map::ways::{dot, face_way};
use world::other_world::lat_lon_on_planet;
use world::worlds::{Which, Worlds};

fn main() -> Result<(), Box<dyn Error>> {
    let said: Vec<u32> = std::env::args().skip(1).map(|a| a.parse()).collect::<Result<_, _>>()?;
    let [threads, seed] = said[..] else { return Err("how many threads, which world".into()) };
    let pool = Pool::new(threads as usize);
    let mut worlds = Worlds::new(1, 256, pool.threads());
    let id = worlds.ask(Which::gate(seed), Need::Ahead, &pool).ok_or("no such world")?;
    while !worlds.get(id).is_some_and(|w| w.ready()) {
        worlds.beat(&[], &pool);
        std::thread::sleep(Duration::from_millis(1));
    }
    let p = worlds.get(id).and_then(|w| w.placed()).ok_or("not laid")?;
    let (map, size) = (&p.mapped.map, p.mapped.map.size);
    let cell = |face: usize, x: usize, y: usize| 4 * (face * size * size + y * size + x);
    let gate = lat_lon_on_planet(seed, p.gate.place.up)[1].to_degrees();
    for band in -6..14 {
        let low = 2.0 * band as f32;
        let mut found: Vec<(f32, [f64; 3])> = Vec::new();
        for k in 0..6 * size * size {
            let (face, x, y) = (k / size / size, k % size, k / size % size);
            if x < 4 || y < 4 || x + 4 >= size || y + 4 >= size || !(low..low + 2.0).contains(&map.cells[4 * k + 1]) {
                continue;
            }
            let top = (0..81).map(|n| map.cells[cell(face, x + n % 9 - 4, y + n / 9 - 4)]).fold(f32::MIN, f32::max);
            if top < -300.0 {
                found.push((top, face_way(face, (x as f64 + 0.5) / size as f64, (y as f64 + 0.5) / size as f64)));
            }
        }
        found.sort_by(|a, b| a.0.total_cmp(&b.0));
        let mut told: Vec<[f64; 3]> = Vec::new();
        for (top, w) in found {
            if told.len() == 2 || told.iter().any(|t| dot(*t, w) > 0.95) {
                continue;
            }
            told.push(w);
            let [lat, lon] = lat_lon_on_planet(seed, w).map(f64::to_degrees);
            println!("{low:4.0} degC  {lat:.4},{lon:.4} hour {:.1}  its shallowest round it {top:.0} m", (11.0 - (lon - gate) / 15.0).rem_euclid(24.0));
        }
    }
    Ok(())
}
