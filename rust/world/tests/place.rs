//! Where the gate stands on its planet against today's TypeScript: its place as the answers have it, read again at the way they tell (its finest level's
//! tiles drew it); and places drawn from the map alone, or with a finest level made up, the same in both (`given/map/draws.jsonl`: web/src/tuner/camera/
//! place.ts `drawPlace`, at 32 cells a face, without fires).
#![allow(clippy::unwrap_used)]

use std::collections::HashSet;

use base::bytemuck::Zeroable;
use base::jobs::Pool;
use base::num::{V2, V3};
use rules::environment::{Environment, seeded_planet};
use rules::system::{StarSystem, star_system};
use today::{LAST_PLACES, Value, apart};
use world::given::{Lattices, World_};
use world::land::one::State;
use world::map::covers::{There, biome_at, game_biome, summer_dry};
use world::map::crew::Crew;
use world::map::kit::{EARTHLIKE, KitNumbers};
use world::map::lava::off_fires;
use world::map::own::{FLAT, OWN_AT, Own};
use world::map::place::{Finest, Placed, Places, dangers_of};
use world::map::rolling::formed_by;
use world::map::{GlobeMap, MapPlan, gate_orbit, globe_plan};
use world::tiles::Planes;
use world::tiles::finest::Underfoot;

struct World {
    env: Environment,
    system: StarSystem,
    map: GlobeMap,
    plan: MapPlan,
}
fn world(seed: u32, size: usize, pool: &Pool) -> World {
    let env = seeded_planet(seed);
    let system = star_system(&env, seed);
    let (map, plan) = globe_plan(&env, seed, &system.planet, system.star.age, size, &gate_orbit(&env, seed), Some(pool));
    World { env, system, map, plan }
}
impl World {
    fn places(&self, pool: &Pool) -> Places<'_> {
        Places::new(&self.map, &self.env, self.system.planet.gravity, &dangers_of(&self.env, &self.system), Crew(Some(pool)))
    }
}
/// What differs of a place but its cells, and but what else is named.
fn other(today: &Value, ours: &Placed, but: &str) -> Vec<String> {
    let (mut today, mut ours) = (today.clone(), serde_json::to_value(ours).unwrap());
    for v in [&mut today, &mut ours] {
        v.as_object_mut().unwrap().retain(|k, _| k != "cells" && k != but);
    }
    apart(&today, &ours, LAST_PLACES)
}

#[test]
fn the_gate_stands_where_today_s_does() {
    if today::folder().is_none() {
        return println!("the answers are not written out here: see `a_place_is_drawn_as_today_s`");
    }
    let pool = Pool::for_this_computer();
    for seed in [3000, 114, 41, 6, 86, 161, 107, 66] {
        let place = today::lines(&format!("places/{seed}.jsonl")).unwrap()[0]["place"].clone();
        let w = world(seed, 96, &pool);
        let from = std::time::Instant::now();
        let places = w.places(&pool);
        println!("{seed}: {:.0} ms for where it could stand", from.elapsed().as_secs_f64() * 1000.0);
        let way: [f64; 3] = serde_json::from_value(place["up"].clone()).unwrap();
        let ours = places.place_at(way, place["facing"].as_f64().unwrap());
        // (Its `flat` is its finest level's, which waits for its tiles.)
        let wrong = other(&place, &ours, "flat");
        assert!(wrong.is_empty(), "seed {seed}: {wrong:#?}");
        let tipped: Vec<usize> = (0..ours.cells.len()).filter(|c| place["cells"][c] != ours.cells[*c]).collect();
        assert!(tipped.is_empty(), "seed {seed}: the cells {tipped:?} are not what they are today");
    }
}

/// The relief the gate's ground is judged by is the land's own rule, written again in 64 bits: the two must be one land.
#[test]
fn the_gate_s_relief_is_the_land_s() {
    let (own, mut lattices) = (Own::default(), Lattices::zeroed());
    for (i, at) in own.lattices(OWN_AT).into_iter().enumerate() {
        let (cell, within) = (at.map(|v| v.floor() as i32), at.map(|v| (v - v.floor()) as f32));
        (lattices.cell[i].x, lattices.cell[i].y, lattices.cell[i].z) = (cell[0], cell[1], cell[2]);
        (lattices.within[i].x, lattices.within[i].y, lattices.within[i].z) = (within[0], within[1], within[2]);
    }
    let world = World_::zeroed();
    let mut land = State::new(&world, &lattices);
    for k in 0..4000 {
        let of = |by: f64, n: i32| by * f64::from(k * n % 101) / 101.0;
        let (up, cut, x, z, (warm, rain)) = (of(2.4, 7), of(1.0, 13), of(600.0, 29) - 300.0, of(600.0, 41) - 300.0, (of(40.0, 17) - 10.0, of(3.0, 23)));
        let form = formed_by(warm, rain, 0.14);
        let (h, about) = own.relief([OWN_AT[0] + x, OWN_AT[1], OWN_AT[2] + z], up, cut, form.round);
        land.formBy(warm as f32, rain as f32, 0.14);
        let there = f64::from(land.reliefOf(V3::new(x as f32, 0.0, z as f32), V2::new(up as f32, cut as f32), 0.0, 0.0));
        assert!((there - h).abs() < 0.01 && (f64::from(land.mean_) - about).abs() < 0.01, "{h} m, and {there} by the land's rule, at {x}, {z}");
        assert!((f64::from(land.foot_) - form.foot).abs() < 1e-5);
    }
}

/// How far apart a gate's own ground may be judged, degrees.
const HAIR: f64 = 0.01;

/// The gate's place from a seed alone: its map, its fires, its finest level's tiles made as its ground is tried. Forty seeds, kept (`given/map/gates.jsonl`:
/// web/src/tuner/camera/place.ts `placeGate`, at the game's 96 cells a face), and the eight of the answers where those are.
#[test]
fn a_gate_s_place_is_drawn_by_its_seed_alone() {
    let text = std::fs::read_to_string(concat!(env!("CARGO_MANIFEST_DIR"), "/tests/given/map/gates.jsonl")).unwrap();
    let mut gates: Vec<(u32, Value)> = text.lines().map(|l| serde_json::from_str::<Value>(l).unwrap()).map(|v| (v["seed"].as_u64().unwrap() as u32, v["placed"].clone())).collect();
    if today::folder().is_some() {
        gates.extend([3000, 114, 41, 6, 86, 161, 107, 66].map(|seed| (seed, today::lines(&format!("places/{seed}.jsonl")).unwrap()[0]["place"].clone())));
    }
    let pool = Pool::for_this_computer();
    let (mut took, mut tiles, mut elsewhere, mut wrong) = (0.0, 0, 0, Vec::new());
    for (seed, place) in &gates {
        let w = world(*seed, 96, &pool);
        let planes = Planes::new(&w.map, &w.plan, Crew(Some(&pool)));
        let from = std::time::Instant::now();
        let mut under = Underfoot::new(&w.plan, &w.map, &planes);
        let ours = w.places(&pool).draw(*seed, |d| off_fires(&w.map.fires, d, w.map.radius_km * 1000.0), Some(&mut under));
        took += from.elapsed().as_secs_f64() * 1000.0;
        tiles += under.made();
        let mut other = other(place, &ours, "flat");
        let flat = place["flat"].as_f64().unwrap();
        // (A try on a hair of 1° is taken by one and not by the other: the tile's rule is in 32 bits, today's in 64, and its heights go by tenths of a metre.)
        if !other.is_empty() && (FLAT - flat.max(ours.flat)).abs() < HAIR {
            println!("seed {seed}: drawn elsewhere, on a hair: {flat}° today, {}° here", ours.flat);
            elsewhere += 1;
            continue;
        }
        if (flat - ours.flat).abs() > HAIR {
            other.push(format!("flat: {flat} today, {} here", ours.flat));
        }
        if !other.is_empty() {
            wrong.push(format!("seed {seed}: {other:#?}"));
        }
    }
    println!("{} gates placed, {:.0} ms each, {tiles} tiles in all", gates.len(), took / gates.len() as f64);
    assert!(wrong.is_empty(), "{} of them elsewhere:\n{}", wrong.len(), wrong.join("\n"));
    assert!(elsewhere <= 1, "{elsewhere} gates stand elsewhere than today's");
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
    let pool = Pool::for_this_computer();
    for draws in lines.chunk_by(|a, b| a["world"] == b["world"]) {
        let w = world(draws[0]["world"].as_u64().unwrap() as u32, 32, &pool);
        let places = w.places(&pool);
        for d in draws {
            let mut finest = MadeUp::default();
            let fine = d["fine"].as_bool().unwrap();
            let ours = places.draw(d["draw"].as_u64().unwrap() as u32, |_| true, if fine { Some(&mut finest) } else { None });
            let wrong = other(&d["placed"], &ours, "");
            assert!(wrong.is_empty() && d["made"] == finest.made(), "seed {}, drawn by {}: {wrong:#?}", d["world"], d["draw"]);
        }
    }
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
        let quick = biome_at(&there, kit);
        let ours = serde_json::to_value((quick, game_biome(quick, r.share() < 0.1, summer_dry(warm, climate)))).unwrap();
        let ours = format!("{},{}", ours[0].as_str().unwrap(), ours[1].as_str().unwrap());
        assert_eq!(today["names"][name.as_u64().unwrap() as usize], ours, "place {k}: {there:?}");
    }
}
