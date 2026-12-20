//! A world's rocks against today's: each form in each bedrock for some seeds, made here; what each mesh tells of itself, whole and in few faces (how
//! many numbers, each column's sum, eight corners whole; a number made of all its bytes, and of its triangles) against `rocks.jsonl`, written by
//! `tools/today/answers/rocks.ts`. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use forms::rocks::FORMS;
use forms::rocks::whole::{CORNER, Mesh, rocks_of};
use rules::environment::Rock;
use serde_json::{Value, json};
use today::{Within, apart, lines};

fn bytes(all: impl Iterator<Item = u8>) -> u32 {
    all.fold(0x811c_9dc5u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
}
/// A mesh told as today's is; and the two numbers made of all its bytes.
fn told(m: &Mesh) -> (Value, [u32; 2]) {
    let a = &m.corners;
    let mut sums = [0f64; CORNER];
    for (i, v) in a.iter().enumerate() {
        sums[i % CORNER] += f64::from(*v);
    }
    let corners = a.len() / CORNER;
    let some: Vec<Value> = if corners == 0 { Vec::new() } else { (0..8).map(|k| (k * (corners - 1)) / 7).map(|c| json!(a[c * CORNER..(c + 1) * CORNER])).collect() };
    let hashes = [bytes(a.iter().flat_map(|v| v.to_le_bytes())), bytes(m.triangles.iter().flat_map(|v| v.to_le_bytes()))];
    // (Its shape for whoever walks: its heights' bytes in a number, each piece's outline's and its peak's.)
    let floats = |f: &[f32]| bytes(f.iter().flat_map(|v| v.to_le_bytes()));
    let shape = m.shape.as_ref().map(|s| json!({ "half": s.half, "heights": floats(&s.heights), "pieces": s.pieces.iter().map(|p| json!([p.0.len(), floats(&p.0), floats(&p.1)])).collect::<Vec<_>>() }));
    (json!({ "n": a.len(), "sums": sums, "some": some, "triangles": m.triangles.len(), "shape": shape }), hashes)
}

#[test]
fn a_world_s_rocks_are_today_s() {
    let Some(all) = lines("rocks.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let mut outlines = (0u32, 0u32);
    let (mut wrong, mut same, mut made, began) = (Vec::new(), 0, 0, std::time::Instant::now());
    let mut kept: Option<(u64, String, forms::rocks::whole::Quarried)> = None;
    for line in &all {
        let (seed, name) = (line["seed"].as_u64().unwrap(), line["rock"].as_str().unwrap().to_string());
        if kept.as_ref().is_none_or(|k| k.0 != seed || k.1 != name) {
            let rock: Rock = serde_json::from_value(line["rock"].clone()).unwrap();
            kept = Some((seed, name.clone(), rocks_of(rock, seed as u32, line["tint"].as_f64().unwrap())));
            made += 1;
        }
        let q = &kept.as_ref().unwrap().2;
        let form = FORMS.iter().position(|f| format!("{f:?}").to_lowercase() == line["form"].as_str().unwrap()).unwrap();
        for (which, mesh) in [("full", q.full.get(form)), ("rough", q.rough.get(form))] {
            let mut today = line[which].clone();
            let Some(mesh) = mesh else {
                assert!(today.is_null(), "{seed} {name} {which}: today's has one");
                continue;
            };
            let (here, hashes) = told(mesh);
            let its = today.as_object_mut().unwrap();
            let (hash, order) = (its.remove("hash"), its.remove("order"));
            same += u32::from(hash == Some(json!(hashes[0])) && order == Some(json!(hashes[1])));
            // (A piece's outline: today's to the bit but where three of its points lie in a line to the last bit of sixty-four, which a sum's last
            // bit decides: one point more or less on a straight side. Counted apart; their number of pieces and their peaks are held.)
            let mut here = here;
            if let (Some(theirs), Some(ours)) = (today["shape"]["pieces"].as_array_mut(), here["shape"]["pieces"].as_array_mut()) {
                assert_eq!(theirs.len(), ours.len(), "{seed} {name} {which}: as many pieces");
                for (t, o) in theirs.iter_mut().zip(ours.iter_mut()) {
                    outlines.0 += 1;
                    // (Its peak likewise, where two of its corners are as high to the last bit.)
                    if t[2] != o[2] {
                        outlines.1 += 1;
                        t[2] = o[2].clone();
                    }
                    if t[0] != o[0] || t[1] != o[1] {
                        outlines.1 += 1;
                        assert!((t[0].as_i64().unwrap() - o[0].as_i64().unwrap()).abs() <= 6, "{seed} {name}: an outline of {} numbers, today's {}", o[0], t[0]);
                        (t[0], t[1]) = (o[0].clone(), o[1].clone());
                    }
                }
            }
            let found = apart(&today, &here, Within { share: 2e-6, much: 2e-6 });
            if !found.is_empty() {
                wrong.push(format!("{seed} {name} {} {which}: {}", line["form"], found.iter().take(3).cloned().collect::<Vec<_>>().join("; ")));
            }
        }
    }
    let meshes = all.iter().map(|l| 1 + usize::from(!l["rough"].is_null())).sum::<usize>();
    println!("{} meshes of {meshes} are not today's; to the bit: {same}; a world's rocks made in {:.0} ms", wrong.len(), 1000.0 * began.elapsed().as_secs_f64() / f64::from(made.max(1)));
    println!("{} outlines of {} are a point or two off today's", outlines.1, outlines.0);
    assert!(outlines.1 * 30 < outlines.0, "too many outlines are not today's");
    assert!(wrong.is_empty(), "{} of {meshes}:\n{}", wrong.len(), wrong.iter().take(40).cloned().collect::<Vec<_>>().join("\n"));
    assert_eq!(same as usize, meshes, "not all are today's to the bit");
}

/// The rocks' grain: its two blocks, to the byte.
#[test]
fn the_rocks_grain_is_today_s() {
    let Some(all) = lines("grain.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let began = std::time::Instant::now();
    let [relief, marks] = forms::rocks::grain::grain_blocks();
    println!("the grain in {:.0} ms", 1000.0 * began.elapsed().as_secs_f64());
    assert_eq!(json!({ "relief": bytes(relief.iter().copied()), "marks": bytes(marks.iter().copied()), "n": relief.len() }), all[0]);
    assert_eq!(forms::rocks::grain::smaller(&relief, 64).len(), 4 * 32 * 32 * 32);
}
