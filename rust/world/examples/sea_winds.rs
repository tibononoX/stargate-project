//! What raises the waves of worlds' open seas (world/src/moment/waves.rs), to find one to look at: each world's pull and air, then of its seas the most and the least
//! stirred, by where they are: the wind as the Earth's air would push, the room it has, how long and how high the waves are, the swell, its year's warmth; then the most stirred of those too warm for ice. No game, no card:
//! `sea_winds <threads> <seed> [seed ...]`.
use std::error::Error;
use std::time::Duration;

use base::jobs::{Need, Pool};
use world::map::ways::face_way;
use world::moment::Chart;
use world::moment::waves::{Raised, Waves};
use world::other_world::lat_lon_on_planet;
use world::worlds::{Which, Worlds};

fn main() -> Result<(), Box<dyn Error>> {
    let said: Vec<u32> = std::env::args().skip(1).map(|a| a.parse()).collect::<Result<_, _>>()?;
    let (threads, seeds) = said.split_first().ok_or("how many threads, which worlds")?;
    let pool = Pool::new(*threads as usize);
    let mut worlds = Worlds::new(seeds.len().max(1), 64, pool.threads());
    for &seed in seeds {
        let Some(id) = worlds.ask(Which::gate(seed), Need::Ahead, &pool) else { continue };
        while !worlds.get(id).is_some_and(|w| w.ready()) {
            worlds.beat(&[], &pool);
            std::thread::sleep(Duration::from_millis(1));
        }
        let w = worlds.get(id).ok_or("no world")?;
        let p = w.placed().ok_or("not laid")?;
        let (map, size) = (&p.mapped.map, p.mapped.map.size);
        let at = |k: usize| (k as f64 + 0.5) / size as f64;
        let mut seas = Vec::new();
        for c in (0..6 * size * size).step_by(37).filter(|c| map.kit.no_water < 0.5 && map.cells[4 * c] < -150.0) {
            let way = face_way(c / size / size, at(c % size), at(c / size % size));
            let mut waves = Waves::new(size);
            waves.beat(p, (&Chart::default(), p.globe.from_map(way), 50_000.0), &w.squares, (0.0, [0.0; 3]), (0.0, 0.0));
            if let Some(r) = waves.raising() {
                seas.push((lat_lon_on_planet(seed, way).map(f64::to_degrees), *r, waves.told.world[1], waves.ask.more[1], map.cells[4 * c + 1]));
            }
        }
        let Some((_, _, push, pull, _)) = seas.first() else {
            println!("{seed}: no open sea");
            continue;
        };
        println!("{seed}: pull {:.2} of the Earth's, its air pushes {push:.2}, {} seas read", pull / 9.81, seas.len());
        seas.sort_by(|a, b| b.1.wind.total_cmp(&a.1.wind));
        let some = seas.len().min(3);
        let warm = seas.iter().filter(|s| s.4 > 12.0).take(4);
        for ([lat, lon], r, _, pull, year) in seas[..some].iter().chain(&seas[seas.len() - some..]).chain(warm) {
            let raised = Raised::by(r.wind, r.sea, f64::from(*pull));
            println!("  {lat:.4},{lon:.4}: {:.1} m/s over {:.0} km, waves {:.0} m long, {:.2} m high; a swell {:.0} m long, {:.2} m high; {year:.0} °C", r.wind, r.sea / 1000.0, raised.long, raised.high, r.swell.long, r.swell.high);
        }
    }
    Ok(())
}
