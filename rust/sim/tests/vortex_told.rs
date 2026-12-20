//! What the card is told as Play in 3D draws its gate's kawoosh, against today's: some 250 frames in nine runs (`vortexDrawn.jsonl`: what each was
//! asked with, and every step it took), written by `tools/today/answers/vortexDrawn.ts` from today's `GateWorld.prepare`, `vortex` and `lay`,
//! `VortexBody`, `Samples` and `Blur` on a card that writes down what it is told: openings by the game's settings and by two others, every 50 ms or
//! so from the burst to the vortex drawn back, seen from before it, aside and behind, on windows of several sizes; two under the sea, to the last of
//! their bubbles; the gate's first frames (drawn unseen); one with no spray; an iris in the way. A run is told in one room. Held: whether there is
//! any of it and how far out (64 bits); every step in order with the card's state; the uniforms in the order they were first told, their numbers to
//! the bit as the card keeps them (the pictures' units left out); the puffs' places handed over, to the bit; the three meshes. Where today's answers
//! are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use forms::gate::told::Footing;
use sim::horizon::HORIZON_DEFAULTS;
use sim::horizon::told::{HORIZON_RADIUS, Now};
use sim::vortex::VortexParams;
use sim::vortex::behind::Vortex;
use sim::vortex::told::{
    BLOOM, BODY, Blend, By, Depth, Drawn, EDGE, MOST_PIXELS, Mesh, PUFF, Room, SAMPLES, Seen, Step, TUFTS_OF_SPRAY, Table, Target, body, lay, out_now, puff, tufts, vortex,
};
use today::{Value, lines, list};

/// A number as today's answers write it (text has no word for -0, nor for what is no number).
fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| v.as_str().unwrap().parse().unwrap())
}
fn nums(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(num).collect()
}
fn bits(of: &[f32]) -> Vec<u32> {
    of.iter().map(|v| v.to_bits()).collect()
}
fn pair(v: &Value) -> [usize; 2] {
    [v[0].as_u64().unwrap() as usize, v[1].as_u64().unwrap() as usize]
}

/// A step of ours, kept.
#[derive(Debug, PartialEq)]
enum Got {
    Begin([usize; 2]),
    Hide,
    Place,
    Places(Vec<f32>),
    Draw(Drawn, Table),
    Resolve(bool, [usize; 2]),
}
fn keep(all: &mut Vec<Got>) -> impl FnMut(Step) + '_ {
    |step| {
        all.push(match step {
            Step::Begin { size } => Got::Begin(size),
            Step::Hide => Got::Hide,
            Step::Place => Got::Place,
            Step::Places(p) => Got::Places(p.to_vec()),
            Step::Draw(d, t) => Got::Draw(d, t.clone()),
            Step::Resolve { blurred, size } => Got::Resolve(blurred, size),
        })
    }
}

/// What a test has held so far.
#[derive(Default)]
struct Held {
    frames: usize,
    none: usize,
    /// Draw calls by program: the vortex's, its bubbles', the blur's, the lay's (over the view, over the bloom).
    draws: [usize; 5],
    spray: [usize; 2],
    straight: usize,
    uniforms: usize,
    numbers: usize,
    stepped: Vec<String>,
    places: usize,
    places_stepped: usize,
    wide: usize,
    near: usize,
    names: [Vec<&'static str>; 4],
    wrong: Vec<String>,
}
impl Held {
    /// A table against today's: the same names in the same order, the same bits (or one step of 32 bits off, counted).
    fn table(&mut self, at: &str, which: usize, ours: &Table, theirs: &Value) {
        let rest: Vec<&Value> = theirs.as_array().unwrap().iter().filter(|u| !["u_disc_", "u_drawn", "u_picture"].contains(&u[0].as_str().unwrap())).collect();
        assert_eq!(ours.iter().map(|u| u.0).collect::<Vec<_>>(), rest.iter().map(|u| u[0].as_str().unwrap()).collect::<Vec<_>>(), "{at}: the uniforms told");
        for ((name, here), u) in ours.iter().zip(rest) {
            if !self.names[which].contains(name) {
                self.names[which].push(name);
            }
            self.uniforms += 1;
            self.numbers += here.len();
            let (a, b): (Vec<u32>, Vec<u32>) = (bits(here), u[1].as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u32).collect());
            if a == b {
                continue;
            }
            let today: Vec<f32> = b.iter().map(|b| f32::from_bits(*b)).collect();
            if a.len() == b.len() && a.iter().zip(&b).all(|(a, b)| a.abs_diff(*b) <= 1) {
                self.stepped.push(format!("{at} {name}: {here:?}, today's {today:?}"));
            } else {
                self.wrong.push(format!("{at} {name}: {here:?}, today's {today:?}"));
            }
        }
    }
    /// Numbers of 64 bits against today's: to the bit, or within a last place or so of a sine or a power (counted).
    fn wide(&mut self, at: &str, ours: &[f64], theirs: &[f64]) {
        assert_eq!(ours.len(), theirs.len(), "{at}");
        for (a, b) in ours.iter().zip(theirs) {
            self.wide += 1;
            if a.to_bits() == b.to_bits() || (*a == 0.0 && *b == 0.0) {
                continue;
            }
            if (a - b).abs() <= 1e-12 * b.abs() {
                self.near += 1;
            } else {
                self.wrong.push(format!("{at}: {a:?}, today's {b:?}"));
            }
        }
    }
}

/// Today's draw call as ours say it; the card's state where ours have no word for it is held to what they say of it.
fn drawn_of(at: &str, d: &Value) -> Drawn {
    let word = |k: &str| d[k].as_str().unwrap();
    let by = match word("program") {
        "vortex" => By::Vortex,
        "bubbles" => By::Bubbles,
        "blur" => By::Blur,
        "lay" => By::Lay,
        other => panic!("{at}: drawn by {other}"),
    };
    let target = match word("target") {
        "samples" => Target::Samples,
        "plume" => Target::Plume,
        "view" => Target::View,
        other => panic!("{at}: drawn into {other}"),
    };
    let mesh = match (word("mesh"), word("mode")) {
        ("puff", "TRIANGLES") => Mesh::Puffs,
        ("body", "TRIANGLES") => Mesh::Body,
        ("tufts", "TRIANGLES") => Mesh::Tufts,
        ("empty", "TRIANGLE_STRIP") => Mesh::Bubbles,
        ("quad", "TRIANGLE_STRIP") => Mesh::Square,
        (made, "TRIANGLES") if made.starts_with("made") => Mesh::Corner,
        other => panic!("{at}: drawn of {other:?}"),
    };
    let depth = match (d["test"].as_bool().unwrap(), d["depth"].as_bool().unwrap(), word("func")) {
        (false, _, _) => Depth::Off,
        (true, true, "LEQUAL") => Depth::Nearest,
        (true, false, "EQUAL") => Depth::Same,
        other => panic!("{at}: its depth {other:?}"),
    };
    let blend = if d["blend"].is_null() {
        Blend::Off
    } else {
        assert_eq!((d["blend"][0].as_str(), d["blend"][1].as_str()), (Some("ONE"), Some("ONE_MINUS_SRC_ALPHA")), "{at}");
        Blend::Over
    };
    assert!(d["others"].as_array().unwrap().is_empty() && d["offset"].is_null(), "{at}: culled, cut or pushed back");
    // (Today's instances are written -1 - n; 0: not by instances.)
    let instances = d["instances"].as_i64().unwrap();
    assert!(instances == 0 || instances < -1 || by == By::Vortex, "{at}");
    Drawn {
        by,
        target,
        size: pair(&d["size"]),
        mesh,
        count: d["count"].as_u64().unwrap() as usize,
        instances: if instances == 0 { 0 } else { (-1 - instances) as usize },
        colour: d["colour"].as_bool().unwrap(),
        depth,
        blend,
        coverage: d["coverage"].as_bool().unwrap(),
    }
}

/// Our steps against today's, one by one.
fn steps(at: &str, ours: &[Got], theirs: &[Value], places: &[f32], bloom: bool, held: &mut Held) {
    let said = |s: &Value| s["e"].as_str().unwrap().to_owned();
    assert_eq!(ours.len(), theirs.len(), "{at}: {} steps, today's {:?}", ours.len(), theirs.iter().map(said).collect::<Vec<_>>());
    for (i, (o, t)) in ours.iter().zip(theirs).enumerate() {
        let at = format!("{at} step {i}");
        // (What the caller draws, and the target emptied: the state they are met with.)
        let state = || {
            (
                t["target"].as_str().unwrap(),
                t["colour"].as_bool().unwrap(),
                t["test"].as_bool().unwrap(),
                t["depth"].as_bool().unwrap(),
                t["func"].as_str().unwrap(),
                t["blend"].is_null(),
            )
        };
        match (o, said(t).as_str()) {
            (Got::Begin(size), "begin") => {
                assert_eq!((*size, state()), (pair(&t["size"]), ("samples", true, true, true, "LEQUAL", true)), "{at}");
                let stores: Vec<&str> = t["stores"].as_array().unwrap().iter().map(|s| s.as_str().unwrap()).collect();
                let s = SAMPLES;
                assert_eq!(
                    stores[..6],
                    [&format!("RGBA4x{s}"), "COLOR_ATTACHMENT0", &format!("RGBA8x{s}"), "COLOR_ATTACHMENT1", &format!("DEPTH_COMPONENT24x{s}"), "DEPTH_ATTACHMENT"],
                    "{at}"
                );
                assert!(t["others"].as_array().unwrap().is_empty() && !t["coverage"].as_bool().unwrap(), "{at}");
            }
            (Got::Hide, "hide") => assert_eq!((state(), t["offset"].is_null()), (("samples", false, true, true, "LEQUAL", true), true), "{at}"),
            (Got::Place, "place") => assert_eq!((state(), nums(&t["offset"])), (("samples", false, true, true, "LEQUAL", true), vec![2.0, 8.0]), "{at}"),
            (Got::Places(p), "places") => {
                let (from, n) = (t["from"].as_u64().unwrap() as usize, t["floats"].as_u64().unwrap() as usize);
                assert_eq!(p.len(), n, "{at}: how many places");
                held.places += n;
                for (j, (a, b)) in p.iter().zip(&places[from..from + n]).enumerate() {
                    match a.to_bits().abs_diff(b.to_bits()) {
                        0 => {}
                        1 => held.places_stepped += 1,
                        _ => held.wrong.push(format!("{at} place {j}: {a:?}, today's {b:?}")),
                    }
                }
            }
            (Got::Draw(d, told), "draw") => {
                assert_eq!(*d, drawn_of(&at, t), "{at}");
                let which = d.by as usize;
                held.draws[if bloom { 4 } else { which }] += 1;
                held.table(&at, which, told, &t["told"]);
            }
            (Got::Resolve(blurred, size), "resolve") => {
                assert_eq!((t["from"].as_str(), if *blurred { "aside" } else { "plume" }, *size), (Some("samples"), t["to"].as_str().unwrap(), pair(&t["size"])), "{at}");
                held.straight += usize::from(!*blurred);
            }
            (o, e) => panic!("{at}: {o:?}, today's {e}"),
        }
    }
}

/// A frame against today's, told in its run's room.
fn frame(case: &Value, sets: &[VortexParams], places: &[f32], room: &mut Room, held: &mut Held) {
    let k = case["k"].as_u64().unwrap();
    let footing = match case["footing"].as_str() {
        Some("ramp") => Footing::Ramp,
        Some("sgc") => Footing::Sgc,
        Some("floor") => Footing::Floor,
        _ => Footing::Buried,
    };
    let now = Now {
        ms: num(&case["ms"]),
        horizon: &HORIZON_DEFAULTS,
        look: &sets[case["set"].as_u64().unwrap() as usize],
        passage: None,
        vortex: Some(Vortex { at: num(&case["at"]), clear: case["clear"].as_bool().unwrap() }),
        ripples: &[],
        sea: case["sea"].as_bool().unwrap(),
        footing,
        sheen: [0.0, 0.0],
    };
    held.wide(&format!("{k} centre"), &[now.centre()], &[num(&case["centre"])]);
    let out = out_now(&now);
    assert_eq!(out.is_some(), !case["own"].is_null(), "{k}: whether there is some of it");
    if let Some(o) = &out {
        held.wide(&format!("{k} out"), &[o.ms, o.reach], &[num(&case["own"]["ms"]), num(&case["own"]["reach"])]);
    }
    let see: [f64; 16] = nums(&case["see"]).try_into().unwrap();
    let (view, eye, bent) = (nums(&case["view"]), nums(&case["eye"]), nums(&case["bent"]));
    let seen = Seen {
        see: &see,
        w: view[0],
        h: view[1],
        px: num(&case["px"]),
        across: num(&case["across"]),
        eye: [eye[0], eye[1], eye[2]],
        bent: [bent[0], bent[1], bent[2]],
        first: case["warm"].as_bool().unwrap(),
    };
    let mut ours = Vec::new();
    vortex(room, &now, out.as_ref(), &seen, &mut keep(&mut ours));
    let theirs = case["steps"].as_array().unwrap();
    held.none += usize::from(theirs.is_empty());
    held.spray[usize::from(ours.iter().any(|o| matches!(o, Got::Draw(d, _) if d.mesh == Mesh::Tufts)))] +=
        usize::from(ours.iter().any(|o| matches!(o, Got::Draw(d, _) if d.mesh == Mesh::Body)));
    steps(&format!("{k}"), &ours, theirs, places, false, held);
    // (Where something of it was drawn, the card is left testing depths, blending nothing, the view bound.)
    if !theirs.is_empty() {
        assert_eq!(
            (case["left"]["test"].as_bool(), case["left"]["blend"].as_bool(), case["left"]["target"].as_str()),
            (Some(true), Some(false), Some("view")),
            "{k}: how the card is left"
        );
    }
    // Later, its light alone over the bloom, while there is some of it.
    let mut ours = Vec::new();
    if out.is_some() {
        lay(room, BLOOM, [view[0] as usize, view[1] as usize], &mut keep(&mut ours));
    }
    steps(&format!("{k} bloom"), &ours, case["bloom"].as_array().unwrap(), places, true, held);
    held.frames += 1;
}

#[test]
fn the_card_is_told_what_today_s_is() {
    let (Some(cases), Some(sets), Some(facts), Some(places)) =
        (lines("vortexDrawn.jsonl"), lines("vortexDrawnSets.jsonl"), lines("vortexDrawnFacts.jsonl"), list::<f32>("vortexDrawn/places.f32"))
    else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let facts = &facts[0];
    assert_eq!(
        [MOST_PIXELS, BLOOM, EDGE, HORIZON_RADIUS].map(f64::to_bits),
        ["most", "bloom", "edge", "radius"].map(|k| num(&facts[k]).to_bits()),
        "the numbers today's keeps to itself"
    );
    let sets: Vec<VortexParams> = sets.iter().map(|s| VortexParams::from_values(&nums(&s["v"])).unwrap()).collect();
    assert_eq!(sets[0], sim::vortex::VORTEX_DEFAULTS, "the game's own settings");
    let mut held = Held::default();
    let mut room = Room::new();
    for case in &cases {
        if case["first"].as_bool().unwrap() {
            room = Room::new();
        }
        frame(case, &sets, &places, &mut room, &mut held);
    }
    // Every name told is one its program's sources have.
    for (told, program) in held.names.iter().zip(["vortex", "bubbles", "blur", "lay"]) {
        let named: Vec<&str> = facts["uniforms"][program].as_array().unwrap().iter().map(|n| n.as_str().unwrap()).collect();
        assert!(told.iter().all(|n| named.contains(n)), "{program} has no place for some of {told:?}");
    }
    println!(
        "{} frames, {} with none of it; draw calls: {} of the vortex ({} frames with its spray, {} without), {} of its bubbles, {} blurred ({} pictures not), {} laid over the view, {} over the bloom",
        held.frames, held.none, held.draws[0], held.spray[1], held.spray[0], held.draws[1], held.draws[2], held.straight, held.draws[3], held.draws[4]
    );
    println!(
        "{} uniforms ({} numbers) held to the bit but {} one step off; {} places' numbers to the bit but {} one step off; {} numbers of 64 bits, {} of them a last place off",
        held.uniforms,
        held.numbers,
        held.stepped.len(),
        held.places,
        held.places_stepped,
        held.wide,
        held.near
    );
    for s in held.stepped.iter().take(8) {
        println!("  a step off: {s}");
    }
    println!("vortex: {}\nbubbles: {}\nblur: {}\nlay: {}", held.names[0].join(" "), held.names[1].join(" "), held.names[2].join(" "), held.names[3].join(" "));
    assert!(held.draws.iter().chain(&held.spray).all(|n| *n > 0) && held.straight > 0 && held.none > 0, "a kind of step was never met");
    assert!(held.wrong.is_empty(), "{} numbers are not today's:\n{}", held.wrong.len(), held.wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
    assert!(held.stepped.len() * 200 < held.numbers && held.places_stepped * 200 < held.places, "too many a step off: {}, {}", held.stepped.len(), held.places_stepped);
}

#[test]
fn its_meshes_are_today_s() {
    for (name, (corners, triangles), n) in [("body", body(), BODY[0] * BODY[1] * 6), ("puff", puff(), PUFF[0] * PUFF[1] * 6), ("tufts", tufts(), TUFTS_OF_SPRAY * 6)] {
        assert_eq!(triangles.len(), n, "{name}");
        let (Some(c), Some(t)) = (list::<f32>(&format!("vortexDrawn/{name}.corners.f32")), list::<u16>(&format!("vortexDrawn/{name}.triangles.u16"))) else {
            println!("today's answers are not at hand: nothing held");
            return;
        };
        assert_eq!(bits(&corners), bits(&c), "{name}: its corners");
        assert_eq!(triangles, t, "{name}: its triangles");
        println!("{name}: {} corners' numbers, {} triangles' corners, to the bit", corners.len(), triangles.len());
    }
}

/// Nothing is told where there is none of it, past the gate's first frames.
#[test]
fn none_of_it() {
    let now = Now {
        ms: 5000.0,
        horizon: &HORIZON_DEFAULTS,
        look: &sim::vortex::VORTEX_DEFAULTS,
        passage: None,
        vortex: None,
        ripples: &[],
        sea: true,
        footing: Footing::Buried,
        sheen: [0.0, 0.0],
    };
    assert_eq!(out_now(&now), None);
    let seen = Seen { see: &[0.0; 16], w: 800.0, h: 600.0, px: 500.0, across: 200.0, eye: [0.0, 2.0, 5.0], bent: [0.0, 0.0, 1.0], first: false };
    vortex(&mut Room::new(), &now, None, &seen, &mut |step| panic!("{step:?}"));
}
