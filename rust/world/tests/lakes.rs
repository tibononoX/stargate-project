//! A lake district's lakes on a world's own land (`world/src/tiles/lakes.rs`): each whole, its water over no dry land beside it nor another's, whichever
//! square tells it, and as many as its district has. (Ticket 42: they were cut straight along the map's cells, in walls of water up to some 100 m high.)
#![allow(clippy::unwrap_used)]
#[path = "common/frame.rs"]
#[allow(dead_code)]
mod frame;

use base::jobs::{Need, Pool};
use world::map::crew::Crew;
use world::tiles::{CELLS, Lists, SIDE, TILE, TileKey, TileNumbers, level_size, make};
use world::worlds::{Eye, Ground, Mapped, Stand, Which, Worlds};

/// So many of a level's squares in its world's lake districts, all over it, with their share of lake.
fn districts(m: &Mapped, level: u32, many: usize) -> impl Iterator<Item = (TileKey, f64)> + '_ {
    let (side, size) = (level_size(level) / TILE, m.map.size);
    let cell = move |v: u32| ((f64::from(v) + 0.5) / f64::from(side) * size as f64) as usize;
    let all = (0..400_000u32).map(move |k| TileKey { level, face: k % 6, i: k.wrapping_mul(7919) % (side - 1), j: k.wrapping_mul(104_729).wrapping_add(13) % side });
    let share = move |k: &TileKey| f64::from(m.plan.shapes.lake_share[(k.face as usize * size + cell(k.j)) * size + cell(k.i)]);
    all.map(move |k| (k, share(&k))).filter(|k| k.1 > 0.03).take(many)
}
/// A cell of a square's, by its column and its row, its border's among them.
fn at(x: usize, y: usize) -> usize {
    4 * (y * SIDE + x)
}

#[test]
fn a_district_s_lakes_are_whole_and_flat() {
    let pool = Pool::for_this_computer();
    let mut told = Vec::new();
    for seed in [3000, 201, 12] {
        let p = frame::world(Which::gate(seed), &pool).0;
        let m = &p.mapped;
        for level in [3, 4] {
            // (Side by side, as in its other test here: by one thread a square after another was most of this file's time.)
            let asked: Vec<_> = districts(m, level, 40).collect();
            let each = Crew(Some(&pool)).few(asked.len(), |n| {
                let (key, of) = asked[n];
                let (mut lists, mut a, mut b) = (Lists::default(), TileNumbers::default(), TileNumbers::default());
                let (mut land, mut lakes, mut wrong, mut worst, mut share, mut met) = (0, 0, 0, 0.0f32, 0.0, 0);
                make(&m.plan, &m.map, &m.planes, key, &mut lists, &mut a, true);
                make(&m.plan, &m.map, &m.planes, TileKey { i: key.i + 1, ..key }, &mut lists, &mut b, true);
                // (The square beside it tells the two columns they share the same, their water and how their land is held too.)
                for (x, y) in (0..SIDE).flat_map(|y| [(0, y), (1, y)]) {
                    let (one, two) = (at(x + TILE as usize, y), at(x, y));
                    let same = a.land[one] == b.land[two] && a.water[one] == b.water[two] && a.water[4 * CELLS + one + 2] == b.water[4 * CELLS + two + 2];
                    met += usize::from(!same);
                }
                let wet = |c: usize| a.water[c] > a.land[c] && a.water[c] > 0.5;
                for (x, y) in (1..TILE as usize).flat_map(|y| (1..TILE as usize).map(move |x| (x, y))) {
                    let c = at(x, y);
                    if a.land[c] <= 0.0 {
                        continue;
                    }
                    (land, lakes, share) = (land + 1, lakes + usize::from(wet(c)), share + of);
                    for (c, d) in [at(x + 1, y), at(x, y + 1)].into_iter().flat_map(|d| [(c, d), (d, c)]).filter(|p| wet(p.0)) {
                        let over = a.water[c] - if wet(d) { a.water[d] } else { a.land[d] };
                        (wrong, worst) = (wrong + usize::from(over > 1.0), worst.max(over));
                    }
                }
                (land, lakes, wrong, worst, share, met)
            });
            let (land, lakes, wrong, worst, share, met) =
                each.into_iter().fold((0, 0, 0, 0.0f32, 0.0, 0), |s, t| (s.0 + t.0, s.1 + t.1, s.2 + t.2, s.3.max(t.3), s.4 + t.4, s.5 + t.5));
            let water = lakes;
            let [lakes, share] = [lakes as f64, share].map(|v| 100.0 * v / land as f64);
            told.push(format!("world {seed}, level {level}: {lakes:.1} % lake, its districts' share {share:.1} %; of {water} cells of water {wrong} over what is beside them, {worst:.1} m at most; {met} told otherwise by the square beside"));
            println!("{}", told[told.len() - 1]);
            // (One in 500 at the most: where one of the map's own lakes falls away at its end, and by a shore more ragged than a cell is wide.)
            if 500 * wrong < water && met == 0 && (0.4 * share..1.6 * share).contains(&lakes) {
                told.pop();
            }
        }
    }
    assert!(told.is_empty(), "{told:#?}");
}

/// Its shores run smoothly between the map's cells: of its cells that stand alone out of one, water with land on three sides or land with water on three (an
/// island is one), fewer than there were till 2026-12-24, 668 of 17,227, square corners all, their bends finer than the cells. And no river's bed by a
/// lake's shore lies under its water: its valley stood full of it, cut off at its end.
#[test]
fn its_shores_are_smooth_and_no_river_drains_it() {
    let pool = Pool::for_this_computer();
    let p = frame::world(Which::gate(3000), &pool).0;
    let m = &p.mapped;
    let asked: Vec<_> = districts(m, 4, 60).collect();
    let each = Crew(Some(&pool)).few(asked.len(), |n| {
        let (key, mut lists, mut t) = (asked[n].0, Lists::default(), TileNumbers::default());
        let (mut water, mut alone, mut beds, mut under) = (0, 0, 0, 0);
        make(&m.plan, &m.map, &m.planes, key, &mut lists, &mut t, true);
        let wet = |x: usize, y: usize| t.water[at(x, y)] > t.land[at(x, y)] && t.water[at(x, y)] > 0.5;
        for (x, y) in (1..=TILE as usize).flat_map(|y| (1..=TILE as usize).map(move |x| (x, y))) {
            let all = [(x - 1, y), (x + 1, y), (x, y - 1), (x, y + 1)];
            let beside = all.into_iter().filter(|c| wet(c.0, c.1)).count();
            water += usize::from(wet(x, y));
            alone += usize::from(if wet(x, y) { beside <= 1 } else { beside >= 3 });
            // (By a district's lake alone: its relief is let be there, the first river's spare room.)
            let first = 4 * CELLS + at(x, y);
            let by = t.water[first + 2] % 64.0 < 1.0;
            if let Some(c) = all.into_iter().find(|c| by && beside > 0 && !wet(x, y) && wet(c.0, c.1) && t.water[first + 1] != 0.0) {
                let bed = f64::from((t.water[first + 2] / 64.0).floor()) / 8.0 - 12_000.0;
                beds += 1;
                under += usize::from(bed < f64::from(t.water[at(c.0, c.1)]) - 1.0);
            }
        }
        [water, alone, beds, under]
    });
    let [water, alone, beds, under] = each.into_iter().fold([0; 4], |s, t| core::array::from_fn(|k| s[k] + t[k]));
    println!("of {water} cells of water and their shores' {alone} stand alone; of {beds} beds by a shore {under} lie under its water");
    assert!(water > 5000 && 100 * alone < 3 * water, "{alone} of {water}");
    assert!(beds > 100 && 50 * under < beds, "{under} of {beds}");
}

/// World 3000's lake district at 53 N, 38 W, as one stands on it, 120 m from point to point over 19 km: the land goes up from its big lakes as hills do. It
/// stood round each in a wall, straight along the map's cells: 148 of these steps over 40 % and 29 over 60 %, till 2026-12-24. And in the middle of its winter its
/// lakes' ice holds up what comes down on it, not what is under it already; in its summer the cold ones' still does, those open hold nobody up.
#[test]
fn no_wall_stands_round_a_lake_and_its_ice_holds_one_up() {
    const SIDE: usize = 160;
    const STEP: f64 = 120.0;
    let (pool, from) = (Pool::for_this_computer(), std::time::Instant::now());
    let mut worlds = Worlds::new(1, 256, pool.threads());
    let id = worlds.ask_at(Which::gate(3000), Stand::Landing([53.0, -38.0]), Need::Ahead, &pool).unwrap();
    let wait = |worlds: &mut Worlds, eyes: &[_]| {
        assert!(from.elapsed().as_secs() < 60, "it never came");
        std::thread::sleep(std::time::Duration::from_millis(1));
        worlds.beat(eyes, &pool);
    };
    while !worlds.get(id).unwrap().ready() {
        wait(&mut worlds, &[]);
    }
    let (mut ground, mut high, mut wet) = (Ground::new(96), Vec::new(), 0);
    let (mut deep, mut held, mut open, mut summer) = (0, 0, 0, 0);
    let radius = f64::from(worlds.get(id).unwrap().placed().unwrap().numbers.R_);
    for k in 0..SIDE * SIDE {
        let [x, z] = [k % SIDE, k / SIDE].map(|c| (c as f64 - SIDE as f64 / 2.0) * STEP / radius);
        let l = (1.0 + x * x + z * z).sqrt();
        let d = [x / l, 1.0 / l, z / l];
        while !ground.hold(worlds.get(id).unwrap().placed().unwrap(), d, |k| worlds.get(id).unwrap().squares.get(k)) {
            let up = worlds.get(id).unwrap().placed().unwrap().globe.to_map(d);
            wait(&mut worlds, &[(id, Eye { at: up, high: 0.0, reach: 0.4 })]);
        }
        let p = worlds.get(id).unwrap().placed().unwrap();
        let here = ground.here(p, d);
        high.push(here.bed);
        if here.water > 1.0 {
            let top = here.bed + here.water;
            let stands = |season: f32, from: f64, on: f64| (ground.bottoms(p, &[d], season)[0].under(f64::INFINITY, from) - on).abs() < 0.01;
            deep += 1;
            held += usize::from(ground.iced(p, d, -1.0) && stands(-1.0, top + 1.0, top) && stands(-1.0, top - 2.0, here.bed));
            let ice = ground.iced(p, d, 1.0);
            open += usize::from(!ice);
            summer += usize::from(stands(1.0, top + 1.0, if ice { top } else { here.bed }));
        }
        wet += usize::from(here.water > 0.05);
    }
    let pairs = (0..SIDE * (SIDE - 1)).filter(|k| k % SIDE + 1 < SIDE).flat_map(|k| [(k, k + 1), (k, k + SIDE)]);
    let slopes: Vec<f64> = pairs.map(|(a, b)| (high[a] - high[b]).abs() / STEP).collect();
    let over = |t: f64| slopes.iter().filter(|s| **s > t).count();
    let (steep, walls) = (over(0.4), over(0.6));
    println!("of {} steps {steep} over 40 %, {walls} over 60 %; {wet} points of {} in water", slopes.len(), high.len());
    assert!(steep < 40 && walls < 6, "a wall: {steep} steps over 40 %, {walls} over 60 %");
    assert!((1200..3500).contains(&wet), "its lakes: {wet} points in water");
    println!("of {deep} points in over 1 m of water {held} are ice in winter, {open} open in summer");
    assert!(deep > 500 && held == deep && summer == deep && open > 30, "of {deep}: {held} held in winter, {summer} right in summer, {open} open then");
}
