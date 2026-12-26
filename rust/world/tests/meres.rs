//! A lake district's smallest lakes near (9b, q; the owner: the same lakes from orbit and on the ground): the ground one stands on has them, each flat.
#![allow(clippy::unwrap_used)]
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use base::table::Id;
use world::map::crew::Crew;
use world::worlds::{Eye, Ground, Here, Placed, Stand, Which, World, Worlds};

/// Beats, till it is so; a minute at most.
fn until(worlds: &mut Worlds, eyes: &[(Id<World>, Eye)], pool: &Pool, mut so: impl FnMut(&Worlds) -> bool) {
    let from = Instant::now();
    while !so(worlds) {
        assert!(from.elapsed() < Duration::from_secs(60), "it never came");
        worlds.beat(eyes, pool);
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// Points of land `step` m apart, `side` of them a side, round a place, as a world of the game's has them and as the same without its smallest lakes near
/// (its `meres_` none: its land otherwise the same).
fn grounds(at: [f64; 2], side: i32, step: f64, pool: &Pool) -> Vec<(Here, Here)> {
    let mut worlds = Worlds::new(1, 256, pool.threads());
    let id = worlds.ask_at(Which::gate(3000), Stand::Landing(at), Need::Ahead, pool).unwrap();
    until(&mut worlds, &[], pool, |w| w.get(id).unwrap().ready());
    let mut none = Placed::new(worlds.get(id).unwrap().placed().unwrap().mapped.clone(), Stand::Landing(at), Crew(Some(pool)));
    none.numbers.meres_ = 0.0;
    let mut ground = Ground::new(96);
    let mut all = Vec::new();
    let radius = f64::from(none.numbers.R_);
    for j in 0..side {
        for i in 0..side {
            let (x, z) = (f64::from(i - side / 2) * step / radius, f64::from(j - side / 2) * step / radius);
            let l = (1.0 + x * x + z * z).sqrt();
            let d = [x / l, 1.0 / l, z / l];
            let eye = Eye { at: none.globe.to_map(d), high: 0.0, reach: 0.4 };
            until(&mut worlds, &[(id, eye)], pool, |w| {
                let world = w.get(id).unwrap();
                ground.hold(world.placed().unwrap(), d, |k| world.squares.get(k))
            });
            let world = worlds.get(id).unwrap();
            let now = ground.here(world.placed().unwrap(), d);
            assert!(ground.hold(&none, d, |k| world.squares.get(k)));
            all.push((now, ground.here(&none, d)));
        }
    }
    all
}

/// Over 23 km of world 3000's lake district, points 60 m apart: hardly more of it is steep than of the same land without its smallest lakes. A cliff stood
/// between two of them, their land let go within 50 m half way: 37 steps over 60 % for 5 without them, till 2026-12-24.
#[test]
fn no_cliff_stands_between_its_smallest_lakes() {
    const SIDE: usize = 380;
    let pool = Pool::for_this_computer();
    let all = grounds([53.0, -38.0], SIDE as i32, 60.0, &pool);
    let steep = |of: &dyn Fn(&(Here, Here)) -> f64, over: f64| {
        let pairs = (0..SIDE * (SIDE - 1)).filter(|k| k % SIDE + 1 < SIDE).flat_map(|k| [(k, k + 1), (k, k + SIDE)]);
        pairs.filter(|(a, b)| (of(&all[*a]) - of(&all[*b])).abs() / 60.0 > over).count()
    };
    let [with, without] = [steep(&|p| p.0.bed, 0.6), steep(&|p| p.1.bed, 0.6)];
    let wet = all.iter().filter(|(a, b)| a.water > 0.05 && b.water <= 0.0).count();
    println!("steps over 60 %: {with} with its smallest lakes, {without} without; {wet} points of {} in them", all.len());
    assert!(with <= without + 5, "a cliff by them: {with} steps over 60 %, {without} without them");
    assert!(wet > 2000, "its smallest lakes: {wet} points in them");
}

/// In world 3000's lake district at 52.8 N, 37.7 W (the ice's, its share of lake 0.12: its smallest lakes 150 to 300 m from their middle to their shore, which
/// no level of its map draws), points 50 m apart over 3 km: some lie in water where the same world without them has none, as much of them as its share
/// gives on the mean, and each lake's water is flat: its points that touch one another have its surface within a few centimetres.
#[test]
fn a_lake_district_s_smallest_lakes_are_flat_water_near() {
    const SIDE: i32 = 61;
    // (Their lattice the map's tiles' own.)
    assert_eq!(world::numbers::MERES, world::tiles::lists::DISTRICT_SCALES[2]);
    let pool = Pool::for_this_computer();
    let all = grounds([52.75602, -37.74626], SIDE, 50.0, &pool);
    let wet: Vec<bool> = all.iter().map(|(a, b)| a.water > 0.05 && b.water <= 0.0).collect();
    let count = wet.iter().filter(|w| **w).count();
    // (Each lake: its points that touch, one after another.)
    let mut seen = vec![false; wet.len()];
    let (mut lakes, mut worst) = (0, 0f64);
    for start in 0..wet.len() {
        if !wet[start] || seen[start] {
            continue;
        }
        lakes += 1;
        let (mut low, mut high) = (f64::MAX, f64::MIN);
        let mut todo = vec![start];
        seen[start] = true;
        while let Some(k) = todo.pop() {
            let top = all[k].0.bed + all[k].0.water;
            (low, high) = (low.min(top), high.max(top));
            let (i, j) = (k as i32 % SIDE, k as i32 / SIDE);
            for (a, b) in [(i - 1, j), (i + 1, j), (i, j - 1), (i, j + 1)] {
                let n = (b * SIDE + a) as usize;
                if a >= 0 && b >= 0 && a < SIDE && b < SIDE && wet[n] && !seen[n] {
                    seen[n] = true;
                    todo.push(n);
                }
            }
        }
        worst = worst.max(high - low);
    }
    let share = count as f64 / all.len() as f64;
    println!("of {} points, {count} in its smallest lakes ({:.1} %), {lakes} lakes, their surfaces within {:.3} m", all.len(), 100.0 * share, worst);
    assert!(lakes >= 2 && share > 0.005 && share < 0.15, "not its share of lake");
    assert!(worst < 0.05, "a lake not flat");
}

/// Heights on a grid of `side` by `side` points `step` m apart round a place, north up, east right, read from a world whose gate is far from it (none of its
/// smallest lakes lie by a gate).
fn far_from_its_gate(at: [f64; 2], side: i32, step: f64, pool: &Pool) -> Vec<Here> {
    let mut worlds = Worlds::new(1, 256, pool.threads());
    let id = worlds.ask_at(Which::gate(3000), Stand::Landing([at[0] + 0.15, at[1]]), Need::Ahead, pool).unwrap();
    until(&mut worlds, &[], pool, |w| w.get(id).unwrap().ready());
    let mut ground = Ground::new(96);
    let per = f64::from(worlds.get(id).unwrap().placed().unwrap().numbers.R_) * std::f64::consts::PI / 180.0;
    let mut all = Vec::new();
    for k in 0..side * side {
        let [i, j] = [k % side, k / side].map(|v| f64::from(v - side / 2) * step / per);
        let way = world::other_world::way_on_planet(3000, at[0] - j, at[1] + i / at[0].to_radians().cos());
        let d = worlds.get(id).unwrap().placed().unwrap().globe.from_map(way);
        until(&mut worlds, &[(id, Eye { at: way, high: 0.0, reach: 0.4 })], pool, |w| {
            let world = w.get(id).unwrap();
            ground.hold(world.placed().unwrap(), d, |k| world.squares.get(k))
        });
        all.push(ground.here(worlds.get(id).unwrap().placed().unwrap(), d));
    }
    all
}

/// The bank of one of world 3000's smallest lakes (50.1 N, 131.8 E) rises from its water by degrees: its land's bumps, some 13 m high, were let be within a few
/// metres of it, and the bank stood up to 8 m high in teeth of the mesh's (ticket 166: 60 of its shore's steps over 3 m, of points 3 m apart).
#[test]
fn a_smallest_lake_s_bank_is_no_row_of_teeth() {
    const SIDE: usize = 200;
    let all = far_from_its_gate([50.1059, 131.8179], SIDE as i32, 3.0, &Pool::for_this_computer());
    let beside = (0..SIDE * (SIDE - 1)).filter(|k| k % SIDE + 1 < SIDE).flat_map(|k| [(k, k + 1), (k + 1, k), (k, k + SIDE), (k + SIDE, k)]);
    let rises: Vec<f64> = beside.filter(|(a, b)| all[*a].water > 0.05 && all[*b].water <= 0.0).map(|(a, b)| all[b].bed - all[a].bed - all[a].water).collect();
    let over = |m: f64| rises.iter().filter(|r| **r > m).count();
    println!("{} steps of its shore, {} over 1 m, {} over 3 m", rises.len(), over(1.0), over(3.0));
    assert!(rises.len() > 400, "its lake is there");
    assert!(over(3.0) == 0 && over(1.0) * 20 < rises.len(), "its bank stands up: {} over 1 m, {} over 3 m", over(1.0), over(3.0));
}

/// Its land's slope goes over from one cell of its map to the next with no fold along the line between them: at 1.3365 N, 48.826 E it jumped by some 0.2 along
/// one, and a slope's stones ended there in an edge drawn with a ruler (ticket 170). On the mean along that line, so that its bumps are none of it.
#[test]
fn no_fold_runs_along_its_map_s_cells() {
    const SIDE: usize = 160;
    const STEP: f64 = 2.5;
    let all = far_from_its_gate([1.3365, 48.826], SIDE as i32, STEP, &Pool::for_this_computer());
    // (That line there, points from the grid's middle: it leans by one to the west for 7.9 south.)
    let slope = |from: f64| {
        let rows = (30..130).map(|j| {
            let line = SIDE as f64 / 2.0 - 9.0 - (j as f64 - SIDE as f64 / 2.0) * 0.127;
            let i = (line + from / STEP).round() as usize;
            (all[j * SIDE + i + 4].bed - all[j * SIDE + i - 4].bed) / (8.0 * STEP)
        });
        rows.sum::<f64>() / 100.0
    };
    let along: Vec<f64> = (-6..=2).map(|k| (slope(f64::from(k) * 10.0) * 1000.0).round() / 1000.0).collect();
    println!("its slope across it, every 10 m: {along:?}");
    assert!(along.windows(3).all(|s| (s[0] - s[2]).abs() < 0.1), "a fold: {along:?}");
}
