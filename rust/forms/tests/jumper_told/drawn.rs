//! What the card is told as the jumper is drawn, frame by frame, against today's real renderer on a card that writes down what it is told.
use super::of_today;
use super::tally::{Tally, flat, num};
use forms::jumper::hull::{Jumper, level_for, make_jumper};
use forms::jumper::mesh::indexed;
use forms::jumper::shape::SHAPE;
use forms::jumper::told::placed::{glows, head_glow, into_ship, out_of_ship, parked_matrix, steady_way, turn_of};
use forms::jumper::told::{Cull, Eye, GLYPH_BOX, Look, Parked, Part, Pass, Room, SUN_PX, Step, Table, WorldLight, dial_turn};
use serde_json::Value;
use std::collections::HashMap;
use today::{lines, list};

fn v3(v: &Value) -> [f64; 3] {
    let all = flat(v);
    [all[0], all[1], all[2]]
}
fn many<const N: usize>(v: &Value) -> [f64; N] {
    let all = flat(v);
    std::array::from_fn(|k| all[k])
}
fn look_of(l: &Value) -> Look {
    Look {
        lift: num(&l["lift"]),
        power: [num(&l["power"]["cockpit"]), num(&l["power"]["aft"])],
        panels: l.get("panels").map(|p| [num(&p["sides"]), num(&p["dash"])]),
        dials: l.get("dials").map(many),
        drive: num(&l["drive"]),
        turn: num(&l["turn"]),
        pods: num(&l["pods"]),
        door: num(&l["door"]),
        head: num(&l["head"]),
        weapons: num(&l["weapons"]),
    }
}
fn name_of(part: Part) -> String {
    match part {
        Part::Outside => "outside".into(),
        Part::Fore => "fore".into(),
        Part::Aft => "aft".into(),
        Part::Ramp => "ramp".into(),
        Part::Glass => "glass".into(),
        Part::Pod(k) => format!("pod.{k}"),
        Part::Leaf(k) => format!("leaf.{k}"),
        Part::Weapon(k) => format!("weapon.{k}"),
        Part::Glow(k) => format!("glow.{k}"),
        Part::HeadGlow => "headGlow".into(),
    }
}
/// How many corners its triangles have, as the card is handed each mesh.
fn counts(j: &Jumper) -> HashMap<String, usize> {
    let mut all: Vec<(Part, &[f32])> = vec![(Part::Outside, &j.outside), (Part::Fore, &j.fore), (Part::Aft, &j.aft), (Part::Ramp, &j.ramp), (Part::Glass, &j.glass)];
    all.extend(j.pods.iter().enumerate().map(|(k, p)| (Part::Pod(k), &p.data[..])));
    all.extend(j.leaves.iter().enumerate().map(|(k, p)| (Part::Leaf(k), &p.data[..])));
    all.extend(j.weapons.iter().enumerate().map(|(k, p)| (Part::Weapon(k), &p.data[..])));
    let mut counts: HashMap<String, usize> = all.into_iter().map(|(part, data)| (name_of(part), indexed(data).1.len())).collect();
    // (Today's glows have no triangle left once handed over: all three corners of each are at one place, and `indexed` leaves such out.)
    counts.extend(glows().iter().enumerate().map(|(k, g)| (format!("glow.{k}"), indexed(g).1.len())));
    counts.insert("headGlow".into(), indexed(&head_glow()).1.len());
    counts
}
enum Got {
    Sun,
    SunDone,
    Draw(Pass, Part, Table),
}
/// One of our draw calls against today's: the mesh, how many corners, the card's state, all the program has been told.
fn same_draw(held: &mut Tally, what: &str, (pass, part, table): (&Pass, &Part, &Table), theirs: &Value, before: &Value, counts: &HashMap<String, usize>) {
    let name = name_of(*part);
    held.same(&format!("{what}: its mesh"), &theirs["mesh"].as_str().unwrap().split('|').any(|n| n == name), &true);
    if of_today(&name) {
        held.same(&format!("{what}: its corners"), &(counts[&name] as u64), &theirs["count"].as_u64().unwrap());
    }
    let state = pass.state();
    let had = |k: &str| before["on"].as_array().unwrap().iter().any(|v| v == k);
    let mut on = Vec::new();
    for (k, is) in [("DEPTH_TEST", state.depth_test), ("CULL_FACE", Some(state.cull != Cull::Off)), ("STENCIL_TEST", state.stencil), ("BLEND", state.blend)] {
        if is.unwrap_or(had(k)) {
            on.push(Value::from(k));
        }
    }
    held.same(&format!("{what}: what is on"), &Value::from(on), &theirs["on"]);
    held.same(&format!("{what}: the faces left out"), &Value::from(if state.cull == Cull::Front { "FRONT" } else { "BACK" }), &theirs["cull"]);
    held.same(&format!("{what}: its depth written"), &Value::from(state.depth_write.unwrap_or(true)), &theirs["mask"]);
    if state.blend == Some(true) {
        held.same(&format!("{what}: how it is laid"), &serde_json::json!(["ONE", "ONE_MINUS_SRC_ALPHA"]), &theirs["blend"]);
    }
    let sun = *pass == Pass::Sun;
    held.same(&format!("{what}: into what"), &Value::from(if sun { "sunward" } else { "given" }), &theirs["target"]);
    held.same(&format!("{what}: how big"), &if sun { serde_json::json!([SUN_PX, SUN_PX]) } else { Value::Null }, &theirs["view"]);
    if matches!(pass, Pass::Solid | Pass::Glass | Pass::Glow) {
        held.same(&format!("{what}: its pictures"), &serde_json::json!(["picture0", "picture1"]), &serde_json::json!([theirs["lit"], theirs["glyphs"]]));
    }
    let told = theirs["told"].as_array().unwrap();
    held.same(&format!("{what}: the names told"), &table.iter().map(|(n, _)| *n).collect::<Vec<_>>(), &told.iter().map(|t| t[0].as_str().unwrap()).collect());
    for ((name, ours), t) in table.iter().zip(told) {
        let bits: Vec<f32> = t[1].as_array().unwrap().iter().map(|b| f32::from_bits(b.as_u64().unwrap() as u32)).collect();
        let what = format!("{what}: {name}");
        match (*name, part) {
            // (Where its nozzles are; what is worked out from how far the whole ship reaches, a hair other than today's by the coarser meshes.)
            ("u_place", Part::Glow(_)) => {}
            ("u_light", _) => held.close(&what, ours, &bits, 2e-3),
            _ => held.floats(&what, ours, &bits),
        }
    }
}
fn same_steps(held: &mut Tally, what: &str, ours: &[Got], theirs: &Value, before: &Value, counts: &HashMap<String, usize>) -> usize {
    // (Its pods and its weapon bays have other parts than today's: these calls apart, one for one.)
    let moves = |name: &str| name.starts_with("pod") || name.starts_with("weapon");
    let ours: Vec<&Got> = ours.iter().filter(|g| !matches!(g, Got::Draw(_, part, _) if moves(&name_of(*part)))).collect();
    let theirs: Vec<&Value> = theirs
        .as_array()
        .unwrap()
        .iter()
        .filter(|s| s["e"] != "emptied" || s["what"] != "DEPTH_BUFFER_BIT" || s["view"] != serde_json::json!([SUN_PX, SUN_PX]))
        .filter(|s| !s["mesh"].as_str().is_some_and(moves))
        .collect();
    held.same(&format!("{what}: how many steps"), &ours.len(), &theirs.len());
    let mut draws = 0;
    for (k, (got, t)) in ours.iter().zip(&theirs).enumerate() {
        match got {
            Got::Sun => held.same(&format!("{what}, step {k}"), &serde_json::json!({"e": "sun", "unbound": true}), t),
            Got::SunDone => held.same(&format!("{what}, step {k}"), &Value::from("sunDone"), &t["e"]),
            Got::Draw(pass, part, table) => {
                held.same(&format!("{what}, step {k}"), &Value::from("draw"), &t["e"]);
                same_draw(held, &format!("{what}, step {k}"), (pass, part, table), t, before, counts);
                draws += 1;
            }
        }
    }
    draws
}
fn taken(steps: &mut Vec<Got>) -> impl FnMut(Step) + '_ {
    |step| match step {
        Step::Sun => steps.push(Got::Sun),
        Step::SunDone => steps.push(Got::SunDone),
        Step::Pictures => {}
        Step::Draw(pass, part, table) => steps.push(Got::Draw(pass, part, table.clone())),
    }
}
fn frame(room: &mut Room, f: &Value, ships: &[(Jumper, HashMap<String, usize>)], k: usize, held: &mut Tally) -> usize {
    let level = f["level"].as_u64().unwrap() as usize;
    let (ship, counts) = &ships[level];
    let parked = Parked { at: v3(&f["at"]), turn: many(&f["turn"]) };
    let (mut prepared, mut cast, mut drawn) = (Vec::new(), Vec::new(), Vec::new());
    room.prepare((level, ship), &parked, v3(&f["sun"]), &look_of(&f["look"]), &mut taken(&mut prepared));
    if f["casts"] == true {
        room.cast(ship, &many(&f["map"]), &mut taken(&mut cast));
    }
    let eye = Eye { at: v3(&f["eye"]["at"]), right: v3(&f["eye"]["right"]), up: v3(&f["eye"]["up"]) };
    let lit = WorldLight {
        direct: v3(&f["lit"]["direct"]),
        ambient: v3(&f["lit"]["ambient"]),
        ground: f["lit"].get("ground").map(v3),
        adapt: num(&f["lit"]["adapt"]),
        cd: num(&f["lit"]["cd"]),
    };
    let away = (!f["away"].is_null()).then(|| v3(&f["away"]));
    room.draw_in(ship, &many(&f["see"]), &eye, &lit, away, &mut taken(&mut drawn));
    let mut draws = 0;
    for (name, ours, theirs) in [("prepare", &prepared, &f["prepared"]), ("cast", &cast, &f["cast"]), ("drawIn", &drawn, &f["drawn"])] {
        draws += same_steps(held, &format!("frame {k}, {name}"), ours, theirs, &f["before"], counts);
    }
    draws
}
pub fn drawn() {
    let (Some(frames), Some(facts)) = (lines("jumperTold.jsonl"), lines("jumperToldFacts.jsonl")) else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let ships: Vec<(Jumper, HashMap<String, usize>)> = (0..4).map(|level| make_jumper(&SHAPE, level)).map(|j| (counts(&j), j)).map(|(c, j)| (j, c)).collect();
    let (mut held, mut room, mut draws) = (Tally::default(), Room::new(), 0);
    for (k, f) in frames.iter().enumerate() {
        draws += frame(&mut room, f, &ships, k, &mut held);
    }
    println!("{} frames, {draws} draw calls", frames.len());
    held.done("the jumper's drawing");
    let (t, mut held) = (&facts[0], Tally::default());
    {
        let name = "headGlow";
        let (corners, triangles) = indexed(&head_glow());
        held.floats(name, &corners, &list::<f32>(&format!("jumper/told.{name}.corners.f32")).unwrap());
        held.same(&format!("{name}'s triangles"), &triangles, &list::<u32>(&format!("jumper/told.{name}.triangles.u32")).unwrap());
    }
    held.same("its corners' numbers", &serde_json::json!([[0, 3, 1, 64, 0], [1, 3, 1, 64, 12], [2, 3, 1, 64, 24], [3, 4, 1, 64, 36], [4, 3, 1, 64, 52]]), &t["attributes"]);
    held.same("its pictures' sizes", &serde_json::json!([[SUN_PX, SUN_PX], GLYPH_BOX.px]), &serde_json::json!([t["pictures"][0]["size"], t["pictures"][1]["size"]]));
    let ways: Vec<[f64; 3]> = t["ways"].as_array().unwrap().iter().map(v3).collect();
    held.held("steadyWay", &ways.iter().flat_map(|w| steady_way(*w)).collect::<Vec<_>>(), &flat(&t["steady"]));
    held.held("turnOf", &[0.0, 0.7, -2.2, std::f64::consts::PI].iter().flat_map(|y| turn_of(*y)).collect::<Vec<_>>(), &flat(&t["yaws"]));
    let p = Parked { at: [12.5, -3.25, 800.125], turn: turn_of(0.7) };
    held.held("parkedMatrix", &parked_matrix(&p), &flat(&t["parked"]));
    held.held(
        "intoShip, outOfShip",
        &ways.iter().flat_map(|w| [into_ship(&p, *w, false), into_ship(&p, *w, true), out_of_ship(&p, *w)]).flatten().collect::<Vec<_>>(),
        &flat(&t["into"]),
    );
    held.held("dialTurn", &[-1.0, 0.0, 0.25, 0.5, 1.0, 2.0].map(dial_turn), &flat(&t["dials"]));
    for l in t["levels"].as_array().unwrap() {
        held.same(&format!("the level for {} px a metre", l[0]), &(level_for(num(&l[0]), l[1].as_u64().unwrap() as usize) as u64), &l[2].as_u64().unwrap());
    }
    held.done("the jumper's drawing, its own meshes and rules");
}
