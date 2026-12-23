//! A moment over a world told to the card, against what today's game gave it in its views (`rust/worlds`, out of git: a-view-of-today.md).
#![allow(clippy::unwrap_used)]

#[path = "common/frame.rs"]
mod frame;

use std::path::Path;
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use frame::{MINE, places, told};
use rules::environment::time_at;
use rules::weather::WeatherKind;
use serde_json::Value;
use world::moment::{At, Chart, Moment, Over, View, When};
use world::pieces::{Detail, Land};
use world::worlds::{Body, Eye, Stand, Which, Worlds};

/// What is not told yet: the near shadows' maps, the land's own, the gate's textures, the woods' crowns as their trees' pictures have them.
const LATER: &str = "u_sunsee u_sunsee2 u_sunsee3 u_shaded u_landSee u_landShaded u_groundMeans u_groundOn u_crowns u_crownWays u_coverCrowns u_coverBlooms u_coverFirs u_auroraOn";
/// Told otherwise: the ground under the eye as it is, not as the pieces last drawn had it; how far each slot's square has come in, all of them wholly.
const OTHERWISE: &str = "u_terrain u_fade";

fn given(view: &Value, name: &str) -> Option<(Vec<f64>, usize)> {
    let u = view["draws"].as_array().unwrap().iter().find_map(|d| d["uniforms"].get(name))?;
    let v: Vec<f64> = u["v"].as_array().unwrap().iter().map(|v| v.as_f64().unwrap_or(0.0)).collect();
    let each = v.len() / u["size"].as_u64().unwrap().max(1) as usize;
    Some((v, [(9, 3), (16, 4)].into_iter().find(|(n, _)| *n == each).map_or(each, |(_, k)| k)))
}
fn asked<'a>(url: &'a str, name: &str) -> Option<&'a str> {
    url.split(['?', '&']).find_map(|p| p.strip_prefix(name)?.strip_prefix('='))
}

#[test]
fn the_card_is_told_the_land_as_today() {
    let pool = Pool::for_this_computer();
    let places = places();
    let mut wrong = Vec::new();
    for name in ["1km", "37km", "moon", "space", "night", "cold", "dry", "fly-5km"] {
        let at = Path::new(env!("CARGO_MANIFEST_DIR")).join("../worlds").join(name).join("frame.json");
        let Ok(text) = std::fs::read_to_string(at) else { continue };
        let view: Value = serde_json::from_str(&text).unwrap();
        let url = view["url"].as_str().unwrap();
        let number = |n: &str| asked(url, n).map(|v| v.parse::<f64>().unwrap());
        let seed = number("seed").unwrap_or(3000.0) as u32;
        let which = asked(url, "body").map_or(Which::gate(seed), |b| Which::named(seed, b).unwrap());
        // (Today's land, without its mountains' ranges, 9b, i: what is held to today's game.)
        let mut worlds = Worlds::new(1, 128, pool.threads()).as_today(true);
        let id = worlds.ask_at(which, if which.body == Body::Gate { Stand::said(today::gate(seed)) } else { Stand::Drawn }, Need::Ahead, &pool).unwrap();
        let from = Instant::now();
        while !worlds.get(id).unwrap().ready() {
            worlds.beat(&[], &pool);
            std::thread::sleep(Duration::from_millis(1));
            assert!(from.elapsed() < Duration::from_secs(30));
        }
        let p = worlds.get(id).unwrap().placed().unwrap().clone();
        let (eye_at, see) = (given(&view, "u_eyeAt").unwrap().0, given(&view, "u_see").unwrap().0);
        let seen = packet::eye::of(&core::array::from_fn(|k| see[k] as f32));
        let mut over = Over::new(p.clone(), Land::new(&p, Detail::default())).unwrap();
        // (Today's look from high up, as the views were taken, not the game's own since 2026-12-21.)
        over.light.look_from_high(false);
        let at = At::on_chart(&Chart::default(), [eye_at[0], eye_at[2]], eye_at[1], seen.yaw.into(), seen.pitch.into(), p.globe.radius);
        let on = Eye { at: p.globe.to_map(at.up).map(|v| v * (1.0 + at.y / p.globe.radius)), high: at.y, reach: 4.2353 };
        while worlds.get(id).unwrap().squares.told().waiting > 0 || worlds.get(id).unwrap().squares.told().ready < 12 {
            worlds.beat(&[(id, on)], &pool);
            std::thread::sleep(Duration::from_millis(1));
            assert!(from.elapsed() < Duration::from_secs(30), "{:?}", worlds.get(id).unwrap().squares.told());
        }
        let v = View { walks: false, wide: seen.wide, tall: 1440.0 / 2560.0, across: 2560 };
        let time = time_at(&p.gate.env.day, number("hour").unwrap_or(10.0), 0.0, number("now").unwrap());
        let squares = &worlds.get(id).unwrap().squares;
        over.land.beat(&p, squares, &over.seen(&at, &v), 0.0, 16);
        let mut m = Moment::default();
        over.at(&at, &v, squares, &When { time, played: time, since: 0.0, forced: Some(WeatherKind::Clear) }, &mut m);
        let mut held = 0;
        for (n, place) in &places {
            if LATER.split_whitespace().chain(MINE.split_whitespace()).chain(OTHERWISE.split_whitespace()).any(|l| l == n) {
                continue;
            }
            let Some((mut today, each)) = given(&view, n) else { continue };
            if n == "u_fires" {
                // (Past how many there are: what was there before.)
                let many = given(&view, "u_fireCount").unwrap().0[0] as usize;
                today.truncate(many * 21 * 4);
                // (And what nothing reads: flows past how many one has, the pools of one without a spring.)
                today.chunks_exact_mut(21 * 4).for_each(|v| {
                    let many = v[15] as usize;
                    v[(5 + 2 * many) * 4..17 * 4].fill(0.0);
                    if v[14] == 0.0 {
                        v[17 * 4..].fill(0.0);
                    }
                });
            }
            let ours = told(&m.frame, *place, today.len(), each);
            let big = |k: usize| today[k / each * each..(k / each * each + each).min(today.len())].iter().fold(1e-3f64, |m, v| m.max(v.abs()));
            // (As far as there is room for its squares: ours keeps some more for its gate's.)
            let hair = if n == "u_levelReach" { 3e-3 } else { 6e-6 };
            held += 1;
            if let Some(k) = (0..today.len()).find(|k| (today[*k] - ours[*k]).abs() > hair * big(*k)) {
                wrong.push(format!("{name} {n}[{k}]: {} today, {} here", today[k], ours[k]));
            }
        }
        println!("{name}: {held} names; {:.1} s", from.elapsed().as_secs_f64());
    }
    assert!(wrong.is_empty(), "{} of them:\n{}", wrong.len(), wrong.join("\n"));
}
