//! A walk on a real world with no window (docs/systems/what-is-heard.md): from its gate's country, across the nearest edge of two covers, then down to the
//! nearest river, heard twice over the same steps: by the world's biome alone, as the game was, and by its land. Tells what the land said on the way, what was
//! playing, what asking it cost, how often a river is where its ground is wet; writes both to listen to, one after the other, given a folder.
//! `cargo run --profile live -p desk --example land_walk -- <threads> <seed> [folder] [sun, degrees] [rising: 1 or 0]`.
use std::error::Error;
use std::path::Path;
use std::sync::Arc;
use std::time::{Duration, Instant};

use base::glam::Vec3;
use base::jobs::{Need, Pool};
use base::table::Id;
use desk::aloud::{HEAD, recordings};
use desk::lay::{Lay, number, underfoot};
use desk::round::{Round, air_of, cover, ground_of, met, spot_over};
use rules::environment::Biome;
use sound::RATE;
use sound::beds::{BARE, Land, Patch, Water, ring};
use sound::covers::COVERS;
use sound::ears::{Ears, HEADS};
use sound::events::{self, Body};
use sound::foley;
use sound::life::Moment;
use sound::loudness::Range;
use sound::meter::Meter;
use sound::place::{Around, Met};
use sound::render::{Between, write_wav};
use sound::score::{Hearing, Listener, World};
use sound::wind::Spot;
use world::moment::Under;
use world::worlds::{Eye, Ground, Here, Which, World as Made, Worlds};

const EAR: f64 = 1.7;
const STRIDE: f64 = 0.75;
/// m/s, between a walk and a run; m walked on each side of the edge, and down to the river.
const PACE: f64 = 2.6;
const ASIDE: f64 = 80.0;
const DOWN: f64 = 110.0;
/// m: how far round the gate an edge and a river are looked for, and how far apart its places are asked.
const FAR: f64 = 2400.0;
const APART: f64 = 40.0;

type Fails = Box<dyn Error>;

/// A made world, its squares asked where one is.
struct Country {
    worlds: Worlds,
    id: Id<Made>,
    pool: Pool,
    reader: Ground,
    under: Under,
}
impl Country {
    fn new(threads: usize, seed: u32) -> Result<Country, Fails> {
        let pool = Pool::new(threads);
        let mut worlds = Worlds::new(1, 256, pool.threads());
        let id = worlds.ask(Which::gate(seed), Need::Ahead, &pool).ok_or("no such world")?;
        while !worlds.get(id).is_some_and(|w| w.ready()) {
            worlds.beat(&[], &pool);
            std::thread::sleep(Duration::from_millis(1));
        }
        let place = worlds.get(id).and_then(|w| w.placed()).ok_or("not laid")?.clone();
        Ok(Country { worlds, id, pool, reader: Ground::new(place.mapped.map.size), under: Under::new(place) })
    }
    /// The ground so far east and south of the gate, its squares waited for.
    fn at(&mut self, at: [f64; 2]) -> Result<Here, Fails> {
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
fn name(h: &Here) -> &'static str {
    COVERS[usize::from(number(h.cover))].name
}
/// A straight walk, from a place to another; what it is.
struct Leg {
    from: [f64; 2],
    to: [f64; 2],
    told: String,
}
fn leg(middle: [f64; 2], way: [f64; 2], (before, after): (f64, f64), told: String) -> Leg {
    let at = |d: f64| [middle[0] + way[0] * d, middle[1] + way[1] * d];
    Leg { from: at(-before), to: at(after), told }
}
/// The nearest edge between two covers on dry land, each some way across, and the nearest river: looked for ring after ring round the gate.
fn legs(c: &mut Country) -> Result<Vec<Leg>, Fails> {
    let (mut edge, mut river, mut wet) = (None, None, [0u32; 2]);
    let mut far = APART;
    while far < FAR && (edge.is_none() || river.is_none()) {
        let many = (std::f64::consts::TAU * far / APART).ceil() as usize;
        for k in 0..many {
            let a = std::f64::consts::TAU * k as f64 / many as f64;
            let (at, way) = ([far * a.sin(), -far * a.cos()], [a.sin(), -a.cos()]);
            let on = |d: f64| [at[0] + way[0] * d, at[1] + way[1] * d];
            let here = c.at(at)?;
            if let Some(r) = here.river.filter(|r| (r.off - r.half).abs() > 1.5 && r.off < 200.0) {
                wet[usize::from((r.off < r.half) == (here.water > 0.0))] += 1;
            }
            if edge.is_none() && here.water <= 0.0 {
                let [a, b, mid] = [c.at(on(-60.0))?, c.at(on(60.0))?, c.at(on(-30.0))?];
                let dry = a.water <= 0.0 && b.water <= 0.0;
                if dry && a.cover != b.cover && mid.cover == a.cover {
                    edge = Some(leg(at, way, (ASIDE, ASIDE), format!("from {} to {}", name(&a), name(&b))));
                }
            }
            if river.is_none()
                && let Some(r) = here.river.filter(|r| r.off < 60.0 && here.water <= 0.0)
            {
                // (Which way it is: where it comes nearer the fastest.)
                let mut near = (r.off, [0.0, 0.0]);
                for k in 0..32 {
                    let a = std::f64::consts::TAU * f64::from(k) / 32.0;
                    let to = c.at([at[0] + 8.0 * a.sin(), at[1] - 8.0 * a.cos()])?;
                    if let Some(o) = to.river.filter(|o| o.off < near.0) {
                        near = (o.off, [a.sin(), -a.cos()]);
                    }
                }
                let to_edge = f64::from(r.away());
                river = Some(leg(at, near.1, (DOWN - to_edge, to_edge + 0.6 * f64::from(r.half)), format!("down to a river {:.0} m wide, some {:.1} m³/s", 2.0 * r.half, r.flow())));
            }
        }
        far += APART;
    }
    println!("rivers against the ground's own water: {} places agree, {} do not", wet[1], wet[0]);
    Ok([edge, river].into_iter().flatten().collect())
}

/// The land as the game heard it: its biome all over, its sea.
struct Flat<'a>(Biome, &'a Round<'a>);
impl Land for Flat<'_> {
    fn at(&self, east: f32, north: f32) -> Patch {
        if self.1.sea.is_some_and(|s| self.1.high(f64::from(east), f64::from(north)) < s) {
            return Patch { water: Water::Sea, ..BARE };
        }
        let (trees, grass) = cover(self.0);
        Patch { trees, grass, ..BARE }
    }
}
impl Around for Flat<'_> {
    fn ray(&self, from: Vec3, dir: Vec3, far: f32) -> Option<Met> {
        met((from, dir, far), self.1.ear[1], self.1.sea, |e, n| self.1.high(e, n))
    }
}

struct Way {
    at: [f64; 2],
    ahead: [f64; 2],
    walked: f64,
    steps: u32,
}
/// One hearing of a walk: what it has rendered.
struct Heard {
    between: Between,
    pcm: Vec<f32>,
}
impl Heard {
    fn new(w: &World) -> Heard {
        let clips = Arc::new(recordings(&Path::new(env!("CARGO_MANIFEST_DIR")).join("..")));
        let mut between = Between::new(Ears::Headphones(HEADS[HEAD]), Range::Normal, clips, RATE);
        between.hearing.world(w);
        Heard { between, pcm: Vec::new() }
    }
    /// A tenth of a second.
    fn beat(&mut self, step: Option<(foley::Ground, u32)>, tell: impl Fn(&mut Hearing)) {
        let pcm = self.between.render(0.1, |h, t| {
            if t > 0.0 {
                return;
            }
            tell(h);
            if let Some((ground, n)) = step {
                events::body(h, Body::Step, ground, 0.6, 0.0, None, n);
            }
        });
        self.pcm.extend(pcm);
    }
    fn playing(&self) -> String {
        let mut all: Vec<String> = self.between.hearing.told().iter().filter(|t| t.spl > 15.0).map(|t| format!("{} {:.0}", t.row.name, t.spl)).collect();
        all.sort();
        all.dedup();
        all.join(", ")
    }
}
/// One leg walked: each hearing told the same; what the land said of it each five seconds.
fn walk(c: &mut Country, l: &Leg, (w, celsius, sun, rising): (&World, f32, f32, bool), clock: &mut f64, both: &mut [Heard; 2]) -> Result<(), Fails> {
    println!("\n{}: from {:.0} m east, {:.0} m south of the gate", l.told, l.from[0], l.from[1]);
    let long = base::sums::length([l.to[0] - l.from[0], l.to[1] - l.from[1]]);
    let ahead = [(l.to[0] - l.from[0]) / long, (l.to[1] - l.from[1]) / long];
    let (mut lay, mut way) = (Lay::default(), Way { at: l.from, ahead, walked: 0.0, steps: 0 });
    let (mut asked, mut frames, mut most) = (0.0f64, 0u32, 0.0f64);
    let beats = (long / PACE * 10.0) as usize + 60;
    for n in 0..beats {
        let gone = (n as f64 * 0.1 * PACE).min(long);
        way.at = [l.from[0] + ahead[0] * gone, l.from[1] + ahead[1] * gone];
        let here = c.at(way.at)?;
        let up = c.under.chart.way(way.at, c.under.radius());
        let squares = &c.worlds.get(c.id).ok_or("no world")?.squares;
        c.under.read(up, squares);
        // (Six frames a beat; all of it asked before the first is heard.)
        for _ in 0..if n == 0 { 400 } else { 6 } {
            let from = Instant::now();
            lay.beat(&c.under.place, squares, &c.under.chart, up, EAR);
            if n > 0 {
                let took = from.elapsed().as_secs_f64() * 1e6;
                (asked, frames, most) = (asked + took, frames + 1, most.max(took));
            }
        }
        let ear = [way.at[0], c.under.high + EAR, way.at[1]];
        let land = Round::new(&c.under, &lay, ear);
        let listener = Listener { at: ear, ahead: [way.ahead[0], 0.0, way.ahead[1]], top: [0.0, 1.0, 0.0], up: [0.0, 1.0, 0.0], air: air_of(false, 1.0, celsius, false) };
        way.walked += if gone < long { 0.1 * PACE } else { 0.0 };
        let steps = way.walked >= STRIDE;
        if steps {
            way.walked -= STRIDE;
            way.steps += 1;
        }
        let now = *clock;
        let mut tell = |k: usize, land: &dyn Land, around: &dyn Around, spot: Spot, ground: foley::Ground| {
            both[k].beat(steps.then_some((ground, way.steps)), |h| {
                let moment = Moment { sun, rising: Some(rising), season: None, celsius, wind: h.wind.speed };
                h.beat(now, &listener, around, land, &moment, &spot);
            });
        };
        let flat = Flat(w.biome, &land);
        tell(0, &flat, &flat, spot_over(w.biome, EAR as f32, w.seed), ground_of(w.biome));
        tell(1, &land, &land, land.spot(EAR as f32, w.seed), lay.underfoot().unwrap_or(foley::Ground::Metal));
        *clock += 0.1;
        if n % 50 == 49 || n + 1 == beats {
            let r = ring(&land);
            println!("{:>4.0} m  {} {:?}, river {}, carries {:?}", gone, name(&here), underfoot(&here), here.river.map_or("none".into(), |r| format!("{:.0} m off", r.away())), r.flow());
            println!("        its biome: {}\n        its land:  {}", both[0].playing(), both[1].playing());
        }
    }
    println!("the land asked: {:.1} µs a frame on the average, {most:.0} the longest; all known: {}", asked / f64::from(frames), lay.whole());
    Ok(())
}

fn main() -> Result<(), Fails> {
    let said: Vec<String> = std::env::args().skip(1).collect();
    let [threads, seed, rest @ ..] = &said[..] else { return Err("how many threads, which world: see the top of rust/desk/examples/land_walk.rs".into()) };
    let seed: u32 = seed.parse()?;
    let mut c = Country::new(threads.parse()?, seed)?;
    let place = c.under.place.clone();
    let (facts, env) = (&place.mapped.facts, &place.gate.env);
    let w = World { biome: env.biome, variant: env.variant, lives: facts.body.life, habitability: facts.body.habitability as f32, seed };
    let celsius = place.gate.place.warmth as f32;
    println!("world {seed}: {:?}, {:?}, {celsius:.0} °C; at its gate {}", w.biome, w.lives, name(&c.at([0.0, 0.0])?));
    let walks = legs(&mut c)?;
    let sun = rest.get(1).map_or(Ok(12.0), |a| a.parse())?;
    let rising = rest.get(2).is_none_or(|a| a != "0");
    let (mut both, mut clock) = ([Heard::new(&w), Heard::new(&w)], 0.0);
    for l in &walks {
        walk(&mut c, l, (&w, celsius, sun, rising), &mut clock, &mut both)?;
    }
    for (h, told) in both.iter().zip(["as today, by its biome", "by its land"]) {
        let mut m = Meter::new(Ears::Headphones(HEADS[HEAD]), RATE);
        m.hear(&h.pcm);
        println!("{told}: {:?}", m.all());
        if let Some(to) = rest.first().filter(|a| *a != "-") {
            write_wav(&Path::new(to).join(format!("{seed} {told}.wav")), &h.pcm, 2, RATE)?;
        }
    }
    Ok(())
}
