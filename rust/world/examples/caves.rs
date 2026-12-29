//! A world's caves counted: over squares of its lava's ground drawn at random, how many hold one, how one comes in, how long a square takes; and where the first few
//! are, as the game is told a place. No game, no card: `caves <threads> <squares> <seed>...`.
use std::error::Error;
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use base::stream::Stream;
use forms::caves::tube::Mouth;
use world::caves::{Cell, cave_of, lava_ran};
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
        // (Ways as likely anywhere, those on its lava kept, out of the sea.)
        let mut squares: Vec<Cell> = Vec::new();
        let dry = |q: V3| p.high(p.globe.from_map(q)) > p.globe.land[0] + 5.0;
        let mut asked = 0;
        while squares.len() < *many as usize && asked < 20_000 {
            asked += 1;
            let v: V3 = std::array::from_fn(|_| random.between(-1.0, 1.0));
            let long = dot(v, v).sqrt();
            if (0.1..1.0).contains(&long) && dry(v.map(|c| c / long)) && lava_ran(&p.mapped, v.map(|c| c / long)) {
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
        let hills = found.iter().filter(|f| f.tube.mouth == Mouth::Hillside).count();
        let share = squares.len() as f64 / f64::from(asked);
        println!("{seed}: dry lava on {:.3} % of it; {} squares, {} caves, {hills} from a hillside; {:.1} ms a square, {:.0} the worst", 100.0 * share, squares.len(), found.len(), 1000.0 * from.elapsed().as_secs_f64() / squares.len().max(1) as f64, 1000.0 * worst);
        for f in found.iter().take(3) {
            // (Two views as `spot` takes them: from before its mouth, looking in; from over it.)
            let place = |z: f64| lat_lon_on_planet(*seed, p.globe.to_map(f.chart.way([0.0, z], p.globe.radius))).map(f64::to_degrees);
            let [lat, lon] = place(0.0);
            let ([a, b], [c, d]) = (place(-14.0), place(14.0));
            let way = ((d - b) * lat.to_radians().cos()).atan2(c - a).to_degrees().rem_euclid(360.0);
            let told = |[lat, lon]: [f64; 2], rest: String| format!("{:.6}{} {:.6}{} {rest}", lat.abs(), if lat < 0.0 { 'S' } else { 'N' }, lon.abs(), if lon < 0.0 { 'W' } else { 'E' });
            println!("    {lat:.5} {lon:.5}  {:?}, {:.0} m long, {:.1} wide", f.tube.mouth, f.tube.line.long(), 2.0 * f.tube.half);
            println!("      {}\n      {}", told([a, b], format!("3m h{way:.0} d12")), told(place(-30.0), format!("22m h{way:.0} d28")));
        }
    }
    Ok(())
}
