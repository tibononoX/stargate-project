//! The land a walk goes over: a real world made, the nearest edge of two of its covers and its nearest river looked for from its gate.
use std::error::Error;
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use base::table::Id;
use desk::lay::number;
use sound::covers::COVERS;
use world::moment::Under;
use world::other_world::lat_lon_on_planet;
use world::worlds::{Eye, Ground, Here, Runs, Which, World as Made, Worlds};

/// m walked on each side of the edge, and down to the river.
const ASIDE: f64 = 80.0;
const DOWN: f64 = 110.0;
/// m: how far round the gate an edge and a river are looked for, how far apart its places are asked on each of so many ways out.
const FAR: f64 = 40_000.0;
const APART: f64 = 400.0;
const WAYS: usize = 16;

pub type Fails = Box<dyn Error>;

/// A made world, its squares asked where one is.
pub struct Country {
    pub worlds: Worlds,
    pub id: Id<Made>,
    pool: Pool,
    reader: Ground,
    pub under: Under,
    seed: u32,
}
impl Country {
    pub fn new(threads: usize, seed: u32) -> Result<Country, Fails> {
        let pool = Pool::new(threads);
        let mut worlds = Worlds::new(1, 256, pool.threads());
        let id = worlds.ask(Which::gate(seed), Need::Ahead, &pool).ok_or("no such world")?;
        while !worlds.get(id).is_some_and(|w| w.ready()) {
            worlds.beat(&[], &pool);
            std::thread::sleep(Duration::from_millis(1));
        }
        let place = worlds.get(id).and_then(|w| w.placed()).ok_or("not laid")?.clone();
        Ok(Country { worlds, id, pool, reader: Ground::new(place.mapped.map.size), under: Under::new(place), seed })
    }
    /// A way's latitude and longitude, as the orders to an open copy take them.
    pub fn place(&self, way: [f64; 3]) -> String {
        let [lat, lon] = lat_lon_on_planet(self.seed, self.under.place.globe.to_map(way)).map(f64::to_degrees);
        format!("{lat:.5},{lon:.5}")
    }
    /// How the river nearest there runs.
    pub fn runs(&mut self, at: [f64; 2]) -> Result<Option<Runs>, Fails> {
        self.at(at)?;
        Ok(self.reader.runs(&self.under.place, self.under.chart.way(at, self.under.radius())))
    }
    /// The ground so far east and south of the gate, its squares waited for.
    pub fn at(&mut self, at: [f64; 2]) -> Result<Here, Fails> {
        let way = self.under.chart.way(at, self.under.radius());
        let from = Instant::now();
        loop {
            let w = self.worlds.get(self.id).ok_or("no world")?;
            if self.reader.hold(&self.under.place, way, |k| w.squares.get(k)) {
                return Ok(self.reader.here(&self.under.place, way));
            }
            if from.elapsed() > Duration::from_secs(60) {
                return Err("its squares never came".into());
            }
            let eye = Eye { at: self.under.place.globe.to_map(way), high: 0.0, reach: 0.4 };
            self.worlds.beat(&[(self.id, eye)], &self.pool);
            std::thread::sleep(Duration::from_millis(1));
        }
    }
}
pub fn name(h: &Here) -> &'static str {
    COVERS[usize::from(number(h.cover))].name
}
/// A straight walk, from a place to another; what it is.
pub struct Leg {
    pub from: [f64; 2],
    pub to: [f64; 2],
    pub told: String,
}
fn leg(middle: [f64; 2], way: [f64; 2], (before, after): (f64, f64), told: String) -> Leg {
    let at = |d: f64| [middle[0] + way[0] * d, middle[1] + way[1] * d];
    Leg { from: at(-before), to: at(after), told }
}
fn round(k: usize, of: usize) -> [f64; 2] {
    let a = std::f64::consts::TAU * k as f64 / of as f64;
    [a.sin(), -a.cos()]
}
fn on(from: [f64; 2], way: [f64; 2], d: f64) -> [f64; 2] {
    [from[0] + way[0] * d, from[1] + way[1] * d]
}
/// An edge between two covers met on a way out between two places of it: found to 2 m; dry land some way on each side, or none.
fn edge(c: &mut Country, way: [f64; 2], (mut near, mut far): (f64, f64)) -> Result<Option<Leg>, Fails> {
    let first = c.at(on([0.0; 2], way, near))?.cover;
    while far - near > 2.0 {
        let mid = 0.5 * (near + far);
        *(if c.at(on([0.0; 2], way, mid))?.cover == first { &mut near } else { &mut far }) = mid;
    }
    let at = on([0.0; 2], way, near);
    let (mut sides, mut dry) = ([Vec::new(), Vec::new()], true);
    for k in 1..=8 {
        for (side, d) in sides.iter_mut().zip([-10.0, 10.0]) {
            let h = c.at(on(at, way, d * f64::from(k)))?;
            dry &= h.water <= 0.0;
            side.push(name(&h));
        }
    }
    let [a, b] = sides;
    let even = |s: &[&str]| s.iter().all(|n| *n == s[0]);
    Ok((dry && a[0] != b[0] && even(&a) && even(&b)).then(|| leg(at, way, (ASIDE, ASIDE), format!("from {} to {}", a[0], b[0]))))
}
/// From a place that knows of a river, down to its bank: each step the way it comes nearer the fastest.
fn bank(c: &mut Country, mut at: [f64; 2]) -> Result<Option<Leg>, Fails> {
    for _ in 0..40 {
        let here = c.at(at)?;
        let Some(r) = here.river else { return Ok(None) };
        let step = (0.6 * f64::from(r.away())).max(6.0);
        let mut best = (r.off, [0.0, 0.0]);
        for k in 0..24 {
            let way = round(k, 24);
            if let Some(o) = c.at(on(at, way, step))?.river.filter(|o| o.off < best.0) {
                best = (o.off, way);
            }
        }
        if best.1 == [0.0, 0.0] {
            return Ok(None);
        }
        if r.away() < 40.0 && here.water <= 0.0 {
            let to_edge = f64::from(r.away());
            let told = format!("down to a river {:.0} m wide, some {:.1} m³/s", 2.0 * r.half, r.flow());
            return Ok(Some(leg(at, best.1, (DOWN - to_edge, to_edge + 0.6 * f64::from(r.half)), told)));
        }
        at = on(at, best.1, step);
    }
    Ok(None)
}
/// The nearest edge between two covers on dry land and the nearest river, looked for on every way out from the gate. Then the rivers told are held against
/// the ground's own water, on a line across that river.
pub fn legs(c: &mut Country) -> Result<Vec<Leg>, Fails> {
    let (mut border, mut river) = (None, None);
    let mut last = [None; WAYS];
    let mut far = APART;
    while far < FAR && (border.is_none() || river.is_none()) {
        for (k, was) in last.iter_mut().enumerate() {
            let way = round(k, WAYS);
            let here = c.at(on([0.0; 2], way, far))?;
            let now = (here.water <= 0.0).then_some(here.cover);
            if border.is_none() && now.zip(*was).is_some_and(|(a, b)| a != b) {
                border = edge(c, way, (far - APART, far))?;
            }
            *was = now;
            if river.is_none() && here.river.is_some() && here.water <= 0.0 {
                river = bank(c, on([0.0; 2], way, far))?;
            }
        }
        far += APART;
    }
    if let Some(l) = &river {
        let mut wet = [0u32; 2];
        let long = base::sums::length([l.to[0] - l.from[0], l.to[1] - l.from[1]]);
        let way = [(l.to[0] - l.from[0]) / long, (l.to[1] - l.from[1]) / long];
        for k in 0..400 {
            let h = c.at(on(l.from, way, f64::from(k)))?;
            if let Some(r) = h.river.filter(|r| (r.off - r.half).abs() > 1.5) {
                wet[usize::from((r.off < r.half) == (h.water > 0.0))] += 1;
            }
        }
        println!("the river told against the ground's own water, 400 m across it: {} places agree, {} do not", wet[1], wet[0]);
    }
    Ok([border, river].into_iter().flatten().collect())
}
/// Its rivers round the gate, to `far` m: how many run how white, then where one stands by the whitest and the stillest, as the orders to an open copy take it.
pub fn whites(c: &mut Country, far: f64) -> Result<(), Fails> {
    let pull = c.under.place.mapped.facts.body.gravity as f32;
    let mut all: Vec<(f32, [f64; 2])> = Vec::new();
    for j in 1..=(far / APART) as usize {
        for k in 0..2 * WAYS {
            let at = on([0.0; 2], round(k, 2 * WAYS), APART * j as f64);
            if c.at(at)?.river.is_some() {
                all.extend(c.runs(at)?.map(|r| (desk::lay::run(&r, pull).white(), at)));
            }
        }
    }
    all.sort_by(|a, b| b.0.total_cmp(&a.0));
    let of = |lo: f32| all.iter().filter(|a| (lo..lo + 0.2).contains(&a.0)).count();
    println!("{} places know how a river near runs; so white from 0, each fifth: {:?}", all.len(), [0.0, 0.2, 0.4, 0.6, 0.8].map(of));
    let few: Vec<[f64; 2]> = all.iter().take(8).chain(all.iter().rev().take(2)).map(|a| a.1).collect();
    for from in few {
        // (Down to its bank, then how it runs there.)
        let Some(l) = bank(c, from)? else { continue };
        let long = base::sums::length([l.to[0] - l.from[0], l.to[1] - l.from[1]]);
        let by = on(l.from, [(l.to[0] - l.from[0]) / long, (l.to[1] - l.from[1]) / long], DOWN - 6.0);
        let (Some(river), Some(r)) = (c.at(by)?.river, c.runs(by)?) else { continue };
        let (run, place) = (desk::lay::run(&r, pull), c.place(c.under.chart.way(by, c.under.radius())));
        let (white, loud, falls) = (run.white(), run.loud(desk::lay::carried(&river)), 100.0 * r.fall);
        println!("  {white:.2} white, {loud:+.0} dB, {}, falling {falls:.2} %, {:.1} m/s, {:.0} m off: --at={place}", l.told, r.speed, river.away());
    }
    Ok(())
}
