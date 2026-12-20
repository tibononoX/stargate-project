//! The wormhole's opening and closing and its surface's pure parts against today's (`vortex.jsonl`, `tools/today/answers/vortex.ts`): the numbers the
//! game runs by; every rule that takes a moment, every 10 ms from 200 ms before an opening and a closing to 200 ms past their ends by the game's
//! settings, and at moments by seeded chance by 100 other sets of them; an opening's own look by each set; its puffs and its column's bubbles whole
//! at fewer moments. To the bit where no sine or power is taken, within 1e-12 of each number elsewhere; the puffs and the bubbles, which are written as
//! the card takes them (32 bits), within one step of such a number: a last place of a sine can tip one over. Where today's answers are not at hand,
//! nothing is held.
#![allow(clippy::unwrap_used)]
use std::collections::BTreeMap;

use rules::gate::{GatePhase, IrisState};
use rules::timings::TIMINGS;
use sim::horizon::{FADE_IN_MS, FADE_OUT_MS, HORIZON, HORIZON_DEFAULTS, HORIZON_UNIFORMS, MAX_WAVES, WAVE_SECONDS, Wave, horizon_alpha, wave_uniforms};
use sim::vortex::behind::{Deep, Vortex, behind_at, bend_at, clear_at, clear_of, deep_at, last_of, plume_lamp, whirl_at};
use sim::vortex::disc::{WHITE_GLOW, disc_at, disc_smear, flecks_at, glow_of, haze_at, joined_at, melt_at, pull_at, pulled_at, smear_at, stir_at, swell_at, whiten_at};
use sim::vortex::own::{Own, Shape, caught, in_sea, leant, own_of, roomiest, sided};
use sim::vortex::plume::{
    BOILS, CAP, NARROWS, PUFF_FLOATS, PUFFS, ROUGH, base_at, flux_at, place_boils, place_puffs, puffs_of, radius_at, reach_at, torn_at, turbulent_at, width_at,
};
use sim::vortex::{Kind, OPEN_AT, Opens, PHASES_CLOSING, PHASES_OPENING, SHUTS, Seen, Shuts, VORTEX_DEFAULTS, VortexParams, WHEN, in_step, passage_of};
use today::Value;

/// The numbers of an answer, in the order it holds them (out.ts `plain`: "-0" for minus zero; yes and no as 1 and 0; nothing as none).
fn nums(v: &Value) -> Vec<f64> {
    match v {
        Value::Number(n) => vec![n.as_f64().unwrap()],
        Value::Bool(b) => vec![f64::from(u8::from(*b))],
        Value::String(s) => vec![match s.as_str() {
            "-0" => -0.0,
            "NaN" => f64::NAN,
            "Infinity" => f64::INFINITY,
            "-Infinity" => f64::NEG_INFINITY,
            other => panic!("no number: {other}"),
        }],
        Value::Array(a) => a.iter().flat_map(nums).collect(),
        Value::Object(o) => o.values().flat_map(nums).collect(),
        Value::Null => vec![],
    }
}
fn flag(v: bool) -> f64 {
    f64::from(u8::from(v))
}
/// A setting's name as today's has it.
fn camel(name: &str) -> String {
    let mut out = String::new();
    let mut up = false;
    for c in name.chars() {
        match c {
            '_' => up = true,
            c if up => {
                out.push(c.to_ascii_uppercase());
                up = false;
            }
            c => out.push(c),
        }
    }
    out
}

/// How near ours must be to today's, of each number: to the bit; a last place or so of a sum; one step of a number of 32 bits.
const BIT: f64 = 0.0;
const NEAR: f64 = 1e-12;
const STEP: f64 = 1.2e-7;
/// What was held to today's: the worst of each rule, of its number, of how many, how many of them not to the bit; those that are off.
#[derive(Default)]
struct Held {
    worst: BTreeMap<String, (f64, usize, usize)>,
    wrong: Vec<String>,
}
impl Held {
    /// Ours against today's, each number `within` so much of it.
    fn hold(&mut self, rule: &str, within: f64, theirs: &[f64], ours: &[f64], at: &dyn Fn() -> String) {
        let one = |(a, b): (&f64, &f64)| if a.to_bits() == b.to_bits() || (a.is_nan() && b.is_nan()) { 0.0 } else { f64::max((a - b).abs() / a.abs(), f64::MIN_POSITIVE) };
        let offs: Vec<f64> = theirs.iter().zip(ours).map(one).collect();
        let off = if theirs.len() == ours.len() { offs.iter().copied().fold(0.0, f64::max) } else { f64::INFINITY };
        let worst = self.worst.entry(rule.to_string()).or_default();
        *worst = (worst.0.max(off), worst.1 + theirs.len(), worst.2 + offs.iter().filter(|o| **o > 0.0).count());
        if off > within && self.wrong.len() < 12 {
            // (The first that is off, of a long list.)
            let k = offs.iter().position(|o| *o > within).unwrap_or(0);
            let some = |of: &[f64]| format!("{} numbers, from the {k}th {:?}", of.len(), &of[k.min(of.len())..(k + 8).min(of.len())]);
            self.wrong.push(format!("{rule}, {}: {off:e} off\n   today {}\n   ours  {}", at(), some(theirs), some(ours)));
        }
    }
    fn told(&self, what: &str) {
        println!("{what}:");
        let (mut bit, mut near) = (Vec::new(), Vec::new());
        for (rule, (off, count, differ)) in &self.worst {
            if *off == 0.0 { bit.push(format!("{rule} ({count})")) } else { near.push(format!("{rule} {off:.1e} ({differ} of {count})")) }
        }
        println!("   to the bit: {}", bit.join(", "));
        println!("   off at the most, of the number (how many are, of how many): {}", if near.is_empty() { "none".to_string() } else { near.join(", ") });
        let worst = self.worst.values().map(|w| w.0).fold(0.0, f64::max);
        println!("   the worst of all: {worst:e}");
        assert!(self.wrong.is_empty(), "{}", self.wrong.join("\n"));
    }
}

fn answers() -> Option<Vec<Value>> {
    let all = today::lines("vortex.jsonl");
    if all.is_none() {
        println!("today's answers are not at hand: nothing held");
    }
    all
}
fn texts(v: &Value) -> Vec<&str> {
    v.as_array().unwrap().iter().map(|s| s.as_str().unwrap()).collect()
}

#[test]
fn the_numbers_the_game_runs_by() {
    let Some(all) = answers() else { return };
    let c = &all[0];
    assert_eq!(c["f"], "constants");
    assert_eq!(nums(&c["timings"]), [TIMINGS.open_sound, TIMINGS.open, TIMINGS.kawoosh, TIMINGS.close]);
    assert_eq!(nums(&c["openAt"]), [OPEN_AT]);
    assert_eq!((nums(&c["when"]), texts(&c["whenKeys"])), (WHEN.values().to_vec(), Opens::NAMES.to_vec()));
    assert_eq!((nums(&c["shuts"]), texts(&c["shutsKeys"])), (SHUTS.values().to_vec(), Shuts::NAMES.to_vec()));
    assert_eq!(in_step(&WHEN, &SHUTS), (WHEN, SHUTS));
    assert_eq!(texts(&c["keys"]), VortexParams::NAMES.iter().map(|n| camel(n)).collect::<Vec<_>>());
    assert_eq!(nums(&c["vortex"]), VORTEX_DEFAULTS.values());
    assert_eq!((texts(&c["phases"]["opening"]), texts(&c["phases"]["closing"])), (PHASES_OPENING.to_vec(), PHASES_CLOSING.to_vec()));
    assert_eq!(nums(&c["cap"]), [CAP]);
    assert_eq!(nums(&c["narrows"]), [NARROWS]);
    assert_eq!(nums(&c["rough"]), [ROUGH]);
    assert_eq!([&c["puffs"], &c["puffFloats"], &c["boils"], &c["maxWaves"]].map(|v| v.as_u64().unwrap() as usize), [PUFFS, PUFF_FLOATS, BOILS, MAX_WAVES]);
    assert_eq!(nums(&c["whiteGlow"]), WHITE_GLOW);
    // (The deep water's moments: each after the one today's names.)
    let after = |key: &str| WHEN.values()[Opens::NAMES.iter().position(|n| *n == c["deep"][key]).unwrap()];
    let deep = [(Deep::Shows, "deepShows", 0.5), (Deep::Bare, "deepBare", -0.25), (Deep::Calms, "deepCalms", 1.5), (Deep::Calm, "deepCalm", 2.0)];
    for (key, name, s) in deep {
        let p = VortexParams { deep_shows: s, deep_bare: s, deep_calms: s, deep_calm: s, ..VORTEX_DEFAULTS };
        assert_eq!(deep_at(key, &p), after(name) + 1000.0 * s, "{name}");
    }
    assert_eq!(nums(&c["horizon"]), [HORIZON.cx, HORIZON.cy, HORIZON.r]);
    assert_eq!(nums(&c["fades"]), [FADE_IN_MS, FADE_OUT_MS]);
    assert_eq!(nums(&c["waveSeconds"]), [WAVE_SECONDS]);
    assert_eq!(nums(&c["surface"]), HORIZON_DEFAULTS.values());
    assert_eq!(texts(&c["uniforms"]), HORIZON_UNIFORMS);
    // (Given in that order: each is the setting of its name.)
    let named: BTreeMap<&str, Vec<f64>> = texts(&c["surfaceKeys"]).into_iter().zip(c["surface"].as_array().unwrap().iter().map(nums)).collect();
    for (name, given) in HORIZON_UNIFORMS.iter().zip(HORIZON_DEFAULTS.uniforms()) {
        let ours = match given {
            sim::horizon::Given::Color(c) => c.to_vec(),
            sim::horizon::Given::Number(n) => vec![n],
        };
        assert_eq!(named[name], ours, "{name}");
    }
    println!("the numbers the game runs by: today's, all");
}

#[test]
fn what_is_asked_is_answered_as_today() {
    let Some(all) = answers() else { return };
    let mut held = Held::default();
    let real = |v: &Value| v.as_f64().unwrap();
    let phase = |v: &Value| (!v.is_null()).then(|| serde_json::from_value::<GatePhase>(v.clone()).unwrap());
    for line in &all {
        let (theirs, at) = (nums(&line["v"]), || line.to_string());
        match line["f"].as_str().unwrap() {
            "inStep" => {
                let (o, s) = in_step(&Opens::from_values(&nums(&line["opens"])).unwrap(), &Shuts::from_values(&nums(&line["shuts"])).unwrap());
                held.hold("in_step", BIT, &theirs, &[&o.values()[..], &s.values()].concat(), &at);
            }
            "passageOf" => {
                let seen = phase(&line["phase"]).map(|phase| Seen { phase, since: real(&line["since"]), iris: None });
                let ours = passage_of(seen.as_ref()).map_or(vec![], |p| vec![flag(p.kind == Kind::Closing), p.at]);
                held.hold("passage_of", BIT, &theirs, &ours, &at);
            }
            "clearOf" => {
                let iris = line["iris"].as_array().map(|i| IrisState { closed: i[0].as_bool().unwrap(), moving_until: i[1].as_f64() });
                let seen = phase(&line["phase"]).map(|phase| Seen { phase, since: real(&line["since"]), iris });
                let was = line["was"].as_array().map(|w| Vortex { at: real(&w[0]), clear: w[1].as_bool().unwrap() });
                let ours = clear_of(was.as_ref(), seen.as_ref()).map_or(vec![], |v| vec![v.at, flag(v.clear)]);
                held.hold("clear_of", BIT, &theirs, &ours, &at);
            }
            "horizonAlpha" => held.hold("horizon_alpha", BIT, &theirs, &[horizon_alpha(real(&line["since"]), line["until"].as_f64())], &at),
            "waveUniforms" => {
                let waves: Vec<Wave> = line["waves"].as_array().unwrap().iter().map(|w| Wave { x: real(&w[0]), y: real(&w[1]), at: real(&w[2]), strong: w[3].as_f64() }).collect();
                held.hold("wave_uniforms", BIT, &theirs, &wave_uniforms(&waves, real(&line["now"])).map(f64::from), &at);
            }
            _ => {}
        }
    }
    held.told("what is asked of the gate and of its surface");
}

/// A set of the vortex's settings, and what the answers were made with besides.
struct Set {
    n: u64,
    p: VortexParams,
    own: Own,
    disc: f64,
    centre: f64,
    spots: Vec<[f64; 3]>,
}
fn own_flat(own: &Own) -> Vec<f64> {
    [&own.shape.values()[..], &own.lean, &[own.patch, own.side], &own.middle, &[own.long, own.seed]].concat()
}
fn set_of(line: &Value, held: &mut Held) -> Set {
    let (p, s) = (VortexParams::from_values(&nums(&line["p"])).unwrap(), line);
    let (n, own, at) = (s["n"].as_u64().unwrap(), own_of(s["at"].as_f64().unwrap(), &p), || format!("set {}", s["n"]));
    let shape: &Shape = &own.shape;
    held.hold("own_of", NEAR, &nums(&s["own"]), &own_flat(&own), &at);
    held.hold("in_sea", NEAR, &nums(&s["sea"]), &own_flat(&in_sea(&own, true)), &at);
    assert_eq!(in_sea(&own, false), own);
    let room = roomiest(&p);
    held.hold("roomiest", BIT, &nums(&s["roomiest"]), &[room.length, room.head, room.neck, room.lumps, room.lean], &at);
    held.hold("deep_at", BIT, &nums(&s["deep"]), &[Deep::Shows, Deep::Bare, Deep::Calms, Deep::Calm].map(|k| deep_at(k, &p)), &at);
    held.hold("last_of", BIT, &nums(&s["last"]), &[last_of(false), last_of(true)], &at);
    let asked = |k: &str| s[k].as_array().unwrap().iter().map(nums).collect::<Vec<_>>();
    for a in asked("sided") {
        held.hold("sided", BIT, &a[2..], &[sided(a[0], a[1])], &at);
    }
    for a in asked("leant") {
        held.hold("leant", NEAR, &a[2..], &[leant(a[0], a[1])], &at);
    }
    for a in asked("radius") {
        let ours = [
            radius_at(a[0], shape.head, shape.neck, shape.head_long, a[1]),
            radius_at(a[0], shape.head, shape.neck, 1.0, 1.0),
            radius_at(0.0, shape.head, shape.neck, shape.head_long, 1.0),
        ];
        held.hold("radius_at", BIT, &a[2..], &ours, &at);
    }
    if n < 3 {
        let ours: Vec<f64> = puffs_of(own.seed).iter().flat_map(|f| [f.after, f.pace, f.from, f.turn, f.size, f.seed]).collect();
        held.hold("puffs_of", NEAR, &nums(&s["puffs"]), &ours, &at);
    }
    let spots = s["spots"].as_array().unwrap().iter().map(|v| <[f64; 3]>::try_from(nums(v)).unwrap()).collect();
    Set { n, p, own, disc: s["disc"].as_f64().unwrap(), centre: s["centre"].as_f64().unwrap(), spots }
}

/// Every rule of an opening's moment: its name in today's answers, how near it is held, ours.
fn opening(ms: f64, set: &Set) -> Vec<(&'static str, f64, Vec<f64>)> {
    let (p, own, s, disc) = (&set.p, &set.own, &set.own.shape, set.disc);
    let look = disc_at(Kind::Opening, ms, p);
    let (glow, level) = glow_of(&look, [0.4, 0.64, 1.1]);
    let (stir, behind, base) = (stir_at(ms, p), behind_at(ms, s, disc, p), base_at(s, width_at(ms, &s.widths()), reach_at(ms, s.length), disc));
    let lamp = plume_lamp(Some(&Vortex { at: 1_765_000_000_000.0 + 977.0 * set.n as f64, clear: true }), ms);
    assert_eq!(plume_lamp(Some(&Vortex { at: 5.0, clear: false }), ms), None);
    vec![
        ("disc", NEAR, disc_flat(&look)),
        ("glow", NEAR, [&glow[..], &[level]].concat()),
        ("flecks", NEAR, vec![flecks_at(ms, p)]),
        ("swell", NEAR, swell_at(ms, p).to_vec()),
        ("pull", NEAR, pull_at(ms, s.length, s.fabric).to_vec()),
        ("pulled", NEAR, pulled_at(ms, s.length, s.fabric, p).to_vec()),
        ("stir", NEAR, [&stir.stir[..], &[stir.flecked]].concat()),
        ("smear", NEAR, [smear_at(ms, s.length, &s.widths(), p.motion), smear_at(ms, s.length, &s.widths(), 1.0)].concat()),
        ("discSmear", NEAR, [disc_smear(ms, s.length, s.fabric, p.motion), disc_smear(ms, s.length, s.fabric, 1.0)].concat()),
        ("haze", BIT, vec![haze_at(ms)]),
        ("melt", NEAR, vec![melt_at(ms)]),
        ("joined", NEAR, vec![joined_at(ms)]),
        ("reach", BIT, vec![reach_at(ms, s.length)]),
        ("width", NEAR, vec![width_at(ms, &s.widths()), width_at(ms, &p.widths())]),
        ("flux", BIT, vec![flux_at(ms, s.length)]),
        ("turbulent", BIT, vec![turbulent_at(ms)]),
        ("torn", BIT, vec![torn_at(ms, s.spiky_when), torn_at(ms, 0.35)]),
        ("bend", NEAR, bend_at(ms, s, disc, p).to_vec()),
        ("whirl", NEAR, whirl_at(ms, p).to_vec()),
        ("clear", BIT, vec![clear_at(Kind::Opening, ms, p, false), clear_at(Kind::Opening, ms, p, true)]),
        ("behind", NEAR, [&[behind.water, behind.base, behind.clock][..], &behind.over].concat()),
        ("base", NEAR, vec![base.r, base.long, base.based]),
        ("caught", BIT, set.spots.iter().map(|at| flag(caught(*at, set.centre, ms, own))).collect()),
        ("lamp", NEAR, lamp.map_or(vec![], |l| vec![l.z, l.r, l.power])),
    ]
}
fn disc_flat(look: &sim::vortex::disc::DiscLook) -> Vec<f64> {
    [&look.mask[..], &look.white, &[look.azure, flag(look.surface), look.swell], &look.froth, &[look.loose, flag(look.foam), look.light, look.pale]].concat()
}
fn closing(ms: f64, p: &VortexParams) -> Vec<(&'static str, f64, Vec<f64>)> {
    let w = whiten_at(ms, p);
    vec![
        ("disc", NEAR, disc_flat(&disc_at(Kind::Closing, ms, p))),
        ("whiten", NEAR, [&w.gather[..], &w.edge, &[w.pale, w.crinkled, w.uneven, w.clock]].concat()),
        ("clear", BIT, vec![clear_at(Kind::Closing, ms, p, false)]),
    ]
}
/// Its puffs and its bubbles, as today's answers tell them: how many, then their numbers.
fn placed(ms: f64, set: &Set) -> [(&'static str, Vec<f64>); 3] {
    let (own, reach) = (&set.own, reach_at(ms, set.own.shape.length));
    let told =
        |count: usize, into: &[f32], from: usize| [vec![count as f64], into[from * PUFF_FLOATS..(from + count) * PUFF_FLOATS].iter().map(|v| f64::from(*v)).collect()].concat();
    let (mut a, mut b, mut c) = (vec![0f32; PUFFS * PUFF_FLOATS], vec![0f32; BOILS * PUFF_FLOATS], vec![0f32; (BOILS + 3) * PUFF_FLOATS]);
    let puffs = place_puffs(&puffs_of(own.seed), own, ms, reach, &mut a);
    let boils = place_boils(own, ms, reach, set.disc, &mut b, 0, false);
    let rounded = place_boils(own, ms, reach, set.disc, &mut c, 3, true);
    [("puffs", told(puffs, &a, 0)), ("boils", told(boils, &b, 0)), ("rounded", told(rounded, &c, 3))]
}

#[test]
fn it_opens_and_closes_as_today() {
    let Some(all) = answers() else { return };
    let (mut held, mut set, mut moments) = (Held::default(), None, [0usize; 3]);
    for line in &all {
        let f = line["f"].as_str().unwrap();
        if f == "set" {
            set = Some(set_of(line, &mut held));
        }
        let (Some(set), Some(ms)) = (&set, line["ms"].as_f64()) else { continue };
        let at = || format!("set {}, {ms} ms", set.n);
        match f {
            "opening" | "closing" => {
                moments[usize::from(f == "closing")] += 1;
                for (rule, within, ours) in if f == "opening" { opening(ms, set) } else { closing(ms, &set.p) } {
                    held.hold(&format!("{f}'s {rule}"), within, &nums(&line["v"][rule]), &ours, &at);
                }
            }
            "placed" => {
                moments[2] += 1;
                for (rule, ours) in placed(ms, set) {
                    held.hold(rule, STEP, &nums(&line[rule]), &ours, &at);
                }
            }
            _ => {}
        }
    }
    held.told(&format!("{} moments of openings, {} of closings, the puffs and bubbles of {}", moments[0], moments[1], moments[2]));
}
