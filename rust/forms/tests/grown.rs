//! A species' trees against today's: each skeleton grown here from the very numbers today's game grew it from (`species.jsonl`), at its age, by its own
//! number; what it tells of itself, the sums of its joints and sixteen of them whole (`grown.jsonl`, written by `tools/today/answers/grown.ts`). Where
//! today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use std::collections::HashMap;

use forms::age::AGES;
use forms::grow::one::grown;
use forms::grow::{Joint, Skeleton};
use forms::species::Whole;
use serde_json::{Value, json};
use today::{LAST_PLACES, apart, lines};

/// What a skeleton tells of itself, as today's is written.
fn told(t: &Skeleton, tries: u32) -> Value {
    let (joints, n) = (&t.joints, t.joints.len());
    let sum = |f: &dyn Fn(&Joint) -> f64| joints.iter().fold(0.0, |s, j| s + f(j));
    let flag = |b: bool| if b { 1.0 } else { 0.0 };
    let sums = [
        sum(&|j| j.p[0]),
        sum(&|j| j.p[1]),
        sum(&|j| j.p[2]),
        sum(&|j| j.r),
        sum(&|j| f64::from(j.parent)),
        sum(&|j| f64::from(j.main)),
        sum(&|j| f64::from(j.order)),
        sum(&|j| f64::from(j.far)),
        sum(&|j| flag(j.bare)),
        sum(&|j| flag(j.broke)),
        sum(&|j| j.head),
        sum(&|j| j.sides.len() as f64),
    ];
    let some: Vec<Value> = (0..16)
        .map(|k| {
            let i = (k * (n - 1)) / 15;
            let mut j = serde_json::to_value(&joints[i]).unwrap();
            j["i"] = json!(i);
            j
        })
        .collect();
    let mut all = serde_json::to_value(Skeleton { joints: Vec::new(), ..t.clone() }).unwrap();
    let all = all.as_object_mut().unwrap();
    all.remove("joints");
    // (No break: today's writes an empty list where it looked for some, and nothing where it did not.)
    all.entry("cuts").or_insert(json!([]));
    all.extend([("n".to_string(), json!(n)), ("sums".to_string(), json!(sums)), ("some".to_string(), json!(some)), ("tries".to_string(), json!(tries))]);
    Value::Object(all.clone())
}

#[test]
fn a_species_trees_are_grown_as_today_s() {
    let (Some(species), Some(trees)) = (lines("species.jsonl"), lines("grown.jsonl")) else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let species: HashMap<(u64, String), Whole> =
        species.into_iter().map(|l| ((l["world"].as_u64().unwrap(), l["kind"].as_str().unwrap().to_string()), serde_json::from_value(l["species"].clone()).unwrap())).collect();
    // (On half the machine's threads: a tree takes some 46 ms to grow, as today's.)
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get() / 2).max(1);
    let per = trees.len().div_ceil(threads);
    let parts: Vec<Held> = std::thread::scope(|s| {
        let all: Vec<_> = trees.chunks(per).map(|some| s.spawn(|| held(some, &species))).collect();
        all.into_iter().map(|t| t.join().unwrap()).collect()
    });
    let (mut wrong, mut other, mut took, mut by_age) = (Vec::new(), 0, 0.0, HashMap::<String, (u32, u32)>::new());
    for part in parts {
        wrong.extend(part.wrong);
        (other, took) = (other + part.other, took + part.took);
        for (k, v) in part.by_age {
            let c = by_age.entry(k).or_insert((0, 0));
            (c.0, c.1) = (c.0 + v.0, c.1 + v.1);
        }
    }
    let mut by_age: Vec<_> = by_age.into_iter().filter(|(_, c)| c.1 > 0).collect();
    by_age.sort();
    println!("{other} trees of {} are not today's: {by_age:?}; grown in {:.1} ms each", trees.len(), 1000.0 * took / trees.len() as f64);
    assert!(wrong.is_empty(), "{other} trees of {}:\n{}", trees.len(), wrong.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
}

/// What some trees came to: those that are not today's, in words and by age and form; the seconds growing took.
struct Held {
    wrong: Vec<String>,
    other: u32,
    took: f64,
    by_age: HashMap<String, (u32, u32)>,
}
fn held(trees: &[Value], species: &HashMap<(u64, String), Whole>) -> Held {
    let mut h = Held { wrong: Vec::new(), other: 0, took: 0.0, by_age: HashMap::new() };
    for line in trees {
        let of = &species[&(line["world"].as_u64().unwrap(), line["kind"].as_str().unwrap().to_string())];
        let age = AGES.iter().find(|a| json!(a) == line["age"]).unwrap();
        let began = std::time::Instant::now();
        let ours = grown(of, line["tree"].as_u64().unwrap() as u32, *age);
        h.took += began.elapsed().as_secs_f64();
        let mut today = line.clone();
        for k in ["world", "kind", "age", "tree"] {
            today.as_object_mut().unwrap().remove(k);
        }
        today.as_object_mut().unwrap().entry("cuts").or_insert(json!([]));
        let found = apart(&today, &told(&ours.tree, ours.tries), LAST_PLACES);
        let count = h.by_age.entry(format!("{age:?} {:?}", of.form)).or_insert((0, 0));
        count.0 += 1;
        if !found.is_empty() {
            (h.other, count.1) = (h.other + 1, count.1 + 1);
            h.wrong.push(format!("{} {} {age:?} tree {}: {}", line["world"], line["kind"], line["tree"], found.iter().take(3).cloned().collect::<Vec<_>>().join("; ")));
        }
    }
    h
}
