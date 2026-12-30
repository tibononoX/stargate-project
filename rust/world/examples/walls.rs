//! Walls in a world's land: where its ground jumps by two metres and more within a quarter of one, as no rule of its relief means it to (ticket 116: a plumb
//! wall some metres high across a slope of a wood). Along lines east and north round each place, points four metres apart, any step much taller than those
//! beside it halved down to a quarter of a metre. No game, no card: `walls <threads> <seed> <places>`, over places of its land spread evenly round it, or
//! `walls <threads> <seed> <lat> <lon> <m a side> <m between its lines>`, round one.
use std::error::Error;
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use world::map::ways::V3;
use world::other_world::{lat_lon_on_planet, way_on_planet};
use world::worlds::{Eye, Ground, Which, Worlds};

const STEP: f64 = 4.0;
const TALL: f64 = 2.0;
const WITHIN: f64 = 0.25;

/// Where to look, as it was asked: its places' middles (the ways to them on the map), how wide each is and how far apart its lines, m.
fn asked(seed: u32, rest: &[f64]) -> Result<(Vec<V3>, f64, f64), &'static str> {
    Ok(match rest {
        [lat, lon, side, apart] => (vec![way_on_planet(seed, *lat, *lon)], *side, *apart),
        [many, ..] => {
            // (A sunflower's places round the ball, those at sea or under a lake let go.)
            let n = *many;
            let at = |k: usize| {
                let y = 1.0 - 2.0 * (k as f64 + 0.5) / n;
                let (r, a) = ((1.0 - y * y).sqrt(), k as f64 * 2.399_963_229_728_653);
                [r * a.cos(), y, r * a.sin()]
            };
            ((0..n as usize).map(at).collect(), 2000.0, 400.0)
        }
        [] => return Err("where: see the top of rust/world/examples/walls.rs"),
    })
}

fn main() -> Result<(), Box<dyn Error>> {
    let said: Vec<f64> = std::env::args().skip(1).map(|a| a.parse()).collect::<Result<_, _>>()?;
    let [threads, seed, rest @ ..] = &said[..] else { return Err("how many threads, which world: see the top of rust/world/examples/walls.rs".into()) };
    let seed = *seed as u32;
    let pool = Pool::new(*threads as usize);
    let mut worlds = Worlds::new(1, 256, pool.threads());
    let id = worlds.ask(Which::gate(seed), Need::Ahead, &pool).ok_or("no such world")?;
    while !worlds.get(id).is_some_and(|w| w.ready()) {
        worlds.beat(&[], &pool);
        std::thread::sleep(Duration::from_millis(1));
    }
    let (places, side, apart) = asked(seed, rest)?;
    let mut ground = Ground::new(96);
    let radius = worlds.get(id).and_then(|w| w.placed()).map_or(6.0e6, |p| f64::from(p.numbers.R_));
    let (mut points, mut walls, mut cracks, mut land) = (0u64, 0, 0, 0);
    let began = Instant::now();
    for middle in places {
        let other = if middle[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let cross = |a: V3, b: V3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let long = |a: V3| a.iter().map(|v| v * v).sum::<f64>().sqrt();
        let (e, l) = (cross(other, middle), long(cross(other, middle)));
        let east = e.map(|v| v / l);
        let north = cross(middle, east);
        let way = |x: f64, z: f64| -> V3 {
            let w: V3 = std::array::from_fn(|k| middle[k] + (x * east[k] + z * north[k]) / radius);
            w.map(|v| v / long(w))
        };
        // (Its bed's height, m, and what is there in words, asked for only where a wall is found.)
        let mut here = |x: f64, z: f64, told: bool| -> Result<(f64, bool, f64, String), String> {
            points += 1;
            let map = way(x, z);
            let from = Instant::now();
            loop {
                let w = worlds.get(id).ok_or("no world")?;
                let p = w.placed().ok_or("not laid")?;
                let d = p.globe.from_map(map);
                if ground.hold(p, d, |k| w.squares.get(k)) {
                    let g = ground.here(p, d);
                    let words = if told { format!("{:?}, water {:.2} m", g.cover, g.water) } else { String::new() };
                    return Ok((g.bed, g.sea, g.bed + g.water, words));
                }
                if from.elapsed() > Duration::from_secs(60) {
                    return Err("its squares never came".into());
                }
                worlds.beat(&[(id, Eye { at: map, high: 0.0, reach: 0.4 })], &pool);
                std::thread::sleep(Duration::from_millis(1));
            }
        };
        if here(0.0, 0.0, false)?.1 {
            continue;
        }
        land += 1;
        let (n, lines) = ((side / STEP) as i32, (side / apart) as i32);
        for line in 0..2 * lines {
            let off = f64::from(line / 2) * apart - 0.5 * side + 0.5 * apart;
            let on = |t: f64| if line % 2 == 0 { (t, off) } else { (off, t) };
            let mut high = Vec::with_capacity(n as usize);
            for k in 0..n {
                let (x, z) = on(f64::from(k) * STEP - 0.5 * side);
                high.push(here(x, z, false)?.0);
            }
            for k in 1..high.len().saturating_sub(2) {
                let [before, this, after] = [k - 1, k, k + 1].map(|i| high[i + 1] - high[i]);
                if (this - 0.5 * (before + after)).abs() < TALL {
                    continue;
                }
                let (mut a, mut b) = (k as f64 * STEP - 0.5 * side, (k + 1) as f64 * STEP - 0.5 * side);
                let (mut low, mut top) = (high[k], high[k + 1]);
                while b - a > WITHIN {
                    let half = 0.5 * (a + b);
                    let (x, z) = on(half);
                    let mid = here(x, z, false)?.0;
                    if (mid - low).abs() > (top - mid).abs() { (b, top) = (half, mid) } else { (a, low) = (half, mid) }
                }
                if (top - low).abs() < TALL {
                    continue;
                }
                let ((x, z), (x1, z1)) = (on(a), on(b));
                let (was, is) = (here(x, z, true)?, here(x1, z1, true)?);
                // (A glacier's crack is meant: ice on both its sides.)
                if was.3.starts_with("Map(Ice)") && is.3.starts_with("Map(Ice)") {
                    cracks += 1;
                    continue;
                }
                walls += 1;
                if walls <= 40 {
                    let [lat, lon] = lat_lon_on_planet(seed, way(x, z)).map(f64::to_degrees);
                    println!("{lat:.7},{lon:.7}: {:.1} m within {:.2} m, along {}; {}, its water at {:.2} m | {}, at {:.2} m", top - low, b - a, if line % 2 == 0 { "east" } else { "north" }, was.3, was.2, is.3, is.2);
                }
            }
        }
    }
    println!("world {seed}: {walls} walls, {cracks} cracks of its glaciers, {land} places on land, {points} points, {:.0} s", began.elapsed().as_secs_f64());
    Ok(())
}
