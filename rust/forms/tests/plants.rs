//! The plants among the things against today's: each made here by its maker, from its seed and its numbers (`flora::kinds`, written from today's own
//! text); what each model tells of itself in full and at its middle level (how many numbers, each column's sum, eight corners whole; a number made of
//! all its bytes), its bounds, its crown, against `plants.jsonl` (`tools/today/answers/plants.ts`). Where today's answers are not at hand, nothing
//! is held.
#![allow(clippy::unwrap_used)]
use forms::flora::STRIDE;
use forms::flora::kinds::kinds;
use serde_json::{Value, json};
use today::{Within, apart, lines};

/// Numbers as today's answers write them: one text has no word for, by its name (a plant with no leaf has no crown).
fn nums(v: &[f64]) -> Value {
    Value::Array(v.iter().map(|x| if x.is_finite() { json!(x) } else { json!(format!("{x}").replace("inf", "Infinity")) }).collect())
}
fn hash(a: &[f32]) -> u32 {
    a.iter().flat_map(|v| v.to_le_bytes()).fold(0x811c_9dc5u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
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

#[test]
fn the_plants_among_the_things_are_today_s() {
    let Some(all) = lines("plants.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let ours = kinds();
    assert_eq!(ours.len(), all.len(), "as many plants as today's");
    let (mut wrong, mut same, began) = (Vec::new(), [0u32; 2], std::time::Instant::now());
    for (kind, line) in ours.iter().zip(&all) {
        assert_eq!(json!(kind.name), line["kind"]);
        let p = kind.plant();
        let mut today = line.clone();
        for k in ["kind", "flora", "maker", "seed"] {
            today.as_object_mut().unwrap().remove(k);
        }
        for (k, level) in [("full", &p.full), ("mid", &p.mid)].iter().enumerate() {
            let its = today[level.0].as_object_mut().unwrap().remove("hash");
            same[k] += u32::from(its == Some(json!(hash(level.1))));
        }
        let here = json!({ "scale": kind.scale, "full": told(&p.full), "mid": told(&p.mid), "bark": p.bark, "crown": nums(&p.crown), "crownSize": nums(&p.crown_size), "centre": p.centre, "radius": p.radius });
        let found = apart(&today, &here, Within { share: 2e-6, much: 2e-6 });
        if !found.is_empty() {
            wrong.push(format!("{} ({}): {}", kind.name, line["maker"], found.iter().take(3).cloned().collect::<Vec<_>>().join("; ")));
        }
    }
    println!("{} plants of {} are not today's; to the bit: {} in full, {} at their middle level; all made in {:.0} ms", wrong.len(), all.len(), same[0], same[1], 1000.0 * began.elapsed().as_secs_f64());
    assert!(wrong.is_empty(), "{} of {}:\n{}", wrong.len(), all.len(), wrong.join("\n"));
    assert_eq!(same, [all.len() as u32; 2], "not all are today's to the bit");
}

/// Every kind of thing: its number, the ball it fills, how big it is, the room a big one takes, the class its width is of; the tuft's model.
#[test]
fn the_things_kinds_are_today_s() {
    use forms::things::{KINDS, balls, class_of, room, size_of, sized, tuft};
    let Some(all) = lines("things.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let (balls, mut wrong) = (balls(), Vec::new());
    assert_eq!(all.len(), KINDS.len() + 1, "as many kinds as today's");
    for (k, line) in all.iter().take(KINDS.len()).enumerate() {
        let b = &balls[k];
        let classes: Vec<usize> = [0u32, 127].iter().map(|w| class_of(2.0 * b.radius * size_of(k, *w))).collect();
        let here = json!({ "kind": KINDS[k], "k": k, "centre": b.centre, "radius": b.radius, "sized": sized(k), "room": room(k), "classes": classes });
        let found = apart(line, &here, Within { share: 1e-12, much: 1e-12 });
        if !found.is_empty() {
            wrong.push(format!("{}: {}", KINDS[k], found.join("; ")));
        }
    }
    let model = tuft();
    assert_eq!(json!({ "kind": "tuft model", "n": model.len(), "hash": hash(&model) }), all[KINDS.len()], "the tuft");
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
