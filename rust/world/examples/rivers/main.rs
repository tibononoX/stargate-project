//! Whether a world's rivers run down (docs/rust-plan/24, RW1): walks along them on the land as it is drawn near, both ways from rivers of its map's finest squares,
//! some 20 km each way, and tells how far their water's top climbs on its way down; and how far the land of its map's finest squares lies under the rivers' own beds,
//! before the near land is laid on it. No game, no card. `rivers <threads> <seed> <places to begin at>`, 1 GB, a minute.
//! `rivers <threads> <seed> at <lat,lon> <lat,lon>`: the same from one place to another alone, each step told. `… square <lat,lon>`: a finest square's land and rivers.
//! `… steep <places>`: how much of its mountains' rivers is as steep as each kind of bed asks, and the widest of each kind.
//! `… across <lat,lon> …`: the land across the river nearest each place, and along it.
//! `… open`: brooks and rivers of its warm open land, to stand a test or a picture by, and which way each runs.
//! `… cones <many>`: how far under its land its rivers run by so many of its volcanoes.
//! `… troughs <many>`: its deepest valleys, its glaciers' and its rivers' own: where, and how much of a U each is. `… falls <many>`: the widest falls
//! of side streams into so many of its glaciers' valleys, to stand a picture by.
//! `… lakes`: the forty lakes most water runs to, and where the greatest river of each comes to it.
mod cones;
mod steep;
mod troughs;
mod walk;

use std::error::Error;
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::time::Instant;

use base::jobs::{Need, Pool};
use world::map::ways::{V3, aside, cell_of, face_way, unit, way_face};
use world::other_world::{lat_lon_on_planet, way_on_planet};
use world::patch::held;
use world::tiles::{CELLS, Lists, SIDE};
use world::worlds::{Placed, Which, Worlds};

use walk::{BESIDE, Lies, MAY, On, Sides, Step, Stretch, Walker, apart, beside, read_from, picked, stretches};

type Told<T> = Result<T, Box<dyn Error>>;
/// Where the land of its finest squares is counted: the cells a river crosses, those within a kilometre of one; of these, those in a hollow whose lake has no way out, apart.
const WHERE: [&str; 4] =
    ["a river crosses", "a river crosses, in a hollow with no way out", "within a kilometre of a river", "within a kilometre of a river, in a hollow with no way out"];
/// A finest square's land over its sea, m, every other cell; then, of the cells by a river, how high that river's bed is.
fn square_told(p: &Placed, seed: u32, way: V3) {
    let (map, plan) = (&p.mapped.map, &p.mapped.plan);
    let c = cell_of(way, map.size);
    let [i, j] = [c % map.size, c / map.size % map.size].map(|k| (k as f64 + 0.5) / map.size as f64);
    let middle = face_way(c / map.size / map.size, i, j);
    let of = |c: usize| (map.cells[4 * c], map.cells[4 * c + 3], plan.water.ground[c], plan.valleys.bed[c], map.water[4 * c], plan.water.lake[c], plan.water.flow[c]);
    println!(
        "its map: {:?} m, how mountainous; its cell, {c}, its middle at {}, and those round it (height, mountains, ground, bed, water's depth, lake, flow):",
        world::map::ways::map_at(&map.cells, map.size, way),
        told(seed, middle)
    );
    println!("  {:?}", of(c));
    [c - 1, c + 1, c - map.size, c + map.size].iter().for_each(|b| println!("    {:?}", of(*b)));
    let mut one = Lists::default();
    for level in 1..=world::tiles::LEVELS {
        let mut keys = Vec::new();
        held::under(world::tiles::finest(map.radius_km), [way].into_iter(), &mut keys);
        let Some(k) = keys.pop() else { return };
        let by = world::tiles::LEVELS - level;
        let key = world::tiles::TileKey { level, face: k.face, i: k.i >> (2 * by), j: k.j >> (2 * by) };
        let t = p.mapped.square(key, &mut one);
        let across = f64::from(world::tiles::level_size(level));
        let near = |c: &usize| {
            let at = |k: u32, n: usize| (f64::from(k * world::tiles::TILE) + n as f64 - 0.5) / across;
            apart(face_way(key.face as usize, at(key.i, c % SIDE), at(key.j, c / SIDE)), way, 1.0)
        };
        let Some(c) = (0..CELLS).min_by(|a, b| near(a).total_cmp(&near(b))) else { return };
        println!("level {level}: its land {:?}, its water {:?}", &t.land[4 * c..][..4], &t.water[4 * c..][..4]);
    }
    let mut keys = Vec::new();
    held::under(world::tiles::finest(p.mapped.map.radius_km), [way].into_iter(), &mut keys);
    let (Some(key), mut lists) = (keys.pop(), Lists::default()) else { return };
    let tile = p.mapped.square(key, &mut lists);
    let across = f64::from(world::tiles::level_size(key.level));
    let (_, s, t) = way_face(way);
    let [x, y] = [(s, key.i), (t, key.j)].map(|(v, k)| (v * across - f64::from(k * world::tiles::TILE) + 1.0) as i32);
    println!(
        "the cells round it, from it across and down: each one's land; its rivers': off, half as wide, m, bed over its sea, how much of a river, its number, which it runs into"
    );
    for (b, a) in (-3..=3).flat_map(|b| (-3..=3).map(move |a| (b, a))).filter(|(b, a)| (0..SIDE as i32).contains(&(x + a)) && (0..SIDE as i32).contains(&(y + b))) {
        let c = (y + b) as usize * SIDE + (x + a) as usize;
        print!("  {a:2} {b:2} {:7.1}", tile.land[4 * c]);
        for v in (1..4).map(|k| &tile.water[4 * (k * CELLS + c)..][..4]).filter(|v| v[3] as i32 & 2047 != 0) {
            let (wide, of) = ((v[1] / 128.0).floor(), v[3] as i32);
            print!(" | {:6.0} {:4.1} {:7.1} {:3.0} {:4}>{:4}", v[0], wide / 10.0, (v[2] / 64.0).floor() / 8.0 - 12000.0, v[1] - 128.0 * wide, of & 2047, (of / 2048) & 2047);
        }
        println!();
    }
    for bed in [false, true] {
        for y in (1..SIDE - 1).step_by(2) {
            for c in (1..SIDE - 1).step_by(2).map(|x| y * SIDE + x) {
                let v = &tile.water[4 * (CELLS + c)..][..4];
                match (bed, v[3] as i32 & 2047 != 0 && f64::from(v[0].abs()) < 900.0) {
                    (false, _) => print!("{:5.0}", tile.land[4 * c]),
                    (true, true) => print!("{:5.0}", (v[2] / 64.0).floor() / 8.0 - 12000.0),
                    (true, false) => print!("    ."),
                }
            }
            println!();
        }
        println!();
    }
}
/// A place, as one says where it is: how far north, how far east.
fn told(seed: u32, w: V3) -> String {
    let [lat, lon] = lat_lon_on_planet(seed, w).map(f64::to_degrees);
    format!("{lat:.5},{lon:.5}")
}
/// How often a river runs on a dike.
fn beside_told(sides: &mut Sides) {
    for (off, l) in BESIDE.into_iter().zip(sides) {
        l.sort_by(f64::total_cmp);
        let under = |by: f64| 100.0 * l.partition_point(|v| *v < -by) as f64 / l.len().max(1) as f64;
        let at = |q: f64| l.get((q * l.len() as f64) as usize).copied().unwrap_or(f64::NAN);
        println!(
            "the lower side {off:4.0} m off its banks, {} places: half {:.1} m over its water; under it by over 1 m {:.1} %, 5 m {:.1} %, 20 m {:.1} %, 100 m {:.1} %",
            l.len(),
            at(0.5),
            under(1.0),
            under(5.0),
            under(20.0),
            under(100.0)
        );
    }
}
/// What it all comes to: under and over 100 m up, then the worst; the squares' land by the lines.
fn summed(seed: u32, radius_km: f64, all: &mut [Stretch], land: &mut Lies) {
    for (name, low, top) in [("over 100 m up", 100.0, f64::MAX), ("under 100 m up", f64::MIN, 100.0)] {
        let of = |what: fn(&Stretch) -> f64| all.iter().filter(|s| (low..top).contains(&s.high)).map(what).sum::<f64>();
        let long = of(|s| s.long);
        println!(
            "{name}: {:.0} km of rivers: fall {:.0} m, climb {:.0} m, uphill over {:.1} % of their length",
            long / 1000.0,
            of(|s| s.fall),
            of(|s| s.climb),
            100.0 * of(|s| s.uphill) / long.max(1.0)
        );
    }
    let up = all.iter().filter(|s| s.back > MAY).count();
    println!("{up} of {} stretches come back up by more than {MAY} m; the worst:", all.len());
    all.sort_by(|a, b| b.back.total_cmp(&a.back));
    for s in all.iter().take(15).filter(|s| s.back > 0.1) {
        let [a, b] = s.between;
        println!(
            "  {:.1} m, from {} to {}: {:.1} km, half as wide {:.1} m, {:.0} m up, falls {:.1} m",
            s.back,
            told(seed, a),
            told(seed, b),
            s.long / 1000.0,
            s.half,
            s.high,
            s.fall
        );
    }
    for (name, l) in WHERE.into_iter().zip(land) {
        l.sort_by(|a, b| a.0.total_cmp(&b.0));
        let at = |q: f64| l.get((q * l.len() as f64) as usize).map_or(f32::NAN, |v| v.0);
        let under = |by: f32| 100.0 * l.partition_point(|v| v.0 < -by) as f64 / l.len().max(1) as f64;
        println!("its squares' land over the line, {} cells {name}:", l.len());
        print!("  1 % {:.1}, 5 % {:.1}, half {:.1}, 95 % {:.1} m;", at(0.01), at(0.05), at(0.5), at(0.95));
        print!(" under it by over 0.5 m {:.1} %, 3 m {:.1} %, 10 m {:.1} %, 30 m {:.1} %, 100 m {:.1} %; as at", under(0.5), under(3.0), under(10.0), under(30.0), under(100.0));
        [0.0, 0.01, 0.03].iter().filter_map(|q| l.get((q * l.len() as f64) as usize)).for_each(|v| print!(" {} ({:.0})", told(seed, read_from(v.1, radius_km)), v.0));
        println!();
    }
}

/// What its rivers say of how they run, held against what was walked (docs/rust-plan/24, RW3).
fn runs_told(seed: u32, all: &[Stretch]) {
    let sum = |of: fn(&Stretch) -> f64| all.iter().map(of).sum::<f64>();
    println!(
        "their own word: {:.0} km nearer their ends over {:.0} walked, farther again by {:.0} m at the most; a fall of {:.0} m for the {:.0} walked",
        sum(|s| s.told.nearer) / 1000.0,
        sum(|s| s.long) / 1000.0,
        all.iter().map(|s| s.told.farther).fold(0.0, f64::max),
        sum(|s| s.told.fall),
        sum(|s| s.fall)
    );
    let mut again: Vec<&Stretch> = all.iter().filter(|s| s.told.farther > 100.0).collect();
    again.sort_by(|a, b| b.told.farther.total_cmp(&a.told.farther));
    println!("  {} stretches farther again by over 100 m; the most:", again.len());
    again.iter().take(8).for_each(|s| println!("    {:.0} m at {}, half as wide {:.1} m", s.told.farther, told(seed, s.told.there), s.half));
    println!("  by how steep they are, m a km: how many, how long, half as wide as, how fast");
    for (low, top) in [(0.0, 0.3), (0.3, 1.0), (1.0, 3.0), (3.0, 10.0), (10.0, 30.0), (30.0, 100.0), (100.0, f64::MAX)] {
        let of: Vec<&Stretch> = all.iter().filter(|s| (low..top).contains(&(1000.0 * s.fall / s.long))).collect();
        let long = of.iter().map(|s| s.long).sum::<f64>();
        let mean = |f: fn(&Stretch) -> f64| of.iter().map(|s| f(s) * s.long).sum::<f64>() / long.max(1.0);
        let [least, most] = [f64::min, f64::max].map(|m| of.iter().map(|s| s.told.speed).reduce(m).unwrap_or(f64::NAN));
        println!("  from {low:5.1}: {:4} of {:6.1} km, {:6.1} m, {:.2} m a second ({least:.2} to {most:.2})", of.len(), long / 1000.0, mean(|s| s.half), mean(|s| s.told.speed));
        // (Places to look at one, within 40 degrees of the middle of its world: the greatest, the swiftest.)
        let warm = of.iter().filter(|s| lat_lon_on_planet(seed, s.told.swift.1[0])[0].to_degrees().abs() < 40.0);
        for by in [|s: &Stretch| s.half, |s: &Stretch| s.told.swift.0] {
            if let Some(s) = warm.clone().max_by(|a, b| by(a).total_cmp(&by(b))) {
                let [here, on] = s.told.swift.1;
                println!("        as at {}, down to {}: half as wide {:.1} m, {:.2} as swift as its waves", told(seed, here), told(seed, on), s.half, s.told.swift.0);
            }
        }
    }
    let bends: Vec<[f64; 3]> = all.iter().flat_map(|s| s.told.bends.iter().copied()).collect();
    for (low, top) in [(0.0, 3.0), (3.0, 6.0), (6.0, 12.0), (12.0, 30.0)] {
        // (By how many of its widths wide its bend is, as walked.)
        let of: Vec<_> = bends.iter().filter(|[_, walked, half]| (low..top).contains(&(1.0 / (2.0 * half * walked.abs().max(1e-9))))).collect();
        let right = of.iter().filter(|[told, walked, _]| told * walked > 0.0).count();
        let mut share: Vec<f64> = of.iter().map(|[told, walked, _]| told / walked).collect();
        share.sort_by(f64::total_cmp);
        let at = |q: f64| share.get((q * share.len() as f64) as usize).copied().unwrap_or(f64::NAN);
        println!(
            "  bends {low} to {top} widths round: {} steps, their inside told right at {:.1} %; as tight as walked: {:.2} times, half of them {:.2} to {:.2}",
            of.len(),
            100.0 * right as f64 / of.len().max(1) as f64,
            at(0.5),
            at(0.25),
            at(0.75)
        );
    }
}

/// The lakes most water runs to, the most first.
fn lakes_told(p: &Placed, seed: u32) {
    let (map, w) = (&p.mapped.map, &p.mapped.plan.water);
    let cut = world::tiles::Cutter::of(&p.mapped.plan, map, &p.mapped.planes, 407.0, true);
    let mut all: Vec<(usize, usize)> = Vec::new();
    for c in (0..w.down.len()).filter(|c| cut.leaving(*c).is_some()) {
        let Some(n) = w.next(c).filter(|d| cut.leaving(*d).is_none()).and_then(|d| usize::try_from(w.lake[d]).ok()) else { continue };
        match all.iter_mut().find(|l| l.0 == n) {
            Some(l) if w.flow[c] > w.flow[l.1] => l.1 = c,
            Some(_) => {}
            None => all.push((n, c)),
        }
    }
    all.sort_by(|a, b| w.flow[b.1].total_cmp(&w.flow[a.1]));
    for (n, c) in all.into_iter().take(40) {
        let (Some(l), Some(from), Some(d)) = (w.lakes.get(n), cut.leaving(c), w.next(c)) else { continue };
        let stand = l.cells.iter().filter(|c| w.stands(**c as usize)).count();
        let kind = if l.closed { "no way out" } else { "a way out" };
        println!(
            "lake {n}: {kind}, {:.0} m, {stand} of its hollow's {} cells under water; its greatest river, {:.0} m³ a second, at {}, then to {}",
            l.level,
            l.cells.len(),
            w.flow[c],
            told(seed, from.at),
            told(seed, cut.grid.ways[d])
        );
    }
}

/// The walk from one place to another, each step told.
fn from_to(p: &Placed, seed: u32, from: &str, to: &str) -> Told<()> {
    let way = |s: &str| -> Told<V3> {
        let (lat, lon) = s.split_once(',').ok_or("lat,lon")?;
        Ok(way_on_planet(seed, lat.parse()?, lon.parse()?))
    };
    let (a, b) = (way(from)?, way(to)?);
    let mut w = Walker::of(p);
    let u = unit(core::array::from_fn(|i| b[i] - a[i]));
    let Some(first) = [60.0, 280.0].into_iter().find_map(|half| if let Step::On(first) = w.across(a, u, half) { Some(first) } else { None }) else { return Err("no river there".into()) };
    for o in w.walk(first, unit(core::array::from_fn(|i| b[i] - a[i]))).0 {
        println!(
            "{:7.0} m  {}  top {:8.2}  half {:5.1} kept, {:5.1} seen, of {:2}  {:6.0} m to go; {:7.0} m to its end, falls {:6.2} m a km, {:4.2} m a second, bends {:7.4}",
            o.along,
            told(seed, o.at),
            o.top,
            o.half,
            o.seen,
            o.which,
            apart(o.at, b, w.radius),
            o.runs.far,
            1000.0 * o.runs.fall,
            o.runs.speed,
            o.runs.bend
        );
    }
    Ok(())
}

/// What is asked but the walks: whether it was one of those.
fn one_asked(p: &Placed, seed: u32, threads: usize, rest: &[String]) -> Told<bool> {
    if let [square, place] = rest
        && square == "square"
    {
        let (lat, lon) = place.split_once(',').ok_or("lat,lon")?;
        square_told(p, seed, aside(way_on_planet(seed, lat.parse()?, lon.parse()?), p.mapped.map.radius_km));
        return Ok(true);
    }
    if let [across, places @ ..] = rest
        && across == "across"
    {
        for place in places {
            let (lat, lon) = place.split_once(',').ok_or("lat,lon")?;
            steep::across(p, seed, way_on_planet(seed, lat.parse()?, lon.parse()?)).ok_or("no river there")?;
        }
        return Ok(true);
    }
    if let [steep, many] = rest
        && steep == "steep"
    {
        steep::told(p, seed, threads, many.parse()?, told);
        return Ok(true);
    }
    if let [cones, many] = rest
        && cones == "cones"
    {
        cones::told(p, seed, threads, many.parse()?, told);
        return Ok(true);
    }
    if let [troughs, many] = rest
        && troughs == "troughs"
    {
        troughs::told(p, seed, many.parse()?);
        return Ok(true);
    }
    if let [falls, many] = rest
        && falls == "falls"
    {
        troughs::falls_told(p, seed, many.parse()?);
        return Ok(true);
    }
    if rest.first().is_some_and(|r| r == "open") {
        steep::open_told(p, seed, told);
        return Ok(true);
    }
    if rest.first().is_some_and(|r| r == "lakes") {
        lakes_told(p, seed);
        return Ok(true);
    }
    if let [at, from, to] = rest
        && at == "at"
    {
        return from_to(p, seed, from, to).map(|()| true);
    }
    Ok(false)
}

fn main() -> Told<()> {
    let said: Vec<String> = std::env::args().skip(1).collect();
    let [threads, seed, rest @ ..] = &said[..] else { return Err("how many threads, which world, how many places".into()) };
    let (threads, seed): (usize, u32) = (threads.parse()?, seed.parse()?);
    let began = Instant::now();
    let pool = Pool::new(threads);
    let mut worlds = Worlds::new(1, 256, pool.threads());
    let id = worlds.ask(Which::gate(seed), Need::Ahead, &pool).ok_or("no such world")?;
    while worlds.get(id).and_then(|w| w.placed()).is_none() {
        worlds.beat(&[], &pool);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let p: &Placed = worlds.get(id).and_then(|w| w.placed()).ok_or("not laid")?;
    if one_asked(p, seed, threads, rest)? {
        return Ok(());
    }
    let many: usize = rest.first().ok_or("how many places")?.parse()?;
    let (map, size) = (&p.mapped.map, p.mapped.map.size);
    let at = |k: usize| (k as f64 + 0.5) / size as f64;
    let way = |c: usize| face_way(c / size / size, at(c % size), at(c / size % size));
    let mut starts: Vec<usize> = (0..6 * size * size).filter(|c| (20.0..2500.0).contains(&map.cells[4 * c]) && map.water[4 * c + 2] > 0.7).collect();
    // (Between two latitudes, either side: 0 and 45 unless told. What is found there says nothing of the land nearer the poles.)
    let from: f64 = rest.get(1).map_or(Ok(0.0), |d| d.parse())?;
    let to: f64 = rest.get(2).map_or(Ok(45.0), |d| d.parse())?;
    starts.retain(|c| (from..to).contains(&lat_lon_on_planet(seed, way(*c))[0].to_degrees().abs()));
    let starts: Vec<V3> = picked(starts, many).into_iter().map(way).collect();
    println!("world {seed}: ready in {:.1} s, {} places to begin at", began.elapsed().as_secs_f64(), starts.len());
    let ends = Mutex::new(std::collections::BTreeMap::<&str, usize>::new());
    let sides = Mutex::new(Sides::default());
    let (next, all, land) = (AtomicUsize::new(0), Mutex::new(Vec::new()), Mutex::new(Lies::default()));
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                let mut w = Walker::of(p);
                let (mut seen, mut lies) = (Lies::default(), Sides::default());
                loop {
                    let k = next.fetch_add(1, Ordering::Relaxed);
                    let Some(start) = starts.get(k) else { break };
                    let mut begins = Vec::new();
                    beside(p, [*start].into_iter(), &mut seen, &mut begins);
                    if begins.is_empty() {
                        *ends.lock().unwrap_or_else(|e| e.into_inner()).entry("no river in its square").or_insert(0) += 1;
                    }
                    for b in &begins {
                        let Some((first, u)) = w.met(b) else {
                            *ends.lock().unwrap_or_else(|e| e.into_inner()).entry("none met").or_insert(0) += 1;
                            continue;
                        };
                        let [(ahead, a), (behind, b)] = [u, u.map(|v| -v)].map(|u| w.walk(first, u));
                        for (why, line) in [(a, &ahead), (b, &behind)] {
                            // (Up it, that is its source; down it, it ends in nothing.)
                            let last = line.last().unwrap_or(&first);
                            let why = if why == "lost" && last.top < first.top - 0.1 { "lost on its way down" } else { why };
                            *ends.lock().unwrap_or_else(|e| e.into_inner()).entry(why).or_insert(0) += 1;
                            if why == "lost on its way down" {
                                println!("  lost {}, {:.0} m from {}, half as wide {:.1} m", told(seed, last.at), last.along, told(seed, first.at), last.half);
                            }
                        }
                        let line: Vec<On> = behind.into_iter().rev().map(|o| On { along: -o.along, ..o }).chain([first]).chain(ahead).collect();
                        w.sides(&line, &mut lies);
                        let found = stretches(&line);
                        all.lock().unwrap_or_else(|e| e.into_inner()).extend(found);
                    }
                }
                sides.lock().unwrap_or_else(|e| e.into_inner()).iter_mut().zip(lies).for_each(|(l, s)| l.extend(s));
                let mut land = land.lock().unwrap_or_else(|e| e.into_inner());
                land.iter_mut().zip(seen).for_each(|(l, s)| l.extend(s));
            });
        }
    });
    let (mut all, mut land) = (all.into_inner().unwrap_or_default(), land.into_inner().unwrap_or_default());
    println!("how the walks ended: {:?}", ends.into_inner().unwrap_or_default());
    summed(seed, map.radius_km, &mut all, &mut land);
    runs_told(seed, &all);
    beside_told(&mut sides.into_inner().unwrap_or_default());
    println!("{:.0} s in all", began.elapsed().as_secs_f64());
    Ok(())
}
