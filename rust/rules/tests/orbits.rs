//! A seed's orbits are our own since 2026-12-22 (docs/planet-plan/03-orbits.md): what must hold of them, as no answer of today's has them.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use rules::bodies::{Role, SystemBodies, system_bodies};
use rules::environment::seeded_planet;
use rules::orbits::{Lie, around_both_oval, orbits_of};
use rules::sky::system_motion;
use rules::solar::earth_environment;
use rules::system::{StarSystem, star_system};
use rules::vec3::{dot3, length3, orbit_at, scale3, unit3};

const SEEDS: u32 = 4000;
const TURN: f64 = std::f64::consts::TAU;

fn of(seed: u32) -> (StarSystem, rules::orbits::Orbits) {
    let env = seeded_planet(seed);
    let system = star_system(&env, seed);
    let orbits = orbits_of(&system, &system_motion(&system, &env, seed), seed);
    (system, orbits)
}
fn median(mut v: Vec<f64>) -> f64 {
    v.sort_by(f64::total_cmp);
    v[v.len() / 2]
}

#[test]
fn their_shapes_follow_the_rule() {
    let mut by_count: Vec<Vec<f64>> = vec![Vec::new(); 16];
    let (mut tilts, mut tilted, mut many) = (Vec::new(), 0, 0);
    for seed in 0..SEEDS {
        let (system, orbits) = of(seed);
        let n = system.planets.len();
        assert_eq!(orbits.planets.len(), n);
        for (k, (planet, lie)) in system.planets.iter().zip(&orbits.planets).enumerate() {
            by_count[n.min(15)].push(lie.e);
            // (In the gate's world's plane, its own the plane: the map's.)
            if planet.gate {
                assert!(lie.p[2].abs() < 1e-12 && lie.q[2].abs() < 1e-12, "seed {seed}: the gate's world's orbit off its plane");
            } else {
                tilts.push(lie.tilt());
            }
            assert!(lie.tilt() < 39.0, "seed {seed}: planet {k} tilted {}°", lie.tilt());
            assert!((dot3(lie.p, lie.q)).abs() < 1e-12 && (length3(lie.p) - 1.0).abs() < 1e-12 && (length3(lie.q) - 1.0).abs() < 1e-12);
        }
        // (Neighbours never cross: one's farthest well within the next one's nearest.)
        for (a, b) in system.planets.iter().zip(&orbits.planets).zip(system.planets.iter().zip(&orbits.planets).skip(1)) {
            let (out, back) = (a.0.distance * (1.0 + a.1.e), b.0.distance * (1.0 - b.1.e));
            assert!(out < back, "seed {seed}: {} reaches {out} AU, {} comes in to {back}", a.0.id, b.0.id);
        }
        if let (Some(pair), Some(first)) = (orbits.pair, system.planets.first()) {
            let share = system.stars[1].mass / (system.stars[0].mass + system.stars[1].mass);
            assert!(first.distance * (1.0 - orbits.planets[0].e) > around_both_oval(share, pair.e) * system.separation, "seed {seed}: torn from its pair");
            assert!(pair.e <= 0.6 && pair.tilt() < 30.0, "seed {seed}: its pair {} oval, {}° tilted", pair.e, pair.tilt());
        }
        if n >= 2 {
            many += 1;
            tilted += usize::from(orbits.planets.iter().any(|l| l.tilt() > 0.1));
        }
    }
    // (Limbach & Turner 2015: 0.584 n^-1.20, a little less where neighbours hold them in.)
    for (n, es) in by_count.iter().enumerate().filter(|(n, es)| *n >= 2 && es.len() >= 300) {
        let (ours, rule) = (median(es.clone()), 0.584 * (n as f64).powf(-1.2));
        println!("{n} planets ({} drawn): median e {ours:.4}, the rule's {rule:.4}", es.len());
        assert!(ours < 1.05 * rule && (rule > 0.12 || ours > 0.6 * rule), "{n} planets: median e {ours}, the rule's {rule}");
    }
    let tilt = median(tilts);
    println!("median tilt from the gate's world's plane {tilt:.2}°; {tilted} of {many} systems not flat");
    assert!((0.3..3.0).contains(&tilt) && tilted * 10 > many * 9);
}

/// Where each turns about its own middle over a round, evenly in angle, as it goes.
fn round_of(o: &rules::bodies::BodyOrbit, k: usize, steps: usize) -> [f64; 3] {
    orbit_at(o.distance, o.e, o.p, o.q, TURN * k as f64 / steps as f64)
}

#[test]
fn bodies_go_round_on_their_orbits() {
    for seed in (0..SEEDS).step_by(37) {
        let env = seeded_planet(seed);
        let map = system_bodies(&star_system(&env, seed), &env, seed);
        let motion = system_motion(&map.system, &env, seed);
        for now in [0.0, 3.1e9, 7.7e10] {
            let places = map.places(now);
            for (b, place) in map.bodies.iter().zip(&places) {
                let Some(o) = &b.orbit else { continue };
                let own = map.parent(b).map_or(*place, |p| rules::vec3::sub3(*place, map.place(p, now)));
                let on = o.place(now);
                assert!(length3(rules::vec3::sub3(own, on)) <= 1e-9 * o.distance.max(1e-6), "seed {seed}: {} off its way", b.id);
                assert!(dot3(unit3(own), unit3(rules::vec3::cross3(o.p, o.q))).abs() < 1e-9, "seed {seed}: {} off its plane", b.id);
            }
            // (The gate's world, or its giant, where the gate's clock has it: its sun and seasons as they were.)
            let gate = map.gate();
            let home = map.parent(gate).filter(|p| p.role == Role::Planet).unwrap_or(gate);
            let at = map.place(home, now);
            let want = motion.gate_at(now).rem_euclid(TURN);
            let got = at[1].atan2(at[0]).rem_euclid(TURN);
            let off = (got - want).abs().min(TURN - (got - want).abs());
            assert!(off < 1e-9, "seed {seed}: the gate's world {got} round, its clock {want}");
        }
    }
}

/// Its year's warmest light and its nearest: radians of its round from its solstice to its nearest point, found by walking round it.
fn walked(map: &SystemBodies, id: &str) -> Option<f64> {
    let body = map.by_id(id)?;
    let mut home = body;
    while let Some(p) = map.parent(home).filter(|p| p.role != Role::Star) {
        home = p;
    }
    let o = home.orbit.as_ref()?;
    let steps = 72_000;
    let sun_north = |k: usize| dot3(scale3(unit3(round_of(o, k, steps)), -1.0), body.axis);
    let solstice = (0..steps).max_by(|a, b| sun_north(*a).total_cmp(&sun_north(*b)))?;
    let nearest = (0..steps).min_by(|a, b| length3(round_of(o, *a, steps)).total_cmp(&length3(round_of(o, *b, steps))))?;
    Some((TURN * (nearest as f64 - solstice as f64) / steps as f64).rem_euclid(TURN))
}

#[test]
fn the_climate_reads_the_sky_s_year() {
    let mut told = 0;
    for seed in (0..SEEDS).step_by(53) {
        let env = seeded_planet(seed);
        let map = system_bodies(&star_system(&env, seed), &env, seed);
        let ids: Vec<String> = map.bodies.iter().filter(|b| b.role != Role::Star && b.world.is_some()).map(|b| b.id.clone()).collect();
        for id in ids {
            let body = map.by_id(&id).unwrap();
            let (e, nearest) = map.round_of(body);
            let mut home = body;
            while let Some(p) = map.parent(home).filter(|p| p.role != Role::Star) {
                home = p;
            }
            assert_eq!(e, home.orbit.as_ref().unwrap().e);
            // (Only where both are told: a pole leaning, a way oval.)
            let n = unit3(rules::vec3::cross3(home.orbit.as_ref().unwrap().p, home.orbit.as_ref().unwrap().q));
            if e < 0.01 || dot3(body.axis, n).abs() > 0.995 {
                continue;
            }
            let walked = walked(&map, &id).unwrap();
            let off = (walked - nearest).abs().min(TURN - (walked - nearest).abs());
            assert!(off < 0.01, "seed {seed}, {id}: nearest {nearest} from its solstice, walked {walked}");
            told += 1;
        }
    }
    println!("{told} worlds' nearest seasons walked");
    assert!(told > 50);
}

#[test]
fn the_earth_is_nearest_the_sun_in_its_northern_winter() {
    let env = earth_environment();
    let map = system_bodies(&star_system(&env, 0), &env, 0);
    let (e, nearest) = map.round_of(map.gate());
    // (Perihelion at Ls 283°, the northern summer's solstice at 90: 193° on.)
    println!("the Earth: e {e:.4}, nearest {:.2}° after its June solstice", nearest.to_degrees());
    assert!((e - 0.0167).abs() < 0.0005 && (nearest.to_degrees() - 193.0).abs() < 1.5);
    assert_eq!(map.gate().id, "earth");
}

#[test]
fn the_rule_s_draw_is_steady() {
    let flat: Lie = Lie::FLAT;
    assert_eq!(flat.tilt(), 0.0);
    for seed in [1, 42, 2026] {
        assert_eq!(of(seed).1, of(seed).1);
    }
}
