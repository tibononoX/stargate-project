//! A seed's orbits are our own since 2026-12-22 (docs/planet-plan/03-orbits.md): what must hold of them, as no answer of today's has them.
#![allow(clippy::expect_used, clippy::unwrap_used)]

use rules::bodies::{Role, SystemBodies, system_bodies};
use rules::environment::seeded_planet;
use rules::calendar::{Year, year_of};
use rules::moons::{AU_KM, EARTH_SUNS, HILL_SHARE, hill_radius, roche_km};
use rules::orbits::{Lie, ahead_of_even, around_both_oval, orbits_of};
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
            // (The gate's world, or its giant, where the gate's clock has it at Kepler's pace.)
            let gate = map.gate();
            let home = map.parent(gate).filter(|p| p.role == Role::Planet).unwrap_or(gate);
            let at = map.place(home, now);
            let o = home.orbit.as_ref().unwrap();
            let even = motion.gate_at(now);
            let want = (even + ahead_of_even(even - o.p[1].atan2(o.p[0]), o.e)).rem_euclid(TURN);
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

#[test]
fn kepler_s_equation_holds() {
    for e in [0.0, 0.0167, 0.1, 0.3, 0.6, 0.9] {
        for k in -50..=50 {
            let mean = f64::from(k) * 0.0631;
            let ahead = ahead_of_even(mean, e);
            if e == 0.0 {
                assert_eq!(ahead, 0.0);
                continue;
            }
            // (Back from where it is to its even pace: E - e sin E.)
            let true_anomaly = mean + ahead;
            let big = 2.0 * (((1.0 - e) / (1.0 + e)).sqrt() * (true_anomaly / 2.0).tan()).atan();
            let back = big - e * big.sin();
            let off = (back - mean).rem_euclid(TURN);
            assert!(off.min(TURN - off) < 1e-11, "e {e}, mean {mean}: back at {back}");
        }
    }
    // (Quicker near its sun: as many times as the square of how much nearer, the same area swept each moment.)
    let e = 0.3;
    let pace = |m: f64| (ahead_of_even(m + 1e-6, e) - ahead_of_even(m - 1e-6, e)) / 2e-6 + 1.0;
    let ratio = pace(0.0) / pace(std::f64::consts::PI - 1e-3);
    assert!((ratio - ((1.0 + e) / (1.0 - e)).powi(2)).abs() < 1e-3, "{ratio}");
}

#[test]
fn the_calendar_s_sun_is_the_sky_s() {
    let mut told = 0;
    for seed in (0..SEEDS).step_by(29) {
        let env = seeded_planet(seed);
        let map = system_bodies(&star_system(&env, seed), &env, seed);
        let gate = map.gate();
        let home = map.parent(gate).filter(|p| p.role == Role::Planet).unwrap_or(gate);
        let o = home.orbit.as_ref().unwrap();
        let year = Year { round: map.round_of(gate), ..year_of(&env, seed) };
        if env.day.locked.is_some() && map.system.giant.is_none() {
            assert_eq!(o.e, 0.0, "seed {seed}: a world locked to its sun goes round on a circle");
        }
        if year.tilt < 1.0 || o.e < 0.02 {
            continue;
        }
        let (mut worst, mut even_worst) = (0f64, 0f64);
        let even = Year { round: (0.0, 0.0), ..year };
        for k in 0..400 {
            let now = f64::from(k) / 400.0 * year.hours * 3.6e6 + 1.765e12;
            // (Its sun's height over its equator as its sky has it, and as its calendar tells: sin δ = sin ε sin λ.)
            let sun = scale3(unit3(o.place(now)), -1.0);
            let seen = dot3(sun, gate.axis).asin();
            let told_by = |y: &Year| ((y.tilt.to_radians()).sin() * (TURN * y.phase(now)).sin()).asin();
            worst = worst.max((told_by(&year) - seen).abs());
            even_worst = even_worst.max((told_by(&even) - seen).abs());
        }
        assert!(worst < 1e-6, "seed {seed}: its calendar's sun {worst} rad off its sky's");
        assert!(even_worst > 1e-4, "seed {seed}: an even calendar as near, {even_worst}");
        told += 1;
    }
    println!("{told} calendars held to their sun");
    assert!(told > 30);
}

/// The gate's sky as its card tells it (`GateSky`: heights, from the sun) is the scene's (`heavens`): its sun and planets where their orbits have them.
#[test]
fn the_gate_s_card_is_the_scene_s_sky() {
    use rules::bodies::sky_of;
    use rules::heavens::{Heavens, Seat, SkySystem};
    let (mut told, mut worst) = (0, 0f64);
    for seed in (0..SEEDS).step_by(97) {
        let env = seeded_planet(seed);
        let map = system_bodies(&star_system(&env, seed), &env, seed);
        let Some(scene) = SkySystem::of(map.clone(), Seat::Gate) else { continue };
        for now in [1.765e12, 1.7651e12 + 3.3e8, 1.77e12] {
            let mut out = Heavens::default();
            scene.at(now, env.day.latitude, 0.0, 0.0, &mut out);
            let height = |v: [f64; 3]| (v[1] / (v[0] * v[0] + v[1] * v[1] + v[2] * v[2]).sqrt()).asin().to_degrees();
            let apart = |a: [f64; 3], b: [f64; 3]| (dot3(unit3(a), unit3(b))).clamp(-1.0, 1.0).acos().to_degrees();
            let sun = sky_of(&map, &map.system.star.id, now).unwrap();
            assert!((sun.altitude - height(out.sun)).abs() < 1e-6, "seed {seed}: its sun at {} on its card, {} in its sky", sun.altitude, height(out.sun));
            for p in &out.planets {
                let id = &map.bodies[p.body].id;
                let card = sky_of(&map, id, now).unwrap();
                let off = (card.altitude - height(p.way)).abs().max((card.from_sun - apart(p.way, out.sun)).abs());
                worst = worst.max(off);
                assert!(off < 1e-6, "seed {seed}: {id} on its card {} high, {} from the sun; in its sky {}, {}", card.altitude, card.from_sun, height(p.way), apart(p.way, out.sun));
                told += 1;
            }
        }
    }
    println!("{told} planets told as the sky shows them, at most {worst:.1e}° apart");
    assert!(told > 100);
}

/// The owner, 2026-12-25: "the planets drawn in the sky should be their real size based on orbits". A giant is as wide in the sky of the gate's world as its radius over
/// how far that world goes round it, by Kepler's third law in the days it takes; outside what would tear it apart, the giant's rings, and within its hold.
#[test]
fn a_giant_is_as_wide_in_its_moon_s_sky_as_its_orbit_has_it() {
    let (mut wide, mut out_of_hold) = (Vec::new(), Vec::new());
    for seed in 0..SEEDS {
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        let Some(giant) = &system.giant else { continue };
        let map = system_bodies(&system, &env, seed);
        let (gate, host) = (map.gate(), map.parent(map.gate()).unwrap());
        let (world, o) = (host.world().unwrap(), gate.orbit.as_ref().unwrap());
        let km = o.distance * AU_KM;
        let days = system.planet.day_hours / 24.0;
        assert!((o.days / days - 1.0).abs() < 0.01, "seed {seed}: round in {} days, Kepler's {days}", o.days);
        let seen = (world.radius_km / km).asin();
        assert!((rules::giant::giant_angular_radius(giant) / seen - 1.0).abs() < 0.01, "seed {seed}: {} px drawn", giant.size);
        assert!(km > 1.15 * roche_km(world.radius_km, world.density, 3.0), "seed {seed}: torn apart, {km} km off");
        assert!(world.rings.as_ref().is_none_or(|r| km > r.outer * world.radius_km), "seed {seed}: in its rings");
        // (The stars it goes round, by its year.)
        let its = host.orbit.as_ref().unwrap();
        let stars = its.distance.powi(3) / (system.orbit.period_days / 365.25).powi(2);
        let hold = HILL_SHARE * hill_radius(its.distance * AU_KM, world.mass * EARTH_SUNS, stars);
        // (A giant so near its star that it holds nothing: its moon as near as one may go, three of its radii.)
        if km > hold {
            assert!(km < 3.001 * world.radius_km, "seed {seed}: {km} km off, held within {hold}");
            out_of_hold.push(seed);
        }
        if [114, 11].contains(&seed) {
            println!("world {seed}: {:.1} degrees wide, {km:.0} km off, round in {days:.2} days", 2.0 * seen.to_degrees());
        }
        wide.push(2.0 * seen.to_degrees());
    }
    wide.sort_by(f64::total_cmp);
    let at = |s: f64| wide[(s * (wide.len() - 1) as f64) as usize];
    println!("{} giants, {:.1} to {:.1} degrees wide, a middle one {:.1}, one in ten over {:.1}", wide.len(), at(0.0), at(1.0), at(0.5), at(0.9));
    println!("out of their hold: {} {:?}", out_of_hold.len(), &out_of_hold[..out_of_hold.len().min(12)]);
    assert!(out_of_hold.len() * 10 < wide.len(), "{} moons their giant cannot keep", out_of_hold.len());
}
