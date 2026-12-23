//! A gate's ring and its own point of origin against today's (`tools/today/answers/origin.ts`): for Earth's gate, Abydos's and 200 made up, which signs
//! the ring bears, where each stands, where its own is on the DHD, the address's number and its point of origin, whole (`origin.jsonl`); for 4000 more
//! addresses their point of origin, whole (`originMore.jsonl`). The rules to the bit; a point of origin's shapes as many and as long, its numbers to their
//! last places (`LAST_PLACES`), and how many are not to the bit is said. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use rules::origin::{OriginShape, address_seed, origin_of};
use rules::ring::{GateSymbols, KeyRing, origin_key, ring_angle_of, ring_of, ring_slot_of};
use serde_json::{Value, json};
use today::lines;

/// Today's numbers, in the order they are told (a `-0` is told by its name).
fn numbers(v: &Value, into: &mut Vec<f64>) {
    match v {
        Value::Array(all) => all.iter().for_each(|v| numbers(v, into)),
        Value::String(s) if s == "-0" => into.push(-0.0),
        Value::Null => {}
        _ => into.push(v.as_f64().unwrap()),
    }
}
/// A point of origin's numbers, a shape after another: its outline, then its hole's.
fn flat(shapes: &[OriginShape]) -> Vec<f64> {
    shapes.iter().flat_map(|(at, hole)| at.iter().chain(hole.iter().flatten()).flatten().copied()).collect()
}
/// How many of ours are not today's to the bit, and by how much at most.
fn off(today: &[f64], ours: &[f64]) -> (usize, f64) {
    let apart = today.iter().zip(ours).filter(|(a, b)| a.to_bits() != b.to_bits());
    apart.fold((0, 0.0), |(n, most), (a, b)| (n + 1, f64::max(most, (a - b).abs())))
}
/// How far a point of origin's number may be from today's: its last places (a square 100 wide: two of them are 1.4e-14). V8's sine and cosine and
/// ours (`base::sums`, libm's) part by one last place on some 9 numbers in 1,000; with V8's own in their place, every number here is today's to the bit.
const LAST_PLACES: f64 = 1e-12;
/// What is counted: points of origin, those not today's to the bit; their numbers, those not today's to the bit; their shapes, those with a hole.
#[derive(Default)]
struct Counted {
    origins: [usize; 2],
    numbers: [usize; 2],
    shapes: [usize; 2],
    most: f64,
}
/// An address's point of origin against today's: its shapes as many and as long, its numbers to their last places. What is wrong, said.
fn drawn_as_today(address: &str, today: &Value, counted: &mut Counted) -> Option<String> {
    let (shapes, today) = (origin_of(address), today.as_array().unwrap());
    let as_today = today.len() == shapes.len() && today.iter().zip(&shapes).all(|(t, o)| t["at"].as_array().unwrap().len() == o.0.len() && t["hole"].is_null() == o.1.is_none());
    let mut drawn = Vec::new();
    today.iter().for_each(|t| {
        numbers(&t["at"], &mut drawn);
        numbers(&t["hole"], &mut drawn);
    });
    let ours = flat(&shapes);
    if !as_today || drawn.len() != ours.len() {
        return Some(format!("{address} origin: {} shapes of {} numbers here, today's {} of {}", shapes.len(), ours.len(), today.len(), drawn.len()));
    }
    let (n, most) = off(&drawn, &ours);
    counted.origins = [counted.origins[0] + 1, counted.origins[1] + usize::from(n > 0)];
    counted.numbers = [counted.numbers[0] + drawn.len(), counted.numbers[1] + n];
    counted.shapes = [counted.shapes[0] + today.len(), counted.shapes[1] + today.iter().filter(|t| !t["hole"].is_null()).count()];
    counted.most = counted.most.max(most);
    (most > LAST_PLACES).then(|| format!("{address} origin: {n} numbers of {} are not today's, by {most:e} at most", ours.len()))
}
fn said(what: &str, c: &Counted, began: std::time::Instant) {
    let took = 1000.0 * began.elapsed().as_secs_f64() / c.origins[0].max(1) as f64;
    println!("{what}: {} points of origin of {} are not today's to the bit: {} numbers of {}, by {:e} at most", c.origins[1], c.origins[0], c.numbers[1], c.numbers[0], c.most);
    println!("  ({} shapes, {} with a hole; {took:.2} ms a point of origin)", c.shapes[0], c.shapes[1]);
}

#[test]
fn rings_and_points_of_origin_are_today_s() {
    let Some(all) = lines("origin.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let (mut wrong, mut counted, began) = (Vec::new(), Counted::default(), std::time::Instant::now());
    for line in &all {
        let (address, poo) = (line["gate"]["address"].as_str().unwrap(), line["gate"]["poo"].as_u64().unwrap() as u32);
        let gate = GateSymbols { address, poo };
        let ring = ring_of(gate);
        let slots: Vec<i64> = [1, 2, 20, 39, 40, 41].iter().map(|id| ring_slot_of(gate, *id).map_or(-1, |s| s as i64)).collect();
        let key = origin_key(gate).map(|(ring, before)| json!({ "ring": if ring == KeyRing::Outer { "outer" } else { "inner" }, "before": before }));
        let rules = json!({ "seed": address_seed(address), "ring": ring, "slots": slots, "key": key });
        for name in ["seed", "ring", "slots", "key"] {
            if rules[name] != line[name] {
                wrong.push(format!("{address} {poo} {name}: {} here, today's {}", rules[name], line[name]));
            }
        }
        let mut angles = Vec::new();
        numbers(&line["angles"], &mut angles);
        let ours: Vec<f64> = ring.iter().map(|id| ring_angle_of(gate, *id)).collect();
        if angles.len() != ours.len() || off(&angles, &ours).0 > 0 {
            wrong.push(format!("{address} {poo} angles: {} of {} are not today's", off(&angles, &ours).0, angles.len()));
        }
        wrong.extend(drawn_as_today(address, &line["origin"], &mut counted));
    }
    println!("{} gates: their rings, slots, turns, keys and addresses' numbers are today's to the bit but {}", all.len(), wrong.len());
    said("their own", &counted, began);
    assert!(wrong.is_empty(), "{} are not today's:\n{}", wrong.len(), wrong.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
}

#[test]
fn more_points_of_origin_are_today_s() {
    let Some(all) = lines("originMore.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let (mut counted, began) = (Counted::default(), std::time::Instant::now());
    let wrong: Vec<String> = all.iter().filter_map(|line| drawn_as_today(line["address"].as_str().unwrap(), &line["origin"], &mut counted)).collect();
    said("more addresses", &counted, began);
    assert!(wrong.is_empty(), "{} are not today's:\n{}", wrong.len(), wrong.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
}
