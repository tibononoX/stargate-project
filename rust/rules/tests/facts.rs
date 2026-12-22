//! What a seed is, against today's (tools/today/answers/facts.ts).
//! Its bodies laid as today's were, every orbit round and flat (`system_bodies_as_today`): the orbits' shapes are our own since 2026-12-22 (tests/orbits.rs).
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

use common::{Apart, Tell, answers};
use rules::address::seeded_address;
use rules::bodies::{GateSky, SystemBodies, SystemBody, next_eclipse, system_bodies_as_today};
use rules::calendar::{season_at, seasonal_temperature, sun_declination, tidal_heat, year_of, year_phase};
use rules::environment::{Environment, seeded_planet, sky_clock, surface_temperature};
use rules::geology::globe_land;
use rules::history::{raisers_in, raisers_of};
use rules::system::{StarSystem, TidalLock, hold_radius, space_weather, star_system, tidal_lock};
use rules::weather::{Skies, climate, gust_factor, local_temperature, storm_power, weather_at, wind_at};
use serde::Serialize;
use today::{Value, Within};

#[derive(Serialize)]
#[serde(rename_all = "camelCase")]
struct Told<'a> {
    system: &'a StarSystem,
    env: &'a Environment,
    seed: u32,
    bodies: &'a [SystemBody],
    by_id: Vec<(&'a str, &'a SystemBody)>,
    gate: &'a SystemBody,
}
fn told(map: &SystemBodies) -> Told<'_> {
    let by_id = map.bodies.iter().map(|b| (b.id.as_str(), b)).collect();
    Told { system: &map.system, env: &map.env, seed: map.seed, bodies: &map.bodies, by_id, gate: map.gate() }
}
#[derive(Serialize)]
struct Tides {
    lock: TidalLock,
    heat: f64,
    hold: f64,
}

fn seed_of(line: &Value) -> u32 {
    line["seed"].as_u64().unwrap() as u32
}

#[test]
fn a_seeds_facts_are_today_s() {
    let mut apart = Apart::default();
    for line in answers("facts") {
        let seed = seed_of(&line);
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        let bodies = system_bodies_as_today(&system, &env, seed);
        let mut look = |name: &str, ours: &dyn Tell| ours.tell(&mut apart, seed, name, &line[name]);
        look("env", &env);
        look("system", &system);
        look("land", &globe_land(&env, seed, &system.planet, system.star.age, None));
        look("raisers", &raisers_of(&env, seed));
        look("tides", &Tides { lock: tidal_lock(&env, seed), heat: tidal_heat(&env, seed), hold: hold_radius(&env, seed) });
        look("year", &year_of(&env, seed));
        look("warmth", &surface_temperature(&env));
        look("bodies", &told(&bodies));
        assert_eq!(raisers_of(&env, seed), raisers_in(&bodies));
    }
    apart.none();
}

/// How far from the sun a body stands is an arc whose cosine is near 1: what a last place moves there grows as it nears (0.19 degrees at seed 419).
const NEAR_THE_SUN: Within = Within { share: 1e-11, much: 1e-10 };

#[test]
fn its_sky_is_today_s() {
    let mut apart = Apart::default();
    for line in answers("facts") {
        let seed = seed_of(&line);
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        let bodies = system_bodies_as_today(&system, &env, seed);
        for moment in line["moments"].as_array().unwrap() {
            let now = moment["now"].as_f64().unwrap();
            let mut look = |name: &str, ours: &dyn Tell| ours.tell(&mut apart, seed, name, &moment[name]);
            let phase = year_phase(&env, seed, now);
            look("clock", &sky_clock(&env, seed, now));
            look("phase", &phase);
            look("season", &season_at(&env, seed, phase));
            look("declination", &sun_declination(&env, seed, now));
            look("mean", &seasonal_temperature(&env, seed, Some(now)));
            look("space", &space_weather(&system, seed, now));
            look("eclipse", &next_eclipse(&bodies, now, 6));
            let sky = GateSky::of(&bodies, now);
            let places: Vec<_> = bodies.bodies.iter().map(|b| (&b.id, sky.place(&b.id))).collect();
            apart.look(seed, "sky", &moment["sky"], &places, NEAR_THE_SUN);
        }
    }
    apart.none();
}

#[test]
fn its_weather_is_today_s() {
    let mut apart = Apart::default();
    for line in answers("facts") {
        let seed = seed_of(&line);
        let env = seeded_planet(seed);
        climate(&env, Some(seed), None).tell(&mut apart, seed, "climate", &line["climate"]);
        storm_power(&env, seed).tell(&mut apart, seed, "storms", &line["storms"]);
        let skies = Skies::of(&env, seed, star_system(&env, seed).planet.gravity);
        for moment in line["moments"].as_array().unwrap() {
            let now = moment["now"].as_f64().unwrap();
            let mut look = |name: &str, ours: &dyn Tell| ours.tell(&mut apart, seed, name, &moment[name]);
            let weather = skies.at(now);
            assert_eq!(weather, weather_at(&env, seed, now, None));
            look("weather", &weather);
            look("warmth", &local_temperature(&env, seed, now, None));
            look("wind", &wind_at(&env, seed, now, &weather));
            look("gust", &gust_factor(seed, now, 0.4));
        }
    }
    apart.none();
}

#[test]
fn its_address_is_today_s() {
    // (None of these seeds is a world of the show's: those have addresses of their own, told by tables that stay in today's game.)
    for line in answers("facts") {
        let (address, poo) = seeded_address(seed_of(&line), |_| false).unwrap();
        assert!(line["gate"]["address"] == *address && line["gate"]["poo"] == poo, "{}", line["seed"]);
    }
}
