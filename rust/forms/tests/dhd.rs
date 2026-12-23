//! The DHD against today's: its keys and its mesh for some planets, made here, and what its rules answer where today's were asked, against `dhd.jsonl`,
//! written by `tools/today/answers/dhd.ts`. All to the bit: a mesh by a number made of all its bytes, and where that differs, by how many of its
//! numbers and how far (`dhd/<name>.corners.f32`). Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use forms::dhd::layout::{DhdKey, HEAD, KEY_HEIGHT, KeyGlyph, MAX_KEYS, OVAL_DISH, OVAL_RIM, Ring, around, dhd_glyphs, dhd_keys, dial_height, dome_outline, key_outline, on_oval};
use forms::dhd::look::{CharacterLight, DhdLight, Glow, Sunlight, dome_of, look_of, panel_light, standing_light};
use forms::dhd::mesh::{ARM_END, DHD_CORNER, DIAL_FOOT_R, DIAL_FOOT_Y, DOME_BASE, DOME_RISE, LEAN, PART, SHADE, STANDS, dhd_mesh, feet_at, rim_at, upright};
use forms::dhd::place::{DhdPlace, Eye, at_dhd, dhd_block, dhd_clear, dhd_cover, dhd_place, head_outline, standing_outline, standing_pose, to_head, to_world};
use forms::dhd::pose::{Rect, box_of, eye_of_pose, pose_from, pose_matrix, posed, round, within};
use forms::dhd::rise::{Rise, SHOWN};
use forms::dhd::symbols::{ATLAS_ACROSS, ATLAS_CELL, ATLAS_DOWN, KeySymbol, ink_box, solid, symbol_of};
use rules::gate::GateState;
use serde_json::{Value, json};
use today::{lines, list};

fn bytes(all: impl Iterator<Item = u8>) -> u32 {
    all.fold(0x811c_9dc5u32, |h, b| (h ^ u32::from(b)).wrapping_mul(0x0100_0193))
}
/// A number of today's (what text has no number for by its name, out.ts `plain`).
fn num(v: &Value) -> f64 {
    match v {
        Value::String(s) => match s.as_str() {
            "-0" => -0.0,
            "Infinity" => f64::INFINITY,
            "-Infinity" => f64::NEG_INFINITY,
            _ => f64::NAN,
        },
        _ => v.as_f64().unwrap(),
    }
}
fn nums<const N: usize>(v: &Value) -> [f64; N] {
    std::array::from_fn(|k| num(&v[k]))
}
fn named<const N: usize>(v: &Value, names: [&str; N]) -> [f64; N] {
    names.map(|n| num(&v[n]))
}
/// What is not today's: what differs otherwise than in a number's last places (too far, or no number), and the numbers that are not today's to the bit, by
/// the name of their answer, how many and the most by which one is off, as a share of it.
#[derive(Default)]
struct Found {
    wrong: Vec<String>,
    off: std::collections::BTreeMap<String, (usize, f64)>,
}
/// Ours against today's, to the bit: what differs, with the way to it.
fn same(today: &Value, ours: &Value, at: &str, out: &mut Found) {
    let number = |v: &Value| v.is_number() || matches!(v.as_str(), Some("-0" | "Infinity" | "-Infinity" | "NaN"));
    match (today, ours) {
        _ if number(today) && number(ours) => {
            let (a, b) = (num(today), num(ours));
            if a.to_bits() != b.to_bits() && !(a.is_nan() && b.is_nan()) {
                let share = (a - b).abs() / a.abs().max(b.abs());
                let name = at.split(['.', '[']).next().unwrap_or(at).to_string();
                let had = out.off.entry(name).or_default();
                *had = (had.0 + 1, had.1.max(share));
                // (The last places alone: a sine's or a cosine's last bit, which libm's and V8's do not always share, and what a few sums make of it.)
                if !((a - b).abs() <= 1e-12f64.max(1e-11 * a.abs().max(b.abs()))) {
                    out.wrong.push(format!("{at}: {a:?} today, {b:?} here"));
                }
            }
        }
        (Value::Object(a), Value::Object(b)) => {
            let names: std::collections::BTreeSet<&String> = a.keys().chain(b.keys()).collect();
            for k in names {
                same(a.get(k).unwrap_or(&Value::Null), b.get(k).unwrap_or(&Value::Null), &format!("{at}.{k}"), out);
            }
        }
        (Value::Array(a), Value::Array(b)) => {
            if a.len() != b.len() {
                out.wrong.push(format!("{at}: {} of them today, {} here", a.len(), b.len()));
            }
            for (k, (a, b)) in a.iter().zip(b).enumerate() {
                same(a, b, &format!("{at}[{k}]"), out);
            }
        }
        _ if today == ours => {}
        _ => out.wrong.push(format!("{at}: {} today, {} here", today.to_string().chars().take(80).collect::<String>(), ours.to_string().chars().take(80).collect::<String>())),
    }
}
/// What of a line is not today's: each named answer of ours against the line's.
fn held(line: &Value, ours: Value, found: &mut Found, k: usize) {
    let before = found.wrong.len();
    for (name, v) in ours.as_object().unwrap() {
        same(&line[name], v, name, found);
    }
    for w in &mut found.wrong[before..] {
        *w = format!("line {k} ({}): {w}", line["what"]);
    }
}

/// A mesh told as today's is; and the two numbers made of all its bytes.
fn told(corners: &[f32], triangles: &[u16], wide: usize) -> (Value, [u32; 2]) {
    let mut sums = vec![0f64; wide];
    for (i, v) in corners.iter().enumerate() {
        sums[i % wide] += f64::from(*v);
    }
    let n = corners.len() / wide;
    let some: Vec<Vec<f64>> = if n == 0 { Vec::new() } else { (0..8).map(|k| (k * (n - 1)) / 7).map(|c| corners[c * wide..(c + 1) * wide].iter().map(|v| f64::from(*v)).collect()).collect() };
    let hashes = [bytes(corners.iter().flat_map(|v| v.to_le_bytes())), bytes(triangles.iter().flat_map(|v| v.to_le_bytes()))];
    (json!({ "n": corners.len(), "sums": sums, "some": some, "triangles": triangles.len() }), hashes)
}
/// A mesh against today's told one: whether it is today's to the bit; where its bytes are not, how many of its numbers differ and by how much.
fn mesh_held(name: &str, today: &Value, corners: &[f32], triangles: &[u16], wide: usize, wrong: &mut Vec<String>) -> bool {
    let (here, hashes) = told(corners, triangles, wide);
    let mut today = today.clone();
    let its = today.as_object_mut().unwrap();
    let (hash, order) = (its.remove("hash"), its.remove("order"));
    let exact = hash == Some(json!(hashes[0])) && order == Some(json!(hashes[1]));
    if hash != Some(json!(hashes[0])) {
        let theirs: Vec<f32> = list(&format!("dhd/{name}.corners.f32")).unwrap_or_default();
        let off: Vec<f64> = theirs.iter().zip(corners).filter(|(a, b)| a.to_bits() != b.to_bits()).map(|(a, b)| (f64::from(*a) - f64::from(*b)).abs()).collect();
        let most = off.iter().fold(0f64, |m, v| m.max(*v));
        println!("{name}: {} numbers of {} are not today's ({} today), by {most:e} at most", off.len(), corners.len(), theirs.len());
    }
    if order != Some(json!(hashes[1])) {
        let theirs: Vec<u16> = list(&format!("dhd/{name}.triangles.u16")).unwrap_or_default();
        println!("{name}: {} corners of triangles of {} are not today's ({} today)", theirs.iter().zip(triangles).filter(|(a, b)| a != b).count(), triangles.len(), theirs.len());
    }
    let mut found = Found::default();
    same(&today, &here, name, &mut found);
    let exact = exact && found.off.is_empty() && found.wrong.is_empty();
    if !exact {
        wrong.push(format!("{name}: not today's to the bit; {}", found.wrong.iter().take(3).cloned().collect::<Vec<_>>().join("; ")));
    }
    exact
}

fn ring_of(v: &Value) -> Ring {
    if v == "outer" { Ring::Outer } else { Ring::Inner }
}
fn keys_told(keys: &[DhdKey]) -> Value {
    keys.iter().map(|k| json!({ "id": k.glyph.id, "ring": if k.ring == Ring::Outer { "outer" } else { "inner" }, "angle": k.angle, "half": k.half, "turn": k.turn, "own": k.own })).collect()
}
fn place_of(v: &Value) -> DhdPlace {
    let [x, y, z, turn] = named(v, ["x", "y", "z", "turn"]);
    DhdPlace { x, y, z, turn }
}
fn shared() -> Vec<DhdKey> {
    dhd_keys(&dhd_glyphs(0, None))
}

#[test]
fn the_dhd_s_meshes_are_today_s() {
    let Some(all) = lines("dhd.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let (mut wrong, mut exact, mut meshes, began) = (Vec::new(), 0, 0, std::time::Instant::now());
    for line in all.iter().filter(|l| l["what"] == "planet") {
        let name = line["name"].as_str().unwrap();
        let glyphs: Vec<KeyGlyph> = line["glyphs"].as_array().unwrap().iter().map(|g| KeyGlyph { id: g["id"].as_u64().unwrap() as u32, letter: g["letter"].as_str().unwrap().chars().next().unwrap(), exclusive: g["exclusive"].as_bool().unwrap(), origin: g["origin"].as_str().map(String::from) }).collect();
        // (A planet's glyphs are today's too.)
        if let Some(poo) = line["poo"].as_u64() {
            assert_eq!(dhd_glyphs(poo as u32, line["address"].as_str()), glyphs, "{name}: its glyphs");
        }
        let keys = dhd_keys(&glyphs);
        let mut found = Found::default();
        same(&line["keys"], &keys_told(&keys), "keys", &mut found);
        let symbols: Value = keys.iter().map(|k| match symbol_of(k) { KeySymbol::Letter { letter, turn } => json!({ "letter": letter, "turn": turn }), KeySymbol::Origin { address } => json!({ "address": address }) }).collect();
        same(&line["symbols"], &symbols, "symbols", &mut found);
        let mesh = dhd_mesh(&keys).unwrap();
        same(&line["dial"], &json!(mesh.dial), "dial", &mut found);
        same(&line["solid"], &json!(mesh.solid), "solid", &mut found);
        if !found.off.is_empty() || !found.wrong.is_empty() {
            wrong.push(format!("{name}: its keys, its symbols or its counts: {:?} {}", found.off, found.wrong.iter().take(4).cloned().collect::<Vec<_>>().join("; ")));
        }
        meshes += 1;
        exact += usize::from(mesh_held(name, &line["mesh"], &mesh.corners, &mesh.triangles, DHD_CORNER, &mut wrong));
    }
    let made = 1000.0 * began.elapsed().as_secs_f64() / f64::from(meshes.max(1));
    for line in all.iter().filter(|l| l["what"] == "cover") {
        let cover = dhd_cover(&place_of(&line["other"]), &shared()).unwrap();
        meshes += 1;
        exact += usize::from(mesh_held(line["name"].as_str().unwrap(), &line["mesh"], &cover.corners, &cover.triangles, 4, &mut wrong));
    }
    println!("{exact} meshes of {meshes} are today's to the bit; a DHD told and made in {made:.1} ms");
    assert!(dhd_mesh(&[shared(), shared()].concat()).is_err(), "more keys than a DHD has");
    assert!(meshes > 0 && wrong.is_empty(), "{} of {meshes}:\n{}", wrong.len(), wrong.join("\n"));
}

fn measures(line: &Value) -> Value {
    json!({
        "DIAL_FOOT": [DIAL_FOOT_R, DIAL_FOOT_Y], "DOME": [DOME_RISE, DOME_BASE], "ARM_END": ARM_END, "LEAN": LEAN, "STANDS": STANDS, "SHADE": SHADE, "MAX_KEYS": MAX_KEYS, "SHOWN": SHOWN,
        "PART": { "dish": PART.dish, "rim": PART.rim, "dial": PART.dial, "key": PART.key, "bevel": PART.bevel, "collar": PART.collar, "dome": PART.dome, "leg": PART.leg, "core": PART.core, "under": PART.under, "floor": PART.floor, "band": PART.band },
        "DHD_CORNER": DHD_CORNER, "ATLAS": [ATLAS_ACROSS, ATLAS_DOWN, ATLAS_CELL], "headOutline": head_outline(), "standingOutline": standing_outline(), "HEAD": [HEAD.collar, HEAD.dome],
        "domeOutline": dome_outline(24), "what": line["what"],
    })
}
fn layout(line: &Value, keys: &[DhdKey]) -> Value {
    let [turn, r, inset, up, rim] = named(line, ["turn", "r", "inset", "up", "rim"]);
    let (ring, v) = (ring_of(&line["ring"]), nums::<3>(&line["v"]));
    let (key, segments) = (&keys[line["index"].as_u64().unwrap() as usize], line["segments"].as_u64().unwrap() as usize);
    json!({
        "onOval": on_oval(if line["which"] == "dish" { OVAL_DISH } else { OVAL_RIM }, turn), "around": around(r, turn), "dialHeight": dial_height(ring, r), "upright": upright(v), "feetAt": feet_at(turn),
        "rimAt": rim_at(rim), "rimFar": rim_at(turn), "keyOutline": key_outline(key, inset, segments, up), "keyPlain": key_outline(key, 0.0, 4, KEY_HEIGHT), "domeOutline": dome_outline(3 + segments),
    })
}
fn rect(v: &Value) -> Rect {
    let [x, y, w, h] = named(v, ["x", "y", "w", "h"]);
    Rect { x, y, w, h }
}
fn pose(line: &Value) -> Value {
    let [eye, right, up, ahead] = ["eye", "right", "up", "ahead"].map(|n| nums::<3>(&line[n]));
    let [cx, cy, focal, room] = named(line, ["cx", "cy", "focal", "room"]);
    let p = pose_from(eye, right, up, ahead, cx, cy, focal);
    let places: Vec<[f64; 3]> = line["places"].as_array().unwrap().iter().map(nums::<3>).collect();
    let (in_box, other, view) = (rect(&line["box"]), rect(&line["other"]), named(&line["view"], ["width", "height"]));
    json!({
        "pose": p, "posed": places.iter().map(|at| posed(&p, *at)).collect::<Vec<_>>(), "eyeOf": eye_of_pose(&p), "matrix": pose_matrix(&p, in_box).map(f64::from),
        "boxOf": box_of(&p, &places, view, room), "within": within(in_box, view), "round": round(in_box, other),
    })
}
fn light_of(v: &Value) -> Option<DhdLight> {
    (!v.is_null()).then(|| DhdLight {
        light: nums(&v["light"]), shade: nums(&v["shade"]), from: nums(&v["from"]), horizon: nums(&v["horizon"]), shine: nums(&v["shine"]), veil: nums(&v["veil"]), sun: nums(&v["sun"]),
        shadow: nums(&v["shadow"]), under: num(&v["under"]), ring: v["ring"].as_array().unwrap().iter().map(num).collect(),
    })
}
fn place(line: &Value) -> Value {
    let [cx, horizon, focal, eye, distance] = named(&line["eye"], ["cx", "horizon", "focal", "eye", "distance"]);
    let eye = Eye { cx, horizon, focal, eye, distance };
    let at = dhd_place(&eye, |x, z| 0.03 * x + 0.02 * z - 0.1);
    let other = place_of(&line["other"]);
    let glow = |v: &Value| Glow { from: nums(&v["from"]), color: nums(&v["color"]), round: num(&v["round"]) };
    let lit = &line["lit"];
    let lit = CharacterLight {
        light: nums(&lit["light"]), from: nums(&lit["from"]), shade: nums(&lit["shade"]), veil: (!lit["veil"].is_null()).then(|| (nums(&lit["veil"]["color"]), num(&lit["veil"]["amount"]))),
        glows: [glow(&lit["glows"][0]), glow(&lit["glows"][1])], under: num(&lit["under"]),
    };
    let sun = (!line["sun"].is_null()).then(|| Sunlight { from: nums(&line["sun"]["from"]), strength: num(&line["sun"]["strength"]), color: nums(&line["sun"]["color"]), spread: num(&line["sun"]["spread"]) });
    let gate = (!line["gate"].is_null()).then(|| (num(&line["gate"]["centre"]), line["gate"]["filled"].as_bool().unwrap()));
    let stone = (!line["stone"].is_null()).then(|| named(&line["stone"], ["r", "g", "b"]));
    json!({
        "place": at, "pose": standing_pose(&eye, &at), "clear": dhd_clear(&eye, &at), "block": block(&at), "toHead": to_head(other.turn, nums(&line["v"])), "toWorld": to_world(&other, nums(&line["h"])),
        "poseOther": standing_pose(&eye, &other), "atDhd": line["near"].as_array().unwrap().iter().map(|p| at_dhd(&at, nums(p))).collect::<Vec<_>>(),
        "standing": standing_light(&other, &lit, sun.as_ref(), gate), "panel": panel_light(stone, line["open"].as_bool().unwrap(), light_of(&line["by"]).as_ref()),
    })
}
fn block(at: &DhdPlace) -> Value {
    let [x0, x1, z0, z1, top0, top1] = dhd_block(at);
    json!({ "x0": x0, "x1": x1, "z0": z0, "z1": z1, "top0": top0, "top1": top1 })
}
fn rise(line: &Value) -> Value {
    let mut rise = Rise::new(line["open"].as_bool().unwrap());
    let steps: Vec<Value> = line["steps"].as_array().unwrap().iter().map(|s| json!([s[0], s[1], s[2], rise.step(s[0].as_bool().unwrap(), num(&s[1]), s[2].as_bool().unwrap())])).collect();
    json!({ "steps": steps })
}
fn ink(line: &Value) -> Value {
    let size = line["size"].as_u64().unwrap() as usize;
    let small = |v: &Value| v.as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u8).collect::<Vec<u8>>();
    let mut made = small(&line["before"]);
    solid(&mut made, size);
    let [x, y, w, h] = ink_box(&small(&line["data"]), size);
    json!({ "solid": made, "box": { "x": x, "y": y, "w": w, "h": h } })
}

#[test]
fn the_dhd_s_rules_are_today_s() {
    let Some(all) = lines("dhd.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let keys = shared();
    let sets = [dhd_keys(&dhd_glyphs(1, None)), dhd_keys(&dhd_glyphs(41, Some("BCDEFG")))];
    let (mut found, mut asked) = (Found::default(), std::collections::BTreeMap::<String, usize>::new());
    for (k, line) in all.iter().enumerate() {
        let what = line["what"].as_str().unwrap();
        let ours = match what {
            "measures" => measures(line),
            "layout" => layout(line, &keys),
            "pose" => pose(line),
            "place" => place(line),
            "look" => {
                let gate: Option<GateState> = serde_json::from_value(line["gate"].clone()).unwrap();
                json!({ "look": look_of(&sets[line["set"].as_u64().unwrap() as usize], gate.as_ref(), line["selected"].as_str().unwrap()), "dome": dome_of(gate.as_ref()) })
            }
            "rise" => rise(line),
            "ink" => ink(line),
            _ => continue,
        };
        *asked.entry(what.to_string()).or_default() += 1;
        held(line, ours, &mut found, k);
    }
    println!("asked, lines of each: {asked:?}");
    println!("numbers not today's to the bit, by their answer (how many, the most as a share of one): {:?}", found.off);
    assert_eq!(asked.len(), 7, "every rule is asked");
    assert!(found.wrong.is_empty(), "{} are not today's:\n{}", found.wrong.len(), found.wrong.iter().take(30).cloned().collect::<Vec<_>>().join("\n"));
}
