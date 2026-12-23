//! What the card is told as Play in 3D draws its gate's event horizon, against today's: some ninety frames in seven runs (`horizonDrawn.jsonl`: what
//! each was asked with, and all it told), written by `tools/today/answers/horizonDrawn.ts` from today's `GateWorld.prepare`, `from` and `disc` and
//! `HorizonRenderer.draw` on a card that writes down what it is told: an opening by the game's settings at every one of its stages, a gate found open
//! with ripples on it and its closing, three other sets of settings (a whirlpool, a blur, an iris in the way), one for a player who asked for less
//! motion, one whose light is not measured. A run is told in one room, as today's was on one renderer. Held: the picture's size; each draw call of the
//! picture's and of the sheet's with the card's state then; the uniforms in the order they were first told, their numbers to the bit as the card
//! keeps them (the pictures' units and `u_see` left out); what the renderer keeps, what the sheet is told and how see-through it is, as 64 bits; the
//! sheet's mesh. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use forms::gate::told::Footing;
use sim::horizon::told::{
    Blend, HORIZON_RADIUS, Laid, Now, Room, SHEET, SIZES, Sheeted, Start, Step, Surface, Target, Way, clear_of, disc, discs, picture_size, prepare, sheet, waves_told,
};
use sim::horizon::{HorizonParams, Wave, wave_uniforms};
use sim::vortex::behind::Vortex;
use sim::vortex::{Kind, Passage, VortexParams};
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
fn there(u: &Value) -> Vec<u32> {
    u[1].as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u32).collect()
}

/// The surface's settings from today's, in today's order.
const SURFACE_KEYS: [&str; 27] = [
    "deep",
    "body",
    "core",
    "glintColor",
    "tint",
    "glow",
    "glowSize",
    "glints",
    "middle",
    "reach",
    "stretch",
    "soft",
    "halo",
    "water",
    "curve",
    "small",
    "rings",
    "ringCount",
    "drift",
    "ripples",
    "speed",
    "seeThrough",
    "relief",
    "waveStrength",
    "waveSpeed",
    "waveLength",
    "waveTurb",
];
fn surface_of(v: &[f64]) -> HorizonParams {
    let c = |i: usize| [v[i], v[i + 1], v[i + 2]];
    let n = &v[15..];
    HorizonParams {
        deep: c(0),
        body: c(3),
        core: c(6),
        glint_color: c(9),
        tint: c(12),
        glow: n[0],
        glow_size: n[1],
        glints: n[2],
        middle: n[3],
        reach: n[4],
        stretch: n[5],
        soft: n[6],
        halo: n[7],
        water: n[8],
        curve: n[9],
        small: n[10],
        rings: n[11],
        ring_count: n[12],
        drift: n[13],
        ripples: n[14],
        speed: n[15],
        see_through: n[16],
        relief: n[17],
        wave_strength: n[18],
        wave_speed: n[19],
        wave_length: n[20],
        wave_turb: n[21],
    }
}

/// What a test has held so far.
#[derive(Default)]
struct Held {
    frames: usize,
    draws: [usize; 5],
    sheets: [usize; 3],
    uniforms: usize,
    numbers: usize,
    /// Numbers of 32 bits one step from today's (a sine's or a power's last place), and of 64 bits not today's to the bit.
    stepped: Vec<String>,
    near: usize,
    wide: usize,
    names: [Vec<&'static str>; 6],
    wrong: Vec<String>,
}
impl Held {
    /// A table against today's: the same names in the same order, the same bits (or one step of 32 bits off, counted).
    fn table(&mut self, at: &str, which: usize, ours: &[(&'static str, Vec<f32>)], theirs: &Value) {
        let rest: Vec<&Value> = theirs.as_array().unwrap().iter().filter(|u| !["u_phaseMap", "u_drawn", "u_see", "u_disc_"].contains(&u[0].as_str().unwrap())).collect();
        assert_eq!(ours.iter().map(|u| u.0).collect::<Vec<_>>(), rest.iter().map(|u| u[0].as_str().unwrap()).collect::<Vec<_>>(), "{at}: the uniforms told");
        for ((name, here), u) in ours.iter().zip(rest) {
            if !self.names[which].contains(name) {
                self.names[which].push(name);
            }
            self.uniforms += 1;
            self.numbers += here.len();
            let (a, b) = (bits(here), there(u));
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

fn laid_of(d: &Value) -> (usize, Laid) {
    let target = match d["target"].as_str().unwrap() {
        "RGBA/NEAREST" => Target::Phases,
        "RGBA8/LINEAR" => Target::Aside,
        "meter" => Target::Meter,
        "picture" => Target::Picture,
        other => panic!("drawn into {other}"),
    };
    let step = match (d["program"].as_str().unwrap(), target) {
        ("phase", _) => Step::Phase,
        ("surface", Target::Meter) => Step::Meter,
        ("surface", _) => Step::Surface,
        ("foam", _) => Step::Foam,
        ("blur", _) => Step::Blur,
        other => panic!("drawn by {other:?}"),
    };
    let strip = match d["mode"].as_str().unwrap() {
        "TRIANGLE_STRIP" => true,
        "TRIANGLES" => false,
        other => panic!("drawn as {other}"),
    };
    (
        step as usize,
        Laid {
            step,
            target,
            size: d["size"].as_u64().unwrap() as usize,
            cleared: d["cleared"].as_bool().unwrap(),
            blend: blend_of(&d["blend"]),
            strip,
            count: d["count"].as_u64().unwrap() as usize,
        },
    )
}
fn blend_of(v: &Value) -> Blend {
    if v.is_null() {
        return Blend::Off;
    }
    assert_eq!((v[0].as_str(), v[1].as_str()), (Some("ONE"), Some("ONE_MINUS_SRC_ALPHA")));
    Blend::Over
}
fn sheeted_of(d: &Value) -> Sheeted {
    assert_eq!((d["program"].as_str(), d["mode"].as_str()), (Some("disc"), Some("TRIANGLES")));
    let nearest = match d["func"].as_str().unwrap() {
        "LEQUAL" => true,
        "LESS" => false,
        other => panic!("its depth held to {other}"),
    };
    Sheeted { colour: d["colour"].as_bool(), depth: d["depth"].as_bool().unwrap(), nearest, blend: blend_of(&d["blend"]), count: d["count"].as_u64().unwrap() as usize }
}
fn surface_numbers(s: &Surface) -> Vec<f64> {
    [&s.bent[..], &s.swell, &[s.backwash], &s.ripple, &s.whirl, &s.whirled, &s.calm].concat()
}

/// A frame against today's, told in its run's room.
fn frame(case: &Value, sets: &[(HorizonParams, VortexParams)], room: &mut Room, held: &mut Held) {
    let k = case["k"].as_u64().unwrap();
    let (h, v) = &sets[case["set"].as_u64().unwrap() as usize];
    let n = &case["now"];
    let ripples: Vec<Wave> =
        n["ripples"].as_array().unwrap().iter().map(|w| Wave { x: num(&w[0]), y: num(&w[1]), at: num(&w[2]), strong: Some(&w[3]).filter(|s| !s.is_null()).map(num) }).collect();
    let footing = match case["footing"].as_str() {
        Some("ramp") => Footing::Ramp,
        Some("sgc") => Footing::Sgc,
        Some("floor") => Footing::Floor,
        _ => Footing::Buried,
    };
    let now = Now {
        ms: num(&n["ms"]),
        horizon: h,
        look: v,
        passage: Some(Passage { kind: if n["kind"] == "closing" { Kind::Closing } else { Kind::Opening }, at: num(&n["at"]) }),
        vortex: Some(&n["vortex"]).filter(|o| !o.is_null()).map(|o| Vortex { at: num(&o[0]), clear: o[1].as_bool().unwrap() }),
        ripples: &ripples,
        sea: case["sea"].as_bool().unwrap(),
        footing,
        sheen: [num(&case["flash"][0]), num(&case["flash"][1])],
    };
    let (beat, across) = (num(&case["beat"]), num(&case["across"]));
    assert_eq!(room.size() as u64, case["before"].as_u64().unwrap(), "{k}: its picture's size before");
    assert_eq!(picture_size(across, room.size()) as u64, if case["shown"].as_bool().unwrap() { case["size"].as_u64().unwrap() } else { picture_size(across, room.size()) as u64 });
    // The picture.
    let theirs = case["pictured"].as_array().unwrap();
    let mut ours = Vec::new();
    let surface = prepare(room, &now, beat, across, &mut |laid, told| ours.push((*laid, told.clone())));
    assert_eq!((room.shown(), room.size() as u64), (case["shown"].as_bool().unwrap(), case["size"].as_u64().unwrap()), "{k}: whether it is drawn, how big");
    assert_eq!(ours.iter().map(|o| o.0).collect::<Vec<_>>(), theirs.iter().map(|d| laid_of(d).1).collect::<Vec<_>>(), "{k}: the picture's draw calls");
    for ((laid, told), d) in ours.iter().zip(theirs) {
        held.draws[laid.step as usize] += 1;
        held.table(&format!("{k} {:?}", laid.step), laid_of(d).0, told, &d["told"]);
    }
    if let Some(kept) = Some(&case["kept"]).filter(|o| !o.is_null()) {
        held.wide(&format!("{k} kept"), &[room.calm(), room.time(), room.alpha()], &[num(&kept["calm"]), num(&kept["time"]), num(&kept["alpha"])]);
        assert_eq!(room.done(), kept["done"].as_bool().unwrap(), "{k}: whether it stands still");
    }
    // What the sheet is told of it.
    let s = &case["surface"];
    assert_eq!(surface.is_some(), !s.is_null(), "{k}: a surface");
    if let Some(ours) = &surface {
        let theirs = [nums(&s["bent"]), nums(&s["swell"]), vec![num(&s["backwash"])], nums(&s["ripple"]), nums(&s["whirl"]), nums(&s["whirled"]), nums(&s["calm"])].concat();
        held.wide(&format!("{k} surface"), &surface_numbers(ours), &theirs);
        let waves: Vec<u32> = s["waves"].as_array().unwrap().iter().map(|b| b.as_u64().unwrap() as u32).collect();
        assert_eq!(bits(&ours.waves), waves, "{k}: its ripples");
    }
    // From where the eye is, then the sheet each way.
    let eye = [num(&case["eye"][0]), num(&case["eye"][1]), num(&case["eye"][2])];
    held.wide(&format!("{k} centre"), &[now.centre()], &[num(&case["centre"])]);
    let clear = clear_of(&now, eye, now.centre());
    held.wide(&format!("{k} clear"), &[clear], &[num(&case["clear"])]);
    for (i, (way, theirs)) in [Way::Whole, Way::Place, Way::Light].into_iter().zip(case["discs"].as_array().unwrap()).enumerate() {
        let (gain, depth) = way.asked();
        assert_eq!((gain, depth), (num(&theirs["gain"]), theirs["depth"].as_bool().unwrap()));
        let theirs = theirs["draws"].as_array().unwrap();
        let ours = surface.as_ref().map_or(Vec::new(), |s| discs(room, s, (clear, now.centre()), way));
        assert_eq!(ours.iter().map(|o| o.state).collect::<Vec<_>>(), theirs.iter().map(sheeted_of).collect::<Vec<_>>(), "{k} {way:?}: the sheet's draw calls");
        for (o, d) in ours.iter().zip(theirs) {
            held.sheets[i] += 1;
            held.table(&format!("{k} {way:?}"), 5, &o.told, &d["told"]);
        }
    }
    held.frames += 1;
}

#[test]
fn the_card_is_told_what_today_s_is() {
    let (Some(cases), Some(sets), Some(facts)) = (lines("horizonDrawn.jsonl"), lines("horizonDrawnSets.jsonl"), lines("horizonDrawnFacts.jsonl")) else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let facts = &facts[0];
    assert_eq!(SIZES.map(|s| s as f64).to_vec(), nums(&facts["sizes"]), "its picture's sizes");
    assert_eq!(SHEET.map(|s| s as f64).to_vec(), nums(&facts["sheet"]), "its sheet's rings and points round");
    assert_eq!(HORIZON_RADIUS.to_bits(), num(&facts["radius"]).to_bits(), "its radius");
    let sets: Vec<(HorizonParams, VortexParams)> = sets
        .iter()
        .map(|s| {
            assert_eq!(s["hKeys"].as_array().unwrap().iter().map(|k| k.as_str().unwrap()).collect::<Vec<_>>(), SURFACE_KEYS, "the surface's settings, in today's order");
            (surface_of(&nums(&s["h"])), VortexParams::from_values(&nums(&s["v"])).unwrap())
        })
        .collect();
    assert_eq!((sets[0].0, sets[0].1), (sim::horizon::HORIZON_DEFAULTS, sim::vortex::VORTEX_DEFAULTS), "the game's own settings");
    let mut held = Held::default();
    let mut room = Room::new(Start { clock: 0.0, still: false, measure: true });
    for case in &cases {
        if case["first"].as_bool().unwrap() {
            room = Room::new(Start { clock: num(&case["clock"]), still: case["still"].as_bool().unwrap(), measure: case["measure"].as_bool().unwrap() });
        }
        frame(case, &sets, &mut room, &mut held);
    }
    // Every name told is one its program's sources have.
    for (told, program) in held.names.iter().zip(["phase", "surface", "surface", "foam", "blur", "disc"]) {
        let named: Vec<&str> = facts["uniforms"][program].as_array().unwrap().iter().map(|n| n.as_str().unwrap()).collect();
        assert!(told.iter().all(|n| named.contains(n)), "{program} has no place for some of {told:?}");
    }
    println!(
        "{} frames; the picture's draw calls: {} of its phases' map, {} of its surface, {} for its meter, {} of its foam, {} blurred; the sheet's: {} whole, {} its place alone, {} its light alone",
        held.frames, held.draws[0], held.draws[1], held.draws[2], held.draws[3], held.draws[4], held.sheets[0], held.sheets[1], held.sheets[2]
    );
    println!(
        "{} uniforms ({} numbers) held to the bit but {} one step off; {} numbers of 64 bits, {} of them a last place off",
        held.uniforms,
        held.numbers,
        held.stepped.len(),
        held.wide,
        held.near
    );
    for s in held.stepped.iter().take(6) {
        println!("  a step off: {s}");
    }
    println!("surface: {}\nfoam: {}\nblur: {}\nsheet: {}", held.names[1].join(" "), held.names[3].join(" "), held.names[4].join(" "), held.names[5].join(" "));
    assert!(held.draws.iter().chain(&held.sheets).all(|n| *n > 0), "a kind of draw call was never met");
    assert!(held.wrong.is_empty(), "{} numbers are not today's:\n{}", held.wrong.len(), held.wrong.iter().take(12).cloned().collect::<Vec<_>>().join("\n"));
    assert!(held.stepped.len() * 200 < held.numbers, "too many a step off: {}", held.stepped.len());
}

#[test]
fn its_sheet_is_today_s() {
    let (Some(corners), Some(triangles)) = (list::<f32>("horizonDrawn/corners.f32"), list::<u16>("horizonDrawn/triangles.u16")) else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let (ours, ours_triangles) = sheet();
    assert_eq!(bits(&ours), bits(&corners), "its corners");
    assert_eq!(ours_triangles, triangles, "its triangles");
    assert_eq!((ours.len(), ours_triangles.len()), ((SHEET[0] + 1) * (SHEET[1] + 1) * 2, SHEET[0] * SHEET[1] * 6));
    println!("its sheet: {} corners, {} triangles' corners, to the bit", ours.len() / 2, ours_triangles.len());
}

/// The ripples a shader is given, made without asking for memory, against the rule kept (`wave_uniforms`) and the size rule's steps.
#[test]
fn ripples_and_sizes() {
    let wave = |i: usize| Wave { x: i as f64 * 0.1, y: -0.2, at: 1000.0 + 700.0 * i as f64, strong: i.is_multiple_of(2).then_some(1.5) };
    for n in 0..9 {
        let waves: Vec<Wave> = (0..n).map(wave).collect();
        for now in [900.0, 1000.0, 2500.0, 4000.0, 4100.0, 6000.0, 20000.0] {
            assert_eq!(bits(&waves_told(None, &waves, now)), bits(&wave_uniforms(&waves, now)), "{n} ripples at {now}");
        }
    }
    assert_eq!([picture_size(100.0, 0), picture_size(128.0, 0), picture_size(129.0, 0), picture_size(5000.0, 256)], [256, 256, 384, 1536]);
    // (Smaller only once well under it.)
    assert_eq!([picture_size(300.0, 1024), picture_size(394.0, 1024), picture_size(130.0, 1024), picture_size(0.0, 1536)], [1024, 1024, 384, 256]);
    // (Nothing drawn where there is no event horizon.)
    let mut room = Room::new(Start { clock: 1.0, still: false, measure: true });
    let s = Surface {
        bent: [0.0; 3],
        swell: [0.0; 4],
        backwash: 0.0,
        waves: [0.0; 16],
        ripple: [0.0; 3],
        whirl: [0.0; 4],
        whirled: [0.0; 4],
        calm: [0.0; 2],
        params: sim::horizon::HORIZON_DEFAULTS,
    };
    disc(&mut room, &s, (0.0, 2.0), Way::Whole, &mut |_, _| panic!("drawn"));
}
