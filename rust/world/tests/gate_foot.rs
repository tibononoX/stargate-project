//! The ground at the gate's foot (`moment::gate_foot`), read of eight worlds made from their seeds, each at its own gate.
#![allow(clippy::unwrap_used)]
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use world::moment::Light;
use world::moment::gate_foot::{GateFoot, LEGS, foot_of, highs_apart};
use world::worlds::{Stand, Which, Worlds};

const SEEDS: [u32; 8] = [3000, 114, 41, 6, 86, 161, 107, 66];

/// Its legs stand on the ground as it is drawn along its water; its covers there are whole; the colours it is given are light it gives back, in every season.
#[test]
fn a_gate_s_foot_is_its_own_ground() {
    let pool = Pool::for_this_computer();
    let mut worlds = Worlds::new(8, 128, pool.threads());
    let ids = SEEDS.map(|s| worlds.ask_at(Which::gate(s), Stand::Drawn, Need::Ahead, &pool).unwrap());
    let from = Instant::now();
    while !ids.iter().all(|id| worlds.get(*id).unwrap().ready()) {
        assert!(from.elapsed() < Duration::from_secs(120), "they never came");
        worlds.beat(&[], &pool);
        std::thread::sleep(Duration::from_millis(1));
    }
    for (seed, id) in SEEDS.into_iter().zip(ids) {
        let w = worlds.get(id).unwrap();
        let place = w.placed().unwrap();
        let mut foot = GateFoot::new(place);
        let stands = foot.stands(place, &w.squares).expect("its gate's squares are there");
        let along: [f32; 16] = foot.along(place, &w.squares, LEGS).expect("read as its legs' is");
        assert!((f64::from(along[0] + along[15]) / 2.0 - stands.high).abs() < 1e-5, "seed {seed}: {along:?}, {}", stands.high);
        // (Read apart, on a job's thread, it is the same to the bit.)
        let places = || (0..60).map(|k| [f64::from(k % 10) * 1.7 - 8.4, f64::from(k / 10) * 2.9 - 6.0]);
        let high: Vec<f64> = places().map(|at| foot.high_at(place, &w.squares, at).expect("its squares are there")).collect();
        assert_eq!(highs_apart(place, places()), Some(high), "seed {seed}");
        // (Ground so level that a gate may stand there: `a_gate_stands_on_level_ground_as_it_is_drawn`.)
        assert!(stands.high.abs() < 0.5, "seed {seed}: {} m under its legs", stands.high);
        let whole: f32 = stands.shares.iter().sum();
        assert!((whole - 1.0).abs() < 1e-3 && stands.shares.iter().all(|s| *s >= 0.0), "seed {seed}: its covers {whole}");
        let light = Light::new(place).expect("its system says where it is");
        let mut now = Box::new([[0.0; 3]; 2 * 32 * 3]);
        for season in [0.0, 0.25, 0.5, 0.75] {
            light.sky.tones.now(season, &mut now);
            let made = foot_of(&stands, &now, &light.sky.colors);
            for c in made.foot.into_iter().chain(made.aged).chain(made.moss) {
                assert!((0.0..=1.0).contains(&c), "seed {seed}, season {season}: {:?} {:?} {:?}", made.foot, made.aged, made.moss);
            }
        }
    }
}
