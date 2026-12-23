//! What a place's ground is made of, by what made it (rust-plan/13, N3): loose stones where a slope is too steep for soil and not yet rock.
#![allow(clippy::unwrap_used)]
use std::sync::atomic::Ordering;
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use world::worlds::{Eye, Ground, Here, Stand, Which, Worlds};

/// The ground at places so far apart (m) round one, `side` a way, and the same in the old look.
fn grounds(at: [f64; 2], apart: f64, side: i32, pool: &Pool) -> Vec<(Here, Here)> {
    let mut worlds = Worlds::new(1, 256, pool.threads());
    let id = worlds.ask_at(Which::gate(3000), Stand::Landing(at), Need::Ahead, pool).unwrap();
    let from = Instant::now();
    let beat = |worlds: &mut Worlds, eyes: &[(_, Eye)]| {
        assert!(from.elapsed() < Duration::from_secs(60), "it never came");
        worlds.beat(eyes, pool);
        std::thread::sleep(Duration::from_millis(1));
    };
    while !worlds.get(id).unwrap().ready() {
        beat(&mut worlds, &[]);
    }
    let radius = f64::from(worlds.get(id).unwrap().placed().unwrap().numbers.R_);
    let mut ground = Ground::new(96);
    let mut all = Vec::new();
    for k in 0..side * side {
        let (x, z) = (f64::from(k % side - side / 2) * apart / radius, f64::from(k / side - side / 2) * apart / radius);
        let l = (1.0 + x * x + z * z).sqrt();
        let d = [x / l, 1.0 / l, z / l];
        let eye = Eye { at: worlds.get(id).unwrap().placed().unwrap().globe.to_map(d), high: 0.0, reach: 0.4 };
        while !ground.hold(worlds.get(id).unwrap().placed().unwrap(), d, |k| worlds.get(id).unwrap().squares.get(k)) {
            beat(&mut worlds, &[(id, eye)]);
        }
        let placed = worlds.get(id).unwrap().placed().unwrap();
        let read = |new: bool| {
            placed.globe.from_high.store(new, Ordering::Relaxed);
            let mut ground = Ground::new(96);
            assert!(ground.hold(placed, d, |k| worlds.get(id).unwrap().squares.get(k)));
            ground.here(placed, d)
        };
        let old = read(false);
        all.push((read(true), old));
    }
    all
}

/// In world 3000's mountains at 22.9 N, 40.4 E: none on ground that lies back, most of the ground on slopes of some 30 degrees, none in the old look.
#[test]
fn steep_slopes_are_stony_and_gentle_ones_are_not() {
    let pool = Pool::for_this_computer();
    let all = grounds([22.9442, 40.3801], 90.0, 60, &pool);
    let mean = |from: f32, to: f32| {
        let of: Vec<f32> = all.iter().filter(|(h, _)| h.slope >= from && h.slope < to).map(|(h, _)| h.stony).collect();
        println!("slopes of {from} to {to}: {} places, stony {:.2}", of.len(), of.iter().sum::<f32>() / of.len().max(1) as f32);
        (of.len(), of.iter().sum::<f32>() / of.len().max(1) as f32)
    };
    let (gentle, some, steep) = (mean(0.0, 0.14), mean(0.14, 0.4), mean(0.55, 0.7));
    assert!(gentle.0 > 100 && steep.0 > 30);
    assert!(gentle.1 < 0.02 && steep.1 > 0.6 && some.1 < steep.1);
    assert!(all.iter().all(|(_, old)| old.stony == 0.0));
}
