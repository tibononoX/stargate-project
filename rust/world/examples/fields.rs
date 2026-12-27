//! Where a world's fields of flowers are and in flower on a day (world/rules/fields.wgsl), as views to look at them from (`desk --views`): `fields <threads> <seed> [places]
//! [ms since 1970]`. Its land gone over evenly; round each place on open ground the middle of a field looked for within 3 km, its flowers counted. Needs no card.
use std::error::Error;
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use base::num::V3 as Step;
use world::given::Frame;
use world::map::ways::V3;
use world::numbers::fields::{GROUNDS, kinds, rich};
use world::numbers::{covers::COVERS, herbs};
use world::other_world::lat_lon_on_planet;
use world::patch::trees::What;
use world::strewn::Strewn;
use world::worlds::{Eye, Ground, Which, Worlds};

/// The ground at a way, its squares waited for.
fn held(worlds: &mut Worlds, ground: &mut Ground, seed: u32, d: V3, pool: &Pool) -> Result<(), String> {
    let id = worlds.ask(Which::gate(seed), Need::Ahead, pool).ok_or("no world")?;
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
    let [threads, seed, rest @ ..] = &said[..] else { return Err("how many threads, which world: see the top of rust/world/examples/fields.rs".into()) };
    let (many, seed) = (rest.first().copied().unwrap_or(200.0) as usize, *seed as u32);
    let pool = Pool::new(*threads as usize);
    let mut worlds = Worlds::new(1, 256, pool.threads());
    let id = worlds.ask(Which::gate(seed), Need::Ahead, &pool).ok_or("no such world")?;
    while !worlds.get(id).is_some_and(|w| w.ready()) {
        worlds.beat(&[], &pool);
        std::thread::sleep(Duration::from_millis(1));
    }
    // (The north's early summer, unless told a day; its plants' year is behind its sun's, as its warmth is.)
    let env = rules::environment::seeded_planet(seed);
    let of_year = |now: f64| (rules::calendar::year_phase(&env, seed, now) - rules::calendar::LAG).rem_euclid(1.0);
    let first = || (0..4000).map(|d| 1_765_000_000_000.0 + 43_200_000.0 * f64::from(d)).find(|now| (0.22..0.27).contains(&of_year(*now)));
    let day = rest.get(1).copied().or_else(first).unwrap_or(1_765_000_000_000.0);
    let phase = of_year(day);
    println!("fields on --now={day}, {phase:.2} of the year; how many it has: {:.2}", rich(seed));
    let mut ground = Ground::new(96);
    let mut frame = Box::new(<Frame as base::bytemuck::Zeroable>::zeroed());
    for k in 0..many {
        // (Evenly over the globe, a turn of the golden angle a place, from pole to pole.)
        let (y, a) = (1.0 - 2.0 * (k as f64 + 0.5) / many as f64, 2.399_963_229_728_653 * k as f64);
        let r = (1.0 - y * y).sqrt();
        let map: V3 = [r * a.cos(), y, r * a.sin()];
        let d = worlds.get(id).and_then(|w| w.placed()).ok_or("not laid")?.globe.from_map(map);
        held(&mut worlds, &mut ground, seed, d, &pool)?;
        let p = worlds.get(id).and_then(|w| w.placed()).ok_or("not laid")?;
        let on = |c| GROUNDS.iter().position(|g| g.iter().any(|k| COVERS[*k] == c));
        let g = ground.here(p, d);
        let Some(sort) = on(g.cover).filter(|_| !g.sea && g.water <= 0.0) else { continue };
        // (Steps from there, east and north, on the flat: their middle's noises told by the way it is.)
        p.globe.look_from(&mut frame, d);
        let r = p.globe.radius;
        let north_map = [-map[0] * map[1], 1.0 - map[1] * map[1], -map[2] * map[1]];
        let long = |v: V3| v.iter().map(|x| x * x).sum::<f64>().sqrt();
        let n = p.globe.from_map(north_map.map(|x| x / long(north_map)));
        let e: V3 = core::array::from_fn(|k| d[(k + 1) % 3] * n[(k + 2) % 3] - d[(k + 2) % 3] * n[(k + 1) % 3]);
        let step = |x: f64, y: f64| -> V3 { core::array::from_fn(|k| x * e[k] + y * n[k]) };
        let mut rule = world::fields::one::State::new(&frame, &p.numbers);
        let mut at = |x: f64, y: f64| {
            let s = step(x, y);
            let q = Step::new(s[0] as f32, s[1] as f32, s[2] as f32);
            (f64::from(rule.fieldAt_(q, sort as i32)), f64::from(rule.fieldBand_(q)))
        };
        // (Its middle: where five places 40 m apart are the most in one.)
        let mut best = (0.0, [0.0; 2]);
        for (i, j) in (-60..=60).flat_map(|i| (-60..=60).map(move |j| (50.0 * f64::from(i), 50.0 * f64::from(j)))) {
            if at(i, j).0 <= best.0 / 5.0 {
                continue;
            }
            let sum = [[0.0, 0.0], [40.0, 0.0], [-40.0, 0.0], [0.0, 40.0], [0.0, -40.0]].iter().map(|o| at(i + o[0], j + o[1]).0).sum();
            if sum > best.0 {
                best = (sum, [i, j]);
            }
        }
        if best.0 < 3.0 {
            continue;
        }
        let band = at(best.1[0], best.1[1]).1.floor() as usize & 3;
        let s = step(best.1[0], best.1[1]);
        let there: V3 = core::array::from_fn(|k| d[k] + s[k] / r);
        let there = there.map(|x| x / long(there));
        held(&mut worlds, &mut ground, seed, there, &pool)?;
        let p = worlds.get(id).and_then(|w| w.placed()).ok_or("not laid")?;
        let g = ground.here(p, there);
        let [lat, lon] = lat_lon_on_planet(seed, p.globe.to_map(there)).map(f64::to_degrees);
        if on(g.cover) != Some(sort) || g.sea || g.water > 0.0 {
            continue;
        }
        let kind = kinds(&p.numbers)[sort][band];
        let all = p.mapped.herbs();
        let own = kind.and_then(|k| all.iter().find(|h| h.0 == k));
        let look = own.map(|h| (h, h.1.look((phase + if lat < 0.0 { 0.5 } else { 0.0 }).fract())));
        let (hue, much) = look.map_or(([0.0; 3], 0.0), |(h, l)| (h.1.field(&l).0, l.bloom[3]));
        let mut strewn = Strewn::new(p.mapped.map.size, What::Small);
        strewn.hold(p, there, 6.0, 99);
        let near = strewn.lying().filter(|t| herbs::which(&p.numbers, t.kind) && t.way(p).iter().zip(&there).map(|(a, b)| (a - b).powi(2)).sum::<f64>().sqrt() * r < 6.0).count();
        let gate = lat_lon_on_planet(seed, p.gate.place.up)[1].to_degrees();
        let hour = (11.0 - (lon - gate) / 15.0).rem_euclid(24.0);
        println!(
            "field {much:.2} open  {lat:.6},{lon:.6} {hour:.1}  {:?}, {} {:.1} a m2, colour {hue:.2?}, slope {:.2}",
            g.cover,
            own.map_or("none", |h| h.1.name()),
            near as f64 / (core::f64::consts::PI * 36.0),
            g.slope
        );
    }
    Ok(())
}
