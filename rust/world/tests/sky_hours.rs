//! A world's sky and light at hours, in weathers and from places that no view was taken at, against today's (tools/today/answers/hours.ts).
#![allow(clippy::unwrap_used)]

#[path = "common/frame.rs"]
mod frame;

use std::path::{Path, PathBuf};

use base::bytemuck::Zeroable;
use base::jobs::Pool;
use frame::world_at;
use rules::light::V3;
use rules::light::sky_light::SkyLight;
use rules::weather::WeatherKind;
use serde_json::Value;
use world::given::Frame;
use world::sky::eye::{Opened, Read, Room, Round};
use world::sky::given::Seen;
use world::sky::{Eye, Hour, Sky, frame_at};
use world::worlds::Which;

/// The worlds told at hours: by the gate's of some seeds (a giant's moon, two suns, three, without air), other planets, moons.
fn hours() -> Vec<Vec<Value>> {
    let at = today::folder().map(|f| f.join("hours")).filter(|f| f.exists());
    let at = at.unwrap_or_else(|| Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/given/hours"));
    let mut files: Vec<PathBuf> = std::fs::read_dir(at).unwrap().map(|f| f.unwrap().path()).collect();
    files.sort();
    files.iter().map(|f| std::fs::read_to_string(f).unwrap().lines().map(|l| serde_json::from_str(l).unwrap()).collect()).collect()
}
fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}
fn way(v: &Value) -> V3 {
    core::array::from_fn(|k| num(&v[k]))
}
/// The sky's light table today's answers are told with (hours.ts `tableAt`).
fn made_up(top: f64) -> SkyLight {
    let one = |k: usize, c: usize| f64::from(((0.01 + (0.2 * (k % 64) as f64) / 63.0) * (1.0 - (0.3 * (k / 64) as f64) / 15.0) * (1.0 + 0.1 * c as f64)) as f32);
    SkyLight { values: (0..1024).map(|k| core::array::from_fn(|c| one(k, c))).collect(), top }
}
/// What is far from today's: a share of the biggest of its few, or so much.
fn off(today: &[f64], ours: &[f64], each: usize, share: f64) -> Option<String> {
    let big = |k: usize| today[k / each * each..(k / each * each + each).min(today.len())].iter().fold(0f64, |m, v| m.max(v.abs()));
    (0..today.len())
        .find(|k| !((today[*k] - ours.get(*k).copied().unwrap_or(f64::NAN)).abs() <= (share * big(*k)).max(1e-37)))
        .map(|k| format!("[{k}] {} today, {} here", today[k], ours.get(k).copied().unwrap_or(f64::NAN)))
}

/// Under the darkest weather the sky is overcast; over its clouds none of them hides it any more, from none of it at 12 km to all of it at 30.
#[test]
fn its_clouds_are_left_below() {
    let pool = Pool::for_this_computer();
    let (_, sky) = world_at(Which::gate(3000), &pool, None);
    let mut hour = Hour::default();
    let mut at = |high: f64| {
        sky.at(27.15e6, Some(WeatherKind::Storm), &Eye { y: high, high, ..Eye::GATE }, &mut hour);
        hour.overcast
    };
    let low = at(2.0);
    assert!(low > 0.5 && at(12_000.0) == low, "{low}");
    assert!(at(20_000.0) < low && at(20_000.0) > 0.0);
    assert!(at(30_000.0) == 0.0 && at(9.0e6) == 0.0);
}
/// Bodies wholly under the horizon are left out (the owner's rule: nothing drawn that cannot be seen; then no ground is baked for them, the game asking
/// only for those its sky lists): the world's own ball between the eye and them, its top edge too, on foot, high and far out; all others kept, as
/// today's are, the moons kept the widest of those over it.
#[test]
fn bodies_under_the_horizon_are_left_out() {
    use world::sky::{horizon_dip, under};
    let pool = Pool::for_this_computer();
    let (mut all, mut hidden, mut lines) = (Hour::default(), 0, 0);
    let mut kept = Hour::default();
    for told_of in hours() {
        let seed = told_of[0]["system"].as_u64().unwrap() as u32;
        let which = told_of[0]["which"].as_str().map_or(Which::gate(seed), |w| Which::named(seed, w).unwrap());
        let placed = || Some((serde_json::from_value(told_of[0]["place"].clone()).ok()?, told_of[0]["facing"].as_f64()?));
        let (_, mut sky) = world_at(which, &pool, today::gate(seed).or_else(placed));
        for line in &told_of[1..] {
            let up = way(&line["up"]);
            let frame = if line["aloft"].is_null() { Eye::GATE.frame } else { frame_at(up) };
            let eye = Eye { up, frame, y: num(&line["y"]), high: num(&line["high"]), aloft: line["aloft"].as_f64() };
            let kind: WeatherKind = serde_json::from_value(line["kind"].clone()).unwrap();
            sky.culls = false;
            sky.at(num(&line["time"]), Some(kind), &eye, &mut all);
            sky.culls = true;
            sky.at(num(&line["time"]), Some(kind), &eye, &mut kept);
            let dip = horizon_dip(sky.radius, eye.y);
            let key = |p: &world::sky::SkyPlanet| (p.index, p.moon, p.own, p.home);
            let over: Vec<_> = all.planets.iter().filter(|p| !under(p, eye.up, dip)).map(key).collect();
            let ours: Vec<_> = kept.planets.iter().map(key).collect();
            hidden += all.planets.len() - over.len();
            lines += 1;
            assert!(kept.planets.iter().all(|p| !under(p, eye.up, dip)), "{seed} {line}");
            // (The planets over it all kept; the moons, those of them the widest, as many as there is room for.)
            assert!(over.iter().filter(|k| k.0.is_some() || k.3).all(|k| ours.contains(k)), "{seed}: {over:?} {ours:?}");
            assert!(ours.iter().all(|k| over.contains(k) || k.0.is_none()), "{seed}: {ours:?} {over:?}");
        }
    }
    println!("{hidden} bodies under the horizon left out, in {lines} hours");
    assert!(hidden > 0, "no hour has a body under its horizon: the test shows nothing");
}

/// A planet that holds the eye is lit with its relief once its finer ground is kept (today's world.ts close `relief`: its highest land, its radii), its
/// heights in that ground's alpha; none without it (`u_nearClose`'s first).
#[test]
fn a_near_planet_s_relief_is_told() {
    use world::sky::Grounds;
    let pool = Pool::for_this_computer();
    let (mut hour, mut held) = (Hour::default(), 0);
    for told_of in hours() {
        let seed = told_of[0]["system"].as_u64().unwrap() as u32;
        let which = told_of[0]["which"].as_str().map_or(Which::gate(seed), |w| Which::named(seed, w).unwrap());
        let placed = || Some((serde_json::from_value(told_of[0]["place"].clone()).ok()?, told_of[0]["facing"].as_f64()?));
        let (_, mut sky) = world_at(which, &pool, today::gate(seed).or_else(placed));
        let table = made_up(sky.air.top);
        for line in &told_of[1..] {
            let up = way(&line["up"]);
            let frame = if line["aloft"].is_null() { Eye::GATE.frame } else { frame_at(up) };
            let eye = Eye { up, frame, y: num(&line["y"]), high: num(&line["high"]), aloft: line["aloft"].as_f64() };
            let kind: WeatherKind = serde_json::from_value(line["kind"].clone()).unwrap();
            sky.grounds = Grounds::default();
            sky.at(num(&line["time"]), Some(kind), &eye, &mut hour);
            let Some(p) = hour.planets.iter().find(|p| p.close.is_some() && p.body.is_some()) else { continue };
            assert_eq!(p.close.unwrap().relief, 0.0, "no relief without its finer ground");
            let (body, index) = (p.body, p.index.unwrap());
            let radius = hour.heavens.planets.iter().find(|q| q.index == index).unwrap().radius;
            sky.grounds = Grounds { fine: Some((body, [1.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 1.0], 6000.0)), ..Grounds::default() };
            sky.at(num(&line["time"]), Some(kind), &eye, &mut hour);
            let p = hour.planets.iter().find(|p| p.body == body).unwrap();
            assert!(p.near.is_some(), "its finer ground drawn");
            assert!((p.close.unwrap().relief - 6000.0 / radius).abs() < 1e-12, "{:?}", p.close);
            let (_, _, seen) = opening(&sky, &hour, &eye, &table, line, &mut |_, _| ());
            let mut f: Box<Frame> = Box::new(Frame::zeroed());
            sky.give(&hour, &eye, &seen, &mut f);
            assert!((f64::from(f.u_nearClose.x) - 6000.0 / radius).abs() < 1e-9 * (6000.0 / radius).max(1.0), "{:?}", f.u_nearClose);
            held += 1;
        }
    }
    println!("{held} hours by a planet holding the eye");
    assert!(held > 0, "no hour by a planet: the test shows nothing");
}

/// The eye through the three beats the answers were told in.
fn opening(sky: &Sky, hour: &Hour, eye: &Eye, table: &SkyLight, line: &Value, note: &mut impl FnMut(&str, Option<String>)) -> (Round, Opened, Seen) {
    let r = &line["round"];
    let room = Room { share: num(&r["room"]["share"]), lux: num(&r["room"]["lux"]), day: num(&r["room"]["day"]), lighting: false };
    let mut round = Round { reflects: num(&r["reflects"]), lamps: way(&r["lamps"]), sun_seen: 1.0, look: None, room: Some(room) };
    let (mut opened, mut drawn_at, mut at, mut stars, mut in_space) = (Opened::default(), 1.0, 0.0, 1.0, false);
    let look = way(&line["look"]);
    let long = (look[0] * look[0] + look[1] * look[1] + look[2] * look[2]).sqrt();
    for beat in line["beats"].as_array().unwrap() {
        drawn_at = opened.adapt;
        let scale = num(&beat["scale"]);
        let read = (scale > 0.0).then(|| Read { below: num(&line["read"][0]) / scale, sky: num(&line["read"][1]) / scale });
        let wanted = sky.wanted(hour, eye, table, read, &round);
        opened = opened.settled(wanted.open, round.room, (num(&beat["at"]) - at) / 1000.0);
        (at, stars, in_space) = (num(&beat["at"]), wanted.stars, wanted.in_space);
        round.look = Some(look.map(|v| v / long));
        note("adapt", off(&[num(&beat["adapt"])], &[opened.adapt], 1, 1e-7));
        note("lift", off(&[num(&beat["lift"])], &[stars], 1, 1e-7));
    }
    note("drawn at", off(&[num(&line["drawnAt"])], &[drawn_at], 1, 1e-7));
    (round, opened, Seen { adapt: opened.adapt, drawn_at, stars, suns_seen: [1.0; 3], look: round.look.filter(|_| in_space) })
}
