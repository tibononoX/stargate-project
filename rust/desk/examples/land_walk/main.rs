//! A walk on a real world with no window (docs/systems/what-is-heard.md): from its gate's country, across the nearest edge of two covers, then down to the
//! nearest river, heard twice over the same steps: by the world's biome alone, as the game was, and by its land. Tells what the land said on the way, what was
//! playing, what asking it cost, how often a river is where its ground is wet; writes both to listen to, one after the other, given a folder.
//! `cargo run --profile live -p desk --example land_walk -- <threads> <seed> [folder] [sun, degrees] [rising: 1 or 0] [season there: 1 the middle
//! of its summer, as it is if not told, -1 of its winter]`; for the folder, `look`: only what there is to walk, `-`: nothing written, `rivers`: how white
//! its rivers run, and where one hears the loudest and the stillest.
mod country;

use std::path::Path;
use std::sync::Arc;
use std::time::Instant;

use base::glam::Vec3;
use desk::aloud::{HEAD, recordings};
use desk::cold::{Year, warmth};
use desk::lay::{Lay, underfoot};
use desk::round::{Round, air_of, cover, ground_of, met, spot_over};
use rules::environment::Biome;
use sound::RATE;
use sound::beds::{BARE, Land, Patch, Water, ring};
use sound::ears::{Ears, HEADS};
use sound::events;
use sound::foley;
use sound::life::Moment;
use sound::loudness::Range;
use sound::meter::Meter;
use sound::place::{Around, Met};
use sound::render::{Between, write_wav};
use sound::score::{Hearing, Listener, World};
use sound::wind::Spot;

use country::{Country, Fails, Leg, legs, name};

const EAR: f64 = 1.7;
const STRIDE: f64 = 0.75;
/// m/s, between a walk and a run.
const PACE: f64 = 2.6;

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
        between.hearing.heard_by(&desk::saved::heard_built());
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
                events::stride(h, ground, 0.3, None, n);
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
fn walk(c: &mut Country, l: &Leg, (w, celsius, sun, rising, year): (&World, f32, f32, bool, Year), clock: &mut f64, both: &mut [Heard; 2]) -> Result<(), Fails> {
    let to = (l.to[0] - l.from[0]).atan2(l.from[1] - l.to[1]).to_degrees().rem_euclid(360.0);
    println!("\n{}: from {:.0} m east, {:.0} m south of the gate, going {to:.0} degrees round from north by east", l.told, l.from[0], l.from[1]);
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
            lay.beat(&c.under.place, squares, &c.under.chart, (up, EAR), year.season);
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
        let mut tell = |k: usize, land: &dyn Land, around: &dyn Around, (spot, celsius): (Spot, f32), ground: foley::Ground| {
            both[k].beat(steps.then_some((ground, way.steps)), |h| {
                let moment = Moment { sun, rising: Some(rising), season: None, celsius, wind: h.wind.speed };
                h.beat(now, &listener, around, land, &moment, &spot);
            });
        };
        let flat = Flat(w.biome, &land);
        tell(0, &flat, &flat, (spot_over(w.biome, EAR as f32, w.seed), celsius), ground_of(w.biome));
        tell(1, &land, &land, (land.spot(EAR as f32), lay.warmth().unwrap_or(celsius)), lay.underfoot().unwrap_or(foley::Ground::Metal));
        *clock += 0.1;
        if n % 50 == 49 || n + 1 == beats {
            let r = ring(&land);
            println!(
                "{:>4.0} m  ({}) {:.0} °C {} {:?}, river {}, carries {:?}",
                gone,
                c.place(up),
                warmth(&here, year),
                name(&here),
                underfoot(&here, year, desk::cold::iced(&here, here.water, year)),
                here.river.map_or("none".into(), |r| format!("{:.0} m off", r.away())),
                r.flow()
            );
            println!("        its biome: {}\n        its land:  {}", both[0].playing(), both[1].playing());
        }
    }
    println!("the land asked: {:.1} µs a frame on the average, {most:.0} the longest; all known: {}", asked / f64::from(frames), lay.whole());
    Ok(())
}

/// The same way out flown fast and low, as a jumper goes: what asking the land costs a frame, no sound made.
fn flown(c: &mut Country, l: &Leg) -> Result<(), Fails> {
    let (mut lay, mut all) = (Lay::default(), Vec::new());
    for n in 0..1200 {
        // (250 m/s, sixty frames a second, 60 m up.)
        let gone = f64::from(n) * 250.0 / 60.0;
        c.at([l.from[0] + 0.6 * gone, l.from[1] + 0.8 * gone])?;
        let up = c.under.chart.way([l.from[0] + 0.6 * gone, l.from[1] + 0.8 * gone], c.under.radius());
        let squares = &c.worlds.get(c.id).ok_or("no world")?.squares;
        let from = Instant::now();
        lay.beat(&c.under.place, squares, &c.under.chart, (up, 60.0), 1.0);
        all.push(from.elapsed().as_secs_f64() * 1e6);
    }
    all.sort_by(f64::total_cmp);
    let mean = all.iter().sum::<f64>() / all.len() as f64;
    println!(
        "flown at 250 m/s, 60 m up: the land asked in {mean:.1} µs a frame on the average, {:.0} in the slowest of a hundred, {:.0} the longest",
        all[all.len() * 99 / 100],
        all[all.len() - 1]
    );
    Ok(())
}

fn main() -> Result<(), Fails> {
    let said: Vec<String> = std::env::args().skip(1).collect();
    let [threads, seed, rest @ ..] = &said[..] else { return Err("how many threads, which world: see the top of rust/desk/examples/land_walk/main.rs".into()) };
    let seed: u32 = seed.parse()?;
    let mut c = Country::new(threads.parse()?, seed)?;
    let place = c.under.place.clone();
    let (facts, env) = (&place.mapped.facts, &place.gate.env);
    let w = World { biome: env.biome, variant: env.variant, lives: facts.body.life, habitability: facts.body.habitability as f32, seed };
    let celsius = place.gate.place.warmth as f32;
    println!("world {seed}: {:?}, {:?}, {celsius:.0} °C; at its gate {}", w.biome, w.lives, name(&c.at([0.0, 0.0])?));
    if rest.first().is_some_and(|a| a == "rivers") {
        return country::whites(&mut c, 24_000.0);
    }
    let from = Instant::now();
    let walks = legs(&mut c)?;
    println!("found in {:.0} s", from.elapsed().as_secs_f64());
    if walks.is_empty() {
        return Err("no edge of two covers and no river within 40 km of its gate".into());
    }
    if rest.first().is_some_and(|a| a == "look") {
        walks.iter().for_each(|l| println!("  {}", l.told));
        return Ok(());
    }
    let sun = rest.get(1).map_or(Ok(12.0), |a| a.parse())?;
    let rising = rest.get(2).is_none_or(|a| a != "0");
    // (Told as its north's: half a year away in the south.)
    let there: f64 = rest.get(3).map_or(Ok(1.0), |a| a.parse())?;
    let north = c.at([0.0, 0.0])?.north > 0.0;
    let year = Year::of(&place, if north { there } else { -there });
    let (mut both, mut clock) = ([Heard::new(&w), Heard::new(&w)], 0.0);
    for l in &walks {
        walk(&mut c, l, (&w, celsius, sun, rising, year), &mut clock, &mut both)?;
    }
    flown(&mut c, &walks[0])?;
    for (h, told) in both.iter().zip(["as today, by its biome", "by its land"]) {
        let mut m = Meter::new(Ears::Headphones(HEADS[HEAD]), RATE);
        m.hear(&h.pcm);
        println!("{told}: {:?}", m.all());
        if let Some(to) = rest.first().filter(|a| *a != "-") {
            let when = if there < 0.0 { " in winter" } else { "" };
            write_wav(&Path::new(to).join(format!("{seed}{when} {told}.wav")), &h.pcm, 2, RATE)?;
        }
    }
    Ok(())
}
