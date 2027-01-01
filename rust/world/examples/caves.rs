//! A world's caves counted: over squares drawn at random of its ground that may hold one, old lava's or limestone, how many hold one, how one comes in, how long a square takes; how long the walls of its
//! four widest take to make; and where the first few are, as the game is told a place. No game, no card: `caves <threads> <squares> <seed>...`.
use std::error::Error;
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use base::stream::Stream;
use forms::caves::field::{Field, Land};
use forms::caves::mesh::Mesh;
use forms::caves::nets::net;
use forms::caves::tube::Mouth;
use world::caves::walled::Rubble;
use world::caves::{Cell, cave_of, lava_ran, limestone};
use world::map::ways::{V3, dot};
use world::other_world::lat_lon_on_planet;
use world::worlds::{Ground, Own, Which, Worlds};

fn main() -> Result<(), Box<dyn Error>> {
    let said: Vec<u32> = std::env::args().skip(1).map(|a| a.parse()).collect::<Result<_, _>>()?;
    let [threads, many, seeds @ ..] = &said[..] else { return Err("caves <threads> <squares> <seed>...".into()) };
    let pool = Pool::new(*threads as usize);
    for seed in seeds {
        let mut worlds = Worlds::new(1, 256, pool.threads());
        let id = worlds.ask(Which::gate(*seed), Need::Ahead, &pool).ok_or("no such world")?;
        while !worlds.get(id).is_some_and(|w| w.ready()) {
            worlds.beat(&[], &pool);
            std::thread::sleep(Duration::from_millis(1));
        }
        let p = worlds.get(id).and_then(|w| w.placed()).ok_or("not laid")?;
        let (radius, mut random) = (p.globe.radius, Stream::new(*seed, 9));
        // (Ways as likely anywhere, those on its lava kept, or on its limestone, out of the sea.)
        let mut squares: Vec<Cell> = Vec::new();
        let dry = |q: V3| p.high(p.globe.from_map(q)) > p.globe.land[0] + 5.0;
        let mut asked = 0;
        while squares.len() < *many as usize && asked < 200_000 {
            asked += 1;
            let v: V3 = std::array::from_fn(|_| random.between(-1.0, 1.0));
            let long = dot(v, v).sqrt();
            if (0.1..1.0).contains(&long) && dry(v.map(|c| c / long)) && (limestone(&p.mapped) || lava_ran(&p.mapped, v.map(|c| c / long))) {
                squares.push(Cell::of(v.map(|c| c / long), radius));
            }
        }
        let (mut ground, mut own) = (Ground::new(p.mapped.map.size), Own::default());
        let from = Instant::now();
        let (mut found, mut worst) = (Vec::new(), 0.0f64);
        for c in &squares {
            let one = Instant::now();
            found.extend(cave_of(p, *c, &mut ground, &mut own));
            worst = worst.max(one.elapsed().as_secs_f64());
        }
        let hills = found.iter().filter(|f| matches!(f.cave.mouth(), Mouth::Hillside { .. })).count();
        let share = squares.len() as f64 / f64::from(asked);
        println!("{seed}: dry ground for them on {:.3} % of it; {} squares, {} caves, {hills} from a hillside; {:.1} ms a square, {:.0} the worst", 100.0 * share, squares.len(), found.len(), 1000.0 * from.elapsed().as_secs_f64() / squares.len().max(1) as f64, 1000.0 * worst);
        // (Its walls whole, twice each; of that, its rings and its rock's walls, told apart on land that lies flat over it.)
        let mut widest: Vec<_> = found.iter().collect();
        widest.sort_by(|a, b| (b.cave.half() * b.cave.line().long()).total_cmp(&(a.cave.half() * a.cave.line().long())));
        let mut rubble = Rubble::default();
        for f in widest.into_iter().take(4) {
            let timed = |of: &mut dyn FnMut()| { let from = Instant::now(); of(); from.elapsed().as_secs_f64() };
            let mut faces = 0;
            let whole = [0; 3].map(|_| timed(&mut || faces = f.walled(p, &mut ground, &mut own, &mut rubble).map_or(0, |w| w.mesh.faces.len())));
            let rings = timed(&mut || drop(Mesh::of(&*f.cave, f.open())));
            let field = Field::new(&*f.cave, (1, !limestone(&p.mapped)), Land::over(&*f.cave, |at| vec![100.0; at.len()]));
            let walls = timed(&mut || drop(net(&field)));
            println!("  {:.0} m long, {:.0} wide: {faces} triangles, whole {:.2} s, {:.2}, {:.2}; its rings {rings:.2}, its rock's walls {walls:.2}", f.cave.line().long(), 2.0 * f.cave.half(), whole[0], whole[1], whole[2]);
        }
        // (Two of a kind at the most, and two with a hole in a roof.)
        let kind = |hill: bool| found.iter().filter(move |f| matches!(f.cave.mouth(), Mouth::Hillside { .. }) == hill).take(2);
        let holed = found.iter().filter(|f| f.cave.hole().is_some()).take(2);
        println!("  {} with a hole in a roof", found.iter().filter(|f| f.cave.hole().is_some()).count());
        for f in kind(true).chain(kind(false)).chain(holed) {
            // (Views as `spot` takes them, each at its mouth over the land as it lies: from before it, from near it, from over it.)
            let way = |z: f64| f.chart.way([0.0, z], p.globe.radius);
            let place = |z: f64| lat_lon_on_planet(*seed, p.globe.to_map(way(z))).map(f64::to_degrees);
            let [lat, lon] = place(0.0);
            // (The land as its maker reads it, over its mouth's floor: `be "the cave -5"` tells it as it is drawn.)
            let held = ground.hold_own(p, way(0.0), &mut own);
            let told: Vec<String> = [-10.0, -5.0, -1.0, 2.0, 6.0].map(|z| format!("{z:.0}: {:.2}", ground.bed(p, way(z)) - f.high)).into();
            println!("  {:?}, held {held}, the land by how far in, m: {}", f.cave.mouth(), told.join(", "));
            // (The same by the tile each place is on, where that is another than its mouth's: `Ground` reads one at a time.)
            for [x, z] in [[-24.0, 12.0], [-18.0, 12.0], [-12.0, 12.0], [12.0, 12.0], [18.0, 12.0], [24.0, 12.0], [0.0, 30.0], [0.0, -20.0]] {
                let d = f.chart.way([x, z], p.globe.radius);
                ground.hold_own(p, way(0.0), &mut own);
                let one = Ground::one_tile(p, &[way(0.0), d]);
                let by_mouth = ground.bed(p, d) - f.high;
                ground.hold_own(p, d, &mut own);
                println!("    {x:.0} aside, {z:.0} in: {by_mouth:.2} by its mouth's tile, {:.2} by its own{}", ground.bed(p, d) - f.high, if one { "" } else { ", another" });
            }
            let ([a, b], [c, d]) = (place(-14.0), place(14.0));
            let to = ((d - b) * lat.to_radians().cos()).atan2(c - a).to_degrees().rem_euclid(360.0);
            println!("    {lat:.5} {lon:.5}  {:?}, {:.0} m long, {:.1} wide at the most, {} stones dripped", f.cave.mouth(), f.cave.line().long(), 2.0 * f.cave.half(), f.cave.drips().len());
            if !ground.hold_own(p, f.chart.turn[1], &mut own) {
                continue;
            }
            let bed = |z: f64| {
                let mut out = [0.0];
                ground.beds(p, &[way(z)], &mut out);
                out[0]
            };
            let here = ground.here(p, way(0.0));
            println!("      {:?}, summer {:.1}, half its swing {:.1}, north {:.2}", here.cover, here.summer, here.half, here.north);
            if let Some(h) = f.cave.hole() {
                println!("      a hole in its roof {:.0} m in, {:.1} wide, through {:.1} m of rock, {:.1} m over its floor", h.on[0], 2.0 * h.wide, h.top - 1.5 - h.roof, h.roof - f.cave.at(h.at).map_or(0.0, |s| s.floor));
                let over = f.chart.way([h.at[0], h.at[1] - 9.0], p.globe.radius);
                let [lat, lon] = lat_lon_on_planet(*seed, p.globe.to_map(over)).map(f64::to_degrees);
                let [ns, ew] = [if lat < 0.0 { 'S' } else { 'N' }, if lon < 0.0 { 'W' } else { 'E' }];
                println!("      over {seed} {:.6}{ns} {:.6}{ew} 5m h{to:.0} d32", lat.abs(), lon.abs());
            }
            let aim = if matches!(f.cave.mouth(), Mouth::Hillside { .. }) { f.high + 0.5 * f.cave.high() } else { bed(6.0) - 1.0 };
            // (Walked in: how far one turns, degrees, then goes, m, to each 5 m of its middle.)
            let line = f.cave.line();
            let (mut told, mut faces) = (String::new(), 0.0f64);
            for s in (0..(line.long() / 5.0) as usize).map(|k| k as f64 * 5.0) {
                let ([x, z], [a, b]) = (line.place([s, 0.0]), line.place([s + 5.0, 0.0]));
                let to = (a - x).atan2(b - z).to_degrees();
                told += &format!(" {:.0}", to - faces);
                faces = to;
            }
            println!("      turns each 5 m, to its right:{told}");
            for (z, up) in [(-14.0, 3.0), (-5.0, 1.8), (-9.0, 14.0)] {
                let [lat, lon] = place(z);
                let down = (bed(z) + up - aim).atan2(4.0 - z).to_degrees();
                let [ns, ew] = [if lat < 0.0 { 'S' } else { 'N' }, if lon < 0.0 { 'W' } else { 'E' }];
                println!("      {seed} {:.6}{ns} {:.6}{ew} {up}m h{to:.0} {}{:.0}", lat.abs(), lon.abs(), if down < 0.0 { 'u' } else { 'd' }, down.abs());
            }
        }
    }
    Ok(())
}
