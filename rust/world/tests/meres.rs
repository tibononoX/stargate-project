//! A lake district's smallest lakes near (9b, q; the owner: the same lakes from orbit and on the ground): the ground one stands on has them, each flat.
#![allow(clippy::unwrap_used)]
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use base::table::Id;
use world::map::crew::Crew;
use world::map::ways::{aside, way_face};
use world::other_world::way_on_planet;
use world::tiles::{LEVELS, level_size};
use world::worlds::{Eye, Facts, Ground, Here, Placed, Stand, Which, World, Worlds};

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
    // (That line there: 22 m west of the middle, leaning by one to the west for 7.9 south.)
    let along = slopes_across([1.3365, 48.826], 2.5, (-22.5, 0.127), 10.0);
    // (By the line itself, 20 m to either side: further west its land bends down to a stream, as a valley's side does.)
    assert!(along[4..].windows(3).all(|s| (s[0] - s[2]).abs() < 0.1), "a fold: {along:?}");
}
/// Nor along any line of its cells on steep land, a tile's edge or not: its slope turned there more than half way between two lines, as its tiles' edges were read straight
/// and its spurs' height over their streams everywhere, and a bog and a slope's bare rock ended there as by a ruler (34.0162 S, 120.0636 E, by such an edge: ticket 186).
#[test]
fn no_crease_runs_along_any_line_of_its_cells() {
    const SIDE: usize = 251;
    const STEP: f64 = 8.0;
    let (at, pool) = ([-34.0162, 120.0636], Pool::for_this_computer());
    let all = far_from_its_gate(at, SIDE as i32, STEP, &pool);
    let radius = Facts::new(Which::gate(3000)).expect("a world").body.radius_km;
    let per = radius * 1000.0 * std::f64::consts::PI / 180.0;
    // (Where in the finest level's cells a point of the grid is, the middle of one a whole number.)
    let cell = |i: usize, j: usize| {
        let [x, y] = [i, j].map(|v| (v as f64 - (SIDE / 2) as f64) * STEP / per);
        let (_, s, t) = way_face(aside(way_on_planet(3000, at[0] - y, at[1] + x / at[0].to_radians().cos()), radius));
        [s, t].map(|v| v * f64::from(level_size(LEVELS)) - 0.5)
    };
    // (How much its slope square to such lines turns over a quarter of a cell, on the mean along each cell of each line: those `off` cells from its cells' middles.)
    let turns = |off: f64| {
        let mut sums = std::collections::HashMap::<(usize, i64, i64), [[f64; 2]; 2]>::new();
        for (i, j) in (1..SIDE - 1).flat_map(|i| (1..SIDE - 1).map(move |j| (i, j))) {
            let (c, k) = (cell(i, j), j * SIDE + i);
            let (e, s) = (cell(i + 1, j), cell(i, j + 1));
            for a in 0..2 {
                let way = [e[a] - c[a], s[a] - c[a]];
                let past = c[a] - off - (c[a] - off).round();
                if past.abs() < 0.125 {
                    let rise = (all[k + 1].bed - all[k - 1].bed) * way[0] + (all[k + SIDE].bed - all[k - SIDE].bed) * way[1];
                    let sum = &mut sums.entry((a, (c[a] - off).round() as i64, c[1 - a].floor() as i64)).or_default()[usize::from(past > 0.0)];
                    *sum = [sum[0] + rise / (2.0 * STEP * way[0].hypot(way[1])), sum[1] + 1.0];
                }
            }
        }
        let whole: Vec<f64> = sums.values().filter(|s| s[0][1] > 150.0 && s[1][1] > 150.0).map(|s| (s[1][0] / s[1][1] - s[0][0] / s[0][1]).abs()).collect();
        (whole.iter().sum::<f64>() / whole.len() as f64, whole.len())
    };
    let ((on, many), (between, _)) = (turns(0.0), turns(0.5));
    println!("its slope turns by {on:.4} over {many} cells of its lines, by {between:.4} half way between them");
    assert!(many > 20 && on < 1.2 * between, "creased: {on:.4} against {between:.4}, {many} cells");
}
/// The slope across a line through a place, on the mean along 100 steps of `step` m of it, every `apart` m from 6 before it to 2 past it (`line`: how far east of the
/// place it runs, m, and how far it leans west, m a m south).
fn slopes_across(at: [f64; 2], step: f64, (east, leans): (f64, f64), apart: f64) -> Vec<f64> {
    const SIDE: usize = 160;
    let all = far_from_its_gate(at, SIDE as i32, step, &Pool::for_this_computer());
    let slope = |from: f64| {
        let rows = (30..130).map(|j| {
            let line = SIDE as f64 / 2.0 + east / step - (j as f64 - SIDE as f64 / 2.0) * leans;
            let i = (line + from / step).round() as usize;
            (all[j * SIDE + i + 4].bed - all[j * SIDE + i - 4].bed) / (8.0 * step)
        });
        rows.sum::<f64>() / 100.0
    };
    let along: Vec<f64> = (-6..=2).map(|k| (slope(f64::from(k) * apart) * 1000.0).round() / 1000.0).collect();
    println!("its slope across it, every {apart} m: {along:?}");
    along
}

/// Nor round a lake, past its bank: the smooth snow of a valley by one showed its map's cells as a quilt from 1 km up (world 3000, ticket 199). How much its slope turns within
/// 24 m, wherever all of that stands 20 m over the lake: 0.0626 at one place in two hundred by straight lines from cell to cell.
#[test]
fn no_quilt_lies_on_the_snow_by_a_lake() {
    const SIDE: usize = 250;
    const STEP: f64 = 12.0;
    let all = far_from_its_gate([-49.79236, -56.23714], SIDE as i32, STEP, &Pool::for_this_computer());
    let stands = |k: usize| all[k].water < -20.0;
    let mut turns: Vec<f64> = (0..SIDE * SIDE)
        .flat_map(|k| [(k, 1), (k, SIDE)])
        .filter(|(k, by)| (by * 2 + k % SIDE < SIDE || *by > 1) && k + 2 * by < SIDE * SIDE && [0, 1, 2].iter().all(|n| stands(k + n * by)))
        .map(|(k, by)| (all[k].bed + all[k + 2 * by].bed - 2.0 * all[k + by].bed).abs() / STEP)
        .collect();
    turns.sort_by(f64::total_cmp);
    let at = |q: f64| turns.get((q * turns.len() as f64) as usize).copied().unwrap_or(f64::NAN);
    println!("over {} of it: its slope turns by {:.4} at the half, {:.4} at one place in a hundred, {:.4} in two hundred", turns.len(), at(0.5), at(0.99), at(0.995));
    assert!(turns.len() > 20_000, "no land by a lake there: {}", turns.len());
    assert!(at(0.99) < 0.02, "a quilt: {:.4}", at(0.99));
}

/// The smallest lakes round a place, 3 km of it, points 30 m apart: how many lie in one; how far the water of each stands over the lowest dry land within 60 m of it, m, the most.
fn over_their_land(seed: u32, at: [f64; 2], pool: &Pool) -> (usize, f64) {
    const SIDE: i32 = 100;
    let mut worlds = Worlds::new(1, 256, pool.threads());
    // (None lies by a gate.)
    let stand = Stand::Landing([at[0] + 0.15, at[1]]);
    let id = worlds.ask_at(Which::gate(seed), stand, Need::Ahead, pool).unwrap();
    until(&mut worlds, &[], pool, |w| w.get(id).unwrap().ready());
    let mut none = Placed::new(worlds.get(id).unwrap().placed().unwrap().mapped.clone(), stand, Crew(Some(pool)));
    none.numbers.meres_ = 0.0;
    let per = f64::from(none.numbers.R_) * std::f64::consts::PI / 180.0;
    let mut ground = Ground::new(96);
    // (Its bed, its water, whether it is one of theirs.)
    let mut all = Vec::new();
    for k in 0..SIDE * SIDE {
        let [i, j] = [k % SIDE, k / SIDE].map(|v| f64::from(v - SIDE / 2) * 30.0 / per);
        let way = way_on_planet(seed, at[0] - j, at[1] + i / at[0].to_radians().cos());
        let d = none.globe.from_map(way);
        until(&mut worlds, &[(id, Eye { at: way, high: 0.0, reach: 0.4 })], pool, |w| {
            let world = w.get(id).unwrap();
            ground.hold(world.placed().unwrap(), d, |k| world.squares.get(k))
        });
        let world = worlds.get(id).unwrap();
        let (bed, deep) = ground.wet(world.placed().unwrap(), d);
        assert!(ground.hold(&none, d, |k| world.squares.get(k)));
        all.push((bed, deep, deep > 0.05 && ground.wet(&none, d).1 <= 0.0));
    }
    let round = |k: i32| (-2..=2).flat_map(move |a| (-2..=2).map(move |b| (k % SIDE + a, k / SIDE + b))).filter(|(i, j)| (0..SIDE).contains(i) && (0..SIDE).contains(j));
    let theirs = (0..SIDE * SIDE).filter(|k| all[*k as usize].2);
    let most = theirs.clone().fold(0.0f64, |most, k| {
        let low = round(k).map(|(i, j)| all[(j * SIDE + i) as usize]).filter(|o| o.1 <= 0.0).fold(f64::MAX, |low, o| low.min(o.0));
        most.max(all[k as usize].0 + all[k as usize].1 - low)
    });
    (theirs.count(), most)
}

/// None of them stands in the air (ticket 223): by a stream, whose valley was cut down through it, its water was left up to 82 m over the land beside it at five places of these six, a cylinder with
/// teeth. Those a stream does not reach are still there.
#[test]
fn none_of_its_smallest_lakes_stands_in_the_air() {
    let pool = Pool::for_this_computer();
    let mut many = 0;
    for (seed, at) in
        [(14, [-16.4584, 141.4503]), (14, [-20.0496, -96.567]), (14, [64.3915, -151.7528]), (3000, [52.756, -37.746]), (3000, [-52.0486, -64.7973]), (4, [-66.2629, -63.4656])]
    {
        let (points, most) = over_their_land(seed, at, &pool);
        println!("world {seed} at {at:?}: {points} points in them, their water {most:.1} m over the land by them at the most");
        assert!(most < 3.0, "world {seed} at {at:?}: one stands {most:.1} m over the land by it");
        many += points;
    }
    assert!(many > 800, "only {many} points in them");
}
