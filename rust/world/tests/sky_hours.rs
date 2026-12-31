//! A world's sky and light at hours, in weathers and from places of every kind: held to what they were (`given/ours/hours`, made again with `STARGATE_KEEP`).
#![allow(clippy::unwrap_used)]

#[path = "common/frame.rs"]
mod frame;

use std::collections::BTreeMap;
use std::path::Path;

use base::bytemuck::Zeroable;
use base::jobs::Pool;
use frame::{MINE, places, told, world_at};
use rules::light::V3;
use rules::light::sky_light::SkyLight;
use serde_json::Value;
use today::Kept;
use world::weather::AtEye;
use world::given::Frame;
use world::sky::eye::{Opened, Read, Room, Round};
use world::sky::given::Seen;
use world::sky::light::land_around;
use world::sky::{Eye, Hour, Sky, frame_at};
use world::worlds::Which;

/// Five worlds told at hours (a giant's moon, another planet, one by a black hole), each its answers.
fn hours() -> Vec<Kept> {
    let given = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/given");
    let mut names: Vec<String> = std::fs::read_dir(given.join("hours")).unwrap().map(|f| f.unwrap().file_name().into_string().unwrap()).collect();
    names.sort();
    names.iter().map(|n| Kept::read(&given, &format!("hours/{n}"))).collect()
}
/// The weather an hour's answers are told under, by the name they give it: a fog, clouds all over, or none.
fn weather_of(name: &Value) -> AtEye {
    match name.as_str().unwrap() {
        "clear" | "few" => AtEye::CLEAR,
        "fog" | "mist" => AtEye { fog: 1.0, ..AtEye::CLEAR },
        _ => AtEye { sun: 0.95, over: 1.0, ..AtEye::CLEAR },
    }
}
fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or(0.0)
}
fn way(v: &Value) -> V3 {
    core::array::from_fn(|k| num(&v[k]))
}
/// The sky's light table the answers are told with, made up.
fn made_up(top: f64) -> SkyLight {
    let one = |k: usize, c: usize| f64::from(((0.01 + (0.2 * (k % 64) as f64) / 63.0) * (1.0 - (0.3 * (k / 64) as f64) / 15.0) * (1.0 + 0.1 * c as f64)) as f32);
    SkyLight { values: (0..1024).map(|k| core::array::from_fn(|c| one(k, c))).collect(), top }
}
/// What is far from what is kept: a share of the biggest of its few.
fn off(today: &[f64], ours: &[f64], each: usize, share: f64) -> Option<String> {
    let big = |k: usize| today[k / each * each..(k / each * each + each).min(today.len())].iter().fold(0f64, |m, v| m.max(v.abs()));
    (0..today.len())
        .find(|k| !((today[*k] - ours.get(*k).copied().unwrap_or(f64::NAN)).abs() <= (share * big(*k)).max(1e-37)))
        .map(|k| format!("[{k}] {} kept, {} here", today[k], ours.get(k).copied().unwrap_or(f64::NAN)))
}

/// What a line has of a name, a number or a list of them, by what it is here.
type Note<'a> = dyn FnMut(&str, &Value, &[f64], usize, f64) + 'a;

/// On foot, high, far out, by another planet, in seven weathers, the eye through its beats: the sky's, the light's and the seasons' numbers for the card, the
/// land's light, the eye's opening, as they were. What changes them on purpose keeps them again.
#[test]
fn a_sky_at_any_hour_is_as_it_was() {
    let pool = Pool::for_this_computer();
    let places = places();
    let (mut wrong, mut many, mut names) = (BTreeMap::<String, (usize, String)>::new(), 0, 0);
    let mut hour = Hour::default();
    for all in hours() {
        let first = &all.lines()[0];
        let seed = first["system"].as_u64().unwrap() as u32;
        let which = first["which"].as_str().map_or(Which::gate(seed), |w| Which::named(seed, w).unwrap());
        // (Where its gate is said to stand: drawn, it would move with the land.)
        let stand = || Some((serde_json::from_value(first["place"].clone()).ok()?, first["facing"].as_f64()?));
        let (_, sky) = world_at(which, &pool, stand());
        let table = made_up(sky.air.top);
        for (n, line) in all.lines()[1..].iter().enumerate() {
            many += 1;
            let kind = weather_of(&line["kind"]);
            let up = way(&line["up"]);
            let frame = if line["aloft"].is_null() { Eye::GATE.frame } else { frame_at(up) };
            let eye = Eye { up, frame, y: num(&line["y"]), high: num(&line["high"]), aloft: line["aloft"].as_f64() };
            sky.at(num(&line["time"]), Some(kind), &eye, &mut hour);
            let mut note = |name: &str, kept: &Value, ours: &[f64], each: usize, share: f64| {
                names += 1;
                let list = kept.as_array().map_or_else(|| vec![num(kept)], |v| v.iter().map(num).collect());
                if let Some(what) = off(&list, ours, each, share) {
                    all.found(kept, &if kept.is_array() { ours.into() } else { ours[0].into() });
                    wrong.entry(name.into()).or_insert((0, format!("{which:?} case {n}: {what}"))).0 += 1;
                }
            };
            let (opened, seen) = opening(&sky, &hour, &eye, &table, line, &mut note);
            let mut f: Box<Frame> = Box::new(Frame::zeroed());
            sky.give(&hour, &eye, &seen, &mut f);
            if eye.aloft.is_none() {
                sky.give_own(&hour, &eye, &seen, &mut f);
            }
            let mut tones = Box::new([[0.0; 3]; 192]);
            sky.tones.now(hour.season, &mut tones);
            sky.give_seasons(&hour, &tones, &mut f);
            for (name, v) in line["told"].as_object().unwrap() {
                let Some(place) = places.get(name).filter(|_| MINE.split_whitespace().any(|n| n == name)) else { continue };
                let long = v.as_array().unwrap().len();
                let each = if name == "u_laws" { 2 } else { place.3.min(long) };
                note(name, v, &told(&f, *place, long, each), each, 5e-6);
            }
            let l = &line["light"];
            let light = sky.land_light(&hour, &eye, &table, num(&l["over"]), sky.exposure * opened.adapt);
            for (name, ours) in [("from", light.from), ("direct", light.direct), ("ambient", light.ambient), ("ground", light.off_the_ground([0.1, 0.12, 0.08]))] {
                note(name, &l[name], &ours, 3, 1e-7);
            }
            let leaves: Vec<f64> = sky.tones.leaves(&tones).iter().flatten().map(|v| f64::from(*v)).collect();
            note("leaves", &line["leaves"], &leaves, 3, 1e-6);
            let r = &line["reflected"];
            let shares = core::array::from_fn(|k| num(&r["shares"][k]));
            note("around", &r["light"], &land_around(&shares, num(&r["north"]), num(&r["wooded"]), &tones, &sky.colors), 3, 1e-7);
            for (name, ours) in [("hour", hour.heavens.hour), ("cover", hour.cover), ("night", hour.night)] {
                note(name, &line[name], &[ours], 1, 1e-8);
            }
            let aurora = &line["aurora"];
            if let (false, Some(a)) = (aurora.is_null(), hour.aurora) {
                for (name, ours) in [("pole", a.pole), ("night", a.night), ("land", a.land), ("from", a.from), ("sky", a.sky)] {
                    note(&format!("aurora {name}"), &aurora[name], &ours, 3, 1e-7);
                }
            } else if aurora.is_null() != hour.aurora.is_none() {
                all.found(aurora, &hour.aurora.map_or(Value::Null, |a| serde_json::json!({ "pole": a.pole, "night": a.night, "land": a.land, "from": a.from, "sky": a.sky })));
                wrong.insert(format!("aurora {which:?} {n}"), (1, "one has none".into()));
            }
        }
        if all.keep() {
            wrong.clear();
        }
    }
    println!("{many} hours, {names} names held");
    let told: Vec<String> = wrong.iter().map(|(n, (many, first))| format!("{n}: {many}; {first}")).collect();
    assert!(told.is_empty(), "\n{}", told.join("\n"));
}
/// Under clouds a low sun lights the land by their undersides, red before blue, as much as they cover; a high one, one well down, or no clouds: not at all.
#[test]
fn clouds_lit_by_a_low_sun_light_the_land() {
    let pool = Pool::for_this_computer();
    let (_, mut sky) = world_at(Which::gate(3000), &pool, None);
    let mut hour = Hour::default();
    let day = sky.env.day.minutes * 60_000.0;
    let (mut low, mut others) = (0, 0);
    for k in 0..192 {
        let mut under = |over: f64| {
            sky.weather = AtEye { over, ..AtEye::CLEAR };
            sky.at(1.765e12 + day * f64::from(k) / 192.0, None, &Eye::GATE, &mut hour);
            (hour.under, hour.sun.at[1])
        };
        let ((whole, sine), (half, _), (none, _)) = (under(1.0), under(0.5), under(0.0));
        assert_eq!(none, [0.0; 3]);
        if (0.0..0.1).contains(&sine) {
            assert!(whole[0] > 0.01 && whole[0] > 2.0 * whole[2], "{sine}: {whole:?}");
            assert!((half[0] / whole[0] - 0.5).abs() < 1e-9);
            low += 1;
        } else if !(-0.1..0.3).contains(&sine) {
            assert_eq!(whole, [0.0; 3], "{sine}");
            others += 1;
        }
    }
    assert!(low > 2 && others > 50, "{low} {others}");
}
/// Bodies wholly under the horizon are left out (the owner's rule: nothing drawn that cannot be seen; then no ground is baked for them, the game asking
/// only for those its sky lists): the world's own ball between the eye and them, its top edge too, on foot, high and far out; all others kept,
/// the moons kept the widest of those over it.
#[test]
fn bodies_under_the_horizon_are_left_out() {
    use world::sky::{horizon_dip, under};
    let pool = Pool::for_this_computer();
    let (mut whole, mut hidden, mut lines) = (Hour::default(), 0, 0);
    let mut kept = Hour::default();
    for all in hours() {
        let told_of = all.lines();
        let seed = told_of[0]["system"].as_u64().unwrap() as u32;
        let which = told_of[0]["which"].as_str().map_or(Which::gate(seed), |w| Which::named(seed, w).unwrap());
        let placed = || Some((serde_json::from_value(told_of[0]["place"].clone()).ok()?, told_of[0]["facing"].as_f64()?));
        let (_, mut sky) = world_at(which, &pool, placed());
        for line in &told_of[1..] {
            let up = way(&line["up"]);
            let frame = if line["aloft"].is_null() { Eye::GATE.frame } else { frame_at(up) };
            let eye = Eye { up, frame, y: num(&line["y"]), high: num(&line["high"]), aloft: line["aloft"].as_f64() };
            let kind = weather_of(&line["kind"]);
            sky.culls = false;
            sky.at(num(&line["time"]), Some(kind), &eye, &mut whole);
            sky.culls = true;
            sky.at(num(&line["time"]), Some(kind), &eye, &mut kept);
            let dip = horizon_dip(sky.radius, eye.y);
            let key = |p: &world::sky::SkyPlanet| (p.index, p.moon, p.own, p.home);
            let over: Vec<_> = whole.planets.iter().filter(|p| !under(p, eye.up, dip)).map(key).collect();
            let ours: Vec<_> = kept.planets.iter().map(key).collect();
            hidden += whole.planets.len() - over.len();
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

/// A planet that holds the eye is lit with its relief once its finer ground is kept (`relief`: its highest land, its radii), its
/// heights in that ground's alpha; none without it (`u_nearClose`'s first).
#[test]
fn a_near_planet_s_relief_is_told() {
    use world::sky::Grounds;
    let pool = Pool::for_this_computer();
    let (mut hour, mut held) = (Hour::default(), 0);
    for all in hours() {
        let told_of = all.lines();
        let seed = told_of[0]["system"].as_u64().unwrap() as u32;
        let which = told_of[0]["which"].as_str().map_or(Which::gate(seed), |w| Which::named(seed, w).unwrap());
        let placed = || Some((serde_json::from_value(told_of[0]["place"].clone()).ok()?, told_of[0]["facing"].as_f64()?));
        let (_, mut sky) = world_at(which, &pool, placed());
        let table = made_up(sky.air.top);
        for line in &told_of[1..] {
            let up = way(&line["up"]);
            let frame = if line["aloft"].is_null() { Eye::GATE.frame } else { frame_at(up) };
            let eye = Eye { up, frame, y: num(&line["y"]), high: num(&line["high"]), aloft: line["aloft"].as_f64() };
            let kind = weather_of(&line["kind"]);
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
            let (_, seen) = opening(&sky, &hour, &eye, &table, line, &mut |_, _, _, _, _| ());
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
fn opening(sky: &Sky, hour: &Hour, eye: &Eye, table: &SkyLight, line: &Value, note: &mut Note<'_>) -> (Opened, Seen) {
    let r = &line["round"];
    let room = Room { share: num(&r["room"]["share"]), opens: num(&r["room"]["share"]), lux: num(&r["room"]["lux"]), day: num(&r["room"]["day"]), lighting: false };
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
        note("adapt", &beat["adapt"], &[opened.adapt], 1, 1e-7);
        note("lift", &beat["lift"], &[stars], 1, 1e-7);
    }
    note("drawn at", &line["drawnAt"], &[drawn_at], 1, 1e-7);
    (opened, Seen { adapt: opened.adapt, drawn_at, stars, suns_seen: [1.0; 3], look: round.look.filter(|_| in_space) })
}

/// What comes up to what flies is the same to the last bit whether what it is worked out from was kept or is made anew: at each hour and height, and once its air or its table is another.
#[test]
fn what_lights_a_ship_from_below_is_the_same_kept() {
    let pool = Pool::for_this_computer();
    let (_, mut sky) = world_at(Which::gate(3000), &pool, None);
    let (mut hour, mut kept, mut lights) = (Hour::default(), None, Vec::new());
    let all = [made_up(sky.air.top), SkyLight { values: vec![[0.02, 0.03, 0.05]; 1024], top: sky.air.top }];
    for (table, high) in all.iter().zip([true, true]).chain(all.iter().zip([false, false])) {
        sky.look_from_high(high);
        for k in 0..12 {
            let y = [0.0, 60.0, 9000.0, 3e6][k % 4];
            let eye = Eye { y, high: y / sky.radius, ..Eye::GATE };
            sky.at(1.765e9 + 7300.0 * k as f64, Some(AtEye::CLEAR), &eye, &mut hour);
            let land = sky.land_light(&hour, &eye, table, 0.0, 1.0);
            let told = |by: &mut Option<_>| sky.shine(&hour, &eye, (table, by), &land, [0.1, 0.12, 0.08], 1.0);
            let (new, again) = (told(&mut None), told(&mut kept));
            let bits = |s: &rules::heavens::ShineTold| [s.way, s.on, [s.wide; 3]].map(|v| v.map(f64::to_bits));
            assert_eq!(bits(&new), bits(&again), "{y} m up, hour {k}: {new:?} against {again:?}");
            lights.push(new.on);
        }
    }
    assert!(lights.iter().any(|l| l[0] > 1e-6) && lights[..12] != lights[12..24] && lights[..12] != lights[24..36], "each of the four lights otherwise");
}
