//! What the card is told as Play in 3D draws its gate, against today's: sixty drawings (`gateDrawnCases.jsonl`: what each was asked with, read back from
//! there, not drawn again from the seed) and their draw calls (`gateDrawn.jsonl`), written by `tools/today/answers/gateDrawn.ts` from today's
//! `GateWorld.draw` on a card that writes down what it is told. The same calls in the same order, each with the same uniforms in the order they were
//! first told, their numbers the same to the bit as the card keeps them; `u_see`, the view's, left out. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use forms::gate::signs::ring_signs;
use forms::gate::told::{Count, Counts, Foot, Footing, Lamps, Light, Now, Piece, Program, draws, light_on, lit_sectors, slid_of, stone, swung_of};
use forms::gate::{ring_mesh, sector_mesh};
use rules::ring::GateSymbols;
use serde_json::Value;
use today::lines;

/// A number as today's answers write it (text has no word for -0).
fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| v.as_str().unwrap().parse().unwrap())
}
fn three(v: &Value) -> [f64; 3] {
    [num(&v[0]), num(&v[1]), num(&v[2])]
}
fn count(v: &Value) -> Count {
    Count { faces: v[0].as_u64().unwrap() as usize, lines: v[1].as_u64().unwrap() as usize }
}
fn name_of(p: Piece) -> &'static str {
    match p {
        Piece::Sector(_) => "sector",
        Piece::Side(_) => "side",
        Piece::Ring => "ring",
        Piece::Back(_) => "back",
    }
}

#[test]
fn the_card_is_told_what_today_s_is() {
    let (Some(cases), Some(all), Some(stones)) = (lines("gateDrawnCases.jsonl"), lines("gateDrawn.jsonl"), lines("gateDrawnStone.jsonl")) else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    // The stone's tables by themselves.
    let (n, its) = (stone::NUMBERS, &stones[0]);
    let palette: Vec<f32> = its["palette"].as_array().unwrap().iter().map(|v| num(v) as f32).collect();
    assert_eq!(stone::palette(&n).iter().map(|v| v.to_bits()).collect::<Vec<_>>(), palette.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), "the stone's colours");
    for (back, name) in [(false, "front"), (true, "back")] {
        let ours = stone::shades(&n, back);
        let theirs: Vec<f64> = its[name]["patches"].as_array().unwrap().iter().map(num).collect();
        assert_eq!((ours.patches.to_vec(), ours.worn), (theirs, three(&its[name]["worn"])), "its {name}'s patina");
    }
    let sector = Count::of(&sector_mesh());
    let (mut lamps, mut ring, mut at) = (Lamps::default(), None::<(String, Count)>, 0);
    let (mut calls, mut uniforms, mut numbers, mut wrong) = (0, 0, 0, Vec::new());
    let mut worst = (0f64, String::new());
    let mut names: [Vec<&str>; 2] = [Vec::new(), Vec::new()];
    for case in &cases {
        let (k, gate, was) = (case["k"].as_u64().unwrap(), &case["gate"], &case["now"]);
        let key = gate.to_string();
        if ring.as_ref().is_none_or(|r| r.0 != key) {
            let symbols = GateSymbols { address: gate["address"].as_str().unwrap(), poo: gate["poo"].as_u64().unwrap() as u32 };
            ring = Some((key, Count::of(&ring_mesh(&ring_signs(symbols)))));
        }
        let counts = Counts { sector, ring: ring.as_ref().unwrap().1, side: count(&case["counts"]["side"]), back: count(&case["counts"]["back"]) };
        assert_eq!((counts.sector, counts.ring), (count(&case["counts"]["sector"]), count(&case["counts"]["ring"])), "{k}: its pieces made here are as big");
        // The lamps on their way, the pure rules by themselves.
        let levels = lamps.step(lit_sectors(was["lit"].as_i64().unwrap() as i32, was["lockLit"].as_bool().unwrap()), num(&case["beat"]));
        assert_eq!(levels.to_vec(), case["levels"].as_array().unwrap().iter().map(num).collect::<Vec<_>>(), "{k}: its lamps' levels");
        let (top, bottom) = (num(&was["lockTop"]), num(&was["lockBottom"]));
        assert_eq!(slid_of(top, bottom).map(f64::to_bits), [num(&case["slid"][0]), num(&case["slid"][1])].map(f64::to_bits), "{k}: slid");
        assert_eq!(swung_of(num(&case["iris"])).to_bits(), num(&case["swung"]).to_bits(), "{k}: swung, the iris at {}", case["iris"]);
        let light = Light { from: three(&case["light"]["from"]), direct: three(&case["light"]["direct"]), ambient: three(&case["light"]["ambient"]) };
        for (way, on) in [1.0, -1.0].into_iter().zip(case["on"].as_array().unwrap()) {
            assert_eq!(light_on(light.from, way), (three(&on["from"]), num(&on["much"])), "{k}: the light on its side {way}");
        }
        let footing = match was["footing"].as_str() {
            Some("ramp") => Footing::Ramp,
            Some("sgc") => Footing::Sgc,
            Some("floor") => Footing::Floor,
            _ => Footing::Buried,
        };
        let f = &case["foot"];
        let foot = Foot { foot: three(&f["foot"]), high: num(&f["footHigh"]), aged: three(&f["aged"]), moss: three(&f["moss"]) };
        let now = Now { ring: num(&was["ring"]), lock_top: top, lock_bottom: bottom, footing, levels, foot, counts };
        let ours = draws(&now, three(&case["eye"]), num(&case["px"]), (num(&case["w"]), num(&case["h"])), &light);
        let theirs: Vec<&Value> = all[at..].iter().take_while(|l| l["k"].as_u64() == Some(k)).collect();
        at += theirs.len();
        assert_eq!(ours.len(), theirs.len(), "{k}: as many draw calls");
        assert_eq!(theirs.len() as u64, case["draws"].as_u64().unwrap());
        for (n, (o, t)) in ours.iter().zip(&theirs).enumerate() {
            let program = if o.program == Program::Faces { "faces" } else { "cuts" };
            assert_eq!((program, name_of(o.piece), o.count as u64), (t["program"].as_str().unwrap(), t["piece"].as_str().unwrap(), t["count"].as_u64().unwrap()), "{k}, call {n}");
            let told: Vec<&Value> = t["told"].as_array().unwrap().iter().filter(|u| u[0] != "u_see").collect();
            assert_eq!(o.told.iter().map(|u| u.0).collect::<Vec<_>>(), told.iter().map(|u| u[0].as_str().unwrap()).collect::<Vec<_>>(), "{k}, call {n}: the uniforms told");
            calls += 1;
            for ((name, here), u) in o.told.iter().zip(told) {
                let there: Vec<u32> = u[1].as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u32).collect();
                let list = &mut names[o.program as usize];
                if !list.contains(name) {
                    list.push(name);
                }
                uniforms += 1;
                numbers += there.len();
                if here.iter().map(|v| v.to_bits()).collect::<Vec<_>>() != there {
                    let far =
                        here.iter().zip(&there).map(|(a, b)| f64::from((a - f32::from_bits(*b)).abs())).fold(if here.len() == there.len() { 0.0 } else { f64::INFINITY }, f64::max);
                    if far >= worst.0 {
                        worst = (far, format!("{k}, call {n}, {program} {name}: {here:?}, today's {:?}", there.iter().map(|b| f32::from_bits(*b)).collect::<Vec<_>>()));
                    }
                    wrong.push(format!("{k} {n} {name}"));
                }
            }
        }
    }
    assert_eq!(at, all.len(), "every call of today's is held");
    println!("{} drawings, {calls} draw calls, {uniforms} uniforms ({numbers} numbers) held; not today's to the bit: {}", cases.len(), wrong.len());
    println!("told to its faces: {}\ntold to its cuts: {}", names[0].join(" "), names[1].join(" "));
    assert!(
        wrong.is_empty(),
        "{} uniforms are not today's; the worst {} off: {}\n{}",
        wrong.len(),
        worst.0,
        worst.1,
        wrong.iter().take(20).cloned().collect::<Vec<_>>().join("; ")
    );
}

/// The gate's legs, as the shader has them at the ground (`offLegs_`), are the ring's own there: from its inner edge to its outer one, as thin as it is.
#[test]
fn the_ground_meets_the_gate_s_legs_by_their_own_outline() {
    use forms::gate::layout::{BAND, RADIUS, RISE, frame_at, rim_at, ring_at, slope_at, tile_at};
    let shader = include_str!("../../draw/shaders/made/bulges.wgsl");
    let told = |name: &str| -> Vec<f64> {
        let line = shader.lines().find(|l| l.starts_with(&format!("const {name}:"))).and_then(|l| l.split_once(" = ")).expect("its line").1;
        let line = line.replace("vec2f", "").replace("vec3f", "").replace("array<, 5>", "");
        line.split(|c: char| !c.is_ascii_digit() && c != '.').filter_map(|n| n.parse().ok()).collect()
    };
    let (leg, thick) = (told("LEG_"), told("LEG_THICK_"));
    assert!(leg.len() == 3 && thick.len() == 10, "{leg:?} {thick:?}");
    let centre = forms::gate::told::centre_for(forms::gate::told::Footing::Buried);
    assert!((leg[2] - centre).abs() < 2e-3, "its middle {centre} m over its ground");
    for (x, r) in [(leg[0], BAND.opening), (leg[1], BAND.outer)] {
        assert!((x.hypot(leg[2]) - r * RADIUS).abs() < 1e-3, "{x}");
    }
    for k in 0..=50 {
        let r = BAND.opening + (BAND.outer - BAND.opening) * f64::from(k) / 50.0;
        let true_ = RADIUS
            * match r {
                r if r < BAND.tiles[0] => rim_at(r),
                r if r < BAND.rim => tile_at(r),
                r if r < BAND.lip => ring_at(r),
                r if r < BAND.scales[1] => slope_at(r),
                _ => frame_at(r),
            };
        let i = (1..4).find(|i| r * RADIUS < thick[2 * i]).unwrap_or(4);
        let [x0, y0, x1, y1] = [thick[2 * i - 2], thick[2 * i - 1], thick[2 * i], thick[2 * i + 1]];
        let its = y0 + (y1 - y0) * (r * RADIUS - x0) / (x1 - x0);
        assert!((its - true_).abs() < 0.04, "{r}: {its} m, not {true_}");
    }
    assert!((thick[1] - RISE.inside * RADIUS).abs() < 2e-3 && (thick[9] - RISE.edge * RADIUS).abs() < 2e-3);
}
