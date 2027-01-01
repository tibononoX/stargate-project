//! Places to look at and to time, by what covers them and how steep they are, since a change of the land's rules moves every one that was kept by its
//! latitude and longitude. A world's most mountainous places (or, with a 1 at the end, its flattest shores), far from one another, each looked over on a square; of each cover and each band of slopes
//! (degrees), the three whose ground is the most even for 60 m round, as `desk --at --hour` takes them: the world laid by its own gate, its relief hangs on
//! it; the hour its gate's clock shows when it is eleven there. No game, no card: `spots <threads> <seed> [places] [km a side] [step m] [1: shores]`.
use std::collections::BTreeMap;
use std::error::Error;
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use base::table::Id;
use world::map::ways::{V3, dot, face_way};
use world::numbers::covers::COVERS;
use world::other_world::lat_lon_on_planet;
use world::worlds::{Eye, Ground, Placed, Which, World, Worlds};

const BANDS: [f64; 6] = [0.0, 10.0, 25.0, 35.0, 45.0, 90.0];

/// A world's most mountainous places over its sea, `apart` km from one another; or the flattest of its shores: low land with the sea in the next cell.
fn places_of(p: &Placed, many: usize, apart: f64, shores: bool) -> Vec<V3> {
    let (map, size) = (&p.mapped.map, p.mapped.map.size);
    let at = |k: usize| (k as f64 + 0.5) / size as f64;
    // (The next cells of its own face: a shore by a face's edge is let go.)
    let by_sea = |c: usize| (!c.is_multiple_of(size) && map.cells[4 * (c - 1)] < 0.0) || (!(c / size).is_multiple_of(size) && map.cells[4 * (c - size)] < 0.0);
    let there = |c: &usize| if shores { (0.0..60.0).contains(&map.cells[4 * c]) && by_sea(*c) } else { map.cells[4 * c] > 300.0 };
    let mut order: Vec<usize> = (0..6 * size * size).filter(there).collect();
    order.sort_by(|a, b| map.cells[4 * b + 3].total_cmp(&map.cells[4 * a + 3]).then(a.cmp(b)));
    if shores {
        order.reverse();
    }
    let near = (apart / map.radius_km).cos();
    let mut found: Vec<V3> = Vec::new();
    for c in order {
        let w = face_way(c / size / size, at(c % size), at(c / size % size));
        if found.len() < many && found.iter().all(|f| dot(*f, w) < near) {
            found.push(w);
        }
    }
    found
}

/// The ground's height at a way, its squares waited for.
fn held(worlds: &mut Worlds, ground: &mut Ground, id: Id<World>, d: V3, pool: &Pool) -> Result<(), String> {
    let from = Instant::now();
    loop {
        let w = worlds.get(id).ok_or("no world")?;
        let p = w.placed().ok_or("not laid")?;
        if ground.hold(p, d, |k| w.squares.get(k)) {
            return Ok(());
        }
        if from.elapsed() > Duration::from_secs(60) {
            return Err("its squares never came".into());
        }
        let eye = Eye { at: p.globe.to_map(d), high: 0.0, reach: 0.4 };
        worlds.beat(&[(id, eye)], pool);
        std::thread::sleep(Duration::from_millis(1));
    }
}

fn main() -> Result<(), Box<dyn Error>> {
    let said: Vec<f64> = std::env::args().skip(1).map(|a| a.parse()).collect::<Result<_, _>>()?;
    let [threads, seed, rest @ ..] = &said[..] else { return Err("how many threads, which world: see the top of rust/world/examples/spots.rs".into()) };
    let or = |k: usize, d: f64| rest.get(k).copied().unwrap_or(d);
    let (many, side, step, seed) = (or(0, 12.0) as usize, 1000.0 * or(1, 4.0), or(2, 200.0), *seed as u32);
    let pool = Pool::new(*threads as usize);
    let mut worlds = Worlds::new(1, 256, pool.threads());
    let id = worlds.ask(Which::gate(seed), Need::Ahead, &pool).ok_or("no such world")?;
    while !worlds.get(id).is_some_and(|w| w.ready()) {
        worlds.beat(&[], &pool);
        std::thread::sleep(Duration::from_millis(1));
    }
    let places = places_of(worlds.get(id).and_then(|w| w.placed()).ok_or("not laid")?, many, 900.0, or(3, 0.0) > 0.5);
    let mut best: BTreeMap<(String, usize), Vec<(f64, String)>> = BTreeMap::new();
    let mut ground = Ground::new(96);
    let n = (side / step) as i32;
    let shores = or(3, 0.0) > 0.5;
    for middle in places {
        let radius = worlds.get(id).and_then(|w| w.placed()).map_or(6.0e6, |p| f64::from(p.numbers.R_));
        // (Its own two ways along the ground, whichever: a place on the globe, then so many metres off.)
        let other = if middle[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] };
        let cross = |a: V3, b: V3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let long = |a: V3| dot(a, a).sqrt();
        let (e, l) = (cross(other, middle), long(cross(other, middle)));
        let east = e.map(|v| v / l);
        let north = cross(middle, east);
        let way = |x: f64, z: f64| -> V3 {
            let w: V3 = std::array::from_fn(|k| middle[k] + (x * east[k] + z * north[k]) / radius);
            w.map(|v| v / long(w))
        };
        // (By the sea: where each row meets its water, to a metre, then so far up from it: a beach is some metres wide, and no step of a hundred falls on one.)
        let mut seen: Vec<(f64, f64)> = (0..n * n).map(|k| (f64::from(k % n) * step - 0.5 * side, f64::from(k / n) * step - 0.5 * side)).collect();
        if shores {
            let mut sea = |x: f64, z: f64| -> Result<bool, String> {
                let d = worlds.get(id).and_then(|w| w.placed()).ok_or("not laid")?.globe.from_map(way(x, z));
                held(&mut worlds, &mut ground, id, d, &pool)?;
                let p = worlds.get(id).and_then(|w| w.placed()).ok_or("not laid")?;
                Ok(ground.here(p, d).sea)
            };
            let mut met = Vec::new();
            for pair in seen.windows(2).filter(|w| w[0].1 == w[1].1) {
                let (mut a, mut b, z) = (pair[0].0, pair[1].0, pair[0].1);
                let first = sea(a, z)?;
                if first == sea(b, z)? {
                    continue;
                }
                while b - a > 1.0 {
                    let half = 0.5 * (a + b);
                    if sea(half, z)? == first { a = half } else { b = half }
                }
                met.extend([4.0, 9.0, 18.0, 35.0].map(|up| (if first { b + up } else { a - up }, z)));
            }
            seen = met;
        }
        for (x, z) in seen {
            let map = way(x, z);
            let mut high = |dx: f64, dz: f64| -> Result<f64, String> {
                let d = worlds.get(id).and_then(|w| w.placed()).ok_or("not laid")?.globe.from_map(way(x + dx, z + dz));
                held(&mut worlds, &mut ground, id, d, &pool)?;
                let p = worlds.get(id).and_then(|w| w.placed()).ok_or("not laid")?;
                Ok(ground.bed(p, d))
            };
            let slope = |a: f64, b: f64, c: f64, d: f64, off: f64| ((a - b) / (2.0 * off)).hypot((c - d) / (2.0 * off)).atan().to_degrees();
            let mut steep = |ox: f64, oz: f64, off: f64| -> Result<f64, String> { Ok(slope(high(ox + off, oz)?, high(ox - off, oz)?, high(ox, oz + off)?, high(ox, oz - off)?, off)) };
            let here = steep(0.0, 0.0, 10.0)?;
            let round = [(30.0, 0.0), (-30.0, 0.0), (0.0, 30.0), (0.0, -30.0)];
            let mut uneven = 0.0f64;
            for (ox, oz) in round {
                uneven = uneven.max((steep(ox, oz, 10.0)? - here).abs());
            }
            let p = worlds.get(id).and_then(|w| w.placed()).ok_or("not laid")?;
            let d = p.globe.from_map(map);
            let w = worlds.get(id).ok_or("no world")?;
            if !ground.hold(p, d, |k| w.squares.get(k)) {
                continue;
            }
            let g = ground.here(p, d);
            if g.sea || g.water > 0.0 {
                continue;
            }
            let band = BANDS.windows(2).position(|b| here < b[1]).unwrap_or(4);
            let [lat, lon] = lat_lon_on_planet(seed, map).map(f64::to_degrees);
            let gate = lat_lon_on_planet(seed, p.gate.place.up)[1].to_degrees();
            let hour = (11.0 - (lon - gate) / 15.0).rem_euclid(24.0);
            let told = format!("--at={lat:.4},{lon:.4} --hour={hour:.1}  {here:.0} degrees, {uneven:.0} more or less round it; {:.0} m high, {:.0} degC in summer, {:.1} m of rain", g.bed, g.summer, g.rain);
            let cover = COVERS.iter().position(|c| *c == g.cover).map_or_else(|| "?".into(), |k| format!("{k:02} {:?}", g.cover));
            let kept = best.entry((cover, band)).or_default();
            kept.push((uneven, told));
            kept.sort_by(|a, b| a.0.total_cmp(&b.0));
            kept.truncate(3);
        }
    }
    for ((cover, band), kept) in best {
        for (_, told) in kept {
            println!("{cover:<28} {:>2} to {:>2}  {told}", BANDS[band], BANDS[band + 1]);
        }
    }
    Ok(())
}
