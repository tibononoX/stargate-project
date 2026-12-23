//! Where the gate stands on its planet against today's TypeScript: its place as the answers have it, read again at the way they tell (its finest level's
//! tiles drew it); and places drawn from the map alone, or with a finest level made up, the same in both (`given/map/draws.jsonl`: web/src/tuner/camera/
//! place.ts `drawPlace`, at 32 cells a face, without fires): but where a cell on a hair of the limit is judged otherwise.
#![allow(clippy::unwrap_used)]

use std::collections::HashSet;
use std::sync::Arc;

use base::jobs::Pool;
use today::{LAST_PLACES, Value, apart};
use world::map::covers::{MapCovers, There, game_biome, summer_dry};
use world::map::crew::Crew;
use world::map::kit::{EARTHLIKE, KitNumbers};
use world::map::place::{Finest, Placed};
use world::worlds::{Facts, Mapped, Which};

fn world(seed: u32, size: usize, pool: &Pool) -> Mapped {
    Mapped::sized(Arc::new(Facts::new(Which::gate(seed)).unwrap().with_today_s_orbits()), size, Crew(Some(pool)))
}
/// What differs of a place but its cells, and but what else is named.
fn other(today: &Value, ours: &Placed, but: &str) -> Vec<String> {
    let (mut today, mut ours) = (today.clone(), serde_json::to_value(ours).unwrap());
    for v in [&mut today, &mut ours] {
        v.as_object_mut().unwrap().retain(|k, _| k != "cells" && k != but);
    }
    apart(&today, &ours, LAST_PLACES)
}

/// What differs of a place but its cells and its slopes, which are within a hair.
fn told(today: &Value, ours: &Placed) -> Vec<String> {
    let mut wrong: Vec<String> = other(today, ours, "flat").into_iter().filter(|w| !w.starts_with(".steep")).collect();
    for (name, here) in [("flat", ours.flat), ("steep", ours.steep)] {
        if today[name].as_f64().is_some_and(|t| (t - here).abs() > HAIR) {
            wrong.push(format!("{name}: {} today, {here} here", today[name]));
        }
    }
    wrong
}

/// A gate's ground is judged as today's, at the way today's drew, on the eight kept worlds: all it tells of the place, its slopes within a hair; and the cells
/// that can hold a gate, but those on a hair of the limit (the rule is the land's, in 32 bits; today's judged by a copy in 64).
#[test]
fn a_gate_s_ground_is_judged_as_today_s() {
    if today::folder().is_none() {
        return println!("the answers are not written out here: see `a_place_is_drawn_as_today_s`");
    }
    let pool = Pool::for_this_computer();
    let (mut tipped, mut cells) = (0, 0);
    for seed in [3000, 114, 41, 6, 86, 161, 107, 66] {
        let place = today::lines(&format!("places/{seed}.jsonl")).unwrap()[0]["place"].clone();
        let w = world(seed, 96, &pool);
        let from = std::time::Instant::now();
        let places = w.places(Crew(Some(&pool)));
        println!("{seed}: {:.0} ms for where it could stand", from.elapsed().as_secs_f64() * 1000.0);
        let way: [f64; 3] = serde_json::from_value(place["up"].clone()).unwrap();
        let ours = places.place_at(way, place["facing"].as_f64().unwrap());
        // (Its `flat` is its finest level's, which waits for its tiles; how many places could hold it moves with each cell on a hair.)
        let wrong: Vec<String> = told(&place, &ours).into_iter().filter(|w| !w.starts_with("flat") && !w.starts_with(".places") && !w.starts_with(".kind")).collect();
        assert!(wrong.is_empty(), "seed {seed}: {wrong:#?}");
        let other = (0..ours.cells.len()).filter(|c| place["cells"][c] != ours.cells[*c]).count();
        println!("{seed}: {other} cells of {} on the other side of the limit", ours.cells.len());
        (tipped, cells) = (tipped + other, cells + ours.cells.len());
    }
    assert!(tipped * 20_000 <= cells, "{tipped} cells of {cells} are not what they are today");
}

/// How far apart a gate's own ground may be judged, degrees.
const HAIR: f64 = 0.001;

/// The gate's place from a seed alone: its map, its fires, its finest level's tiles made as its ground is tried, at the game's 96 cells a face. Forty-eight
/// seeds, held to the Rust's own answers (`given/map/ours.jsonl`, kept again by STARGATE_KEEP): a cell on a hair of the limit is judged otherwise than today's,
/// and a gate drawn after it stands elsewhere. Against today's (`given/map/gates.jsonl`: web/src/tuner/camera/place.ts `placeGate`): how many stand
/// where they did is told, not held: the worlds' climate and their mountains left today's on purpose (docs/terrain/4.10, docs/rust-plan/18).
#[test]
fn a_gate_s_place_is_drawn_by_its_seed_alone() {
    let read = |name: &str| -> Vec<(u32, Value)> {
        let text = std::fs::read_to_string(format!("{}/tests/given/map/{name}.jsonl", env!("CARGO_MANIFEST_DIR"))).unwrap_or_default();
        text.lines().map(|l| serde_json::from_str::<Value>(l).unwrap()).map(|v| (v["seed"].as_u64().unwrap() as u32, v["placed"].clone())).collect()
    };
    let (today, kept) = (read("gates"), read("ours"));
    let seeds: Vec<u32> = today.iter().map(|g| g.0).chain([3000, 114, 41, 6, 86, 161, 107, 66]).collect();
    let pool = Pool::for_this_computer();
    let (mut took, mut tiles, mut as_today, mut wrong, mut out) = (0.0, 0, 0, Vec::new(), String::new());
    for (k, seed) in seeds.iter().enumerate() {
        let w = world(*seed, 96, &pool);
        let from = std::time::Instant::now();
        let (gate, made) = w.gate(&w.places(Crew(Some(&pool))));
        let mut ours = gate.place;
        took += from.elapsed().as_secs_f64() * 1000.0;
        tiles += made.len();
        ours.cells.clear();
        as_today += usize::from(today.get(k).is_some_and(|(_, place)| told(place, &ours).iter().all(|w| w.starts_with(".places") || w.starts_with(".kind"))));
        out += &format!("{}\n", serde_json::json!({ "seed": seed, "placed": ours }));
        match kept.get(k) {
            Some((_, place)) => wrong.extend(Some(told(place, &ours)).filter(|w| !w.is_empty()).map(|w| format!("seed {seed}: {w:#?}"))),
            None => wrong.push(format!("seed {seed}: not kept")),
        }
    }
    println!("{} gates placed, {:.0} ms each, {tiles} tiles in all; {as_today} of {} stand where today's do", seeds.len(), took / seeds.len() as f64, today.len());
    if std::env::var_os("STARGATE_KEEP").is_some() {
        return std::fs::write(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/given/map/ours.jsonl"), out).unwrap();
    }
    assert!(wrong.is_empty(), "{} of them elsewhere than kept:\n{}", wrong.len(), wrong.join("\n"));
}

/// Tiles made up: each 400th of the way a side, its slope a sine of its place.
#[derive(Default)]
struct MadeUp(HashSet<[i64; 3]>);
fn tile(d: [f64; 3]) -> [i64; 3] {
    d.map(|v| (v * 400.0).floor() as i64)
}
impl Finest for MadeUp {
    fn made(&self) -> usize {
        self.0.len()
    }
    fn has(&self, d: [f64; 3]) -> bool {
        self.0.contains(&tile(d))
    }
    fn tilt_at(&mut self, d: [f64; 3]) -> Option<f64> {
        use base::sums::sin;
        self.0.insert(tile(d));
        if sin(9000.0 * d[2]) > 0.9 { None } else { Some(0.004 + 0.03 * sin(5000.0 * d[0] + 7000.0 * d[1]).abs()) }
    }
}

#[test]
fn a_place_is_drawn_as_today_s() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/given/map/draws.jsonl")).unwrap();
    let lines: Vec<Value> = text.lines().map(|l| serde_json::from_str(l).unwrap()).collect();
    let (pool, mut elsewhere) = (Pool::for_this_computer(), 0);
    for draws in lines.chunk_by(|a, b| a["world"] == b["world"]) {
        let w = world(draws[0]["world"].as_u64().unwrap() as u32, 32, &pool);
        let places = w.places(Crew(Some(&pool)));
        for d in draws {
            let mut finest = MadeUp::default();
            let fine = d["fine"].as_bool().unwrap();
            let ours = places.draw(d["draw"].as_u64().unwrap() as u32, |_| true, if fine { Some(&mut finest) } else { None });
            let wrong = told(&d["placed"], &ours);
            elsewhere += usize::from(!wrong.is_empty() || d["made"] != finest.made());
        }
    }
    println!("{elsewhere} draws of {} elsewhere than today's", lines.len());
    assert!(elsewhere * 8 <= lines.len(), "{elsewhere} places of {} are drawn elsewhere than today's", lines.len());
}

/// What 6,000 places drawn anyhow are, on worlds with all, without plants, without water (`given/map/biomes.json`: web/src/tuner/camera/biomes.ts, place.ts).
#[test]
fn a_place_is_the_biome_it_is_today() {
    use base::{stream::Stream, sums::pow};
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/given/map/biomes.json")).unwrap();
    let today: Value = serde_json::from_str(&text).unwrap();
    let kits = [EARTHLIKE, KitNumbers { no_plants: 1.0, ..EARTHLIKE }, KitNumbers { no_plants: 1.0, no_water: 1.0, caps: -20.0, high: 900.0, old_sea: 200.0, ..EARTHLIKE }];
    let mut r = Stream::new(7, 1);
    for (k, name) in today["each"].as_array().unwrap().iter().enumerate() {
        let kit = &kits[(k % 8).saturating_sub(5)];
        let high = if r.share() < 0.2 { 4.0 * r.share() - 1.0 } else { 2500.0 * r.share() };
        let (warm, rain) = (-15.0 + 45.0 * r.share(), 4.0 * pow(r.share(), 2.0));
        let climate = [20.0 * pow(r.share(), 2.0), 0.28 * pow(r.share(), 1.5), r.share(), 0.0];
        let belts = pow(r.share(), 2.0);
        let above = if r.share() < 0.5 { high } else { high.max(1.0) };
        let there = There { above, warm, rain, climate, belts };
        let quick = MapCovers::new(kit).biome_at(&there);
        let ours = serde_json::to_value((quick, game_biome(quick, r.share() < 0.1, summer_dry(warm, climate)))).unwrap();
        let ours = format!("{},{}", ours[0].as_str().unwrap(), ours[1].as_str().unwrap());
        assert_eq!(today["names"][name.as_u64().unwrap() as usize], ours, "place {k}: {there:?}");
    }
}
