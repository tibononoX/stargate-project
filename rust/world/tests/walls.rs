//! No wall stands across the land where no rule means one (ticket 116).
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use world::other_world::way_on_planet;
use world::worlds::{Eye, Ground, Which, Worlds};

/// Where one stood till 2026-12-26, 2 to 20 m high within a quarter of a metre (`world/examples/walls.rs` found them): at the end of a small lake's land, over
/// a lake far under it, where mountains begin. A line east and one north through each, 12 m long, points a quarter of a metre apart: none a metre over the next.
#[test]
fn no_wall_stands_across_a_slope() {
    const STOOD: [(u32, f64, f64); 5] =
        [(28, 42.0584, 162.2439), (3000, -48.583_694, -21.094_453_6), (3000, -56.787_305_5, -8.680_742_7), (27, -58.439_450_5, -43.994_567), (41, -8.515_160_4, 96.610_707_7)];
    let pool = Pool::for_this_computer();
    let mut ground = Ground::new(16);
    for (seed, lat, lon) in STOOD {
        let mut worlds = Worlds::new(1, 64, pool.threads());
        let id = worlds.ask(Which::gate(seed), Need::Ahead, &pool).expect("a slot");
        let middle = way_on_planet(seed, lat, lon);
        let since = Instant::now();
        let mut high = |east: f64, north: f64| loop {
            let w = worlds.get(id).expect("asked for");
            if let Some(p) = w.placed().filter(|_| w.ready()) {
                let a_metre = (1.0 / f64::from(p.numbers.R_)).to_degrees();
                let d = p.globe.from_map(way_on_planet(seed, lat + north * a_metre, lon + east * a_metre / lat.to_radians().cos()));
                if ground.hold(p, d, |k| w.squares.get(k)) {
                    return ground.here(p, d).bed;
                }
            }
            assert!(since.elapsed() < Duration::from_secs(60), "world {seed}: its squares never came");
            worlds.beat(&[(id, Eye { at: middle, high: 0.0, reach: 0.4 })], &pool);
            std::thread::sleep(Duration::from_millis(1));
        };
        let mut most = 0.0f64;
        for north in [false, true] {
            let line: Vec<f64> = (-24..=24).map(|k| 0.25 * f64::from(k)).map(|t| if north { high(0.0, t) } else { high(t, 0.0) }).collect();
            most = line.windows(2).map(|s| (s[1] - s[0]).abs()).fold(most, f64::max);
        }
        println!("world {seed}, {lat}, {lon}: {most:.2} m at the most within 0.25");
        assert!(most < 1.0, "a wall on world {seed} at {lat}, {lon}: {most:.2} m within 0.25");
    }
}
