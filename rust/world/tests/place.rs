//! Where the gate stands on its planet: places drawn from the map alone, or with a finest level made up, as they were (`given/map/ours.jsonl`,
//! `given/ours/map/draws.jsonl`, made again with `STARGATE_KEEP`); on level ground as it is drawn.
#![allow(clippy::unwrap_used)]

use std::collections::{HashMap, HashSet};
use std::sync::Arc;

use base::jobs::Pool;
use today::{LAST_PLACES, Value, apart};
use world::map::covers::{MapCovers, There, game_biome, summer_dry};
use world::map::crew::Crew;
use world::map::kit::{EARTHLIKE, KitNumbers};
use world::map::place::{Finest, Placed};
use world::patch::trees::tile_at;
use world::tiles::{Lists, TileKey, TileNumbers};
use world::worlds::{Facts, Ground, Mapped, Stand, Which};

fn world(seed: u32, size: usize, pool: &Pool) -> Arc<Mapped> {
    Arc::new(Mapped::sized(Arc::new(Facts::new(Which::gate(seed)).unwrap().with_today_s_orbits()), size, Crew(Some(pool))))
}
/// The same, its land today's: none of its ranges, its spurs nor its gullies.
fn today_s(seed: u32, size: usize, pool: &Pool) -> Mapped {
    Mapped::sized(Arc::new(Facts { ranges: false, ..Facts::new(Which::gate(seed)).unwrap().with_today_s_orbits() }), size, Crew(Some(pool)))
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
    let kept = read("ours");
    let seeds: Vec<u32> = kept.iter().map(|g| g.0).collect();
    let pool = Pool::for_this_computer();
    let (mut took, mut tiles, mut wrong, mut out) = (0.0, 0, Vec::new(), String::new());
    for (k, seed) in seeds.iter().enumerate() {
        let w = world(*seed, 96, &pool);
        let from = std::time::Instant::now();
        let (gate, made) = w.gate(&w.places(Crew(Some(&pool))));
        let mut ours = gate.place;
        took += from.elapsed().as_secs_f64() * 1000.0;
        tiles += made.len();
        ours.cells.clear();
        out += &format!("{}\n", serde_json::json!({ "seed": seed, "placed": ours }));
        wrong.extend(Some(told(&kept[k].1, &ours)).filter(|w| !w.is_empty()).map(|w| format!("seed {seed}: {w:#?}")));
    }
    assert!(seeds.len() > 20, "{} gates kept", seeds.len());
    println!("{} gates placed, {:.0} ms each, {tiles} tiles in all", seeds.len(), took / seeds.len() as f64);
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

/// Places drawn from the map alone, and with squares made up: the Rust's own answers (`given/ours/map/draws.jsonl`), as the maps left today's on purpose.
#[test]
fn a_place_is_drawn_as_it_was() {
    let given = std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/given");
    let all = today::Kept::read(&given, "map/draws.jsonl");
    let (pool, mut elsewhere) = (Pool::for_this_computer(), Vec::new());
    for draws in all.lines().chunk_by(|a, b| a["world"] == b["world"]) {
        let w = today_s(draws[0]["world"].as_u64().unwrap() as u32, 32, &pool);
        let places = w.places(Crew(Some(&pool)));
        for d in draws {
            let mut finest = MadeUp::default();
            let fine = d["fine"].as_bool().unwrap();
            let mut ours = places.draw(d["draw"].as_u64().unwrap() as u32, |_| true, if fine { Some(&mut finest) } else { None });
            let wrong = told(&d["placed"], &ours);
            if !wrong.is_empty() || d["made"] != finest.made() {
                ours.cells.clear();
                all.found(&d["placed"], &serde_json::to_value(&ours).unwrap());
                all.found(&d["made"], &finest.made().into());
                elsewhere.push(format!("{} {}: {wrong:?}", d["world"], d["draw"]));
            }
        }
    }
    if all.keep() {
        return;
    }
    assert!(elsewhere.is_empty(), "{} places of {} are drawn elsewhere:\n{}", elsewhere.len(), all.lines().len(), elsewhere.join("\n"));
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

/// The ground round a gate as it is drawn, its squares made as they are asked for.
struct Round<'a> {
    p: &'a world::worlds::Placed,
    ground: Ground,
    lists: Lists,
    kept: HashMap<TileKey, TileNumbers>,
}
impl Round<'_> {
    /// Its height over the gate's at a place on the gate's chart, m.
    fn high(&mut self, x: f64, z: f64) -> f64 {
        let (p, mut keys) = (self.p, Vec::new());
        let long = (x * x + z * z + p.globe.radius * p.globe.radius).sqrt();
        let d = [x / long, p.globe.radius / long, z / long];
        p.lattice.reads(tile_at(p.lattice, p.globe.to_map(d)).0, &mut keys);
        for key in keys {
            self.kept.entry(key).or_insert_with(|| {
                let mut made = TileNumbers::default();
                p.mapped.tile(key, &mut self.lists, &mut made);
                made
            });
        }
        assert!(self.ground.hold(p, d, |k| self.kept.get(&k)));
        self.ground.bed(p, d)
    }
}
/// A world of the show keeps the cover it is known by, wherever its gate is put for a sight (docs/rust-plan/29, GP3).
#[test]
fn a_world_of_the_show_keeps_its_cover() {
    let (pool, mut moved) = (Pool::for_this_computer(), 0);
    for name in ["Chulak", "Abydos", "Cimmeria", "Edora"] {
        let seed = rules::canon::CANON.iter().find(|c| c.name == name).unwrap().seed;
        let mapped = Arc::new(Mapped::new(Arc::new(Facts::new(Which::gate(seed)).unwrap()), Crew(Some(&pool))));
        let [known, now] = [Stand::Unturned, Stand::Drawn].map(|s| world::worlds::Placed::new(mapped.clone(), s, Crew(Some(&pool))).gate.place);
        assert_eq!(known.quick, now.quick, "{name}");
        moved += usize::from(known.up != now.up);
    }
    println!("{moved} of 4 stand before a sight");
}
/// A gate is turned to the best of what lies round it (docs/rust-plan/29, GP2): by all the land its view reads as one stands there, no gate has a worse one before it
/// than as its seed drew it, but for a hair (its far land is read a level coarser to turn it), and several have a far better one.
#[test]
fn a_gate_is_turned_to_what_lies_round_it() {
    use world::tiles::sights::sights;
    use world::worlds::view::{AHEAD, Land, Panorama, score};
    let (pool, mut better) = (Pool::for_this_computer(), 0);
    for seed in [3000, 13, 66, 67, 169] {
        let mapped = Arc::new(Mapped::new(Arc::new(Facts::new(Which::gate(seed)).unwrap()), Crew(Some(&pool))));
        let seen = |stand: Stand| {
            let p = world::worlds::Placed::new(mapped.clone(), stand, Crew(Some(&pool)));
            let there = sights(&mapped.plan, &mapped.map, &mapped.planes, &|at| Some(p.high(p.globe.from_map(at))));
            let v = Panorama::new(&p, &mut Land::new(mapped.map.size, None, Crew(Some(&pool))), &there, AHEAD).unwrap().view(0.0, p.gate.glade);
            (score(&v.parts), p.gate.place.up, p.gate.place.facing)
        };
        let [was, now] = [Stand::Unturned, Stand::Drawn].map(seen);
        println!("{seed}: {:.2}, turned {:.2}", was.0, now.0);
        // (One moved into its woods or its jungle may see less far: 2 gates in 10 are.)
        assert!(now.0 > was.0 - 0.7 || now.1 != was.1, "seed {seed}: {} before it, {} as it was drawn", now.0, was.0);
        better += usize::from(now.0 > was.0 + 0.5);
    }
    assert!(better >= 2, "{better} of 5 see better");
}
/// Most gates stand before something worth seeing (docs/rust-plan/29, GP3): of the first eight whose seeds ask for a sight, half at least have a view one stops for (3.5, by
/// arrivals looked at in the game; one in 138 had it when a gate was put on level ground and no more was asked), and all stand on ground as level.
#[test]
fn most_gates_stand_before_a_sight() {
    use world::tiles::sights::sights;
    use world::worlds::view::{AHEAD, Land, Panorama, score};
    let (pool, mut fine) = (Pool::for_this_computer(), 0);
    for seed in [1, 2, 3, 7, 11, 12, 14, 15] {
        let mapped = Arc::new(Mapped::new(Arc::new(Facts::new(Which::gate(seed)).unwrap()), Crew(Some(&pool))));
        let p = world::worlds::Placed::new(mapped.clone(), Stand::Drawn, Crew(Some(&pool)));
        let there = sights(&mapped.plan, &mapped.map, &mapped.planes, &|at| Some(p.high(p.globe.from_map(at))));
        let v = Panorama::new(&p, &mut Land::new(mapped.map.size, None, Crew(Some(&pool))), &there, AHEAD).unwrap().view(0.0, p.gate.glade);
        println!("{seed}: {:.2}, {:?}, its ground {:.2}", score(&v.parts), v.sight, p.gate.place.flat);
        assert!(p.gate.place.flat <= 1.0, "seed {seed}: its ground slopes by {}", p.gate.place.flat);
        fine += usize::from(score(&v.parts) >= 3.5);
    }
    assert!(fine >= 4, "{fine} of 8 have a fine view");
}
/// What a world's map alone tells is told where its land is drawn, for its map is read aside, up to 30 km (`ways::laid`): its peaks on their cells' own height, its lakes in water,
/// its great rivers' lines by their water. Till 2026-12-27 each was told where its map is read.
#[test]
fn what_a_map_tells_is_told_where_its_land_is() {
    use world::tiles::{courses, sights::Kind, sights::sights};
    let (pool, mut lakes, mut off) = (Pool::for_this_computer(), Vec::new(), Vec::new());
    for seed in [1, 3, 7, 11] {
        let mapped = Arc::new(Mapped::new(Arc::new(Facts::new(Which::gate(seed)).unwrap()), Crew(Some(&pool))));
        let p = world::worlds::Placed::new(mapped.clone(), Stand::Unturned, Crew(Some(&pool)));
        let (m, mut ground, mut own) = (&*mapped, Ground::new(mapped.map.size), world::worlds::Own::default());
        for s in sights(&m.plan, &m.map, &m.planes, &|at| Some(p.high(p.globe.from_map(at)))) {
            let d = p.globe.from_map(s.at);
            if s.kind == Kind::Peak {
                assert!((p.high(d) - s.great).abs() < 0.02 * s.great, "seed {seed}: a peak of {} m on {} m", s.great, p.high(d));
            } else if s.kind == Kind::Lake {
                assert!(ground.hold_own(&p, d, &mut own));
                lakes.push(ground.wet(&p, d).1 > 0.0);
            }
        }
        let rivers = courses::courses(&m.plan, &m.map, &m.planes);
        for c in rivers.iter().filter(|c| c.of == courses::Of::River).take(3) {
            for at in c.along.iter().skip(2).step_by(5) {
                let d = p.globe.from_map(*at);
                assert!(ground.hold_own(&p, d, &mut own));
                off.push(ground.river(&p, d).map_or(f32::INFINITY, |r| r.0.away()));
            }
        }
    }
    off.sort_by(f32::total_cmp);
    let (wet, half) = (lakes.iter().filter(|w| **w).count(), off[off.len() / 2]);
    println!("{wet} of {} lakes in water; {} places of rivers, a quarter within {:.0} m, half within {half:.0}, three quarters {:.0}", lakes.len(), off.len(), off[off.len() / 4], off[3 * off.len() / 4]);
    assert!(4 * wet >= 3 * lakes.len(), "{wet} of {} lakes are in water", lakes.len());
    assert!(half < 1_000.0, "half of the rivers' places are {half} m off");
}
/// World 3000's gate is held in its jungle, where it stood (`worlds/held.rs`), whatever the rules or the land become.
#[test]
fn world_3000_has_its_gate_in_its_jungle() {
    let pool = Pool::for_this_computer();
    let mapped = Mapped::new(Arc::new(Facts::new(Which::gate(3000)).unwrap()), Crew(Some(&pool)));
    let radius_km = mapped.map.radius_km;
    let p = world::worlds::Placed::new(Arc::new(mapped), Stand::Drawn, Crew(Some(&pool)));
    let (place, stood) = (&p.gate.place, [-0.229_613_438, -0.083_377_380, -0.969_704_017]);
    let far = place.up.iter().zip(stood).map(|(a, b)| (a - b) * (a - b)).sum::<f64>().sqrt() * radius_km;
    println!("{:.1} km from where it stood, {:.0} m high, {:.2} degrees, by water: {}", far, place.above, place.flat, place.by_water);
    assert_eq!((place.quick, place.facing), (world::map::covers::QuickBiome::Jungle, 0.256_230_850_597_699_34));
    assert!(far < 100.0 && place.flat <= 1.0, "{far} km off, {} degrees", place.flat);
}
/// How steep the ground may be drawn within 20 m of a gate, degrees: what it is judged by (`own::FLAT`), a hair with it (its sea is told once it is placed).
const DRAWN: f64 = 1.02;

/// A gate stands on level ground as it is drawn, the parked jumper's place with it, whose ramp hung 2 m over a slope of 11° at world 3000's (ticket 115): the
/// rule that places it was told neither its planet's size, so that every world was a small moon to it, without a hill, nor of its ranges, spurs and gullies.
#[test]
fn a_gate_stands_on_level_ground_as_it_is_drawn() {
    let (pool, mut wrong) = (Pool::for_this_computer(), Vec::new());
    for seed in [3000, 3010, 114, 66, 1, 2, 4, 7, 12, 14, 41, 107] {
        let mapped = Mapped::new(Arc::new(Facts::new(Which::gate(seed)).unwrap()), Crew(Some(&pool)));
        let p = world::worlds::Placed::new(Arc::new(mapped), Stand::Drawn, Crew(Some(&pool)));
        let mut round = Round { p: &p, ground: Ground::new(p.mapped.map.size), lists: Lists::default(), kept: HashMap::new() };
        let middle = round.high(0.0, 0.0);
        let mut steep = |radii: &[f64]| {
            let ways = radii.iter().flat_map(|r| (0..16).map(move |k| (*r, f64::from(k) / 8.0 * std::f64::consts::PI)));
            ways.map(|(r, a)| ((round.high(r * a.cos(), r * a.sin()) - middle).abs() / r).atan().to_degrees()).fold(0.0, f64::max)
        };
        let (own, region) = (steep(&[5.0, 10.0, 20.0]), steep(&[100.0, 300.0]));
        let place = &p.gate.place;
        println!(
            "{seed}: drawn {own:.2} degrees within 20 m, judged {:.2}; its region {region:.1}, judged {:.1}; {} places, {:.0} m over its sea",
            place.flat, place.steep, place.places, place.above
        );
        if own > DRAWN {
            wrong.push(format!("{seed}: {own:.2} degrees"));
        }
    }
    assert!(wrong.is_empty(), "gates on slopes: {}", wrong.join(", "));
}
