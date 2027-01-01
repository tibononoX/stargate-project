//! A world's weather drawn with no game and no card (docs/rust-weather-plan/12, weather 2a): sheets of its systems as seen from orbit, a year of maps, and when
//! next it has something. `cargo run --profile live -p world --example weather -- <seed> <what> <file.png> ...`:
//! - `sheet <file> [days from] [hours between] [latitude looked down on] [longitude] [lines]`: six moments of a half of it, side by side;
//! - `year <file> [longitude]`: its whole map, twelve moments of its year;
//! - `map <file> <days from> [lines]`: its whole map at one moment, larger;
//! - `climate <file>`: what its climate gives the weather, twelve maps: its heights, its year's warmth and rain, its class; its warmth in July, its rain in January and July, its
//!   driest hour's thirst; its low, middle and high clouds and its towers over the year;
//! - `jumps <hours since the epoch: a spot's t is its minutes>`: where its covers change most in 4 km at a moment, each layer's: a line in the sky is found so;
//! - `find <low|cyclone|block> <days from> [hPa]`: when next, and where. Days are 24 hours of its time since the epoch, not of ours: a spot's t / 1440; places
//!   are the game's own (its `go`).
mod png;

use std::error::Error;

use base::bytemuck::Zeroable;
use base::jobs::{Need, Pool};
use world::given::Systems_;
use world::map::ways::{V3, cross, map_at};
use world::other_world::{lat_lon_on_planet, way_on_planet};
use world::weather::Grounds;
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
    grounds: Grounds,
}
impl Scene<'_> {
    fn at(&self, hours: f64) -> Drawn {
        let (mut room, mut systems, mut told) = (Lows::new(), Systems::new(), Box::new(Systems_::zeroed()));
        self.made.at(&self.p.mapped.plan.weather, hours, &mut room, &mut systems);
        systems.give(self.made, &mut told);
        let grounds = Grounds::new(&self.p.mapped.plan.weather, self.made.tracks.clock.season_at(hours));
        Drawn { systems, told, grounds }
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
                            let o = over(&self.p.numbers, &of.told, d, &of.grounds.at(d));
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
fn sheet(s: &Scene<'_>, file: &str, [from, apart, latitude, longitude, wide]: [f64; 5], lines: bool) -> Result<(), Box<dyn Error>> {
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
            let (a, b) = (wide * (x - half) / (half - 4.0), wide * (half - y) / (half - 4.0));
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
/// Dark blue, blue, green, yellow, red: 0 to 1.
fn ramp(v: f64) -> [f64; 3] {
    const OF: [[f64; 3]; 6] = [[20.0, 16.0, 70.0], [40.0, 90.0, 200.0], [60.0, 180.0, 190.0], [90.0, 180.0, 70.0], [240.0, 210.0, 60.0], [200.0, 40.0, 30.0]];
    let at = v.clamp(0.0, 1.0) * 4.999;
    let (k, u) = (at as usize, at - at.floor());
    std::array::from_fn(|c| OF[k][c] + (OF[k + 1][c] - OF[k][c]) * u)
}
/// Köppen's classes as Beck draws them, then the sea.
const CLASSES: [[u8; 3]; 15] = [
    [0, 0, 255], [0, 120, 255], [70, 170, 250], [255, 0, 0], [255, 150, 150], [245, 165, 0], [255, 220, 100], [255, 255, 0], [150, 255, 150], [200, 255, 80], [100, 255, 80],
    [55, 200, 255], [0, 125, 125], [178, 178, 178], [102, 102, 102],
];
fn climate(s: &Scene<'_>, file: &str) -> Result<(), Box<dyn Error>> {
    const W: usize = 640;
    let (m, t) = (&s.p.mapped.map, &s.p.mapped.plan.weather);
    let grounds: Vec<Grounds> = (0..4).map(|k| Grounds::new(t, world::weather::LATE + 0.25 * f64::from(k))).collect();
    let mut all = vec![0u8; W * 4 * (W / 2) * 3 * 3];
    let least = |of: &dyn Fn(usize) -> f64, what: &str| {
        let mut v: Vec<f64> = (0..t.land.len()).map(of).collect();
        v.sort_by(f64::total_cmp);
        println!("{what}: {:.2} least, {:.2} middle, {:.2} most", v[0], v[v.len() / 2], v[v.len() - 1]);
    };
    least(&|c| f64::from(m.cells[4 * c + 1]), "the year's warmth");
    least(&|c| f64::from(m.cells[4 * c + 2]), "the year's rain");
    for k in 0..4 {
        least(&|c| f64::from(t.warmth[c][k]), ["warmth in July", "in October", "in January", "in April"][k]);
        least(&|c| f64::from(t.rain[c][k]), "   its rain");
    }
    for panel in 0..12 {
        let rows: Vec<u8> = (0..W * W / 2)
            .flat_map(|k| {
                let d = way_on_planet(s.seed, (0.5 - ((k / W) as f64 + 0.5) / (W / 2) as f64) * 180.0, ((k % W) as f64 / W as f64 - 0.5) * 360.0);
                let g = map_at(&m.cells, m.size, d).map(f64::from);
                let c = world::map::ways::cell_of(d, m.size);
                let sky = |k: usize| grounds.iter().map(|g| f64::from(g.at(d).skies[k])).sum::<f64>() / 4.0;
                let v = match panel {
                    0 => if g[0] < 0.0 { [20.0, 40.0, 90.0 + 60.0 * (1.0 + g[0] / 5000.0).max(0.0)] } else { ramp(0.5 + g[0] / 9000.0) },
                    1 => ramp((g[1] + 40.0) / 75.0),
                    2 => ramp(g[2] / 3.0),
                    3 => CLASSES.get(usize::from(t.class[c])).map_or([16.0, 28.0, 52.0], |c| c.map(f64::from)),
                    4 => ramp((f64::from(t.warmth[c][0]) + 40.0) / 75.0),
                    5 => ramp(f64::from(t.rain[c][2]) / 3.0),
                    6 => ramp(f64::from(t.rain[c][0]) / 3.0),
                    7 => ramp(f64::from(t.dries[c][0]) / 3.0),
                    k => ramp(sky(k - 8) * if k == 11 { 6.0 } else { 1.4 }),
                };
                v.map(|v| v.clamp(0.0, 255.0) as u8)
            })
            .collect();
        put(&mut all, W * 4, &rows, W, [panel % 4 * W, panel / 4 * W / 2]);
    }
    png::written(file, W * 4, W / 2 * 3, &all)
}
/// Where each layer's cover changes most within 4 km, one place in each ten degrees.
fn jumps(s: &Scene<'_>, hours: f64) {
    let drawn = s.at(hours);
    let see = |d: V3| over(&s.p.numbers, &drawn.told, d, &drawn.grounds.at(d));
    let mut all: Vec<(f32, usize, [i32; 2], String)> = Vec::new();
    let step = 4.0 / s.made.tracks.radius;
    for row in 0..600 {
        let lat = -84.0 + 168.0 * (f64::from(row) + 0.5) / 600.0;
        let mut was: Option<Over> = None;
        let round = (360.0 * RAD * (lat * RAD).cos() / step) as usize;
        for k in 0..round {
            let lon = 360.0 * k as f64 / round as f64 - 180.0;
            let is = see(way_on_planet(s.seed, lat, lon));
            if let Some(w) = was {
                for (layer, (a, b)) in [(w.low, is.low), (w.middle, is.middle), (w.high, is.high), (w.tower, is.tower)].into_iter().enumerate() {
                    if (a - b).abs() > 0.12 {
                        all.push(((a - b).abs(), layer, [(lat / 10.0) as i32, (lon / 10.0) as i32], format!("{lat:.2} N {lon:.2} E: {w:?} then {is:?}")));
                    }
                }
            }
            was = Some(is);
        }
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("{} places where a layer changes by over 0.12 in 4 km", all.len());
    let mut told = Vec::new();
    for (much, layer, cell, what) in all {
        if told.len() < 14 && !told.contains(&(layer, cell)) {
            told.push((layer, cell));
            println!("{much:.2} {} at {what}", ["low", "middle", "high", "towers"][layer]);
        }
    }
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
        "sheet" => sheet(&s, file, [number(3, 20_000.0), number(4, 24.0), number(5, 90.0), number(6, 0.0), number(7, 1.0)], lines),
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
        "climate" => climate(&s, file),
        "jumps" => {
            jumps(&s, file.parse::<f64>()?);
            Ok(())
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
