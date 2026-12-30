//! The light through airs, auroras, and the sky's bodies from any body of a system, against today's (tools/today/answers/skies.ts).
//! Its bodies laid as today's were, every orbit round and flat (`system_bodies_as_today`): the orbits' shapes are our own since 2026-12-22 (tests/orbits.rs).
#![allow(clippy::expect_used, clippy::unwrap_used)]

mod common;

use common::{Apart, Tell, answers};
use rules::bodies::system_bodies_as_today;
use rules::environment::{Environment, seeded_planet};
use rules::galaxy::{Galaxy, galaxy_sky};
use rules::heavens::{
    Cover, GiantRound, Heavens, MoonNow, Round, Seat, SkySystem, Veil, albedo_of, covered, gate_basis, hill_of, law_of, planet_albedo, planetshine, seen_middle, sun_on_moon,
};
use rules::light::air::{AirLayers, air_layers, air_mass_row, mist_at_eye, mist_of, mist_veil, sun_left, sun_on_land};
use rules::light::atmosphere::{night, night_glow, optics, overcast, sky_exposure, star_color, sun_above};
use rules::light::aurora::{aurora_at, aurora_light, aurora_on_land};
use rules::light::planet_air::{PlanetAir, Spread};
use rules::light::sky_light::{many_table, sky_light_at};
use rules::light::{V3, each};
use rules::system::{space_weather, star_system};
use rules::weather::{WeatherKind, weather_at};
use serde::de::DeserializeOwned;
use serde_json::{Value, json};
use today::{LAST_PLACES, Within};

fn of<T: DeserializeOwned>(v: &Value) -> T {
    serde_json::from_value(v.clone()).unwrap()
}
fn f(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}
/// Sums of some thousand steps, each a hair apart.
const MANY_STEPS: Within = Within { share: 1e-10, much: 1e-11 };

/// Whose an answer is told by its numbers: what each is worked out from is in it.
#[test]
fn light_through_an_air_is_today_s() {
    let mut apart = Apart::default();
    for line in answers("airs").iter().filter(|l| l["planet"].is_null()) {
        let seed = line["seed"].as_u64().unwrap() as u32;
        let env = seeded_planet(seed);
        let system = star_system(&env, seed);
        let body = &system.planet;
        let a = air_layers(&env, body.scale_height * 1000.0, body.radius_km * 1000.0);
        told(&mut apart, seed, line, &env, &a);
        let (high, sun) = (f(&line["high"]), f(&line["sun"]));
        apart.look(seed, "land", &line["land"], &sun_on_land(&a, high, sun, true), LAST_PLACES);
        let now = [1_765_000_000_000.0, 1_765_321_987_654.0, 1_801_234_567_890.0][seed as usize % 3];
        let mist = [WeatherKind::Fog, WeatherKind::Dust, WeatherKind::Rain, WeatherKind::Clear].map(|k| {
            let w = weather_at(&env, seed, now, Some(k));
            let m = mist_of(w.fog, w.dust);
            let eye = mist_at_eye(m, 120.0);
            let (direct, ambient) = mist_veil(eye, 0.6, [1.0, 0.8, 0.5], [0.1, 0.2, 0.3]);
            json!([m, eye, { "direct": direct, "ambient": ambient }])
        });
        apart.look(seed, "mist", &line["mist"], &mist, LAST_PLACES);
        if !line["many"].is_null() {
            let many = many_table(&a);
            apart.look(seed, "many", &line["many"], &[0.1, 0.4].map(|h| many.at(h * a.top, 0.3)), MANY_STEPS);
            apart.look(seed, "sky", &line["sky"], &[[0.0, 0.5], [0.2 * a.top, -0.05], [0.0, 1.0]].map(|[h, s]| sky_light_at(&a, h, s, &many)), MANY_STEPS);
        }
        let activity = f(&line["activity"]);
        apart.look(seed, "weather", &line["weather"], &space_weather(&system, seed, now), LAST_PLACES);
        let aurora = aurora_at(&env, seed, body, system.giant.is_some(), now, activity);
        apart.look(seed, "aurora", &line["aurora"], &aurora, LAST_PLACES);
        if let Some(aurora) = aurora {
            apart.look(seed, "on land", &line["onLand"], &aurora_on_land(&aurora, [0.0, 1.0, 0.0], of(&line["pole"]), [0.6, -0.8, 0.0], body.radius_km), MANY_STEPS);
        }
    }
    apart.none();
}
fn told(apart: &mut Apart, seed: u32, line: &Value, env: &Environment, a: &AirLayers) {
    let o = optics(&env.atmosphere);
    let ours = json!({
        "rayleigh": o.rayleigh, "absorb": o.absorb, "dust": o.dust, "haze": o.haze, "extinction": o.extinction, "pressure": o.pressure, "maxPath": o.max_path, "thick": o.thick, "ozone": o.ozone,
    });
    apart.look(seed, "optics", &line["optics"], &ours, LAST_PLACES);
    star_color(env.star.temperature).tell(apart, seed, "star", &line["star"]);
    apart.look(seed, "glow", &line["glow"], &night_glow(&env.atmosphere), LAST_PLACES);
    apart.look(seed, "exposure", &line["exposure"], &sky_exposure(env), LAST_PLACES);
    apart.look(seed, "above", &line["above"], &[-20.0, -7.0, -0.4, 0.1, 5.0, 40.0, 88.0].map(|h| sun_above(env, h)), LAST_PLACES);
    apart.look(seed, "night", &line["night"], &night(env, 3.0, 0.3), LAST_PLACES);
    apart.look(seed, "overcast", &line["overcast"], &overcast(&env.atmosphere), LAST_PLACES);
    apart.look(seed, "layers", &line["layers"], a, LAST_PLACES);
    apart.look(seed, "left", &line["left"], &sun_left(a, f(&line["high"]), f(&line["sun"])), LAST_PLACES);
    let row: Vec<f32> = air_mass_row(a, 37).step_by(15).flat_map(|v| [v.x, v.y, v.z, v.w]).collect();
    apart.look(seed, "row", &line["row"], &row, LAST_PLACES);
    let seen: Option<PlanetAir> = of(&line["seen"]);
    let ground = [0.1, 0.2, 0.3];
    apart.look(
        seed,
        "spread",
        &line["spread"],
        &[0.0, 1.0, 2.6].map(|alpha| [(seen.as_ref(), false), (None, false), (None, true)].map(|(air, lambert)| Spread::of(air, lambert, alpha).over(air, lambert, ground))),
        LAST_PLACES,
    );
    apart.look(seed, "albedo", &line["albedo"], &planet_albedo(&Veil { air: *a, clouds: env.atmosphere.clouds, cloud_depth: 3.7 }, 0.5, 0.1, ground), LAST_PLACES);
    if let Some(light) = line["aurora"].get("light") {
        apart.look(seed, "aurora's light", light, &aurora_light(env), LAST_PLACES);
    }
}

/// As today's `Heavens` has them: each body by its name.
fn as_today(s: &SkySystem, h: &Heavens) -> Value {
    let id = |body: usize| &s.map.bodies[body].id;
    let moon = |m: &MoonNow| {
        let mut v = json!({ "id": id(m.body), "axis": m.axis, "at": m.at, "radius": m.radius, "mass": m.mass, "albedo": albedo_of(m.surface), "law": law_of(m.surface), "surface": m.surface });
        if m.of == Round::Home {
            (v["elongation"], v["tint"]) = (json!(m.elongation), json!(m.tint));
        }
        v
    };
    let moons = |of: Round| h.moons_of(of).map(moon).collect::<Vec<_>>();
    let suns: Vec<Value> = h
        .suns
        .iter()
        .map(|s| {
            json!({ "id": id(s.body), "way": s.way, "radius": s.radius, "share": s.share, "temperature": s.temperature, "behind": s.behind, "hidden": s.hidden, "hides": s.hides, "far": s.far, "mass": s.mass })
        })
        .collect();
    let planets: Vec<Value> = h
        .planets
        .iter()
        .enumerate()
        .map(|(k, p)| {
            json!({ "id": id(p.body), "index": p.index, "way": p.way, "far": p.far, "radius": p.radius, "sun": p.sun, "light": p.light, "before": p.before, "axis": p.axis, "meridian": p.meridian,
                    "mass": p.mass, "sphere": p.sphere, "moons": moons(Round::Planet(k)) })
        })
        .collect();
    let giant = h.giant.zip(s.giant.as_ref()).map(|(g, GiantRound { body, radius, face, mass, sphere, .. })| {
        json!({ "at": g.at, "axis": g.axis, "meridian": g.meridian, "radius": radius, "face": face, "mass": mass, "sphere": sphere, "id": id(*body), "moons": moons(Round::Giant) })
    });
    json!({ "axes": h.axes, "sun": h.sun, "sunRadius": h.sun_radius, "sunFar": h.sun_far, "sunMass": h.sun_mass, "sunId": s.map.system.star.id, "home": { "id": id(s.me), "mass": s.mass, "sphere": s.sphere },
            "moons": moons(Round::Home), "suns": suns, "giant": giant, "planets": planets, "hour": h.hour, "phase": h.phase })
}

#[test]
fn the_sky_s_bodies_are_where_today_s_are() {
    // (A near moon's place is the difference of two far ones': some 4 figures fewer.)
    const NEAR: Within = Within { share: 1e-9, much: 1e-9 };
    let (mut apart, mut many, mut kept) = (Apart::default(), 0, Heavens::default());
    for line in answers("heavens") {
        let seed = line["seed"].as_u64().unwrap() as u32;
        let env = seeded_planet(seed);
        let map = system_bodies_as_today(&star_system(&env, seed), &env, seed);
        let from = &line["from"];
        let seat = from["moon"].as_str().map_or_else(|| from["index"].as_u64().map_or(Seat::Gate, |k| Seat::Planet(k as usize)), Seat::Moon);
        let s = SkySystem::of(map, seat).unwrap();
        s.at(f(&line["now"]), f(&line["latitude"]), f(&line["facing"]), f(&from["longitude"]), &mut kept);
        apart.look(seed, &format!("{seat:?}"), &line["heavens"], &as_today(&s, &kept), NEAR);
        many += 1;
    }
    println!("{many} skies");
    apart.none();
}

/// The way told of each body goes round where what it goes round is seen, from any world, and through where it is itself, now and later.
#[test]
fn a_way_goes_round_what_its_body_does() {
    use rules::vec3::{length3, sub3};
    let (now, mut many, mut worst) = (1.797e12, 0, 0.0_f64);
    for seed in [3000, 1, 7, 42, 114, 2024, 555] {
        let env = seeded_planet(seed);
        let map = rules::bodies::system_bodies(&star_system(&env, seed), &env, seed);
        for seat in [Seat::Gate, Seat::Planet(0), Seat::Planet(1)] {
            let Some(s) = SkySystem::of(map.clone(), seat) else { continue };
            let (mut h, mut later) = (Heavens::default(), Heavens::default());
            s.at(now, 40.0, 0.0, 0.0, &mut h);
            let mut seen = vec![(s.me, [0.0; 3]), (s.stars().0, h.sun.map(|c| c * h.sun_far))];
            seen.extend(h.planets.iter().map(|p| (p.body, p.way.map(|c| c * p.far))));
            seen.extend(h.giant.zip(s.giant.as_ref()).map(|(g, of)| (of.body, g.at)));
            seen.extend(h.moons.iter().map(|m| (m.body, m.at)));
            for (body, at) in &seen {
                let Some(way) = s.way_round(*body, *at, &h, now) else { continue };
                let Some(round) = map.parent(&map.bodies[*body]).and_then(|p| seen.iter().find(|(k, _)| map.bodies[*k].id == p.id)) else { continue };
                let off = length3(sub3(way.mid, round.1)) / way.long;
                worst = worst.max(off);
                many += 1;
            }
            // (Its own way, a few hours on: still through where it is, the land turned meanwhile.)
            s.at(now + 1.0e7, 40.0, 0.0, 0.0, &mut later);
            let (a, b) = (s.way_round(s.me, [0.0; 3], &h, now), s.way_round(s.me, [0.0; 3], &later, now + 1.0e7));
            assert_eq!(a.map(|w| w.long), b.map(|w| w.long));
        }
    }
    println!("{many} ways, the middle of one {worst:.1e} of its length off what it goes round at the most");
    assert!(many > 60 && worst < 1e-6, "{many} {worst}");
}
#[test]
fn what_hides_what_is_today_s() {
    let mut apart = Apart::default();
    for (k, line) in answers("discs").iter().enumerate() {
        let (a, b) = (f(&line["a"]), f(&line["b"]));
        let (sun, moon): (V3, V3) = (of(&line["sun"]), of(&line["moon"]));
        let covers: Vec<Cover> = line["covers"].as_array().unwrap().iter().map(|c| Cover { way: of(&c["way"]), radius: f(&c["radius"]) }).collect();
        let ours = json!({ "covered": covered(a, b, f(&line["apart"])), "middle": seen_middle(sun, 0.03, &covers), "on": sun_on_moon(moon, 1.7e6, sun, 0.0047, 6.4e6),
                           "shine": planetshine(moon, sun, 6.4e6), "hill": hill_of(1e9 * a, b, 300.0) });
        for name in ["covered", "middle", "on", "shine", "hill"] {
            apart.look(k as u32, name, &line[name], &ours[name], Within { share: 1e-9, much: 1e-12 });
        }
    }
    // The land's frame on its world is a frame: square, its north the pole's side.
    let [m, e, n] = gate_basis(40.0, 0.3);
    let d = |a: V3, b: V3| each(|k| a[k] * b[k]).iter().sum::<f64>();
    assert!(d(m, e).abs() < 1e-12 && d(m, n).abs() < 1e-12 && n[1] > 0.0);
    apart.none();
}

/// Where gates are, and three skies: their stars' cells and the Milky Way's, byte for byte.
#[test]
fn a_system_s_night_is_today_s() {
    let galaxy = Galaxy::new();
    let mut apart = Apart::default();
    for line in answers("nights") {
        let seed = line["seed"].as_u64().unwrap() as u32;
        let place = galaxy.place_of_seed(seed);
        apart.look(seed, "place", &line["place"], &place, Within { share: 1e-8, much: 1e-3 });
        if line["turn"].is_null() {
            continue;
        }
        let from = std::time::Instant::now();
        let sky = galaxy_sky(&galaxy, seed).unwrap();
        println!("{seed}: {:.0} ms", from.elapsed().as_secs_f64() * 1000.0);
        apart.look(seed, "turn", &line["turn"], &sky.turn, LAST_PLACES);
        apart.look(seed, "galaxies", &line["galaxies"], &sky.galaxies, Within { share: 1e-8, much: 1e-9 });
    }
    apart.none();
}

/// Where there is no mist there is none at any height, under the gate's ground too (no number at all there once, and the land's light with it);
/// where there is some, the thicker the lower.
#[test]
fn no_mist_is_none_at_any_height() {
    for y in [-1802.0, -52.0, 0.0, 98.0, 5000.0] {
        assert_eq!(rules::light::air::mist_at_eye([0.0; 4], y), [0.0; 4], "{y} m over the gate's ground");
        let light = rules::light::air::mist_veil(rules::light::air::mist_at_eye([0.0; 4], y), 0.7, [3.0, 0.6, 0.1], [0.2, 0.1, 0.0]);
        assert_eq!(light, ([3.0, 0.6, 0.1], [0.2, 0.1, 0.0]));
    }
    let [low, high] = [-100.0, 100.0].map(|y| rules::light::air::mist_at_eye([1e-4, 200.0, 0.0, 0.0], y));
    assert!(low[0] > 1e-4 && high[0] < 1e-4 && low[2] == 0.0 && high[2] == 0.0, "{low:?} {high:?}");
}
