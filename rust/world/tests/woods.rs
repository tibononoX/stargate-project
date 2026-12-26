//! The trees standing near an eye, from a world's seed alone.
#![allow(clippy::unwrap_used)]
use std::sync::Arc;

use base::jobs::Pool;
use world::map::crew::Crew;
use world::patch::trees::{TILE, tile_at};
use world::tiles::{Lists, TileNumbers};
use world::woods::Woods;
use world::worlds::{Facts, Ground, Mapped, Placed, Stand, Which};

#[test]
fn the_trees_near_a_gate_stand_on_its_ground() {
    let pool = Pool::for_this_computer();
    let p = Placed::new(Arc::new(Mapped::new(Arc::new(Facts::new(Which::gate(3000)).unwrap()), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
    let mut woods = Woods::new(p.mapped.map.size);
    let up = [0.0, 1.0, 0.0];
    assert!(woods.hold(&p, up, 150.0, 9));
    let all: Vec<_> = woods.standing().copied().collect();
    let chart = world::moment::Chart::default();
    // (Those within 150 m of the gate, on the chart.)
    let near: Vec<_> = all.iter().filter(|t| t.on(&p, &chart).0.iter().fold(0.0, |s, v| s + v * v) < 150.0 * 150.0).collect();
    println!("{} trees in the tiles round the gate, {} within 150 m", all.len(), near.len());
    assert!(near.len() > 50, "a wood stands round the gate of world 3000");
    let (mut ground, mut lists, mut keys) = (Ground::new(p.mapped.map.size), Lists::default(), Vec::new());
    let (mut worst, mut kinds) = (0f64, std::collections::BTreeSet::new());
    for t in &near {
        let way = t.way(&p);
        let (tile, _) = tile_at(p.lattice, p.globe.to_map(way));
        p.lattice.reads(tile, &mut keys);
        let squares: Vec<_> = keys
            .iter()
            .map(|key| {
                let mut n = TileNumbers::default();
                p.mapped.tile(*key, &mut lists, &mut n);
                (*key, n)
            })
            .collect();
        assert!(ground.hold(&p, way, |k| squares.iter().find(|s| s.0 == k).map(|s| &s.1)));
        worst = worst.max((ground.bed(&p, way) - t.foot).abs());
        kinds.insert(t.tree / world::woods::AGES);
        assert!((0.2..=1.3).contains(&t.size) && t.tree < 31 * 7, "{t:?}");
    }
    println!("their feet {worst:.3} m from their ground at most; kinds {kinds:?}; a tile is {TILE} cells");
    assert!(worst < 0.6, "{worst}");
    // (How often the nearest of a tree's own species and age, within 15 m, is the very same tree twice: of one shape, the same side of it seen. The dead alone may be,
    // their looks all one.)
    let (mut twins, mut pairs) = (0, 0);
    for t in &all {
        let off = |o: &&world::woods::Standing| (o.cell[0] - t.cell[0]).hypot(o.cell[1] - t.cell[1]);
        let nearest = all.iter().filter(|o| o.tree == t.tree && o.face == t.face && off(o) > 0.01 && off(o) < 2.7).min_by(|a, b| off(a).total_cmp(&off(b)));
        let Some(o) = nearest else { continue };
        pairs += 1;
        twins += usize::from((o.turn - t.turn).cos() > 0.94 && o.shape() == t.shape());
    }
    println!("of {pairs} trees with one of their own species and age within 15 m, {twins} are that one twice");
    assert!(twins * 50 < pairs, "{twins} of {pairs}");
    snow_is_told_by_the_cold(&p, &all);
}
/// Each tree is told from which season on snow lies on it (draw/shaders/snowed.wgsl): none round a jungle's gate; in the middle of a taiga, what its place's year says,
/// to a tenth of the way from its winter to its summer once each one's own part of a step is taken off.
fn snow_is_told_by_the_cold(p: &Placed, warm: &[world::woods::Standing]) {
    assert!(warm.iter().all(|t| t.snow == 0), "snow at a gate that has none");
    let (map, n) = (&p.mapped.map, p.mapped.map.size);
    let taiga = world::numbers::covers::covers_of(map);
    let cells = (0..taiga.len()).filter(|i| taiga[*i] == Some(world::map::covers::QuickBiome::Taiga));
    let (mut found, mut off) = (0, 0f64);
    for cell in cells.step_by(29) {
        let middle = |v: usize| (v as f64 + 0.5) / n as f64;
        let up = p.globe.from_map(world::map::ways::face_way(cell / (n * n), middle(cell % n), middle(cell / n % n)));
        let mut woods = Woods::new(n);
        assert!(woods.hold(p, up, 60.0, 9));
        let told: Vec<f64> = woods.standing().filter(|t| (1..15).contains(&t.snow)).map(|t| {
            let share = ((t.turn / std::f64::consts::FRAC_PI_2).fract() - 0.15) / 0.7;
            (f64::from(t.snow) - 0.5 - share) * 2.2 / 14.0 - 1.1
        }).collect();
        if told.len() < 10 {
            continue;
        }
        let mean = told.iter().sum::<f64>() / told.len() as f64;
        assert!(told.iter().all(|t| (t - mean).abs() < 0.3), "a wood that whitens all at odds: {told:?}");
        let says = (-1.0 - f64::from(map.cells[4 * cell + 1])) / f64::from(map.climate[4 * cell]).abs();
        (found, off) = (found + 1, off + (mean - says).abs());
    }
    println!("{found} taigas, their snow {:.3} of a season off their places' own", off / f64::from(found));
    assert!(found > 1 && off / f64::from(found) < 0.25);
}

/// No two trees within three cells of one another have one look, over tiles, blocks and the middle of a face; none of the eight round one is turned as it is.
#[test]
fn no_two_neighbours_have_one_look() {
    use world::woods::look_of;
    let at = |i: i32, j: i32| look_of([f64::from(i) + 0.4, f64::from(j) + 0.7]);
    for i in -20..20 {
        for j in -20..20 {
            for a in -3..=3i32 {
                for b in -3..=3i32 {
                    if (a, b) != (0, 0) {
                        assert_ne!(at(i, j), at(i + a, j + b), "{i} {j}, {a} {b}");
                    }
                    if (a, b) != (0, 0) && a.abs() < 2 && b.abs() < 2 {
                        assert_ne!(at(i, j) & 3, at(i + a, j + b) & 3, "{i} {j}, {a} {b}: the same side");
                    }
                }
            }
        }
    }
}

/// Every species of world 3000 is grown and meshed at each of its ages.
#[test]
fn a_world_s_species_are_all_made() {
    let pool = Pool::for_this_computer();
    let m = Mapped::new(Arc::new(Facts::new(Which::gate(3000)).unwrap()), Crew(Some(&pool)));
    let t = m.trees().unwrap();
    for ((kind, _), w) in t.species.iter().zip(&t.wholes) {
        for age in forms::age::AGES {
            let made = std::panic::catch_unwind(|| forms::mesh::tree::made(w, 0, age).packed());
            assert!(made.is_ok(), "{kind:?} at {age:?}");
        }
    }
}

/// How thick a trunk is at its foot, for whoever walks into it (today's `footOfTree`): its world's own species' of its kind where it has one, else the
/// kind's by hand; at its age, the young slender, the ancient nearly three times as thick.
#[test]
fn a_trunk_is_as_thick_as_its_kind_and_age() {
    use world::numbers::kinds::{KINDS, Kind, TRUNK};
    use world::woods::{AGES, trunk_of};
    let oak = Kind::Oak as usize * AGES;
    assert!((trunk_of(&[], oak + 2) - TRUNK[Kind::Oak as usize]).abs() < 1e-12, "a grown oak by hand");
    assert!((trunk_of(&[], oak) - 0.31 * TRUNK[Kind::Oak as usize]).abs() < 1e-12 && (trunk_of(&[], oak + 4) - 2.8 * TRUNK[Kind::Oak as usize]).abs() < 1e-12, "young, ancient");
    let mut feet = [0f32; KINDS];
    feet[Kind::Oak as usize] = 0.75;
    assert!((trunk_of(&feet, oak + 3) - 1.6 * 0.75).abs() < 1e-6, "its world's own oak, old");
    assert!((trunk_of(&feet, Kind::Birch as usize * AGES + 2) - TRUNK[Kind::Birch as usize]).abs() < 1e-12, "none of its own: by hand");
}

/// The tiles round a place asked one at a time are those of its list, and the list is all whose nearest side is within reach: none missing, the nearest first.
#[test]
fn a_tile_within_reach_is_one_of_the_list_s() {
    use world::patch::around::Around;
    use world::patch::trees::{Tile, What};
    let pool = Pool::for_this_computer();
    let p = Placed::new(Arc::new(Mapped::new(Arc::new(Facts::new(Which::gate(3000)).unwrap()), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
    let mut near = Vec::new();
    for (up, reach) in [([0.0, 1.0, 0.0], 5000.0), ([0.6, 0.64, 0.48], 900.0), ([0.7071, 0.70710678, 0.001], 2500.0)] {
        for what in [What::Trees, What::Big] {
            let a = Around::of(&p, up, reach, what);
            a.list(&mut near);
            assert!(near.len() > 4, "{} within {reach} m", near.len());
            assert!(near.iter().all(|t| a.holds(*t)), "one of the list's asked alone");
            let at = near[0];
            let far = |t: &Tile| (t.i - at.i).pow(2) + (t.j - at.j).pow(2);
            assert!(near.is_sorted_by_key(far), "the nearest first");
            let wide = near.iter().map(|t| (t.i - at.i).abs().max((t.j - at.j).abs())).max().unwrap();
            let all = (-2 * wide..=2 * wide).flat_map(|j| (-2 * wide..=2 * wide).map(move |i| Tile { i: at.i + i, j: at.j + j, ..at }));
            assert_eq!(all.filter(|t| a.holds(*t)).count(), near.len(), "none held that the list has not");
            assert!(!a.holds(Tile { face: (at.face + 1) % 6, ..at }), "none of another face's");
        }
    }
}
