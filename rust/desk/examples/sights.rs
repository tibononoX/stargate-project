//! What the jumper tells of on each world asked for (`desk::hud_sights`): each place, its fact, where it stands (for `go` in an open copy), before and after its ground is
//! read; how long both took; then its ranges, whose names lie on the land (`desk::hud_names`): how long each crest is, how many places it has. No game, no card: `sights <threads> <seed> [seed...]`.
use std::error::Error;
use std::sync::Arc;
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use desk::hud_sights::{Truing, found};
use world::other_world::lat_lon_on_planet;
use world::tiles::courses::{Of, courses};
use world::worlds::{Which, Worlds};

fn main() -> Result<(), Box<dyn Error>> {
    let said: Vec<u32> = std::env::args().skip(1).map(|a| a.parse()).collect::<Result<_, _>>()?;
    let [threads, seeds @ ..] = &said[..] else { return Err("how many threads, which worlds: see the top of rust/desk/examples/sights.rs".into()) };
    let pool = Pool::new(*threads as usize);
    for seed in seeds {
        let mut worlds = Worlds::new(1, 256, pool.threads());
        let id = worlds.ask(Which::gate(*seed), Need::Ahead, &pool).ok_or("no such world")?;
        while !worlds.get(id).is_some_and(|w| w.ready()) {
            worlds.beat(&[], &pool);
            std::thread::sleep(Duration::from_millis(1));
        }
        let place: Arc<_> = worlds.get(id).and_then(|w| w.placed()).ok_or("not laid")?.clone();
        let from = Instant::now();
        let mut list = found(&place);
        let (first, took, mut truing, from) = (list.clone(), from.elapsed(), Truing::default(), Instant::now());
        while !truing.done(&list) {
            truing.beat(&pool, &place, &mut list);
            std::thread::sleep(Duration::from_millis(1));
        }
        println!("world {seed}: {} places in {:.1} ms, read in {:.1} s", list.len(), took.as_secs_f64() * 1e3, from.elapsed().as_secs_f64());
        for (p, was) in list.iter().zip(&first) {
            let [lat, lon] = lat_lon_on_planet(*seed, place.globe.to_map(p.way)).map(f64::to_degrees);
            let moved = place.globe.radius * (0..3).map(|k| (p.way[k] - was.way[k]).powi(2)).sum::<f64>().sqrt() / 1000.0;
            let gone = if p.there { "" } else { "  (not there)" };
            println!("  {:<20} {:<20} {lat:.4},{lon:.4}  ground {:.0} m, {:.0} before, {moved:.1} km from there{gone}", p.what, p.fact.as_str(), p.high, was.high);
        }
        let m = &place.mapped;
        for c in courses(&m.plan, &m.map, &m.planes).iter().filter(|c| c.of == Of::Range) {
            let [lat, lon] = lat_lon_on_planet(*seed, c.along[c.along.len() / 2]).map(f64::to_degrees);
            println!("  a range of {:.0} m, {:.0} km long, {} places; its middle {lat:.4},{lon:.4}", c.great, c.long, c.along.len());
        }
    }
    Ok(())
}
