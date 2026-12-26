//! A world's weather drawn with no game and no card (docs/rust-weather-plan/12, weather 2a): sheets of its systems as seen from orbit, a year of maps, and when
//! next it has something. `cargo run --profile live -p world --example weather -- <seed> <what> <file.png> ...`:
//! - `sheet <file> [days from] [hours between] [latitude looked down on] [longitude] [lines]`: six moments of a half of it, side by side;
//! - `year <file> [longitude]`: its whole map, twelve moments of its year;
//! - `map <file> <days from> [lines]`: its whole map at one moment, larger;
//! - `find <low|cyclone|block> <days from> [hPa]`: when next, and where. Days are 24 hours of its time since the epoch; places
//! are the game's own (its `go`).
mod png;

use std::error::Error;

use base::bytemuck::Zeroable;
use base::jobs::{Need, Pool};
use world::given::Systems_;
use world::map::ways::{V3, cross, map_at};
use world::other_world::{lat_lon_on_planet, way_on_planet};
use world::weather::systems::{Lows, Made, Over, Systems, What, over};
use world::worlds::{Placed, Which, Worlds};

const RAD: f64 = std::f64::consts::PI / 180.0;

struct Scene<'a> {
    p: &'a Placed,
    made: &'a Made,
    seed: u32,
    pool: usize,
}
/// One moment, drawn: `at` gives the way a pixel sees and how lit it is, none where it sees space.
struct Drawn {
    systems: Systems,
    told: Box<Systems_>,
}
impl Scene<'_> {
    fn at(&self, hours: f64) -> Drawn {
        let (mut room, mut systems, mut told) = (Lows::new(), Systems::new(), Box::new(Systems_::zeroed()));
        self.made.at(&self.p.mapped.plan.weather, hours, &mut room, &mut systems);
        systems.give(&self.made.tracks, &mut told);
        Drawn { systems, told }
    }
    fn colour(&self, d: V3, o: &Over, lines: bool) -> [f64; 3] {
        let m = &self.p.mapped.map;
        let g = map_at(&m.cells, m.size, d).map(f64::from);
        // (Its ground plain and dark, so that its clouds read: sea, dry land, green land, ice.)
        let mut c = if g[0] < 0.0 {
            if g[1] < -4.0 { [150.0, 165.0, 178.0] } else { [22.0, 46.0, 84.0] }
        } else if g[1] < -4.0 {
            [168.0, 176.0, 184.0]
        } else {
            let green = (g[2] / 0.9).clamp(0.0, 1.0);
            [128.0 - 74.0 * green, 108.0 - 24.0 * green, 74.0 - 26.0 * green]
        };
        let mut lay = |how: f32, white: [f64; 3], much: f64| c.iter_mut().zip(white).for_each(|(c, w)| *c += (w - *c) * f64::from(how.clamp(0.0, 1.0)) * much);
        lay(o.low, [214.0, 220.0, 228.0], 0.85);
        lay(o.middle, [228.0, 232.0, 238.0], 0.95);
        lay(o.high, [236.0, 240.0, 246.0], 0.55);
        lay(o.tower, [252.0, 252.0, 252.0], 1.0);
        if lines && o.front.abs() < 22.0 && o.arm != 0.0 {
            c = if o.arm > 0.0 { [226.0, 58.0, 48.0] } else { [58.0, 92.0, 255.0] };
        }
        // (Its air's pressure, a line every 8 hPa.)
        if lines && (o.press / 8.0 - (o.press / 8.0).round()).abs() < 0.035 && o.press.abs() > 4.0 {
            c = c.map(|v| v * 0.55 + 20.0);
        }
        c
    }
    fn draw(&self, of: &Drawn, (wide, tall): (usize, usize), lines: bool, at: impl Fn(f64, f64) -> Option<(V3, f64)> + Sync) -> Vec<u8> {
        let mut out = vec![8u8; wide * tall * 3];
        let rows: Vec<(usize, &mut [u8])> = out.chunks_mut(wide * 3).enumerate().collect();
        let rows = std::sync::Mutex::new(rows);
        std::thread::scope(|s| {
            for _ in 0..self.pool {
                s.spawn(|| {
                    while let Some((y, row)) = rows.lock().ok().and_then(|mut r| r.pop()) {
                        for x in 0..wide {
                            let Some((d, lit)) = at(x as f64 + 0.5, y as f64 + 0.5) else { continue };
                            let o = over(&self.p.numbers, &of.told, d, self.p.mapped.plan.weather.land_at(d));
                            let c = self.colour(d, &o, lines);
                            (0..3).for_each(|k| row[3 * x + k] = (c[k] * lit).clamp(0.0, 255.0) as u8);
                        }
                    }
                });
            }
        });
        out
    }
}
/// One picture put into a larger one.
fn put(into: &mut [u8], wide: usize, part: &[u8], w: usize, [x, y]: [usize; 2]) {
    for (k, row) in part.chunks(w * 3).enumerate() {
        into[((y + k) * wide + x) * 3..][..w * 3].copy_from_slice(row);
    }
}
fn told(d: &Drawn, days: f64, seed: u32) {
    let s = &d.systems;
    let at = |way: V3| lat_lon_on_planet(seed, way).map(|v| v / RAD);
    println!("day {days:.2}: {} lows, {} blocks, {} cyclones, {} easterly waves", s.lows.len(), s.blocks.len(), s.cyclones.len(), s.waves.len());
    for l in s.lows.iter().filter(|l| l.deep > 12.0) {
        let [lat, lon] = at(l.at);
        println!("  a low at {lat:.0} N, {lon:.0} E: {:.0} hPa, {:.0} km, {:.0} % of its life", l.deep, l.radius, 100.0 * l.age);
    }
    for c in &s.cyclones {
        let [lat, lon] = at(c.at);
        println!("  a cyclone at {lat:.0} N, {lon:.0} E: {:.0} hPa, {:.0} km", c.deep * c.shown, c.radius);
    }
}
const SIDE: usize = 640;
fn sheet(s: &Scene<'_>, file: &str, [from, apart, latitude, longitude]: [f64; 4], lines: bool) -> Result<(), Box<dyn Error>> {
    let mut all = vec![0u8; SIDE * 3 * SIDE * 2 * 3];
    let up = way_on_planet(s.seed, latitude, longitude);
    let east = way_on_planet(s.seed, 0.0, longitude + 90.0);
    let north = cross(up, east);
    for k in 0..6 {
        let days = from + apart * k as f64 / 24.0;
        let of = s.at(days * 24.0);
        told(&of, days, s.seed);
        let part = s.draw(&of, (SIDE, SIDE), lines, |x, y| {
            let half = SIDE as f64 / 2.0;
            let (a, b) = ((x - half) / (half - 4.0), (half - y) / (half - 4.0));
            let h = 1.0 - a * a - b * b;
            (h > 0.0).then(|| (std::array::from_fn(|k| east[k] * a + north[k] * b + up[k] * h.sqrt()), 0.5 + 0.5 * h.sqrt()))
        });
        put(&mut all, SIDE * 3, &part, SIDE, [k % 3 * SIDE, k / 3 * SIDE]);
    }
    png::written(file, SIDE * 3, SIDE * 2, &all)
}
fn flat(s: &Scene<'_>, days: f64, wide: usize, lines: bool) -> Vec<u8> {
    let of = s.at(days * 24.0);
    told(&of, days, s.seed);
    s.draw(&of, (wide, wide / 2), lines, |x, y| Some((way_on_planet(s.seed, (0.5 - 2.0 * y / wide as f64) * 180.0, (x / wide as f64 - 0.5) * 360.0), 1.0)))
}
fn main() -> Result<(), Box<dyn Error>> {
    let args: Vec<String> = std::env::args().skip(1).collect();
    let word = |k: usize| args.get(k).map(String::as_str);
    let number = |k: usize, or: f64| word(k).and_then(|a| a.parse().ok()).unwrap_or(or);
    let lines = args.iter().any(|a| a == "lines");
    let (Some(seed), Some(what), Some(file)) = (word(0), word(1), word(2)) else { return Err("a seed, what, a file: see its first lines".into()) };
    let threads = Pool::for_this_computer().threads().min(4);
    let pool = Pool::new(threads);
    let mut worlds = Worlds::new(1, 64, threads);
    let id = worlds.ask(Which::gate(seed.parse()?), Need::Ahead, &pool).ok_or("no room for it")?;
    while !worlds.get(id).is_some_and(|w| w.ready()) {
        worlds.beat(&[], &pool);
        std::thread::sleep(std::time::Duration::from_millis(5));
    }
    let p = worlds.get(id).and_then(|w| w.placed()).ok_or("no such world")?.clone();
    let made = p.weather();
    let t = &made.tracks;
    println!("world {seed}: {} km, {:.1} h a turn, {} rings of {:?} slots, their lows {:.2} the Earth's size; {:.0} cyclones a year of the Earth's", t.radius, t.day, t.rings.len(), t.rings.first().map(|r| r.slots), t.rings.first().map_or(0.0, |r| r.large), made.sea.rate(0.5) * 8766.0);
    let s = Scene { p: &p, made: &made, seed: seed.parse()?, pool: threads };
    match what {
        "sheet" => sheet(&s, file, [number(3, 20_000.0), number(4, 24.0), number(5, 90.0), number(6, 0.0)], lines),
        "map" => png::written(file, 1600, 800, &flat(&s, number(3, 20_000.0), 1600, lines)),
        "year" => {
            let mut all = vec![0u8; 720 * 3 * 360 * 4 * 3];
            let year = t.clock.hours() / 24.0;
            for k in 0..12 {
                let part = flat(&s, number(3, 20_000.0) + year * k as f64 / 12.0, 720, false);
                put(&mut all, 720 * 3, &part, 720, [k % 3 * 720, k / 3 * 360]);
            }
            png::written(file, 720 * 3, 360 * 4, &all)
        }
        "find" => {
            let what = match file {
                "low" => What::Low(number(4, 40.0)),
                "cyclone" => What::Cyclone(number(4, 50.0)),
                _ => What::Block,
            };
            match made.find(&p.mapped.plan.weather, what, number(3, 20_000.0) * 24.0, 6.0, 4000.0) {
                Some(f) => {
                    let [lat, lon] = lat_lon_on_planet(s.seed, f.at).map(|v| v / RAD);
                    println!("day {:.2}: at {lat:.0} N, {lon:.0} E, {:.0} hPa", f.hours / 24.0, f.deep);
                }
                None => println!("none in 4000 days"),
            }
            Ok(())
        }
        _ => Err("sheet, year, map or find".into()),
    }
}
