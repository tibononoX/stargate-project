//! Twenty gates' symbol rings against today's, each from its address and its point of origin alone (`signs::ring_signs`, then `ring_mesh`): what each
//! mesh tells of itself (how many numbers, each column's sum, eight corners whole; a number made of all the bytes of its corners, of its triangles,
//! of its lines) against `originRings.jsonl`, written by `tools/today/answers/origin.ts`. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use forms::gate::signs::ring_signs;
use forms::gate::{CORNER, Mesh, ring_mesh};
use rules::ring::GateSymbols;
use serde_json::{Value, json};
use today::{Within, apart, lines};

fn bytes(all: impl Iterator<Item = u8>) -> u32 {
    all.fold(0x811c_9dc5u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
}
/// A mesh told as today's is.
fn told(m: &Mesh) -> Value {
    let a = &m.corners;
    let mut sums = [0f64; CORNER];
    for (i, v) in a.iter().enumerate() {
        sums[i % CORNER] += f64::from(*v);
    }
    let corners = a.len() / CORNER;
    let whole = |c: usize| a[c * CORNER..(c + 1) * CORNER].iter().map(|v| f64::from(*v)).collect::<Vec<f64>>();
    let some: Vec<Vec<f64>> = if corners == 0 { Vec::new() } else { (0..8).map(|k| (k * (corners - 1)) / 7).map(whole).collect() };
    let floats = |f: &[f32]| bytes(f.iter().flat_map(|v| v.to_le_bytes()));
    json!({ "n": a.len(), "sums": sums, "some": some, "triangles": m.triangles.len(), "count": m.count, "hash": floats(a), "order": bytes(m.triangles.iter().flat_map(|v| v.to_le_bytes())), "lines": floats(&m.lines) })
}

#[test]
fn the_rings_of_gates_are_today_s() {
    let Some(all) = lines("originRings.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let (mut wrong, mut same, began) = (Vec::new(), 0, std::time::Instant::now());
    for line in &all {
        let (address, poo) = (line["gate"]["address"].as_str().unwrap(), line["gate"]["poo"].as_u64().unwrap() as u32);
        let mesh = ring_mesh(&ring_signs(GateSymbols { address, poo }));
        let (here, mut today) = (told(&mesh), line.clone());
        today.as_object_mut().unwrap().remove("gate");
        let found = apart(&today, &here, Within { share: 0.0, much: 0.0 });
        if found.is_empty() && ["hash", "order", "lines"].iter().all(|h| here[h] == today[h]) {
            same += 1;
            continue;
        }
        println!("{address} {poo}: NOT today's: {}", found.iter().take(4).cloned().collect::<Vec<_>>().join("; "));
        wrong.push(format!("{address} {poo}"));
    }
    println!("{same} rings of {} are today's to the bit ({:.1} ms a ring)", all.len(), 1000.0 * began.elapsed().as_secs_f64() / all.len() as f64);
    assert!(wrong.is_empty(), "not today's: {}", wrong.join(", "));
}
