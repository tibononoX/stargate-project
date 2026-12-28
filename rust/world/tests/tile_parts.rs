//! What a tile of trees costs, part by part (run by hand: `--ignored --nocapture`).
#![allow(clippy::unwrap_used)]
use std::sync::Arc;
use std::time::Instant;

use base::jobs::Pool;
use world::map::crew::Crew;
use world::patch::stand::{Maker, grown, storeys};
use world::patch::trees::{BORDER, TILE, Tile, What, give, tile_at};
use world::tiles::Lists;
use world::woods::Woods;
use world::worlds::{Facts, Ground, Mapped, Placed, Stand, Which};

#[test]
#[ignore = "times"]
fn parts_of_a_tile() {
    let pool = Pool::for_this_computer();
    let p = Placed::new(Arc::new(Mapped::new(Arc::new(Facts::new(Which::gate(3000)).unwrap()), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
    let mut near = Vec::new();
    Woods::round(&p, [0.0, 1.0, 0.0], 5000.0, &mut near);
    let tiles: Vec<Tile> = near.iter().copied().step_by(near.len() / 24).collect();
    println!("{} tiles within 5 km; {} timed", near.len(), tiles.len());
    let ms = |n: usize, from: Instant| from.elapsed().as_secs_f64() * 1000.0 / n as f64;
    let (mut lists, mut keys, mut ground, mut maker) = (Lists::default(), Vec::new(), Ground::new(p.mapped.map.size), Maker::default());
    let from = Instant::now();
    p.lattice.reads(tiles[0], &mut keys);
    let key = keys[0];
    let mut one = Default::default();
    p.mapped.tile(key, &mut lists, &mut one);
    println!("{} squares; the first {:.1} ms", keys.len(), ms(1, from));
    let from = Instant::now();
    (0..5).for_each(|_| p.mapped.tile(key, &mut lists, &mut one));
    println!("one again {:.1} ms", ms(5, from));
    let mut took = [0.0; 6];
    let (mut a, mut b, mut c) = (Vec::new(), Vec::new(), Vec::new());
    for t in &tiles {
        let from = Instant::now();
        p.lattice.reads(*t, &mut keys);
        let squares: Vec<_> = keys.iter().map(|k| (*k, p.mapped.square(*k, &mut lists))).collect();
        took[0] += ms(1, from);
        let from = Instant::now();
        assert!(ground.hold_for(&p, *t, |k| squares.iter().find(|s| s.0 == k).map(|s| &*s.1)));
        took[1] += ms(1, from);
        let middle = |v: i32| (f64::from(v) + 0.5) * f64::from(TILE);
        let high = p.high(p.globe.from_map(p.lattice.way(t.face, middle(t.i), middle(t.j))));
        give(&p.globe, Tile { what: What::Trees, ..*t }, 0, high, &mut maker.frame, &mut maker.lattices);
        p.globe.give(&mut maker.frame);
        p.globe.look(&mut maker.frame);
        let from = Instant::now();
        grown(&maker.frame, &maker.lattices, ground.read(&p), BORDER, &mut a);
        took[2] += ms(1, from);
        let from = Instant::now();
        storeys(&maker.frame, ground.read(&p), &a, &mut b, &mut c);
        took[3] += ms(1, from);
    }
    let n = tiles.len() as f64;
    println!("squares {:.2} ms, held {:.2}, grown {:.2}, storeys {:.2}", took[0] / n, took[1] / n, took[2] / n, took[3] / n);
    let mut woods = Woods::new(p.mapped.map.size);
    let chart = world::moment::Chart::default();
    let here = world::bend::Here::of(&p);
    let (mut whole, mut lows, mut bends, mut trees) = (0.0, 0.0, 0.0, 0);
    for t in &tiles {
        let from = Instant::now();
        let all = woods.tile(&p, *t);
        whole += ms(1, from);
        trees += all.len();
        let from = Instant::now();
        std::hint::black_box(woods.lows(&p, *t));
        lows += ms(1, from);
        let from = Instant::now();
        std::hint::black_box(world::bend::tile(&here, &p, &chart, *t, &all, |_| false));
        bends += ms(1, from);
    }
    println!("whole {:.2} ms, lows {:.2}, bends {:.2}; {:.0} trees each", whole / n, lows / n, bends / n, trees as f64 / n);
    let _ = tile_at(p.lattice, [0.0, 1.0, 0.0]);
}

/// What the ground costs to ask, a place: its height, eight heights at once, and all of it.
#[test]
#[ignore = "times"]
fn asking_the_ground() {
    let pool = Pool::for_this_computer();
    let p = Placed::new(Arc::new(Mapped::new(Arc::new(Facts::new(Which::gate(3000)).unwrap()), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
    let (mut lists, mut keys, mut ground) = (Lists::default(), Vec::new(), Ground::new(p.mapped.map.size));
    let chart = world::moment::Chart::default();
    let ways: Vec<[f64; 3]> = (0..8000).map(|k| chart.way([f64::from(k % 89) * 0.9 - 40.0, f64::from(k / 89) * 0.9 - 40.0], f64::from(p.numbers.R_))).collect();
    p.lattice.reads(tile_at(p.lattice, p.globe.to_map(ways[0])).0, &mut keys);
    let squares: Vec<_> = keys.iter().map(|k| (*k, p.mapped.square(*k, &mut lists))).collect();
    assert!(ground.hold(&p, ways[0], |k| squares.iter().find(|s| s.0 == k).map(|s| &*s.1)));
    let ns = |from: Instant| from.elapsed().as_secs_f64() * 1e9 / ways.len() as f64;
    let mut out = vec![0.0; ways.len()];
    let from = Instant::now();
    let one: f64 = ways.iter().map(|w| ground.bed(&p, *w)).sum();
    let alone = ns(from);
    let from = Instant::now();
    ground.beds(&p, &ways, &mut out);
    let eights = ns(from);
    assert!((one - out.iter().sum::<f64>()).abs() < 1e-6 * one.abs().max(1.0));
    let from = Instant::now();
    let all: f64 = ways.iter().map(|w| std::hint::black_box(ground.here(&p, *w)).bed).sum();
    println!("a place, ns: its height {alone:.0}, by eights {eights:.0}, all of it {:.0} ({all:.0})", ns(from));
}
