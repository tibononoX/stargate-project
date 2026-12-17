//! What a seed is, against today's (tools/today/answers/facts.ts).
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

use common::{Apart, answers};
use rules::bodies::{GateSky, SystemBodies, SystemBody, next_eclipse, system_bodies};
use rules::calendar::{season_at, seasonal_temperature, sun_declination, tidal_heat, year_of, year_phase};
use rules::environment::{Environment, seeded_planet, sky_clock, surface_temperature};
use rules::geology::globe_land;
use rules::history::{raisers_in, raisers_of};
use rules::system::{StarSystem, TidalLock, hold_radius, space_weather, star_system, tidal_lock};
use serde::Serialize;
use today::{LAST_PLACES, Value, Within};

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
        let bodies = system_bodies(&system, &env, seed);
        let mut look = |name: &str, ours: &dyn erased::Tell| ours.tell(&mut apart, seed, name, &line[name]);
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
        let bodies = system_bodies(&system, &env, seed);
        for moment in line["moments"].as_array().unwrap() {
            let now = moment["now"].as_f64().unwrap();
            let mut look = |name: &str, ours: &dyn erased::Tell| ours.tell(&mut apart, seed, name, &moment[name]);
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

/// Anything that can be told, by one name.
mod erased {
    use super::{Apart, LAST_PLACES, Serialize, Value};

    pub trait Tell {
        fn tell(&self, apart: &mut Apart, seed: u32, name: &str, today: &Value);
    }
    impl<T: Serialize> Tell for T {
        fn tell(&self, apart: &mut Apart, seed: u32, name: &str, today: &Value) {
            apart.look(seed, name, today, self, LAST_PLACES);
        }
    }
}
