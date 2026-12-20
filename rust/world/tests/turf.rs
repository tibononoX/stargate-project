//! The ground the grass stands on: its patches round a gate, and a square's covers packed as today's.
#![allow(clippy::unwrap_used)]
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use base::table::Id;
use world::numbers::covers::COVERS;
use world::worlds::{Eye, Ground, Stand, Which, World, Worlds};

/// Beats, till it is so; a minute at most.
fn until(worlds: &mut Worlds, eyes: &[(Id<World>, Eye)], pool: &Pool, mut so: impl FnMut(&Worlds) -> bool) {
    let from = Instant::now();
    while !so(worlds) {
        assert!(from.elapsed() < Duration::from_secs(60), "it never came");
        worlds.beat(eyes, pool);
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// The patches of ground the grass stands on, round a gate: each one's grid of heights is its ground (its middle's height read off its grid's
/// triangles, to a few centimetres), its places map onto that grid as the land's finest pieces lie, and its covers are its place's.
#[test]
fn a_patch_of_grass_has_its_ground() {
    use world::moment::Chart;
    use world::turf::{BLOCK, NUMBERS, PATCH, Turf};
    let pool = Pool::for_this_computer();
    let mut worlds = Worlds::new(2, 128, pool.threads());
    let id = worlds.ask_at(Which::gate(3000), Stand::said(today::gate(3000)), Need::Ahead, &pool).unwrap();
    until(&mut worlds, &[], &pool, |w| w.get(id).unwrap().ready());
    let chart = Chart::default();
    let (mut turf, mut ground) = (Turf::new(96), Ground::new(96));
    let eye = Eye { at: worlds.get(id).unwrap().placed().unwrap().globe.to_map([0.0, 1.0, 0.0]), high: 0.0, reach: 0.4 };
    let mut made: Vec<((i32, i32), [f32; NUMBERS])> = Vec::new();
    let from = Instant::now();
    for i in -8..8 {
        for j in -8..8 {
            let mut patch = None;
            until(&mut worlds, &[(id, eye)], &pool, |w| {
                let world = w.get(id).unwrap();
                patch = turf.patch(world.placed().unwrap(), &chart, &world.squares, (i, j));
                patch.is_some()
            });
            made.push(((i, j), patch.unwrap()));
        }
    }
    println!("{} patches in {:.0} ms", made.len(), from.elapsed().as_secs_f64() * 1000.0);
    let world = worlds.get(id).unwrap();
    let p = world.placed().unwrap();
    assert!(ground.hold(p, [0.0, 1.0, 0.0], |k| world.squares.get(k)));
    let (mut worst, mut covers) = (0f64, std::collections::BTreeMap::new());
    for ((i, j), n) in &made {
        assert_eq!([n[0], n[1], n[2]], [*i as f32 * PATCH as f32, *j as f32 * PATCH as f32, 1.0]);
        // (Its middle on its grid: the grid's place = ab0 + A (x - x0, z - z0); read off the triangle it lies in, cut along the main diagonal.)
        let (a, b) = (f64::from(n[8]) + (f64::from(n[4]) + f64::from(n[6])) * PATCH / 2.0, f64::from(n[9]) + (f64::from(n[5]) + f64::from(n[7])) * PATCH / 2.0);
        let (k, l) = (a.floor() as usize, b.floor() as usize);
        assert!(k + 1 < BLOCK && l + 1 < BLOCK, "patch {i}, {j}: its middle at {a}, {b} of its grid");
        let at = |dk: usize, dl: usize| f64::from(n[10 + (l + dl) * BLOCK + k + dk]);
        let (u, v) = (a - k as f64, b - l as f64);
        let read = if u + v < 1.0 { at(0, 0) + (at(1, 0) - at(0, 0)) * u + (at(0, 1) - at(0, 0)) * v } else { at(1, 1) + (at(0, 1) - at(1, 1)) * (1.0 - u) + (at(1, 0) - at(1, 1)) * (1.0 - v) };
        worst = worst.max((read - f64::from(n[3])).abs());
        *covers.entry(n[NUMBERS - 2] as u32 % 32).or_insert(0) += 1;
    }
    println!("its middle off its grid by {worst:.3} m at the most; its first covers: {covers:?}");
    assert!(worst < 0.12, "a patch's grid is not its ground");
    let here = ground.here(p, [0.0, 1.0, 0.0]).cover;
    assert!(covers.keys().any(|c| COVERS[*c as usize] == here), "the gate's cover, {here:?}, is none of its patches'");
}

/// A square's covers packed in the two numbers its tufts read: today's (`packed.jsonl`), in its middle and at a place of it. Where today's answers
/// are not at hand, nothing is held.
#[test]
fn a_squares_covers_are_packed_as_today_s() {
    use world::turf::pack_covers;
    use world::worlds::Covered;
    let Some(all) = today::lines("packed.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let real = |v: &serde_json::Value| v.as_f64().unwrap();
    for (n, line) in all.iter().enumerate() {
        let four: Vec<Covered> = line["four"]
            .as_array()
            .unwrap()
            .iter()
            .map(|c| Covered { shares: core::array::from_fn(|k| real(&c["shares"][k]) as f32), only: c["only"].as_i64().unwrap() as i32, north: real(&c["north"]) as f32, thin: real(&c["thin"]) as f32 })
            .collect();
        let these = [&four[0], &four[1], &four[2], &four[3]];
        let place = [real(&line["place"][0]), real(&line["place"][1])];
        for (name, ours) in [("middle", pack_covers(these, None)), ("there", pack_covers(these, Some(place)))] {
            let today = [real(&line[name][0]) as f32, real(&line[name][1]) as f32];
            assert_eq!(ours, today, "square {n}, {name}");
        }
    }
    assert!(all.len() >= 100);
}
