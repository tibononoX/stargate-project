//! Places by water to stand at in a test or a picture, found anew each time the land's rules move them (ticket 122): warm rivers, from a bank some metres
//! before one to the other side, by the way across them; warm sea a few metres deep over an even floor; and its deepest warm sea, open all round. No game, no card: `waters <threads> <seed>`.
use std::error::Error;
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use base::table::Id;
use world::map::ways::{V3, face_way};
use world::other_world::lat_lon_on_planet;
use world::worlds::{Eye, Ground, Here, Placed, Which, World, Worlds};

/// How far from the line warm water is looked for, degrees; how far each way from a cell's middle, m, a step at a time.
const WARM: f64 = 14.0;
const FAR: f64 = 3000.0;
const STEP: f64 = 6.0;
/// So many of each told.
const TOLD: usize = 6;

/// The ground there, its squares waited for.
fn here(worlds: &mut Worlds, ground: &mut Ground, id: Id<World>, map: V3, pool: &Pool) -> Result<Here, Box<dyn Error>> {
    let from = Instant::now();
    loop {
        let w = worlds.get(id).ok_or("no world")?;
        let p = w.placed().ok_or("not laid")?;
        let d = p.globe.from_map(map);
        if ground.hold(p, d, |k| w.squares.get(k)) {
            return Ok(ground.here(p, d));
        }
        if from.elapsed() > Duration::from_secs(30) {
            return Err("its squares never came".into());
        }
        worlds.beat(&[(id, Eye { at: map, high: 0.0, reach: 0.4 })], pool);
        std::thread::sleep(Duration::from_millis(1));
    }
}
/// The middles of its map's warm cells, those whose land `of` takes, the first told by it first.
fn cells(p: &Placed, seed: u32, of: impl Fn(f32) -> bool, by: impl Fn(usize) -> f32) -> Vec<V3> {
    let (map, size) = (&p.mapped.map, p.mapped.map.size);
    let at = |k: usize| (k as f64 + 0.5) / size as f64;
    let mut all: Vec<(f32, V3)> = (0..6 * size * size).filter(|c| of(map.cells[4 * c])).map(|c| (by(c), face_way(c / size / size, at(c % size), at(c / size % size)))).collect();
    all.retain(|(_, w)| lat_lon_on_planet(seed, *w)[0].to_degrees().abs() < WARM);
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    all.into_iter().map(|a| a.1).collect()
}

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
    let radius = f64::from(p.numbers.R_);
    // (Its rivers by how much water its map has going through a cell, `GlobeMap::water`'s third; its shallow sea by how near its top its floor is.)
    let rivers = cells(p, seed, |h| (5.0..400.0).contains(&h), |c| p.mapped.map.water[4 * c + 2]);
    let shallows = cells(p, seed, |h| (-60.0..0.0).contains(&h), |c| p.mapped.map.cells[4 * c]);
    let told = |w: V3| lat_lon_on_planet(seed, w).map(f64::to_degrees);
    for deep in cells(p, seed, |h| h < -500.0, |c| -p.mapped.map.cells[4 * c]).iter().take(3) {
        let [a, b] = told(*deep);
        println!("the open sea, among the deepest: {a:.5},{b:.5}");
    }
    let mut ground = Ground::new(96);
    // (Along a parallel, so many metres to the east.)
    let aside = |w: V3, x: f64| -> V3 {
        let l = w[0].hypot(w[2]).max(1e-9);
        let v = [w[0] + x / radius * w[2] / l, w[1], w[2] - x / radius * w[0] / l];
        let l = v.iter().map(|c| c * c).sum::<f64>().sqrt();
        v.map(|c| c / l)
    };
    let mut found = 0;
    for middle in rivers.iter().step_by(3).take(60) {
        // (Dry, then water a man's height deep and some tens of metres wide, then dry again.)
        let (mut began, mut deep) = (None, 0f64);
        for k in 0..(2.0 * FAR / STEP) as i32 {
            let x = f64::from(k) * STEP - FAR;
            let g = here(&mut worlds, &mut ground, id, aside(*middle, x), &pool)?;
            let wet = g.water > 0.0 && !g.sea;
            match (wet, began) {
                (true, None) if k > 0 => began = Some(x),
                (true, Some(_)) => deep = deep.max(g.water),
                (false, Some(from)) => {
                    if (18.0..90.0).contains(&(x - from)) && deep > 1.2 && found < TOLD {
                        let ([a, b], [c, d]) = (told(aside(*middle, from - 8.0)), told(aside(*middle, x + 8.0)));
                        println!("a river {:.0} m wide, {deep:.1} m deep, {:.0} degC in summer, {:?}: from {a:.5},{b:.5} to {c:.5},{d:.5}", x - from, g.summer, g.cover);
                        found += 1;
                    }
                    (began, deep) = (None, 0.0);
                }
                _ => {}
            }
        }
        if found >= TOLD {
            break;
        }
    }
    // (The sea along a parallel through each, by hundreds of metres.)
    let mut found = 0;
    'cells: for middle in shallows.iter().step_by(3).take(400) {
        for k in -30..=30 {
            let x = f64::from(k) * 100.0;
            let mut deep = Vec::with_capacity(3);
            for off in [0.0, -30.0, 30.0] {
                let g = here(&mut worlds, &mut ground, id, aside(*middle, x + off), &pool)?;
                if !g.sea {
                    break;
                }
                deep.push(g.water);
            }
            let (least, most) = deep.iter().fold((f64::MAX, 0f64), |(a, b), d| (a.min(*d), b.max(*d)));
            if deep.len() == 3 && least > 2.5 && most < 8.0 && most - least < 1.0 {
                let [a, b] = told(aside(*middle, x));
                println!("the sea {least:.1} to {most:.1} m deep over 60 m: {a:.5},{b:.5}");
                found += 1;
                if found >= TOLD {
                    break 'cells;
                }
                continue 'cells;
            }
        }
    }
    Ok(())
}
