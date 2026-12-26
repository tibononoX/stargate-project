//! The ground at the gate's foot (`moment::gate_foot`) against today's (tools/today/answers/gateFoot.ts: `glTrial.ts` `groundAtGate` itself, called, and
//! `gate.footHigh`): on eight worlds, at seven moments of each one's year at its gate and at forty other places of its planet. The rule from today's own
//! inputs, to the bit; then what a world made here reads of its own gate, beside today's.
//! Today's answers are made without a card or a worker, their heights' level set on the map's first level alone: each line at a gate has the gate's own
//! ground on that level (`gate`, 0 in the game) and its covers read at that height (`stood`), which are what the game reads (gateFoot.ts says why).
#![allow(clippy::unwrap_used)]
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use today::{Value, lines};
use world::moment::Light;
use world::moment::gate_foot::{GROWS, GateFoot, LEGS, Stands, foot_of, lives_of};
use world::numbers::covers::COVERS;
use world::sky::Colors;
use world::sky::light::{Lays, lays};
use world::sky::seasons::Now;
use world::worlds::{Stand, Which, Worlds};

const SEEDS: [u32; 8] = [3000, 114, 41, 6, 86, 161, 107, 66];

fn real(v: &Value) -> f64 {
    v.as_f64().unwrap()
}
fn three(v: &Value) -> [f64; 3] {
    core::array::from_fn(|k| real(&v[k]))
}
/// A world's answers: what the rule reads of it, then a line each time it was asked.
fn told(seed: u32) -> Option<(Value, Vec<Value>)> {
    let mut all = lines(&format!("gateFoot/{seed}.jsonl"))?;
    let first = all.remove(0);
    Some((first, all))
}
/// Its colours as today's has them: those the rule reads, the rest never read.
fn colors(first: &Value) -> Colors {
    let c = &first["colors"];
    Colors { grass: three(&c["grass"]), leaf: [0.0; 3], soil: [0.0; 3], rock: three(&c["rock"]), floor: three(&c["floor"]) }
}
fn tones(line: &Value) -> Box<Now> {
    let all = line["tones"].as_array().unwrap();
    let mut now = Box::new([[0.0; 3]; 2 * 32 * 3]);
    assert_eq!(all.len(), 3 * now.len());
    for (k, to) in now.iter_mut().enumerate() {
        *to = core::array::from_fn(|c| real(&all[3 * k + c]) as f32);
    }
    now
}
fn shares(line: &Value) -> [f32; 32] {
    core::array::from_fn(|k| real(&line["shares"][k]) as f32)
}
fn bits(v: [f64; 3]) -> [u64; 3] {
    v.map(f64::to_bits)
}

/// From what today's rule read (its covers' shares there, how far north, its tones, its colours, how habitable its world), its four answers: to the bit.
#[test]
fn the_ground_at_a_gate_s_foot_is_today_s() {
    if today::folder().is_none() || told(SEEDS[0]).is_none() {
        return println!("today's answers are not here (tools/today/answers/main.ts gateFoot)");
    }
    let (mut asked, mut covers) = (0, std::collections::BTreeSet::new());
    for seed in SEEDS {
        let (first, all) = told(seed).unwrap();
        assert_eq!(real(&first["legs"]), LEGS);
        for (i, cover) in COVERS.iter().enumerate() {
            let name = match lays(*cover) {
                Lays::Snow => "snow",
                Lays::Rock => "rock",
                Lays::Litter => "litter",
                Lays::Grass => "grass",
                Lays::Soil => "soil",
            };
            assert_eq!(first["lays"][i].as_str().unwrap(), name, "{cover:?}");
            assert_eq!(three(&first["grows"][i]), GROWS[i], "{cover:?}");
        }
        let (colors, lives) = (colors(&first), lives_of(real(&first["habitability"])));
        for line in &all {
            let stands = Stands { shares: shares(line), north: real(&line["north"]), high: real(&line["high"]), lives, winter: 0.0 };
            let ours = foot_of(&stands, &tones(line), &colors);
            let at = format!("seed {seed}, at {}, time {}", line["at"], line["time"]);
            assert_eq!(bits(ours.foot), bits(three(&line["foot"])), "its colour: {at}");
            assert_eq!(bits(ours.aged), bits(three(&line["aged"])), "what its years laid: {at}");
            assert_eq!(bits(ours.moss), bits(three(&line["moss"])), "its moss: {at}");
            assert_eq!(ours.high.to_bits(), real(&line["high"]).to_bits());
            asked += 1;
            covers.extend(stands.shares.iter().enumerate().filter(|(_, s)| **s > 0.0).map(|(i, _)| i));
        }
    }
    println!("{asked} feet to the bit, on {} covers of 32", covers.len());
}

/// How far apart, at the most.
#[derive(Default)]
struct Apart {
    shares: f64,
    north: f64,
    high: f64,
    colors: f64,
    tones: f64,
    foot: f64,
    aged: f64,
    moss: f64,
}
fn most(of: &mut f64, a: &[f64], b: &[f64]) {
    for (a, b) in a.iter().zip(b) {
        *of = of.max((a - b).abs());
    }
}

/// A world made here from its seed reads of its own gate what today's rule reads in the game (its covers there, how far north, its colours, its tones at
/// today's seasons) to the bit, and so answers as today's rule did wherever that read the same covers; the land under its legs is today's as near as
/// its ground is (`a_world_s_ground_is_today_s`). In today's look: the look from high up makes its near land's covers' borders as ragged as its far
/// land's (world/rules/fromHigh.wgsl `nearWay_`), which today's never were.
#[test]
fn a_world_reads_its_own_gate_s_foot() {
    if today::folder().is_none() || told(SEEDS[0]).is_none() {
        return println!("today's answers are not here (tools/today/answers/main.ts gateFoot)");
    }
    let pool = Pool::for_this_computer();
    let mut worlds = Worlds::new(8, 128, pool.threads());
    let ids = SEEDS.map(|s| worlds.ask_at(Which::gate(s), Stand::said(today::gate(s)), Need::Ahead, &pool).unwrap());
    let from = Instant::now();
    while !ids.iter().all(|id| worlds.get(*id).unwrap().ready()) {
        assert!(from.elapsed() < Duration::from_secs(120), "they never came");
        worlds.beat(&[], &pool);
        std::thread::sleep(Duration::from_millis(1));
    }
    let (mut apart, mut same) = (Apart::default(), 0);
    for (seed, id) in SEEDS.into_iter().zip(ids) {
        let (first, all) = told(seed).unwrap();
        let w = worlds.get(id).unwrap();
        let place = w.placed().unwrap();
        place.globe.from_high.store(false, std::sync::atomic::Ordering::Relaxed);
        let mut foot = GateFoot::new(place);
        let stands = foot.stands(place, &w.squares).expect("its gate's squares are there");
        // (The same ground along its water, from its left to its right: its two ends where its legs stand.)
        let along: [f32; 16] = foot.along(place, &w.squares, LEGS).expect("read as its legs' is");
        assert!((f64::from(along[0] + along[15]) / 2.0 - stands.high).abs() < 1e-5, "seed {seed}: {along:?}, {}", stands.high);
        let light = Light::new(place).expect("its system says where it is");
        let (ours, theirs) = (light.sky.colors, colors(&first));
        most(&mut apart.colors, &[ours.grass, ours.rock, ours.floor].concat(), &[theirs.grass, theirs.rock, theirs.floor].concat());
        assert_eq!(stands.lives, lives_of(real(&first["habitability"])), "seed {seed}");
        let named = |s: &[f32; 32]| s.iter().enumerate().filter(|(_, s)| **s > 0.0).map(|(i, s)| format!("{:?} {s}", COVERS[i])).collect::<Vec<_>>().join(", ");
        let today = real(&all[0]["high"]) - real(&all[0]["gate"]);
        println!("seed {seed}: {}, {:.2} north; under its legs {:.4} m, today's {today:.4}", named(&stands.shares), stands.north, stands.high);
        let wide = |t: &Now| t.iter().flatten().map(|v| f64::from(*v)).collect::<Vec<f64>>();
        let mut now = Box::new([[0.0; 3]; 2 * 32 * 3]);
        for line in all.iter().filter(|l| l["at"].is_null()) {
            let stood = &line["stood"];
            most(&mut apart.shares, &stands.shares.map(f64::from), &shares(stood).map(f64::from));
            most(&mut apart.north, &[stands.north], &[real(&stood["north"])]);
            most(&mut apart.high, &[stands.high], &[real(&line["high"]) - real(&line["gate"])]);
            light.sky.tones.now(real(&line["season"]), &mut now);
            most(&mut apart.tones, &wide(&now), &wide(&tones(line)));
            // (Where today's rule, its level off, read other covers than the game does, its answers are not the game's: world 66.)
            if shares(stood) != shares(line) || real(&stood["north"]) != real(&line["north"]) {
                continue;
            }
            let made = foot_of(&stands, &now, &ours);
            most(&mut apart.foot, &made.foot, &three(&line["foot"]));
            most(&mut apart.aged, &made.aged, &three(&line["aged"]));
            most(&mut apart.moss, &made.moss, &three(&line["moss"]));
            same += 1;
        }
    }
    println!(
        "a world's own, from today's at the most: shares {:e}, north {:e}, colours {:e}, tones {:e}; of {same} feet, its colour {:e}, its years {:e}, its moss {:e}; under its legs {:.4} m",
        apart.shares, apart.north, apart.colors, apart.tones, apart.foot, apart.aged, apart.moss, apart.high
    );
    assert_eq!([apart.shares, apart.north, apart.colors, apart.tones, apart.foot, apart.aged, apart.moss], [0.0; 7]);
    assert!(same >= 6 * 7, "{same} feet alone were asked as the game asks");
    assert!(apart.high < 0.01, "the land under its legs is {} m from today's", apart.high);
}
