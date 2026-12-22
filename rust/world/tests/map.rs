//! A planet's map and its plan against today's TypeScript (tools/today/answers/maps.ts): every list and number of both, by name.
#![allow(clippy::unwrap_used)]

use std::path::{Path, PathBuf};

use base::jobs::Pool;
use rules::environment::seeded_planet;
use rules::system::star_system;
use today::{LAST_PLACES, Value, apart};
use world::map::{GlobeMap, MapPlan, gate_orbit_as_today, globe_plan};

const WORLDS: [&str; 9] = ["3000", "114", "41", "6", "86", "161", "107", "66", "3000-96"];

/// What is kept in git for a computer without the answers: one world's, its longest lists apart; and every list's sum.
fn kept() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/given/map")
}
/// A seed's map at so many cells a face's side, by its name in the answers: `3000`, at 32, or `3000-96`.
fn made(name: &str, pool: Option<&Pool>) -> (GlobeMap, MapPlan) {
    let (seed, size) = name.split_once('-').unwrap_or((name, "32"));
    let seed = seed.parse().unwrap();
    let env = seeded_planet(seed);
    let s = star_system(&env, seed);
    // (Its year as today's climate drew it: the orbits are our own since 2026-12-22, rules/tests/orbits.rs.)
    globe_plan(&env, seed, &s.planet, s.star.age, size.parse().unwrap(), &gate_orbit_as_today(&env, seed), pool)
}
fn told(name: &str) -> Value {
    let pool = Pool::new(4);
    let (map, plan) = made(name, Some(&pool));
    serde_json::json!({ "map": map, "plan": plan })
}

/// A list as the machine held it, by what its name ends with.
fn numbers(bytes: &[u8], name: &str) -> Vec<f64> {
    macro_rules! all {
        ($t:ty) => {
            bytes.chunks_exact(size_of::<$t>()).map(|b| <$t>::from_le_bytes(b.try_into().unwrap()) as f64).collect()
        };
    }
    match name.rsplit('.').next() {
        Some("f32") => all!(f32),
        Some("f64") => all!(f64),
        Some("i32") => all!(i32),
        Some("u16") => all!(u16),
        _ => all!(u8),
    }
}
/// What differs of a list, to the bit: text has no word for a number that is none.
fn other(name: &str, today: &[f64], ours: &Value) -> Option<String> {
    let Some(ours) = ours.as_array() else { return Some(format!("{name}: no such list here")) };
    if ours.len() != today.len() {
        return Some(format!("{name}: {} numbers today, {} here", today.len(), ours.len()));
    }
    let differs = |(a, b): (&f64, &Value)| b.as_f64().map_or(!a.is_nan(), |b| *a != b);
    let many = today.iter().zip(ours).filter(|p| differs(*p)).count();
    let k = today.iter().zip(ours).position(differs)?;
    Some(format!("{name}: {many} of {} differ, the first at {k}: {} today, {} here", today.len(), today[k], ours[k]))
}
/// Today's against ours, name by name; a list of numbers in a file is told there by that file's name.
fn walk(folder: &Path, today: &Value, ours: &Value, at: &str, wrong: &mut Vec<String>) {
    match today {
        Value::Object(names) => {
            let none = serde_json::Map::new();
            let mine = ours.as_object().unwrap_or(&none);
            wrong.extend(mine.keys().filter(|k| !names.contains_key(*k)).map(|k| format!("{at}{k}: here alone")));
            for (k, v) in names {
                walk(folder, v, ours.get(k).unwrap_or(&Value::Null), &format!("{at}{k}."), wrong);
            }
        }
        Value::String(file) if file.starts_with(at) => {
            // (One that is not kept has its sum, `every_list_is_today_s_by_its_sum`.)
            if let Ok(bytes) = std::fs::read(folder.join(file)) {
                wrong.extend(other(file, &numbers(&bytes, file), ours));
            }
        }
        _ => wrong.extend(apart(today, ours, LAST_PLACES).into_iter().take(3).map(|w| format!("{at}{w}"))),
    }
}

fn hold(text: &str, folder: &Path, name: &str) {
    let mut wrong = Vec::new();
    walk(folder, &serde_json::from_str(text).unwrap(), &told(name), "", &mut wrong);
    assert!(wrong.is_empty(), "seed {name}, {} of them:\n{}", wrong.len(), wrong.join("\n"));
}

#[test]
fn the_maps_are_today_s() {
    let Some(folder) = today::folder() else { return println!("the answers are not written out here: see `a_world_kept_is_today_s`") };
    for name in WORLDS {
        let lists = folder.join("maps").join(name);
        assert!(lists.join("plan.water.down.i32").exists(), "{name}: its lists are missing");
        hold(&today::text(&format!("maps/{name}.json")).unwrap(), &lists, name);
    }
}

#[test]
fn a_world_kept_is_today_s() {
    hold(&std::fs::read_to_string(kept().join("107.json")).unwrap(), &kept().join("107"), "107");
}

/// A list's sum (FNV-1a over its numbers as 64 bits), a zero the same whatever its sign, a number that is none always one.
fn sum(numbers: impl Iterator<Item = f64>) -> u64 {
    let bits = |v: f64| if v.is_nan() { 1 } else { (v + 0.0).to_bits() };
    numbers.fold(0xcbf2_9ce4_8422_2325, |h, v| (h ^ bits(v)).wrapping_mul(0x0100_0000_01b3))
}
/// Each list in a file of a world's answers, by its way: its file's name.
fn lists(v: &Value, at: &str, out: &mut Vec<String>) {
    match v {
        Value::Object(names) => names.iter().for_each(|(k, v)| lists(v, &format!("{at}{k}."), out)),
        Value::String(file) if file.starts_with(at) => out.push(file.clone()),
        _ => {}
    }
}

#[test]
fn every_list_is_today_s_by_its_sum() {
    let text = std::fs::read_to_string(kept().join("sums.txt")).unwrap();
    for name in WORLDS {
        let ours = told(name);
        let mine: Vec<[&str; 3]> = text.lines().map(|l| core::array::from_fn(|k| l.split(' ').nth(k).unwrap())).filter(|l| l[0] == name).collect();
        assert!(mine.len() > 50, "{name}: {} sums kept", mine.len());
        for [_, file, today] in mine {
            let way = format!("/{}", file[..file.rfind('.').unwrap()].replace('.', "/"));
            let list = ours.pointer(&way).and_then(Value::as_array).unwrap_or_else(|| panic!("{name}: no {way} here"));
            let sum = sum(list.iter().map(|v| v.as_f64().unwrap_or(f64::NAN)));
            assert_eq!(format!("{sum:016x}"), today, "{name}: {file}");
        }
    }
}

/// The sums kept against the answers they were made from; `STARGATE_KEEP` set, made from them again.
#[test]
fn the_sums_kept_are_the_answers() {
    let Some(folder) = today::folder() else { return };
    let mut out = String::new();
    for name in WORLDS {
        let mut files = Vec::new();
        lists(&today::value(&format!("maps/{name}.json")).unwrap(), "", &mut files);
        for file in files {
            let bytes = std::fs::read(folder.join("maps").join(name).join(&file)).unwrap();
            out += &format!("{name} {file} {:016x}\n", sum(numbers(&bytes, &file).into_iter()));
        }
    }
    let at = kept().join("sums.txt");
    if std::env::var_os("STARGATE_KEEP").is_some() {
        std::fs::write(&at, &out).unwrap();
    }
    assert!(std::fs::read_to_string(at).is_ok_and(|kept| kept.replace('\r', "") == out), "other answers than those the sums were made from");
}

#[test]
fn a_map_is_the_same_whoever_makes_it() {
    let pool = Pool::for_this_computer();
    let told = |who, pool| {
        let from = std::time::Instant::now();
        let made = made("3000-96", pool);
        println!("96 cells a face, {who}: {:.0} ms", from.elapsed().as_secs_f64() * 1000.0);
        serde_json::to_string(&made).unwrap()
    };
    assert!(told("alone", None) == told("the pool's threads with it", Some(&pool)));
}
