//! What the card is told as Play in 3D draws its DHD, against today's: sixty drawings on three worlds (`dhdDrawn/<seed>Cases.jsonl`: what each was asked
//! with, read back from there) and their draw calls (`dhdDrawn/<seed>.jsonl`), written by `tools/today/answers/dhdDrawn.ts` from today's
//! `GateWorld.drawDhd` on a card that writes down what it is told. The same corners, the same uniforms in the order they were first told, their numbers
//! the same to the bit as the card keeps them; `u_symbols`, its picture's unit, left out, and `u_view` held by itself (`view` of `put_whole`). Its
//! lights are one `DhdLights` a world, stepped once a drawing as today's were. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use forms::dhd::layout::{dhd_glyphs, dhd_keys};
use forms::dhd::look::{DhdButton, DomeLight};
use forms::dhd::mesh::dhd_mesh;
use forms::dhd::told::{DhdLights, Foot, Kind, Light, Look, Now, Ranges, Room, Spot, draws, key_places, place_at, put_whole, strong_of, told, view};
use serde_json::Value;
use today::lines;

const SEEDS: [u32; 3] = [3000, 107, 41];

/// A number as today's answers write it (text has no word for -0).
fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| v.as_str().unwrap().parse().unwrap())
}
fn three(v: &Value) -> [f64; 3] {
    [num(&v[0]), num(&v[1]), num(&v[2])]
}
fn spot(v: &Value) -> Option<Spot> {
    match v {
        Value::Null => None,
        Value::String(_) => Some(Spot::Dome),
        _ => Some(Spot::Key(v.as_u64().unwrap() as usize)),
    }
}
fn button(v: &Value) -> DhdButton {
    match v.as_str().unwrap() {
        "active" => DhdButton::Active,
        "next" => DhdButton::Next,
        "disabled" => DhdButton::Disabled,
        _ => DhdButton::Idle,
    }
}
fn bits(of: &[f32]) -> Vec<u32> {
    of.iter().map(|v| v.to_bits()).collect()
}

/// What a test has held so far.
#[derive(Default)]
struct Held {
    drawings: usize,
    uniforms: usize,
    numbers: usize,
    names: Vec<&'static str>,
    wrong: Vec<String>,
    /// Lights met on their way (neither 0 nor 1), and drawings of each kind.
    midway: usize,
    kinds: [usize; 2],
}

/// A world's drawings: its lights stepped, then each draw call against today's.
fn world(seed: u32, cases: &[Value], all: &[Value], held: &mut Held) {
    let first = &cases[0];
    let keys = dhd_keys(&dhd_glyphs(first["gate"]["poo"].as_u64().unwrap() as u32, first["gate"]["address"].as_str()));
    assert_eq!(keys.len() as u64, first["keys"].as_u64().unwrap(), "{seed}: as many keys");
    let (places, ranges) = (key_places(&keys), Ranges::of(&dhd_mesh(&keys).unwrap()));
    let (mut lights, mut room) = (DhdLights::default(), Room::default());
    for (case, theirs) in cases.iter().zip(all) {
        let k = case["k"].as_u64().unwrap();
        assert_eq!((k, 1), (theirs["k"].as_u64().unwrap(), case["draws"].as_u64().unwrap()), "{seed} {k}: a draw call a drawing");
        assert_eq!((ranges.dial[0] as u64, ranges.dial[1] as u64, ranges.solid as u64), (case["dial"][0].as_u64().unwrap(), case["dial"][1].as_u64().unwrap(), case["solid"].as_u64().unwrap()));
        let place = place_at(num(&case["place"]["y"]));
        assert_eq!([place.x, place.z, place.turn], [num(&case["place"]["x"]), num(&case["place"]["z"]), num(&case["place"]["turn"])], "{seed}: where it stands");
        let (look, buttons) = (&case["look"], case["look"]["keys"].as_array().unwrap().iter().map(button).collect::<Vec<_>>());
        let dome = match look["dome"].as_str().unwrap() {
            "armed" => DomeLight::Armed,
            "lit" => DomeLight::Lit,
            _ => DomeLight::Dark,
        };
        let moved = lights.step(&Look { keys: &buttons, dome, dome_next: look["domeNext"].as_bool().unwrap(), down: spot(&look["down"]), over: spot(&look["over"]) }, num(&case["beat"]));
        assert_eq!(moved, case["moved"].as_bool().unwrap(), "{seed} {k}: whether its lights moved");
        held.midway += lights.keys.iter().chain(&lights.dome).filter(|v| **v > 0.0 && **v < 1.0).count();
        let light = Light { from: three(&case["light"]["from"]), direct: three(&case["light"]["direct"]), ambient: three(&case["light"]["ambient"]), ground: Some(&case["light"]["ground"]).filter(|g| !g.is_null()).map(three) };
        let kind = if case["lights"].as_bool().unwrap() { Kind::Lights } else { Kind::Whole };
        held.kinds[kind as usize] += 1;
        if kind == Kind::Whole {
            let (strong, whole) = strong_of(&light);
            assert_eq!((strong.to_bits(), whole.map(f64::to_bits)), (num(&case["strong"]).to_bits(), three(&case["whole"]).map(f64::to_bits)), "{seed} {k}: strong, whole");
        }
        let f = &case["foot"];
        let now = Now { place, lights: &lights, places: &places, foot: Foot { foot: three(&f["foot"]), aged: three(&f["aged"]), moss: three(&f["moss"]) }, ranges };
        let eye = three(&case["eye"]);
        let ours = draws(&now, eye, kind, &light);
        assert_eq!(ours.len(), 1);
        let o = &ours[0];
        assert_eq!((o.kind, o.first as u64, o.count as u64), (kind, theirs["first"].as_u64().unwrap(), theirs["count"].as_u64().unwrap()), "{seed} {k}: its corners");
        // (The same told in a room kept from one drawing to the next.)
        told(&mut room, &now, (eye, kind), &light, &mut |_, first, count, table| assert_eq!((first, count, table), (o.first, o.count, &o.told), "{seed} {k}: in a room kept"));
        let there = |u: &Value| u[1].as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u32).collect::<Vec<u32>>();
        let (seen, rest): (Vec<&Value>, Vec<&Value>) = theirs["told"].as_array().unwrap().iter().filter(|u| u[0] != "u_symbols").partition(|u| u[0] == "u_view");
        let see: Vec<f64> = case["see"].as_array().unwrap().iter().map(num).collect();
        let ours_view = view(&see.try_into().unwrap(), &put_whole(&place)).map(|v| v as f32);
        assert_eq!(bits(&ours_view), there(seen[0]), "{seed} {k}: u_view");
        assert_eq!(o.told.iter().map(|u| u.0).collect::<Vec<_>>(), rest.iter().map(|u| u[0].as_str().unwrap()).collect::<Vec<_>>(), "{seed} {k}: the uniforms told");
        held.drawings += 1;
        for ((name, here), u) in o.told.iter().zip(rest) {
            if !held.names.contains(name) {
                held.names.push(name);
            }
            held.uniforms += 1;
            held.numbers += here.len();
            if bits(here) != there(u) {
                held.wrong.push(format!("{seed} {k} {name}: {here:?}, today's {:?}", there(u).iter().map(|b| f32::from_bits(*b)).collect::<Vec<_>>()));
            }
        }
    }
}

#[test]
fn the_card_is_told_what_today_s_is() {
    let mut held = Held::default();
    for seed in SEEDS {
        let (Some(cases), Some(all)) = (lines(&format!("dhdDrawn/{seed}Cases.jsonl")), lines(&format!("dhdDrawn/{seed}.jsonl"))) else {
            println!("today's answers are not at hand: nothing held");
            return;
        };
        assert_eq!(cases.len(), all.len(), "{seed}: every call of today's is held");
        world(seed, &cases, &all, &mut held);
    }
    println!(
        "{} drawings ({} whole, {} its lights alone), {} uniforms ({} numbers) held, and u_view; lights met on their way: {}; not today's to the bit: {}",
        held.drawings,
        held.kinds[0],
        held.kinds[1],
        held.uniforms,
        held.numbers,
        held.midway,
        held.wrong.len()
    );
    println!("told: {}", held.names.join(" "));
    assert!(held.midway > 50, "its lights were hardly met on their way: {}", held.midway);
    assert!(held.wrong.is_empty(), "{} uniforms are not today's:\n{}", held.wrong.len(), held.wrong.iter().take(10).cloned().collect::<Vec<_>>().join("\n"));
}
