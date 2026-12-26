//! A world's sky and light into the shaders' numbers, against what today's game gave the card (rust/worlds/<view>/frame.json, tools/today/writeOut.mjs).
#![allow(clippy::unwrap_used)]

#[path = "common/frame.rs"]
mod frame;

use std::collections::BTreeMap;
use std::path::{Path, PathBuf};

use base::bytemuck::Zeroable;
use base::jobs::Pool;
use base::num::V4;
use frame::{MINE, lit_as_today_s, places, told, world};
use rules::environment::time_at;
use rules::galaxy::{Galaxy, GalaxySky, galaxy_sky};
use rules::light::V3;
use rules::light::air::air_mass_table;
use rules::light::sky_light::SkyLight;
use rules::weather::WeatherKind;
use serde_json::Value;
use world::given::Frame;
use world::sky::given::{Seen, give_first_crowns, give_galaxy, give_light, planet_airs};
use world::sky::{Eye, Hour, Sky};
use world::worlds::{Placed, Which};

fn views() -> Option<PathBuf> {
    let at = std::env::var_os("STARGATE_WORLDS").map_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("../worlds"), PathBuf::from);
    at.join("1km/frame.json").exists().then_some(at)
}
/// A uniform's numbers, as the first draw that had it was given them; how many each one is.
fn given(view: &Value, name: &str) -> (Vec<f64>, usize) {
    let first = view["draws"].as_array().unwrap().iter().find_map(|d| d["uniforms"].get(name));
    first.map_or((Vec::new(), 1), |u| {
        let v: Vec<f64> = u["v"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap_or(0.0)).collect();
        let each = v.len() / u["size"].as_u64().unwrap().max(1) as usize;
        // (A matrix's columns.)
        (
            v,
            match each {
                9 => 3,
                16 => 4,
                n => n,
            },
        )
    })
}
/// A picture's numbers as they were read back from the card.
fn picture(folder: &Path, view: &Value, name: &str) -> Option<Vec<u8>> {
    let tex = view["draws"].as_array().unwrap().iter().find_map(|d| d["textures"].get(name))?["tex"].to_string();
    std::fs::read(folder.join(view["textures"][&tex]["files"][0].as_str()?)).ok()
}
fn floats(bytes: &[u8]) -> Vec<f64> {
    bytes.chunks_exact(4).map(|b| f64::from(f32::from_le_bytes(b.try_into().unwrap()))).collect()
}
fn asked<'a>(url: &'a str, name: &str) -> Option<&'a str> {
    url.split(['?', '&']).find_map(|p| p.strip_prefix(name)?.strip_prefix('='))
}

/// A share of each number, or of the biggest beside it: the card's are in 32 bits, some of them worked out from others that are.
const HAIR: f64 = 2e-6;
/// By the eye's height over the ground, which the view's address says to some metres (its land has it).
const BY_HEIGHT: [&str; 2] = ["u_airs", "u_seen"];

/// The eye as the view had it; its place is the land's to say, and the sky's picture's was drawn a beat before.
fn eye_of(view: &Value, radius: f64, fly: f64) -> Eye {
    let (frame, globe) = (given(view, "u_frame").0, given(view, "u_globe").0);
    let haze = given(view, "u_hazeEye").0;
    let frame: [V3; 3] = core::array::from_fn(|k| core::array::from_fn(|i| frame[3 * k + i]));
    Eye { up: frame[1], frame, y: haze.first().copied().unwrap_or(globe[1] * radius), high: fly, aloft: Some(globe[0]) }
}

#[test]
fn the_card_is_given_what_today_s_is() {
    let Some(folder) = views() else { return println!("the views are not here: rust/worlds, tools/today/writeOut.mjs") };
    let pool = Pool::for_this_computer();
    let (places, galaxy) = (places(), galaxy_sky(&Galaxy::new(), 3000).unwrap());
    let mut worlds: BTreeMap<Which, (Placed, Sky)> = BTreeMap::new();
    let mut wrong = Vec::new();
    for name in ["1km", "1500m", "2500m", "37km", "moon", "fly-1km", "fly-5km", "fly-37km"] {
        let at = folder.join(name);
        let view: Value = serde_json::from_str(&std::fs::read_to_string(at.join("frame.json")).unwrap()).unwrap();
        let url = view["url"].as_str().unwrap();
        let which = asked(url, "body").map_or(Which::gate(3000), |b| Which::named(3000, b).unwrap());
        let (p, sky) = worlds.entry(which).or_insert_with(|| world(which, &pool));
        // (Today's drew the bodies under the horizon too, the land over them.)
        sky.culls = false;
        lit_as_today_s(sky);
        let number = |n: &str| asked(url, n).map(|v| v.parse::<f64>().unwrap());
        let time = time_at(&p.gate.env.day, number("hour").unwrap_or(10.0), 0.0, number("now").unwrap());
        let eye = eye_of(&view, sky.radius, number("fly").unwrap());
        let mut hour = Hour::default();
        sky.at(time, Some(WeatherKind::Clear), &eye, &mut hour);
        let adapt = given(&view, "u_adapted").0[0];
        // (The light round the eye is worked out before that opens: as it was when the sky's picture was drawn.)
        let drawn_at = adapt / given(&view, "u_skyHdr").0[1];
        let mut f: Box<Frame> = Box::new(Frame::zeroed());
        sky.give(&hour, &eye, &Seen { adapt, drawn_at, stars: 1.0, suns_seen: [1.0; 3], look: None }, &mut f);
        let mut tones = Box::new([[0.0; 3]; 192]);
        sky.tones.now(hour.season, &mut tones);
        sky.give_seasons(&hour, &tones, &mut f);
        give_galaxy(Some(&galaxy), &mut f);
        let table = SkyLight { values: floats(&picture(&at, &view, "u_skyLight").unwrap()).chunks_exact(4).map(|v| [v[0], v[1], v[2]]).collect(), top: sky.air.top };
        let around = given(&view, "u_around").0;
        let over_sea = eye.y - eye.high - given(&view, "u_land").0[0];
        let light = sky.land_light(&hour, &eye, &table, over_sea, sky.exposure * drawn_at);
        give_light(&light, core::array::from_fn(|i| around[i]), &mut f);
        let (mut held, mut untold) = (0, Vec::new());
        // (A world without plants has the crowns first read; the others', their trees' own pictures'.)
        give_first_crowns(&mut f);
        let crowns = if name == "moon" { "u_crowns u_crownWays u_coverBlooms u_coverCrowns u_coverFirs" } else { "" };
        for n in MINE.split_whitespace().chain(crowns.split_whitespace()) {
            let (today, each) = given(&view, n);
            if today.is_empty() {
                untold.push(n);
                continue;
            }
            let ours = told(&f, places[n], today.len(), each);
            let hair = if BY_HEIGHT.contains(&n) { 1e-3 } else { HAIR };
            let big = |k: usize| today[k / each * each..(k / each * each + each).min(today.len())].iter().fold(0f64, |m, v| m.max(v.abs()));
            let apart = (0..today.len()).find(|k| !((today[*k] - ours[*k]).abs() <= hair * big(*k)));
            held += 1;
            if let Some(k) = apart {
                wrong.push(format!("{name} {n}[{k}]: {} today, {} here", today[k], ours[k]));
            }
        }
        println!("{name}: {held} names held; its programs do not read {untold:?}");
        pictures(&at, &view, sky, &hour, &galaxy, &mut wrong);
    }
    assert!(wrong.is_empty(), "{} of them:\n{}", wrong.len(), wrong.join("\n"));
}

/// No haze over the land for now (the owner, 2026-12-22: "no haze until weather is being worked on"): from high up, in fog, the near air takes its gas
/// alone, none of its haze or dust, and the weather's fog and dust near the ground are none; today's look keeps them all.
#[test]
fn the_land_is_seen_through_its_gas_alone() {
    let pool = Pool::new(4);
    let (p, mut sky) = world(Which::gate(3000), &pool);
    let time = time_at(&p.gate.env.day, 10.0, 0.0, 1.765e12);
    let eye = Eye { y: 2000.0, high: 2000.0, aloft: Some(2000.0 / sky.radius), ..Eye::GATE };
    let seen = Seen { adapt: 1.0, drawn_at: 1.0, stars: 1.0, suns_seen: [1.0; 3], look: None };
    for from_high in [true, false] {
        sky.from_high = from_high;
        let mut hour = Hour::default();
        sky.at(time, Some(WeatherKind::Fog), &eye, &mut hour);
        let mut f: Box<Frame> = Box::new(Frame::zeroed());
        sky.give(&hour, &eye, &seen, &mut f);
        let some = |v: [f32; 3]| v.iter().any(|c| *c > 0.0);
        let (gas, haze, dust) = ([f.u_hazeGas.x, f.u_hazeGas.y, f.u_hazeGas.z], [f.u_hazeHaze.x, f.u_hazeHaze.y, f.u_hazeHaze.z], [f.u_hazeDust.x, f.u_hazeDust.y, f.u_hazeDust.z]);
        assert!(some(gas), "its gas always: {gas:?}");
        assert_eq!((some(haze), some(dust), hour.mist[0] > 0.0), (!from_high, !from_high, !from_high), "from high up {from_high}: {haze:?} {dust:?} {:?}", hour.mist);
    }
}

/// The pictures the processor makes: the sun's light through the air, the planets' airs, the stars.
fn pictures(at: &Path, view: &Value, sky: &Sky, hour: &Hour, galaxy: &GalaxySky, wrong: &mut Vec<String>) {
    let mut look = |name: &str, ours: Vec<f64>, hair: f64| {
        let Some(today) = picture(at, view, name).map(|b| floats(&b)) else { return println!("  no {name}") };
        let off = today.iter().zip(&ours).map(|(a, b)| (a - b).abs() / a.abs().max(1.0)).fold(0.0, f64::max);
        println!("  {name}: {off:.1e}");
        if off > hair || ours.len() < today.len() {
            wrong.push(format!("{name}: {off}, {} numbers, {} here", today.len(), ours.len()));
        }
    };
    let flat = |v: V4<f32>| [v.x, v.y, v.z, v.w].map(f64::from);
    // (Kept in half floats on the card.)
    look("u_through", air_mass_table(&sky.air).into_iter().flat_map(flat).collect(), 1e-3);
    look("u_planetAirs", planet_airs(&hour.planets).into_iter().flatten().flat_map(flat).collect(), 1e-6);
    let stars = picture(at, view, "u_starCells").unwrap();
    if stars != galaxy.picture {
        wrong.push("u_starCells".into());
    }
}

/// Its sky's calendar goes at its orbit's pace, Kepler's, as its system's bodies have it (docs/planet-plan/03-orbits.md); held to today's, evenly.
#[test]
fn its_seasons_go_at_its_orbit_s_pace() {
    use world::worlds::Facts;
    let pool = Pool::new(4);
    let which = Which::gate(3000);
    let seen = |facts: Facts| {
        let (p, sky) = frame::drawn_with(facts, &pool);
        (sky.env.year.unwrap().round, p)
    };
    let (round, p) = seen(Facts::new(which).unwrap());
    let map = p.mapped.facts.bodies_of(&p.gate.env);
    assert_eq!(round, map.round_of(map.gate()));
    assert!(round.0 > 0.0, "{round:?}");
    assert_eq!(seen(Facts::new(which).unwrap().with_today_s_orbits()).0.0, 0.0);
}
