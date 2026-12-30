//! A star system's other planets and its moons as worlds, against today's (tools/today/answers/bodies.ts): what each is; of six, their maps, their numbers, the
//! places drawn on them; and several of one system at once.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};
use std::sync::Arc;

use base::jobs::{Need, Pool};
use rules::environment::{Environment, seeded_planet};
use rules::system::{PlanetBody, star_system};
use serde::Serialize;
use serde_json::Value;
use today::{Kept, LAST_PLACES, apart};
use world::map::crew::Crew;
use world::map::place::Placed;
use world::other_world::{OwnWorld, lat_lon_on_planet, way_on_planet, world_of};
use world::worlds::{Body, Eye, Facts, Ground, Mapped, Which, Worlds};

const RAD: f64 = std::f64::consts::PI / 180.0;

fn kept(name: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/given").join(name)
}
/// All of today's, or the few kept here; the Rust's own where a rule left today's game on purpose (`today::Kept`).
fn told(name: &str) -> Kept {
    Kept::read(&kept(""), name)
}
fn which_of(line: &Value) -> Which {
    Which::named(line["system"].as_u64().unwrap() as u32, line["which"].as_str().unwrap()).unwrap()
}

#[test]
fn what_a_body_is_is_today_s() {
    #[derive(Serialize)]
    struct Orbit<'a> {
        #[serde(rename = "yearDays")]
        year_days: f64,
        raisers: &'a [rules::history::TideRaiser],
        steadied: bool,
    }
    #[derive(Serialize)]
    struct Told<'a> {
        seed: u32,
        env: &'a Environment,
        body: &'a PlanetBody,
        orbit: Orbit<'a>,
    }
    let (mut wrong, mut many) = (Vec::new(), 0);
    let mut last = None;
    let all = told("bodies.jsonl");
    for line in all.lines() {
        let which = which_of(line);
        if last.as_ref().is_none_or(|(seed, _, _)| *seed != which.seed) {
            let env = seeded_planet(which.seed);
            let system = star_system(&env, which.seed);
            last = Some((which.seed, env, system));
        }
        let (_, gate, system) = last.as_ref().unwrap();
        let ours = world_of(which.body, gate, system, which.seed);
        let name = format!("{} {}", which.seed, line["which"]);
        let Some(OwnWorld { seed, env, body, orbit }) = ours else {
            if !line["own"].is_null() {
                wrong.push(format!("{name}: none here"));
                all.found(&line["own"], &Value::Null);
            }
            continue;
        };
        many += 1;
        let told = Told { seed, env: &env, body: &body, orbit: Orbit { year_days: orbit.year_days, raisers: &orbit.raisers, steadied: orbit.steadied } };
        let mut found = all.differs(&line["own"], &told, LAST_PLACES);
        let way = way_on_planet(seed, 0.4 / RAD, 2.1 / RAD);
        found.extend(all.differs(&line["way"], &way, LAST_PLACES));
        found.extend(all.differs(&line["back"], &lat_lon_on_planet(seed, way), LAST_PLACES));
        wrong.extend(found.into_iter().take(3).map(|f| format!("{name}{f}")));
    }
    println!("{many} worlds");
    if all.keep() {
        return;
    }
    assert!(many > 10 && wrong.is_empty(), "{} names:\n{}", wrong.len(), wrong[..wrong.len().min(30)].join("\n"));
}

fn mapped(which: Which, size: usize, pool: &Pool) -> Arc<Mapped> {
    Arc::new(Mapped::sized(Arc::new(Facts::new(which).unwrap()), size, Crew(Some(pool))))
}

/// A place told, but its cells (they are its map's).
fn bare(place: &Placed) -> Value {
    let mut told = serde_json::to_value(place).unwrap();
    told.as_object_mut().unwrap().retain(|k, _| k != "cells");
    told
}
/// What differs of a place but its cells, and but its own ground's slope, which hangs on its finest squares.
fn other(today: &Value, ours: &Placed) -> Vec<String> {
    let (mut today, mut ours) = (today.clone(), serde_json::to_value(ours).unwrap());
    for v in [&mut today, &mut ours] {
        v.as_object_mut().unwrap().retain(|k, _| k != "cells" && k != "flat");
    }
    // (How many places could hold a gate moves with each cell on a hair of the limit; its region's slope is the land's rule's, in 32 bits.)
    let hair = |w: &String| {
        w.starts_with(".places")
            || w.starts_with(".kind")
            || w.starts_with(".steep") && (today["steep"].as_f64().unwrap_or(0.0) - ours["steep"].as_f64().unwrap_or(9.0)).abs() < 0.001
    };
    apart(&today, &ours, LAST_PLACES).into_iter().filter(|w| !hair(w)).collect()
}

#[test]
fn one_comes_down_on_a_body_where_it_did() {
    let pool = Pool::for_this_computer();
    let all = told("lands.jsonl");
    let mut wrong = Vec::new();
    let lines = all.lines();
    // (All at once: each body's own search for its places is one thread's work for the most part.)
    let made: Vec<[Placed; 2]> = std::thread::scope(|s| {
        let one = |which| {
            let m = mapped(which, 96, &pool);
            let places = m.places(Crew(Some(&pool)));
            [m.landing(&places, [0.5 / RAD, -1.2 / RAD]).place, m.gate(&places).0.place]
        };
        let each: Vec<_> = lines.iter().map(|line| which_of(line)).map(|w| s.spawn(move || one(w))).collect();
        each.into_iter().map(|t| t.join().unwrap()).collect()
    });
    for (line, [down, drawn]) in lines.iter().zip(&made) {
        for (name, ours) in [("down", down), ("drawn", drawn)] {
            let found = other(&line[name], ours);
            if !found.is_empty() {
                all.found(&line[name], &bare(ours));
            }
            wrong.extend(found.into_iter().map(|w| format!("{}, {name}{w}", line["which"])));
        }
    }
    if all.keep() {
        return;
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

#[test]
fn bodies_of_one_system_are_told_apart() {
    let pool = Pool::for_this_computer();
    let mut worlds = Worlds::new(4, 64, pool.threads());
    let moon = Which::named(3000, "planet-3000-3-moon-3").unwrap();
    assert!(worlds.ask(Which { seed: 3000, body: Body::Planet(8) }, Need::Ahead, &pool).is_none(), "a giant has no ground");
    let ids = [Which::gate(3000), moon, Which { seed: 3000, body: Body::Planet(1) }].map(|w| worlds.ask(w, Need::Ahead, &pool).unwrap());
    assert_eq!(worlds.ask(moon, Need::Ahead, &pool), Some(ids[1]), "asked for twice, it is the same");
    let from = std::time::Instant::now();
    while !ids.iter().all(|id| worlds.get(*id).unwrap().ready()) {
        assert!(from.elapsed().as_secs() < 20, "they never came");
        worlds.beat(&[(ids[1], Eye { at: [1.0, 0.0, 0.0], high: 500.0, reach: 1.0 })], &pool);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    // One reader goes from one to the next and back: its ground is of the world it is asked on.
    let mut ground = Ground::new(96);
    for id in [ids[0], ids[1], ids[2], ids[0]] {
        let w = worlds.get(id).unwrap();
        let p = w.placed().unwrap();
        assert!(ground.hold(p, [0.0, 1.0, 0.0], |k| w.squares.get(k)));
        assert!(ground.bed(p, [0.0, 1.0, 0.0]).abs() < 1e-6, "{:?}", w.which);
    }
}
