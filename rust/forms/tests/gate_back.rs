//! The gate's side and its back against today's: a ninth of each, made here; what each tells of itself (how many numbers, each column's sum, eight
//! corners whole; a number made of all the bytes of its corners, of its triangles, of its lines) against `gateBack.jsonl`, written by
//! `tools/today/answers/gateBack.ts`. Where a mesh is not today's to the bit, how many of its numbers differ and by how much at most is said, from
//! today's whole (`gateBack/`): a last place in three corners is let (1e-12), nothing more. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use forms::gate::{CORNER, Mesh, back_mesh, side_mesh};
use serde_json::{Value, json};
use today::{Within, apart, lines, list};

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
/// How far a list of ours is from today's whole: how many numbers differ, and by how much at most. None: not as many, or today's is not at hand.
fn off<T: base::bytemuck::Pod + PartialEq + Into<f64>>(file: &str, ours: &[T]) -> Option<(usize, f64)> {
    let theirs = list::<T>(file).filter(|theirs| theirs.len() == ours.len())?;
    let apart: Vec<f64> = theirs.iter().zip(ours).filter(|(a, b)| a != b).map(|(a, b)| ((*a).into() - (*b).into()).abs()).collect();
    Some((apart.len(), apart.iter().fold(0f64, |m, d| m.max(*d))))
}

/// The side's and the back's: the back's to the bit; the side's too, but three numbers of its 70,911: the way out of one flat triangle of a plate of
/// the collar, towards the gate's front, which is 0 but for what is lost in the sums (-3.2e-14 today's) and comes out another nothing here, by
/// 4.8e-14 at most (V8's sine against libm's, a last place, where the plate is turned). Those are held to 1e-12, and to be no more than three.
#[test]
fn the_gate_s_side_and_back_are_today_s() {
    let Some(all) = lines("gateBack.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let (mut wrong, mut same) = (Vec::new(), 0);
    for line in &all {
        let (name, began) = (line["name"].as_str().unwrap(), std::time::Instant::now());
        let mesh = if name == "side" { side_mesh() } else { back_mesh() };
        let took = 1000.0 * began.elapsed().as_secs_f64();
        let (here, mut today) = (told(&mesh), line.clone());
        today.as_object_mut().unwrap().remove("name");
        let hashes = ["hash", "order", "lines"].map(|h| here[h] == today[h]);
        if hashes == [true; 3] && apart(&today, &here, Within { share: 0.0, much: 0.0 }).is_empty() {
            same += 1;
            println!("{name}: today's to the bit ({} corners, {} triangles, {} lines; {took:.1} ms)", mesh.corners.len() / CORNER, mesh.triangles.len() / 3, mesh.count);
            continue;
        }
        // (Not today's: how far, from today's whole. A last place in a few corners is let, nothing in the triangles or the lines.)
        let far = [
            off(&format!("gateBack/{name}.corners.f32"), &mesh.corners),
            off(&format!("gateBack/{name}.triangles.u16"), &mesh.triangles),
            off(&format!("gateBack/{name}.lines.f32"), &mesh.lines),
        ];
        let mut said = apart(&today, &here, Within { share: 0.0, much: 0.0 }).into_iter().take(3).collect::<Vec<_>>();
        said.push(format!("corners, triangles, lines (how many numbers differ, by how much at most): {far:?}"));
        let near = matches!(far, [Some((many, most)), Some((0, _)), Some((0, _))] if many <= 3 && most <= 1e-12);
        if near && here["n"] == today["n"] && here["triangles"] == today["triangles"] && here["count"] == today["count"] {
            println!(
                "{name}: today's but for a last place ({} corners, {} triangles, {} lines; {took:.1} ms)\n  {}",
                mesh.corners.len() / CORNER,
                mesh.triangles.len() / 3,
                mesh.count,
                said.join("\n  ")
            );
            continue;
        }
        println!("{name}: NOT today's\n  {}", said.join("\n  "));
        wrong.push(name.to_string());
    }
    println!("{same} meshes of {} are today's to the bit", all.len());
    assert_eq!(all.len(), 2, "the side and the back");
    assert!(same >= 1, "the back is today's to the bit");
    assert!(wrong.is_empty(), "not today's: {}", wrong.join(", "));
}
