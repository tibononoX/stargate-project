//! A great lake's shore is its land's (docs/rust-plan/24, RW6; `world/rules/tile.wgsl` `shoredAt`, `cube.wgsl` `lakeWide`): bays, capes and islands where the land dips under its level, no water
//! over its rim, and the river out of it begun in its water.
#![allow(clippy::unwrap_used)]
#[path = "common/frame.rs"]
#[allow(dead_code)]
mod frame;

use base::jobs::Pool;
use world::map::crew::Crew;
use world::tiles::{Chord, Cutter, Lists, SIDE, TILE, TileKey, TileNumbers, level_size, make};
use world::worlds::Which;

/// A cell of a square's, by its column and its row, its border's among them.
fn at(x: usize, y: usize) -> usize {
    4 * (y * SIDE + x)
}
#[test]
fn a_lake_s_shore_is_its_land_s() {
    let pool = Pool::for_this_computer();
    let mut told = Vec::new();
    for seed in [3000, 201] {
        let p = frame::world(Which::gate(seed), &pool).0;
        let m = &p.mapped;
        let (w, size) = (&m.plan.water, m.map.size);
        let mut lakes: Vec<_> = w.lakes.iter().enumerate().filter(|(_, l)| l.cells.iter().any(|c| w.stands(*c as usize))).collect();
        lakes.sort_by_key(|(_, l)| std::cmp::Reverse(l.cells.len()));
        // (The third level's squares are each a map's cell: a lake's own and all those round it.)
        let level = (0..5).find(|l: &u32| level_size(*l) as usize == size * TILE as usize).expect("a square a cell");
        let (mut cells, mut asked) = (0, Vec::new());
        for (_, l) in lakes.iter().step_by((lakes.len() / 24).max(1)) {
            let mut near = std::collections::BTreeSet::new();
            for c in l.cells.iter().map(|c| *c as usize).filter(|c| w.stands(*c)) {
                cells += 1;
                let (f, i, j) = (c / size / size, (c % size) as i32, (c / size % size) as i32);
                near.extend(
                    (-1..=1).flat_map(|y| (-1..=1).map(move |x| (i + x, j + y))).filter(|(i, j)| [*i, *j].iter().all(|v| (0..size as i32).contains(v))).map(|(i, j)| (f, i, j)),
                );
            }
            asked.extend(near.into_iter().map(|square| (l.level, square)));
        }
        // (Side by side: by one thread, a square after another, they were most of this file's time.)
        let each = Crew(Some(&pool)).few(asked.len(), |n| {
            let (l_level, (face, i, j)) = asked[n];
            let (mut lists, mut a) = (Lists::default(), TileNumbers::default());
            let ([mut water, mut wrong, mut edges, mut lone], mut worst, mut high) = ([0; 4], 0.0f32, Vec::new());
            make(&m.plan, &m.map, &m.planes, TileKey { level, face: face as u32, i: i as u32, j: j as u32 }, &mut lists, &mut a, true);
            let wet = |c: usize| a.water[c] > a.land[c] && (f64::from(a.water[c]) - l_level).abs() < 1.0;
            for (x, y) in (1..TILE as usize - 1).flat_map(|y| (1..TILE as usize - 1).map(move |x| (x, y))) {
                let c = at(x, y);
                if !wet(c) {
                    lone += usize::from([at(x + 1, y), at(x - 1, y), at(x, y + 1), at(x, y - 1)].into_iter().all(wet));
                    continue;
                }
                water += 1;
                for d in [at(x + 1, y), at(x - 1, y), at(x, y + 1), at(x, y - 1)].into_iter().filter(|d| !wet(*d)) {
                    let over = a.water[c] - a.land[d].max(a.water[d]);
                    (edges, wrong, worst) = (edges + 1, wrong + usize::from(over > 1.0), worst.max(over));
                    if over > 1.0 {
                        high.push((over, face, i, j, x, y, l_level, a.land[c], a.land[d], a.water[d]));
                    }
                }
            }
            ([water, wrong, edges, lone], worst, high)
        });
        let ([mut water, mut wrong, mut edges, mut lone], mut worst, mut high) = ([0; 4], 0.0f32, Vec::new());
        for (many, most, over) in each {
            [water, wrong, edges, lone] = [water + many[0], wrong + many[1], edges + many[2], lone + many[3]];
            worst = worst.max(most);
            high.extend(over);
        }
        let (area, full) = (water as f64, (cells * TILE as usize * TILE as usize) as f64);
        println!(
            "world {seed}: {cells} cells of lakes, {:.2} of their room under water; {edges} edges of shore, {:.1} times one square lake's; {wrong} over what is beside them, {worst:.1} m at most; {lone} rocks a cell wide",
            area / full,
            edges as f64 / (4.0 * area.sqrt())
        );
        high.sort_by(|a, b| b.0.total_cmp(&a.0));
        println!("the highest: {:?}", high.iter().step_by((high.len() / 12).max(1)).collect::<Vec<_>>());
        if 200 * wrong > edges || !(0.6..1.5).contains(&(area / full)) {
            told.push((seed, wrong, edges, area / full));
        }
    }
    assert!(told.is_empty(), "{told:?}");
}
#[test]
fn a_lake_s_river_begins_in_its_water() {
    let pool = Pool::for_this_computer();
    let p = frame::world(Which::gate(3000), &pool).0;
    let (plan, map) = (&p.mapped.plan, &p.mapped.map);
    let cut = Cutter::of(plan, map, &p.mapped.planes, 407.0, true);
    let (mut all, mut out) = (0, Vec::new());
    for c in (0..plan.water.down.len()).filter(|c| plan.water.leaves_lake(*c)) {
        let (Some(d), Some(l)) = (plan.water.next(c), plan.water.lake_of(c)) else { continue };
        if !plan.valleys.runs(d) {
            continue;
        }
        let mut chords: Vec<Chord> = Vec::new();
        cut.chords(d, &mut chords);
        let first = chords.iter().position(|k| k.a == cut.grid.ways[c]);
        let falls = first.is_some_and(|f| (chords[f].bed_a - l.level).abs() < 0.01 && chords[f..f + 4].iter().all(|k| k.bed_b <= k.bed_a) && l.level - chords[f].bed_b < 6.0);
        all += 1;
        if let Some(k) = first.map(|f| &chords[f]) {
            let [a, b] = [k.a, k.b].map(|w| world::other_world::lat_lon_on_planet(3000, w).map(f64::to_degrees));
            println!("leaves the lake at {:.0} m by {:.5},{:.5}, from {:.5},{:.5}", l.level, b[0], b[1], a[0], a[1]);
        }
        if !falls {
            out.push((c, l.level, first.map(|f| chords[f..f + 4].iter().map(|k| k.bed_b).collect::<Vec<_>>())));
        }
    }
    println!("{all} lakes' rivers out, {} not from their water: {:?}", out.len(), &out[..out.len().min(6)]);
    assert!(all > 10 && 20 * out.len() < all, "{} of {all}", out.len());
}
