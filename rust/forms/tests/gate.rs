//! The gate's meshes against today's: a ninth of its frame, a blade of its iris, the pieces its back is made of too, six gates' symbol rings, made
//! here; what each tells of itself (how many numbers, each column's sum, eight corners whole; a number made of all the bytes of its corners, of its
//! triangles, of its lines) against `gate3d.jsonl`, written by `tools/today/answers/gate3d.ts`. Where a mesh is not today's to the bit, how many of
//! its numbers differ and by how much at most is said, from today's whole (`gate3d/`). Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use forms::gate::carving::{PLATES_LEFT, PLATES_RIGHT};
use forms::gate::layout::{maze_at, rim_at, swing_for};
use forms::gate::ring::Relief;
use forms::gate::signs::{Edge, origin_sign, sign_box, sign_of};
use forms::gate::{Build, CORNER, Mesh, V2, blade_edges, blade_mesh, chevron, cut_angle, frame, maze, past_edge, raise, rim, ring_mesh, sector_mesh, side_mesh, back_mesh, joined, JOINED, stone};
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
/// How far a list of ours is from today's whole: how many numbers differ, and by how much at most.
fn off<T: base::bytemuck::Pod + PartialEq + Into<f64>>(file: &str, ours: &[T]) -> String {
    let Some(theirs) = list::<T>(file) else { return format!("{file}: today's whole is not at hand") };
    if theirs.len() != ours.len() {
        return format!("{file}: {} numbers today, {} here", theirs.len(), ours.len());
    }
    let apart: Vec<f64> = theirs.iter().zip(ours).filter(|(a, b)| a != b).map(|(a, b)| ((*a).into() - (*b).into()).abs()).collect();
    format!("{file}: {} numbers of {} differ, by {:e} at most", apart.len(), ours.len(), apart.iter().fold(0f64, |m, d| m.max(*d)))
}

/// The pieces the gate's back is made of too, asked for as `gate3d.ts` does.
fn pieces() -> Mesh {
    let mut b = Build::default();
    for side in [-1.0, 1.0] {
        chevron::arm(&mut b, side, false);
        chevron::wedge(&mut b, side, false, &|y| 0.05 + 0.01 * y);
        maze::plates(&mut b, if side > 0.0 { PLATES_LEFT } else { PLATES_RIGHT }, &maze_at, -1.0);
        frame::frame(&mut b, side);
        chevron::shoulder(&mut b, side);
    }
    chevron::foot(&mut b);
    rim::rim(&mut b, &|r| 0.02 - rim_at(r), true);
    let edges = [Edge { hole: false, at: vec![[0.0, 0.0], [10.0, 0.0], [10.0, 8.0], [0.0, 8.0]] }, Edge { hole: true, at: vec![[3.0, 2.0], [7.0, 2.0], [7.0, 6.0], [3.0, 6.0]] }];
    let relief = Relief { low: 0.0, high: 0.003, fine: 0.5, bevel: 0.3, edge: 0.0 };
    raise(&mut b, &edges, &|[x, y]: V2, up: f64| [0.001 * x, 0.9 - up, 0.001 * y], &relief, 5.0, [0.0, -1.0, 0.0], 6.0);
    b.done()
}

type Shapes = Vec<(Vec<V2>, Option<Vec<V2>>)>;
/// A gate's own point of origin as today's drew it: each shape's outline, and its hole's.
fn shapes(origin: &Value) -> Shapes {
    let places = |v: &Value| serde_json::from_value::<Vec<V2>>(v.clone()).unwrap();
    origin.as_array().unwrap().iter().map(|s| (places(&s["at"]), (!s["hole"].is_null()).then(|| places(&s["hole"])))).collect()
}
/// A gate's ring from what today's line says of it: each slot's letter, none for its own point of origin.
fn ring(line: &Value) -> Mesh {
    let sign = |letter: &Value| letter.as_str().map_or_else(|| origin_sign(&shapes(&line["origin"])), |l| sign_of(l.chars().next().unwrap()));
    ring_mesh(&line["letters"].as_array().unwrap().iter().map(sign).collect::<Vec<_>>())
}

#[test]
fn the_gate_s_meshes_are_today_s() {
    let Some(all) = lines("gate3d.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let (mut wrong, mut same) = (Vec::new(), 0);
    for line in &all {
        let (name, began) = (line["name"].as_str().unwrap(), std::time::Instant::now());
        // (Its ninth of the frame has its scales in one clean bend since 2026-12-25, today's in five straight bits: `a_scale_is_smooth_but_for_its_fold`; the rest of it is held with "pieces".)
        if name == "sector" {
            continue;
        }
        let mesh = match name {
            "sector" => sector_mesh(),
            "blade" => blade_mesh(),
            "pieces" => pieces(),
            _ => ring(line),
        };
        let took = 1000.0 * began.elapsed().as_secs_f64();
        let (here, mut today) = (told(&mesh), line.clone());
        for more in ["name", "gate", "letters", "origin"] {
            today.as_object_mut().unwrap().remove(more);
        }
        let hashes = ["hash", "order", "lines"].map(|h| here[h] == today[h]);
        if hashes == [true; 3] && apart(&today, &here, Within { share: 0.0, much: 0.0 }).is_empty() {
            same += 1;
            println!("{name}: today's to the bit ({} corners, {} triangles, {} lines; {took:.1} ms)", mesh.corners.len() / CORNER, mesh.triangles.len() / 3, mesh.count);
            continue;
        }
        // (Not today's: how far, from today's whole.)
        let mut said = apart(&today, &here, Within { share: 0.0, much: 0.0 }).into_iter().take(3).collect::<Vec<_>>();
        said.push(off(&format!("gate3d/{name}.corners.f32"), &mesh.corners));
        said.push(off(&format!("gate3d/{name}.triangles.u16"), &mesh.triangles));
        said.push(off(&format!("gate3d/{name}.lines.f32"), &mesh.lines));
        println!("{name}: NOT today's\n  {}", said.join("\n  "));
        wrong.push(name.to_string());
    }
    println!("{same} meshes of {} are today's to the bit", all.len());
    assert!(wrong.is_empty(), "not today's: {}", wrong.join(", "));
}

/// How many numbers two answers hold, how many of them differ, and by how much at most; their shapes must be the same.
fn tally(today: &Value, ours: &Value, sum: &mut (usize, usize, f64)) {
    match (today, ours) {
        (Value::Array(a), Value::Array(b)) => {
            assert_eq!(a.len(), b.len(), "as many");
            a.iter().zip(b).for_each(|(a, b)| tally(a, b, sum));
        }
        (Value::Object(a), Value::Object(b)) => {
            assert_eq!(a.len(), b.len(), "as many names");
            a.iter().for_each(|(k, v)| tally(v, &b[k], sum));
        }
        (Value::Number(a), Value::Number(b)) => {
            let (a, b) = (a.as_f64().unwrap(), b.as_f64().unwrap());
            *sum = (sum.0 + 1, sum.1 + usize::from(a.to_bits() != b.to_bits()), sum.2.max((a - b).abs()));
        }
        // (Text has no word for a 0 below 0: out.ts writes it so.)
        (Value::String(a), Value::Number(b)) if a == "-0" => {
            *sum = (sum.0 + 1, sum.1 + usize::from(b.as_f64() != Some(0.0) || b.as_f64().is_some_and(f64::is_sign_positive)), sum.2)
        }
        _ => assert_eq!(today, ours),
    }
}
fn edges(pieces: &[Vec<Edge>]) -> Value {
    json!(pieces.iter().map(|p| p.iter().map(|e| json!({ "at": e.at, "hole": e.hole })).collect::<Vec<_>>()).collect::<Vec<_>>())
}

/// The frame's scales: over each side of its fold the way out turns little by little, never by a jump; at the fold it does, sharply.
#[test]
fn a_scale_is_smooth_but_for_its_fold() {
    let mut b = Build::default();
    frame::scale(&mut b, [[0.0, 0.0125, 0.0], [0.0377, 0.0125, 0.0], [0.0377, 0.0, 0.0], [0.0, 0.0, 0.0]], 0.0042, stone::RIDGE, [14, 4]);
    let mesh = b.done();
    let corners: Vec<&[f32]> = mesh.corners.chunks_exact(CORNER).collect();
    let dot = |a: &[f32], b: &[f32]| a[3] * b[3] + a[4] * b[4] + a[5] * b[5];
    let turned = |x: f32| x.min(1.0).acos().to_degrees();
    // (Four corners a piece, one side of the fold, then the other.)
    let (mut most, mut placed) = (1f32, std::collections::HashMap::<[u32; 2], Vec<&[f32]>>::new());
    for piece in corners.chunks_exact(4) {
        for (k, c) in piece.iter().enumerate() {
            most = most.min(dot(c, piece[(k + 1) % 4]));
            placed.entry([c[0].to_bits(), c[1].to_bits()]).or_default().push(c);
        }
    }
    let (mut folded, mut sharpest) = (0, 1f32);
    for met in placed.values() {
        let least = met.iter().map(|c| dot(met[0], c)).fold(1f32, f32::min);
        if least < 0.999 {
            folded += 1;
            sharpest = sharpest.min(least);
        }
    }
    println!("a piece turns by {:.0} degrees at most, the fold by {:.0}, at {folded} places", turned(most), turned(sharpest));
    assert!(most > 0.8 && (8..=15).contains(&folded) && sharpest < 0.3, "{most} {folded} {sharpest}");
    let whole = sector_mesh();
    println!("the ninth: {} corners, {} triangles, {} lines", whole.corners.len() / CORNER, whole.triangles.len() / 3, whole.count);
    assert!(whole.corners.len() / CORNER < usize::from(u16::MAX), "each corner has a number");
}

/// The engraved lines as they are drawn: a hole's six pieces go round a circle, a corner stays one, and what meets does so at one place, each told of the other.
#[test]
fn engraved_curves_are_smooth_and_meet() {
    let six = |k: u32| (f64::from(k % 6) * std::f64::consts::PI / 3.0).sin_cos();
    let mut b = Build::default();
    let (c, r) = ([0.1, 0.92], 0.002);
    b.line(&(0..=6).map(|k| [c[0] + r * six(k).0, c[1] + r * six(k).1, 0.05]).collect::<Vec<_>>(), -0.0005, 0.4, 0.0);
    let round = joined(&b.done().lines);
    assert!(round.len() / JOINED >= 18, "{} pieces of six", round.len() / JOINED);
    for l in round.chunks_exact(JOINED) {
        let off = (f64::from(l[0]) - c[0]).hypot(f64::from(l[1]) - c[1]) - r;
        assert!(off.abs() < 3e-6, "{off:e} off its circle");
        assert!([l[9], l[10]] != [l[0], l[1]] && [l[12], l[13]] != [l[2], l[3]], "it goes on at both ends");
    }
    // A square corner, and a line that is no curve: as they were.
    let mut b = Build::default();
    b.line(&[[0.0, 0.0, 0.0], [0.1, 0.0, 0.0], [0.1, 0.1, 0.0]], -0.0005, 0.4, 0.0);
    b.line(&[[0.5, 0.0, 0.0], [0.6, 0.0, 0.0], [0.7, 0.05, 0.0]], 0.0005, 0.4, 0.0);
    let kept = joined(&b.done().lines);
    assert_eq!(kept.len() / JOINED, 4);
    assert_eq!(kept[9..JOINED], [0.0, 0.0, 0.0, 0.1, 0.1, 0.0], "none before it, the corner's other side after it");
    // The gate's own: how many more, and none turning more than a little from one piece of a curve to the next.
    for (name, mesh) in [("sector", sector_mesh()), ("side", side_mesh()), ("back", back_mesh())] {
        let all = joined(&mesh.lines);
        println!("{name}: {} lines drawn as {}", mesh.count, all.len() / JOINED);
        assert!(all.iter().all(|x| x.is_finite()) && all.len() / JOINED >= mesh.count);
    }
}

/// Each sign as it lies on the ring, and three gates' own points of origin: every number of their edges, in 64 bits.
#[test]
fn the_ring_s_signs_are_today_s() {
    let Some(all) = lines("gate3dSigns.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let mut sum = (0, 0, 0.0);
    for line in &all {
        let before = sum.1;
        if let Some(letter) = line["letter"].as_str().and_then(|l| l.chars().next()) {
            tally(&line["pieces"], &edges(&sign_of(letter)), &mut sum);
            let [w, h] = sign_box(letter);
            tally(&line["box"], &json!({ "w": w, "h": h }), &mut sum);
        } else {
            tally(&line["pieces"], &edges(&origin_sign(&shapes(&line["origin"]))), &mut sum);
        }
        if sum.1 != before {
            println!("{}{}: {} numbers differ", line["letter"], line["address"], sum.1 - before);
        }
    }
    println!("{} signs: {} numbers of {} differ, by {:e} at most", all.len(), sum.1, sum.0, sum.2);
    assert_eq!(sum.1, 0, "not today's to the bit");
}

/// The measures worked out: where the frame's cut crosses a circle, a cut past the edge, a blade's edges, how far the blades have swung in.
#[test]
fn the_gate_s_measures_are_today_s() {
    let Some(all) = lines("gate3dNumbers.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let radii = [0.9, 0.9128, 0.911, 0.9255, 0.9261, 0.944, 0.963, 0.982, 0.994, 0.9985, 1.0];
    let past = [[8.9, 7.9], [17.5, 16.4], [-17.4, -16.5]].map(|[a0, a1]| past_edge(a0, a1));
    let blades: Vec<V2> = (0..41).map(|i| blade_edges(-3.0 + f64::from(i) * 2.3)).collect();
    let swung: Vec<f64> = (0..23).map(|i| swing_for(1.02 - f64::from(i) * 0.05)).collect();
    let here = json!({ "cutAngle": radii.map(cut_angle), "pastEdge": past, "bladeEdges": blades, "swingFor": swung });
    let mut sum = (0, 0, 0.0);
    tally(&all[0], &here, &mut sum);
    println!("{} numbers of {} differ, by {:e} at most", sum.1, sum.0, sum.2);
    assert_eq!(sum.1, 0, "not today's to the bit");
}
