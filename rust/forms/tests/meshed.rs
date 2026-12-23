//! A species' trees against today's, meshed: each grown and meshed here from the very numbers today's game made it from (`species.jsonl`); what each mesh
//! tells of itself at both its levels (how many numbers, each column's sum, eight corners whole), its bounds, its crown, its leaf's and its bark's numbers
//! (`meshed.jsonl`, written by `tools/today/answers/meshed.ts`). A tree on plank roots is held to its growing, its leaf and its bark alone: its planks are
//! the Rust game's own since 2026-12-22 (the owner: "reshape the plank roots in Rust"), and what they take of its triangles changes its leaves. Its roots'
//! ends, ours too (ticket 108), are taken off first, and held to lie under level ground. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use std::collections::HashMap;

use forms::age::AGES;
use forms::mesh::STRIDE;
use forms::mesh::packed::{CORNER, Level};
use forms::mesh::tree::made;
use forms::species::Whole;
use serde_json::{Value, json};
use today::{Within, apart, lines};

/// A number as today's answers write it: one text has no word for, by its name.
fn num(v: f64) -> Value {
    if v.is_finite() { json!(v) } else { json!(format!("{v}").replace("inf", "Infinity")) }
}
fn nums(v: &[f64]) -> Value {
    Value::Array(v.iter().map(|x| num(*x)).collect())
}
/// A number made of all a mesh's bytes: the same only where every corner is the same to the bit.
fn bytes(all: impl Iterator<Item = u8>) -> u32 {
    all.fold(0x811c_9dc5u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
}
fn hash(a: &[f32]) -> u32 {
    bytes(a.iter().flat_map(|v| v.to_le_bytes()))
}
/// A level as the game keeps it, told as today's is.
fn kept(l: &Level) -> Value {
    let order = bytes(l.index.iter().flat_map(|i| i.to_le_bytes()));
    json!({ "corners": l.corners.len() / CORNER, "index": l.index.len(), "twigs": l.twigs, "hash": bytes(l.corners.iter().copied()), "order": order })
}
fn told(a: &[f32]) -> Value {
    let mut sums = [0f64; STRIDE];
    for (i, v) in a.iter().enumerate() {
        sums[i % STRIDE] += f64::from(*v);
    }
    let corners = a.len() / STRIDE;
    let some: Vec<Value> = if corners == 0 { Vec::new() } else { (0..8).map(|k| (k * (corners - 1)) / 7).map(|c| json!(a[c * STRIDE..(c + 1) * STRIDE])).collect() };
    json!({ "n": a.len(), "sums": sums, "some": some })
}

/// What a tree on plank roots is no longer held to: its corners, and what is told by them.
const BY_ITS_PLANKS: [&str; 7] = ["packed", "full", "mid", "crown", "crownSize", "centre", "radius"];
/// What some trees came to: those that are not today's, in words; how many without planks are today's to the bit, at each level; how many stand on planks.
#[derive(Default)]
struct Held {
    wrong: Vec<String>,
    same: [u32; 2],
    planked: u32,
    rooted: u32,
    took: f64,
}
fn held(trees: &[Value], species: &HashMap<(u64, String), Whole>) -> Held {
    let mut h = Held::default();
    for line in trees {
        let of = &species[&(line["world"].as_u64().unwrap(), line["kind"].as_str().unwrap().to_string())];
        let age = AGES.iter().find(|a| json!(a) == line["age"]).unwrap();
        let began = std::time::Instant::now();
        let mut ours = made(of, line["tree"].as_u64().unwrap() as u32, *age);
        h.took += began.elapsed().as_secs_f64();
        let ends = std::mem::take(&mut ours.tree.ends);
        for (level, (many, most)) in [&mut ours.tree.full, &mut ours.tree.mid].into_iter().zip(ends.into_iter().zip([210, 120])) {
            let under = level.drain(..many * STRIDE).as_slice().chunks_exact(STRIDE).all(|c| c[1] < 0.0);
            assert!(under && (many == 0 || many == most), "{} {}: {many} corners of roots' ends, under the ground: {under}", line["world"], line["kind"]);
            h.rooted += u32::from(many > 0);
        }
        let t = &ours.tree;
        let planked = of.genes.planks > 0.0;
        h.planked += u32::from(planked);
        let mut today = line.clone();
        for k in ["world", "kind", "age", "tree"] {
            today.as_object_mut().unwrap().remove(k);
        }
        // (Each mesh's own number apart: it says how many are the same to the bit, and is no fault where the last place of a few corners differs.)
        for (k, level) in [("full", &t.full), ("mid", &t.mid)].iter().enumerate() {
            let its = today[level.0].as_object_mut().unwrap().remove("hash");
            h.same[k] += u32::from(!planked && its == Some(json!(hash(level.1))));
        }
        let p = ours.packed();
        let mut here = json!({
            "packed": { "full": kept(&p.full), "mid": kept(&p.mid), "fit": p.fit, "top": p.top, "squash": p.squash },
            "tries": ours.tries, "tall": ours.tall, "perch": ours.perch, "end": ours.end, "full": told(&t.full), "mid": told(&t.mid), "bark": t.bark,
            "crown": nums(&t.crown), "crownSize": nums(&t.crown_size), "centre": t.centre, "radius": t.radius, "leaf": t.leaf, "barks": t.barks,
        });
        if planked {
            for k in BY_ITS_PLANKS {
                today.as_object_mut().unwrap().remove(k);
                here.as_object_mut().unwrap().remove(k);
            }
        }
        // (Corners are kept in 32 bits: a last place of the sums before is a seventh figure there.)
        let mut found = apart(&today, &here, Within { share: 2e-6, much: 2e-6 });
        // (As the game keeps it: whole numbers and numbers made of bytes, the same or not.)
        if !planked {
            found.extend(apart(&today["packed"], &here["packed"], Within { share: 1e-12, much: 0.0 }));
        }
        if !found.is_empty() {
            h.wrong.push(format!(
                "{} {} {age:?} {:?} tree {}: {}",
                line["world"],
                line["kind"],
                of.form,
                line["tree"],
                found.iter().take(4).cloned().collect::<Vec<_>>().join("; ")
            ));
        }
    }
    h
}

#[test]
fn a_species_trees_are_meshed_as_today_s() {
    let (Some(species), Some(trees)) = (lines("species.jsonl"), lines("meshed.jsonl")) else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let species: HashMap<(u64, String), Whole> =
        species.into_iter().map(|l| ((l["world"].as_u64().unwrap(), l["kind"].as_str().unwrap().to_string()), serde_json::from_value(l["species"].clone()).unwrap())).collect();
    // (On half the machine's threads.)
    let threads = std::thread::available_parallelism().map_or(2, |n| n.get() / 2).max(1);
    let parts: Vec<Held> = std::thread::scope(|s| {
        let all: Vec<_> = trees.chunks(trees.len().div_ceil(threads)).map(|some| s.spawn(|| held(some, &species))).collect();
        all.into_iter().map(|t| t.join().unwrap()).collect()
    });
    let wrong: Vec<&String> = parts.iter().flat_map(|p| &p.wrong).collect();
    let (same, took) = parts.iter().fold(([0, 0], 0.0), |(s, t), p| ([s[0] + p.same[0], s[1] + p.same[1]], t + p.took));
    let planked: u32 = parts.iter().map(|p| p.planked).sum();
    println!(
        "{} trees of {} are not today's; {planked} on planks; the others to the bit: {} in full, {} at their middle level; made in {:.0} ms each",
        wrong.len(),
        trees.len(),
        same[0],
        same[1],
        1000.0 * took / trees.len() as f64
    );
    let rooted: u32 = parts.iter().map(|p| p.rooted).sum();
    println!("{} of them on roots that go on into the ground", rooted / 2);
    assert!(rooted > trees.len() as u32, "{rooted} levels with roots' ends");
    assert!(planked > 0 && planked < trees.len() as u32 / 10, "{planked} on planks");
    assert_eq!(same, [trees.len() as u32 - planked; 2], "not all without planks are today's to the bit");
    assert!(wrong.is_empty(), "{} trees of {}:\n{}", wrong.len(), trees.len(), wrong.iter().take(40).map(|s| s.as_str()).collect::<Vec<_>>().join("\n"));
}
