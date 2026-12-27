//! Where each kind of ground one may walk on lies on a world, as the boots meet it (`desk::lay::underfoot`): the flattest places of each, for `go` and `spot` in an open
//! copy. No game, no card: `underfoot <threads> <the north's season, 0 its summer to 1> <seed> [seed...]`.
use std::collections::BTreeMap;
use std::error::Error;
use std::time::Duration;

use base::jobs::{Need, Pool};
use desk::lay::underfoot;
use world::other_world::lat_lon_on_planet;
use world::sky::seasons::Year;
use world::worlds::{Ground, Own, Which, Worlds};

/// So many places looked at, all round; so many told of a kind.
const LOOKED: usize = 6000;
const TOLD: usize = 4;

fn main() -> Result<(), Box<dyn Error>> {
    let mut said = std::env::args().skip(1);
    let threads: usize = said.next().ok_or("how many threads")?.parse()?;
    let season: f64 = said.next().ok_or("which season")?.parse()?;
    let pool = Pool::new(threads);
    for seed in said {
        let seed: u32 = seed.parse()?;
        let mut worlds = Worlds::new(1, 256, pool.threads());
        let id = worlds.ask(Which::gate(seed), Need::Ahead, &pool).ok_or("no such world")?;
        while !worlds.get(id).is_some_and(|w| w.ready()) {
            worlds.beat(&[], &pool);
            std::thread::sleep(Duration::from_millis(1));
        }
        let place = worlds.get(id).and_then(|w| w.placed()).ok_or("not laid")?.clone();
        let year = Year::of(&place, season);
        let (mut ground, mut own) = (Ground::new(place.mapped.map.size), Own::default());
        let mut found: BTreeMap<String, Vec<(f64, String)>> = BTreeMap::new();
        for k in 0..LOOKED {
            // (Even over the ball: Fibonacci's spiral.)
            let (y, a) = (1.0 - (2 * k + 1) as f64 / LOOKED as f64, k as f64 * 2.399_963_229_728_653);
            let flat = (1.0 - y * y).sqrt();
            let d = [flat * a.cos(), y, flat * a.sin()];
            if !ground.hold_own(&place, d, &mut own) {
                continue;
            }
            let h = ground.here(&place, d);
            if h.sea || h.water > -0.2 {
                continue;
            }
            let [lat, lon] = lat_lon_on_planet(seed, place.globe.to_map(d)).map(f64::to_degrees);
            let told = format!("{lat:.5},{lon:.5}  {:?}  slope {:.3}", h.cover, h.slope);
            found.entry(format!("{:?}", underfoot(&h, year, false))).or_default().push((h.slope.into(), told));
        }
        println!("{seed}");
        for (kind, mut all) in found {
            all.sort_by(|a, b| a.0.total_cmp(&b.0));
            println!("  {kind}: {} of them", all.len());
            all.iter().take(TOLD).for_each(|(_, t)| println!("    {t}"));
        }
    }
    Ok(())
}
