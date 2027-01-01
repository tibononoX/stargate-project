//! A sand shore (`rules/shores.wgsl`): one plain slope from the last dune down under the sea, as the waves are to find it (docs/rust-plan/20-the-ground/32-shore.md).
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use world::other_world::way_on_planet;
use world::worlds::{Eye, Ground, Which, Worlds};

/// Five lines 12 m apart over each shore, from 300 m out at sea to 260 m inland, a point every 2 m: no step in it under water, no wall in it over it, and its sea's edge no heap.
#[test]
fn a_sand_shore_is_one_slope_under_the_sea_and_over_it() {
    const STEP: f64 = 2.0;
    let pool = Pool::for_this_computer();
    let mut ground = Ground::new(96);
    let shores = [
        (3000, 8.04475, -89.27015),
        (3000, 48.20389, 110.97674),
        (3000, 10.320747, 119.006848),
        (20, 35.94503, -33.14741),
        (20, -57.30590, 24.96581),
        (8, 44.87490, -91.43734),
        (8, -7.01813, -23.88681),
    ];
    let (mut soft, mut wrong) = (0, Vec::new());
    for (seed, lat, lon) in shores {
        let mut worlds = Worlds::new(1, 512, pool.threads());
        let id = worlds.ask(Which::gate(seed), Need::Ahead, &pool).expect("a slot");
        let since = Instant::now();
        let mut there = |up: f64, over: f64| loop {
            let w = worlds.get(id).expect("asked for");
            let mut at = way_on_planet(seed, lat, lon);
            if let Some(p) = w.placed().filter(|_| w.ready()) {
                let a_metre = (1.0 / p.globe.radius).to_degrees();
                at = way_on_planet(seed, lat + up * a_metre, lon + over * a_metre / lat.to_radians().cos());
                let d = p.globe.from_map(at);
                if ground.hold(p, d, |k| w.squares.get(k)) {
                    let here = ground.here(p, d);
                    // (A stream or a lake there: not the shore's doing.)
                    let cut = here.water > here.bed && !here.sea || here.river.is_some_and(|r| r.away() < 12.0);
                    return (here.bed - p.globe.land[0], cut);
                }
            }
            assert!(since.elapsed() < Duration::from_secs(90), "{seed}: its squares never came");
            worlds.beat(&[(id, Eye { at, high: 0.0, reach: 0.4 })], &pool);
            std::thread::sleep(Duration::from_millis(1));
        };
        // (The way inland: where a ring round it lies highest.)
        let (mut north, mut east) = (0.0, 0.0);
        for k in 0..16 {
            let (y, x) = (f64::from(k) * std::f64::consts::PI / 8.0).sin_cos();
            let high = there(100.0 * x, 100.0 * y).0.clamp(-3.0, 3.0);
            (north, east) = (north + high * x, east + high * y);
        }
        let long = f64::hypot(north, east).max(1e-6);
        let mut line = |inland: f64, aside: f64| there((inland * north - aside * east) / long, (inland * east + aside * north) / long);
        let (mut under, mut over, mut first) = (0.0f64, 0.0f64, 0.0f64);
        for beside in -2..3 {
            let all: Vec<(f64, bool)> = (0..=280).map(|k| line(-300.0 + STEP * f64::from(k), 12.0 * f64::from(beside))).collect();
            if beside == 0 {
                println!("{seed} {lat} {lon} {:.0}:{}", f64::atan2(east, north).to_degrees(), all.iter().step_by(5).map(|h| format!(" {:.1}{}", h.0, if h.1 { "~" } else { "" })).collect::<String>());
            }
            // (Its water's edge nearest the middle; from there out to where its sea is 6 m deep, and in as far as the line goes: a reef further out is rock.)
            let edges = (0..all.len() - 1).filter(|&k| all[k].0 < 0.0 && all[k + 1].0 > 0.0);
            let Some(edge) = edges.min_by_key(|k| k.abs_diff(150)) else { continue };
            first = first.max(all[edge + 1].0);
            let out = (0..=edge).rev().take_while(|&k| all[k].0 > -6.0).last().unwrap_or(edge);
            for (k, two) in all.windows(2).enumerate().skip(out).filter(|(_, two)| !two[0].1 && !two[1].1) {
                let (step, low) = ((two[1].0 - two[0].0).abs(), two[0].0.min(two[1].0));
                if step > 0.5 && low < 4.0 {
                    println!("  line {beside}, {} m: {:.2} to {:.2}", -300 + 2 * k as i32, two[0].0, two[1].0);
                }
                if k < edge {
                    under = under.max(step);
                } else if low < 8.0 {
                    over = over.max(step);
                }
            }
        }
        soft += u32::from(first < 0.45);
        println!("{seed} {lat} {lon}: the most in {STEP} m: {under:.2} m under the sea, {over:.2} m over it; its first point out of it {first:.2} m high");
        // (0.10 m on the sand; the most over it in frozen peat's own troughs, 190 m behind world 3000's cold shore: 1.43.)
        if under >= 0.8 || over >= 1.5 {
            wrong.push(format!("{seed} {lat} {lon}: {under:.2} under, {over:.2} over"));
        }
    }
    assert!(wrong.is_empty(), "steps, m: {wrong:?}");
    assert!(soft >= 4, "{soft} of these shores are sand");
}
