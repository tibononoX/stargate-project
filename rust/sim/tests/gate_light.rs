//! The Stargate's own light against today's (`gateLight.jsonl`, `tools/today/answers/gateLight.ts`): the block `Gate_`'s 92 numbers over some 90 states
//! of the gate (dark, its chevrons lighting, locked, opening at each stage of the kawoosh, open, closing; each footing; several clocks, eyes and
//! patches of molten rock), held as the card takes them (32 bits) to the bit; what the eye's meter takes of it at ten eyes and the light at ten places
//! from each block (64 bits, sines and roots in them), to the bit too: none is a last place off; the flicker's meter, its picture's mean, its colour
//! and the iris, to the bit. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use forms::gate::told::{Footing, centre_for};
use sim::gate_light::glow::{FLICKER_GAIN, FLICKER_MIN, GLOW_PEAK, Meter, disc_average, light_color, past_iris, shown};
use sim::gate_light::{
    CHEVRON_CD, CHEVRON_CENTERS, DEFAULT_GLOW_COLOR, FLICKER_MAX, GATE_POINTS, GLOWS, Glow, HORIZON_CD, HORIZON_RADIUS, KAWOOSH_CD, Lit, MOST_LAVA, NUMBERS, SUN_LUX, WAVES, block,
    horizon_drawn, light_at, pool_at, shines,
};
use sim::gate_light::seen::{BESIDE_IT, PATCHES, Seen, flicker, seen};
use sim::vortex::behind::Vortex;
use sim::vortex::{Kind, Passage};
use today::Value;

fn num(v: &Value) -> f64 {
    match v {
        Value::Number(n) => n.as_f64().unwrap(),
        Value::String(s) if s == "-0" => -0.0,
        Value::String(s) if s == "Infinity" => f64::INFINITY,
        Value::String(s) if s == "-Infinity" => f64::NEG_INFINITY,
        other => panic!("no number: {other}"),
    }
}
fn nums(v: &Value) -> Vec<f64> {
    match v {
        Value::Array(a) => a.iter().flat_map(nums).collect(),
        Value::Object(o) => o.values().flat_map(nums).collect(),
        Value::Null => vec![],
        one => vec![num(one)],
    }
}
fn three(v: &[f64]) -> [f64; 3] {
    [v[0], v[1], v[2]]
}
fn glow_of(v: &Value) -> Option<Glow> {
    (!v.is_null()).then(|| Glow { color: three(&nums(&v["color"])), level: num(&v["level"]) })
}
fn flat(g: Option<Glow>) -> Vec<f64> {
    g.map_or(vec![], |g| vec![g.color[0], g.color[1], g.color[2], g.level])
}

/// A case's gate, the eye's opening and what is molten, and its wormhole.
fn asked(v: &Value) -> (Lit, f64, Vec<[f64; 4]>, Option<Passage>) {
    let footing = match v["footing"].as_str() {
        None | Some("buried") => Footing::Buried,
        Some("ramp") => Footing::Ramp,
        Some("sgc") => Footing::Sgc,
        Some("floor") => Footing::Floor,
        Some(other) => panic!("no footing: {other}"),
    };
    let passage = (!v["passage"].is_null()).then(|| Passage { kind: if v["passage"]["kind"] == "opening" { Kind::Opening } else { Kind::Closing }, at: num(&v["passage"]["at"]) });
    let vortex = (!v["vortex"].is_null()).then(|| Vortex { at: num(&v["vortex"]["at"]), clear: v["vortex"]["clear"].as_bool().unwrap() });
    let lit = Lit {
        lit: v["lit"].as_i64().unwrap() as i32,
        lock: v["lock"].as_bool().unwrap(),
        horizon: passage.is_some(),
        vortex,
        ms: num(&v["ms"]),
        footing,
        glow: glow_of(&v["glow"]),
    };
    let lava = v["lava"].as_array().unwrap().iter().map(|l| <[f64; 4]>::try_from(nums(l)).unwrap()).collect();
    (lit, num(&v["open"]), lava, passage)
}

/// How many of ours are not today's to the bit; none may be further than `within` of it (of the larger of the two), or `what` says which.
fn held(today: &[f64], ours: &[f64], within: f64, what: &str) -> usize {
    assert_eq!(today.len(), ours.len(), "{what}: how many");
    let mut off = 0;
    for (k, (a, b)) in today.iter().zip(ours).enumerate() {
        if a.to_bits() != b.to_bits() {
            off += 1;
            assert!((a - b).abs() <= within * a.abs().max(b.abs()), "{what}[{k}]: {a} today, {b} here");
        }
    }
    off
}

#[test]
fn the_gates_light_is_todays() {
    let Some(lines) = today::lines("gateLight.jsonl") else { return };
    let (mut cases, mut blocks, mut lit_blocks, mut plumes, mut pools, mut ats) = (0, 0, 0, 0, [0usize; 2], [0usize; 2]);
    for line in &lines {
        let v = &line["v"];
        match line["f"].as_str().unwrap() {
            "constants" => constants(v),
            "case" => {
                let name = line["name"].as_str().unwrap();
                let (lit, open, lava, passage) = asked(&line["in"]);
                let ours = block(&lit, open, &lava);
                let today: Vec<f32> = nums(&line["block"]).iter().map(|v| *v as f32).collect();
                assert_eq!(today.len(), NUMBERS);
                for (k, (a, b)) in today.iter().zip(ours.flat()).enumerate() {
                    assert_eq!(a.to_bits(), b.to_bits(), "{name}: the block's {k}th: {a} today, {b} here");
                }
                blocks += NUMBERS;
                lit_blocks += usize::from(today[0] > 0.0);
                plumes += usize::from(today[9] > 0.0);
                for eye in line["pool"].as_array().unwrap().iter().map(nums) {
                    pools[0] += 3;
                    pools[1] += held(&eye[3..], &pool_at(&lit, three(&eye)), 0.0, &format!("{name}: the pool at {:?}", &eye[..3]));
                }
                for at in line["at"].as_array().unwrap().iter().map(nums) {
                    let (blue, orange) = light_at(&ours, three(&at), three(&at[3..]));
                    ats[0] += 6;
                    ats[1] += held(&at[6..], &[blue, orange].concat(), 0.0, &format!("{name}: the light at {:?}", &at[..6]));
                }
                assert_eq!(horizon_drawn(passage.as_ref(), lit.ms), line["drawn"].as_bool().unwrap(), "{name}: drawn");
                assert_eq!(shines(passage.as_ref(), lit.ms, &[0.0; 9], &[0.0; 8], &[0.0; 4]), line["drawn"].as_bool().unwrap(), "{name}: shines");
                cases += 1;
            }
            "meter" => {
                let mut meter = Meter::default();
                assert_eq!(held(&nums(&line["first"]), &flat(Some(meter.glow())), 0.0, "the meter at first"), 0);
                for (k, add) in line["adds"].as_array().unwrap().iter().map(nums).enumerate() {
                    assert_eq!(held(&add[4..], &flat(Some(meter.add(three(&add), add[3]))), 0.0, &format!("the meter's {k}th")), 0);
                }
            }
            "average" => {
                let pixels: Vec<u8> = nums(&line["pixels"]).iter().map(|v| *v as u8).collect();
                assert_eq!(held(&nums(v), &disc_average(&pixels, num(&line["size"])), 0.0, "a picture's mean"), 0);
            }
            "color" => assert_eq!(held(&nums(v), &light_color(three(&nums(&line["c"]))), 0.0, "a light's colour"), 0),
            "iris" => {
                let since = num(&line["since"]);
                assert_eq!(held(&nums(v), &[past_iris(true, since), past_iris(false, since)], 0.0, "past an iris"), 0);
            }
            "shown" => {
                let ours = shown(glow_of(&line["current"]), line["closed"].as_bool().unwrap(), num(&line["since"]));
                assert_eq!(held(&nums(v), &flat(ours), 0.0, "shown"), 0);
            }
            other => panic!("no such answer: {other}"),
        }
    }
    assert!(cases >= 80 && lit_blocks >= 70 && plumes >= 10, "{cases} cases, {lit_blocks} lit, {plumes} with a kawoosh");
    println!("{cases} cases ({lit_blocks} lit, {plumes} with a kawoosh): {blocks} numbers of the block to the bit (32 bits)");
    println!("the eye's meter: {} numbers, {} not to the bit", pools[0], pools[1]);
    println!("the light at a place: {} numbers, {} not to the bit", ats[0], ats[1]);
}

fn constants(v: &Value) {
    let ours = [GLOWS, HORIZON_CD, KAWOOSH_CD, CHEVRON_CD, GATE_POINTS as f64, SUN_LUX, MOST_LAVA as f64, HORIZON_RADIUS, WAVES, GLOW_PEAK, FLICKER_GAIN, FLICKER_MIN, FLICKER_MAX];
    let names = ["glows", "horizonCd", "kawooshCd", "chevronCd", "points", "sunLux", "mostLava", "radius", "waves", "peak", "gain", "min", "max"];
    for (name, ours) in names.iter().zip(ours) {
        assert_eq!(num(&v[*name]).to_bits(), ours.to_bits(), "{name}");
    }
    assert_eq!(nums(&v["centers"]), CHEVRON_CENTERS.concat());
    assert_eq!(nums(&v["calm"]), DEFAULT_GLOW_COLOR);
    let centres = [Footing::Ramp, Footing::Buried, Footing::Sgc, Footing::Floor].map(centre_for);
    assert_eq!(held(&nums(&v["centres"]), &centres, 0.0, "the gate's middle"), 0);
}

fn told(kind: Kind, ms: f64) -> (Seen, sim::gate_light::Block) {
    told_at(kind, ms, 0.0)
}
fn told_at(kind: Kind, ms: f64, clock: f64) -> (Seen, sim::gate_light::Block) {
    let (passage, vortex) = (Passage { kind, at: 0.0 }, Vortex { at: 0.0, clear: true });
    let lit = Lit { lit: 7, lock: true, horizon: true, vortex: (kind == Kind::Opening).then_some(vortex), ms, footing: Footing::Buried, glow: Some(Glow { color: DEFAULT_GLOW_COLOR, level: 1.0 }) };
    let seen = seen(&passage, ms);
    (seen, block(&lit, 1.0, &[]).as_seen(&seen, clock))
}
fn bright(c: [f64; 3]) -> f64 {
    0.2126 * c[0] + 0.7152 * c[1] + 0.0722 * c[2]
}

/// Its light is of the colours of what gives it (the owner, 2026-12-25): its calm water's blue, white while its disc is, the chevrons' orange.
#[test]
fn its_light_is_of_its_sources_colours() {
    let calm = told(Kind::Opening, 60_000.0).1;
    assert!(calm.gate_disc[2] > 10.0 * calm.gate_disc[0] && calm.gate_disc[2] > 4.0 * calm.gate_disc[1], "blue: {:?}", calm.gate_disc);
    assert!(calm.gate_chevrons[0] > 2.5 * calm.gate_chevrons[1] && calm.gate_chevrons[1] > 5.0 * calm.gate_chevrons[2], "orange: {:?}", calm.gate_chevrons);
    for (kind, ms) in [(Kind::Opening, 1500.0), (Kind::Closing, 2150.0)] {
        let white = told(kind, ms).1.gate_disc;
        assert!(white[2] < 1.3 * white[0], "white: {white:?}");
    }
}

/// What it casts goes with what is seen of it as it opens and shuts (the owner, 2026-12-25): none before its water is there, strongest as that is; no jump from one frame to
/// the next; none once it is gone.
#[test]
fn its_light_is_in_step_with_what_is_seen() {
    let there = |ms: f64, kind: Kind| {
        let (seen, b) = told(kind, ms);
        // (From far before it: nearer, the kawoosh lights the more for coming closer. None of it is in the ground, as the foot of the disc is.)
        let cast = bright(light_at(&b, [0.0, 3.0, 45.0], [0.0, 0.0, -1.0]).0);
        (seen.water + seen.plume, cast)
    };
    let calm = there(60_000.0, Kind::Opening).1;
    for (kind, long) in [(Kind::Opening, 8000.0), (Kind::Closing, 2920.0)] {
        let mut was = None::<f64>;
        for ms in (0..(long / 16.0) as u32).map(|k| f64::from(k) * 16.0) {
            let (seen, cast) = there(ms, kind);
            let cast = cast / calm;
            assert!((cast - seen).abs() <= 0.25 * seen + 1e-9, "{kind:?}, {ms} ms: seen {seen:.2}, cast {cast:.2}, of its calm water's");
            assert!(was.is_none_or(|w| (cast - w).abs() < 0.8), "{kind:?}, {ms} ms: {was:?}, then {cast}");
            was = Some(cast);
        }
    }
    assert!(there(540.0, Kind::Opening).1 == 0.0 && there(2900.0, Kind::Closing).1 < 1e-9, "none before it, none after");
}

/// Its calm water's light flickers a little (the owner, 2026-12-25), all of it by less than a tenth from its least to its most (docs/LOOK_RULES.md: nothing makes the whole
/// view flicker), in patches by more; its disc all white does not; and its clock comes round with no jump.
#[test]
fn its_calm_light_flickers_a_little() {
    let all: Vec<f64> = (0..60_000).map(|k| flicker(f64::from(k) * 0.01)).collect();
    let [least, most] = [all.iter().copied().fold(f64::MAX, f64::min), all.iter().copied().fold(0.0, f64::max)];
    assert!(most - least > 0.04 && most - least < 0.1 * least, "{least} to {most}");
    assert!((all.iter().sum::<f64>() / all.len() as f64 - 1.0).abs() < 1e-3);
    assert!((flicker(599.999) - flicker(600.001)).abs() < 1e-3);
    let two = |kind: Kind, ms: f64| [1.0, 1.3].map(|clock| told_at(kind, ms, clock).1);
    let calm = two(Kind::Opening, 60_000.0);
    assert!(calm[0].gate_disc != calm[1].gate_disc && (f64::from(calm[0].gate_on[1]) - PATCHES).abs() < 1e-6, "calm, it flickers");
    let white = two(Kind::Closing, 2000.0);
    assert!(white[0].gate_disc == white[1].gate_disc && white[0].gate_on[1] == 0.0, "white, it is steady");
}

/// By an open gate its chevrons light what is beside them alone; before it opens, as far as their light shows.
#[test]
fn its_chevrons_are_drowned_by_the_open_gates_light() {
    let far = |ms: f64| {
        let mut b = told(Kind::Opening, ms).1;
        b.gate_chevrons[..3].iter_mut().for_each(|c| *c *= 100.0);
        b.as_far_as_it_shows().1.iter().map(|l| l.far).fold(0.0, f64::max)
    };
    assert!(far(0.0) > 4.0 * BESIDE_IT, "as far as their light shows: {}", far(0.0));
    assert!((far(60_000.0) - BESIDE_IT).abs() < 1e-6, "beside them: {}", far(60_000.0));
}

#[test]
fn what_shines() {
    let (none, keys, dome) = ([0.0; 9], [0.0f32; 8], [0.0f32; 4]);
    assert!(!shines(None, 0.0, &none, &keys, &dome));
    assert!(shines(None, 0.0, &[0.0, 0.0, 0.2, 0.0, 0.0, 0.0, 0.0, 0.0, 0.0], &keys, &dome));
    // (A key's lights are its first two numbers; held down or the keyboard on it shines nothing.)
    assert!(shines(None, 0.0, &none, &[0.0, 0.0, 0.0, 0.0, 0.0, 0.5, 0.0, 0.0], &dome));
    assert!(!shines(None, 0.0, &none, &[0.0, 0.0, 1.0, 1.0, 0.0, 0.0, 1.0, 1.0], &dome));
    assert!(shines(None, 0.0, &none, &keys, &[0.0, 1.0, 0.0, 0.0]));
    assert!(!shines(None, 0.0, &none, &keys, &[0.0, 0.0, 1.0, 1.0]));
}
