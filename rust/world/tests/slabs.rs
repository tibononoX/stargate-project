//! Bare rock (`rules/slabs.wgsl`): humps the ice wore, turf in what is low, the border between them never a saw's.
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use world::other_world::way_on_planet;
use world::worlds::{Eye, Ground, Which, Worlds};

/// Points 2.4 m apart, the land's own, over 290 m on barrens of three worlds: how much of them is bare; how high their humps stand; and how often its rock ends whole within one of them
/// (its edge ran in teeth there, 2026-12-30).
#[test]
fn bare_rock_stands_in_humps_with_soft_borders() {
    const APART: f64 = 2.4;
    const SIDE: usize = 121;
    let pool = Pool::for_this_computer();
    let mut ground = Ground::new(96);
    for (seed, lat, lon) in [(20, 71.519, -33.1474), (8, 71.41906, 11.38825), (16, 52.16942, 35.40298)] {
        let mut worlds = Worlds::new(1, 512, pool.threads());
        let id = worlds.ask(Which::gate(seed), Need::Ahead, &pool).expect("a slot");
        let since = Instant::now();
        let mut there = |east: f64, north: f64| loop {
            let w = worlds.get(id).expect("asked for");
            let mut at = way_on_planet(seed, lat, lon);
            if let Some(p) = w.placed().filter(|_| w.ready()) {
                let a_metre = (1.0 / f64::from(p.numbers.R_)).to_degrees();
                at = way_on_planet(seed, lat + north * a_metre, lon + east * a_metre / lat.to_radians().cos());
                let d = p.globe.from_map(at);
                if ground.hold(p, d, |k| w.squares.get(k)) {
                    let of = ground.covers(p, d, 1.0);
                    return (of.rock, of.hump);
                }
            }
            assert!(since.elapsed() < Duration::from_secs(90), "{seed}: its squares never came");
            worlds.beat(&[(id, Eye { at, high: 0.0, reach: 0.4 })], &pool);
            std::thread::sleep(Duration::from_millis(1));
        };
        let off = |k: usize| (k as f64 - SIDE as f64 / 2.0) * APART;
        let all: Vec<(f32, f32)> = (0..SIDE * SIDE).map(|k| there(off(k % SIDE), off(k / SIDE))).collect();
        let bare = all.iter().filter(|a| a.0 > 0.5).count() as f64 / all.len() as f64;
        let high = all.iter().map(|a| a.1).fold(0.0, f32::max);
        let (mut ends, mut at_once) = (0u32, 0u32);
        for k in (0..SIDE * (SIDE - 1)).filter(|k| k % SIDE < SIDE - 1) {
            for next in [k + 1, k + SIDE] {
                let (a, b) = (all[k].0, all[next].0);
                ends += u32::from((a > 0.5) != (b > 0.5));
                at_once += u32::from((a - b).abs() > 0.9);
            }
        }
        let sharp = f64::from(at_once) / f64::from(ends.max(1));
        println!("{seed}: {bare:.2} of it bare, humps to {high:.1} m, {sharp:.2} of its border within one step");
        assert!((0.1..0.9).contains(&bare), "{seed}: {bare:.2} of a barren is rock");
        assert!((4.0..=16.5).contains(&high), "{seed}: its highest hump {high:.1} m");
        assert!(sharp < 0.35, "{seed}: {sharp:.2} of its rock's border within one step");
    }
}
