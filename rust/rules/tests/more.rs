//! The rest of a seed, against today's (tools/today/answers/more.ts): its rock and colours, its history, where its bodies are and what they do next, its wet
//! ground, its gusts and its flashes; worlds set by hand; Earth.
//! Its bodies laid as today's were, every orbit round and flat (`system_bodies_as_today`): the orbits' shapes are our own since 2026-12-22 (tests/orbits.rs).
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

use common::{Apart, Tell, answers};
use rules::address::seeded_address;
use rules::bodies::{Role, SystemBodies, in_shadow, next_eclipse, next_full, next_horizon, next_nearest, sky_of, system_bodies, system_bodies_as_today};
use rules::calendar::{season_temperature, season_turn, with_season};
use rules::environment::{Environment, resolve_environment, rock_of, season_of, seeded_environment, seeded_planet, sky_clock, variant_of};
use rules::geology::globe_land;
use rules::giant::giant_cycle;
use rules::ground::{ground_wetness, sunlight_on};
use rules::history::{HistoryFacts, history_of, raisers_of, tides_of};
use rules::lightning::{Storm, flash_pace, flashes_of, lightning_at, next_lightning, storm_flashes};
use rules::palette::land_cover;
use rules::sky::system_sky;
use rules::solar::earth_environment;
use rules::system::star_system;
use rules::weather::{WeatherKind, gust_factor, gust_intensity, rain_rate, spell_ms, squalls_between, system_ms, weather_at};
use serde::{Deserialize, Serialize};
use today::Value;

#[derive(Serialize)]
struct Placed<'a> {
    id: &'a str,
    angle: f64,
    place: [f64; 3],
    facing: [f64; 3],
    dark: bool,
    nearest: Option<rules::bodies::Nearest>,
    full: Option<f64>,
}
fn placed(map: &SystemBodies, now: f64) -> Vec<Placed<'_>> {
    let one = |(b, place): (&'_ rules::bodies::SystemBody, [f64; 3])| Placed {
        id: map.by_id(&b.id).unwrap().id.as_str(),
        angle: b.orbit.as_ref().map_or(0.0, |o| o.at(now)),
        place,
        facing: b.facing(now),
        dark: in_shadow(map, &b.id, now),
        nearest: next_nearest(map, &b.id, now),
        full: next_full(map, &b.id, now),
    };
    map.bodies.iter().zip(map.places(now)).map(one).collect()
}

fn of<T: for<'a> Deserialize<'a>>(v: &Value) -> T {
    /// (Text has no -0: out.ts tells it by its name.)
    fn plain(v: &mut Value) {
        match v {
            Value::String(s) if s == "-0" => *v = Value::from(-0.0),
            Value::Array(all) => all.iter_mut().for_each(plain),
            Value::Object(all) => all.values_mut().for_each(plain),
            _ => {}
        }
    }
    let mut v = v.clone();
    plain(&mut v);
    T::deserialize(v).unwrap()
}

#[test]
fn the_rest_of_a_seed_is_today_s() {
    let mut apart = Apart::default();
    for line in answers("more") {
        let seed = line["seed"].as_u64().unwrap() as u32;
        let now = line["now"].as_f64().unwrap();
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        let body = &system.planet;
        let map = system_bodies_as_today(&system, &env, seed);
        let mut look = |name: &str, ours: &dyn Tell| ours.tell(&mut apart, seed, name, &line[name]);
        #[derive(Serialize)]
        struct Address {
            address: String,
            poo: u32,
        }
        let address = |taken: &dyn Fn(&str) -> bool| seeded_address(seed, taken).map(|(address, poo)| Address { address, poo });
        let first = address(&|_| false).unwrap();
        look("again", &address(&|a| a == first.address));
        look("address", &first);
        look("rock", &rock_of(&env, seed));
        look("variant", &variant_of(&env, seed));
        look("season", &season_of(&env, seed));
        look("cover", &land_cover(&env, seed));
        look("tides", &tides_of(body.mass, body.radius_km, &raisers_of(&env, seed).raisers));
        look("cycle", &system.giant.as_ref().and_then(giant_cycle));
        look("turn", &season_turn(&env, seed, now));
        look("look", &with_season(&env, seed, now).variant);
        look("land", &season_temperature(&env, seed, now));
        look("stars", &system_sky(&system, &env, seed, now));
        look("places", &placed(&map, now));
        if seed.is_multiple_of(5) {
            let shown = map.bodies.iter().filter(|b| b.role != Role::Moon || b.sky_moon.is_some());
            look("horizons", &shown.map(|b| next_horizon(&map, &b.id, now)).collect::<Vec<_>>());
        }
        for one in line["history"].as_array().unwrap() {
            let facts: HistoryFacts = of(&one["facts"]);
            history_of(&env, seed, &facts).tell(&mut apart, seed, "history", &one["history"]);
        }
        by_hand(&line["hand"], seed, now, &mut apart);
        assert_eq!(globe_land(&env, seed, body, system.star.age, None).regime, body.regime);
    }
    apart.none();
}

fn by_hand(line: &Value, seed: u32, now: f64, apart: &mut Apart) {
    let env: Environment = of(&line["env"]);
    let system = star_system(&env, seed);
    let mut look = |name: &str, ours: &dyn Tell| ours.tell(apart, seed, &format!("by hand, {name}"), &line[name]);
    look("env", &env);
    look("resolved", &resolve_environment(&env, seed));
    look("back", &seeded_environment(&env, seed).day);
    look("rock", &rock_of(&env, seed));
    look("system", &system);
    look("eclipse", &next_eclipse(&system_bodies_as_today(&system, &env, seed), now, 6));
}

#[test]
fn its_ground_and_its_storms_are_today_s() {
    let mut apart = Apart::default();
    for line in answers("more") {
        let seed = line["seed"].as_u64().unwrap() as u32;
        let now = line["now"].as_f64().unwrap();
        let env = seeded_planet(seed);
        let mut look = |name: &str, ours: &dyn Tell| ours.tell(&mut apart, seed, name, &line[name]);
        let w = weather_at(&env, seed, now, None);
        let kind: WeatherKind = of(&line["forced"]["kind"]);
        look("weather", &w);
        look("falls", &rain_rate(w.rain, w.snow, w.lightning, w.power));
        look("sunlight", &sunlight_on(&env, &w, sky_clock(&env, seed, now).sun.altitude));
        look("pace", &[system_ms(&env), spell_ms(&env)]);
        look("ground", &ground_wetness(&env, seed, now, None));
        look("soaked", &ground_wetness(&env, seed, now, Some(kind)));
        look("gusts", &[0.22, 0.5, 0.8].map(|i| gust_factor(seed, now, i)));
        look("swing", &gust_intensity(w.wind, w.power));
        look("squalls", &squalls_between(seed, now, now + 90_000.0));
        look("flashes", &storm_flashes(seed, now, now + 40_000.0, 0.2 + 0.1 * f64::from(seed % 9), w.power));
        let rate = 0.055 * flash_pace(w.power);
        let far = Storm { seed, salt: 500, strength: 0.6, direction: f64::from(seed % 6), middle: 15.5, spread: 5.5, rate, strikes: 0.0 };
        look("far", &flashes_of(&far, now, now + 60_000.0));
        look("lightning", &[0.0, 20.0, 40.0].map(|k| lightning_at(seed, now + k * 100.0, 0.9, w.power)));
        look("next", &next_lightning(seed, now, 0.5, w.power));
        weather_at(&env, seed, now, Some(kind)).tell(&mut apart, seed, "forced", &line["forced"]["weather"]);
    }
    apart.none();
}

#[test]
fn earth_is_today_s() {
    let mut apart = Apart::default();
    let line = &answers("earth")[0];
    // (Today's tells a real moon's ground twice.)
    let mut bodies = line["bodies"].clone();
    for world in bodies.as_array_mut().unwrap().iter_mut().filter_map(|b| b["world"].as_object_mut()) {
        world.remove("surface");
    }
    let env = earth_environment();
    let system = star_system(&env, 0);
    let map = system_bodies(&system, &env, 0);
    env.tell(&mut apart, 0, "env", &line["env"]);
    system.tell(&mut apart, 0, "system", &line["system"]);
    map.bodies.tell(&mut apart, 0, "bodies", &bodies);
    // (Kept whole as the Rust's own, while keeping: its copy above is not the line.)
    if !today::differs(&bodies, &map.bodies, today::LAST_PLACES).is_empty() {
        common::found(&line["bodies"], &map.bodies);
    }
    variant_of(&env, 0).tell(&mut apart, 0, "biome", &line["biome"]);
    for moment in line["moments"].as_array().unwrap() {
        let now = moment["now"].as_f64().unwrap();
        let mut look = |name: &str, ours: &dyn Tell| ours.tell(&mut apart, 0, name, &moment[name]);
        look("clock", &sky_clock(&env, 0, now));
        look("stars", &system_sky(&system, &env, 0, now));
        look("places", &placed(&map, now));
        look("sky", &map.bodies.iter().map(|b| (&b.id, sky_of(&map, &b.id, now))).collect::<Vec<_>>());
        look("horizon", &next_horizon(&map, "moon", now));
        look("weather", &weather_at(&env, 0, now, None));
    }
    apart.none();
}
