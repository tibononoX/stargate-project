//! The gates' engine, against today's: three trips (tools/today/answers/dial.ts), and four gates driven at random (more.ts).
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

use std::collections::BTreeMap;

use common::{Apart, Tell, answers};
use rules::address::{DialMode, PlanetInfo, check_address, route_kind};
use rules::gate::{CueName, GateEvent, GateWorld, StepContext, next_wake_at, step};
use rules::timings::TIMINGS;
use serde::Deserialize;
use today::Value;

/// Each line's step made from the world the line before left, ours.
struct Played {
    world: GateWorld,
    planets: BTreeMap<u32, PlanetInfo>,
    /// Cues that today's answers leave out.
    left_out: fn(u32, CueName) -> bool,
}
impl Played {
    fn line(&mut self, k: u32, line: &Value, apart: &mut Apart) {
        let now = line["now"].as_f64().unwrap();
        let event = GateEvent::deserialize(&line["event"]).unwrap();
        let hidden = |address: &str, _: u32| self.planets.values().find(|p| p.hidden && p.address == address).map(|p| p.id);
        let mut r = step(&self.world, &event, &StepContext { now, planets: &self.planets, timings: &TIMINGS, find_hidden: Some(&hidden) });
        r.cues.retain(|c| !(self.left_out)(c.planet_id, c.name));
        let mut look = |name: &str, ours: &dyn Tell| ours.tell(apart, k, name, &line[name]);
        look("cues", &r.cues);
        look("changed", &r.changed);
        look("outcome", &r.outcome);
        look("world", &r.world);
        // (What is due has been played.)
        assert!(next_wake_at(&r.world).is_none_or(|at| at > now));
        self.world = r.world;
    }
}

#[test]
fn the_trips_are_today_s() {
    let gates: BTreeMap<u64, Value> = answers("facts").iter().map(|l| (l["seed"].as_u64().unwrap(), l["gate"].clone())).collect();
    let planet = |id: u32, seed: u64| PlanetInfo {
        id,
        address: gates[&seed]["address"].as_str().unwrap().into(),
        poo: gates[&seed]["poo"].as_u64().unwrap() as u32,
        dial_mode: DialMode::Dhd,
        has_iris: false,
        hidden: false,
        leads_nowhere: false,
    };
    let mut trips = [(3000, 114), (41, 6), (86, 86)].into_iter();
    let mut apart = Apart::default();
    let mut played: Option<Played> = None;
    let mut last = f64::INFINITY;
    for (k, line) in answers("gate").iter().enumerate() {
        let now = line["now"].as_f64().unwrap();
        if now < last {
            let (from, to) = trips.next().unwrap();
            let planets = BTreeMap::from([(1, planet(1, from)), (2, planet(2, to))]);
            // (dial.ts names its ways to dial in capitals, so that the engine takes the first gate's for neither: it says nothing as its chevrons light.)
            played = Some(Played { world: GateWorld::default(), planets, left_out: |id, name| id == 1 && name == CueName::DhdChev });
        }
        last = now;
        played.as_mut().unwrap().line(k as u32, line, &mut apart);
    }
    assert!(trips.next().is_none());
    apart.none();
}

#[test]
fn gates_at_random_are_today_s() {
    let lines = answers("dials");
    let planets: Vec<PlanetInfo> = Vec::deserialize(&lines[0]["planets"]).unwrap();
    let mut apart = Apart::default();
    let routes: Vec<_> = planets.iter().flat_map(|a| planets.iter().map(|b| route_kind(a, b))).collect();
    routes.tell(&mut apart, 0, "routes", &lines[0]["routes"]);
    let checked: Vec<_> = ["aBcDeF", "aBcDe", "aacDeF", "ABcDeF", "?BcDeF"].iter().flat_map(|a| [1, 2, 3, 99].map(|poo| check_address(a, poo, false))).collect();
    checked.tell(&mut apart, 0, "checked", &lines[0]["checked"]);
    let mut played = Played { world: GateWorld::default(), planets: planets.into_iter().map(|p| (p.id, p)).collect(), left_out: |_, _| false };
    for (k, line) in lines.iter().enumerate().skip(1) {
        played.line(k as u32, line, &mut apart);
    }
    apart.none();
}
