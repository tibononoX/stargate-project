//! The ground the grass stands on: its patches round a gate, their covers, their climate.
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
    let id = worlds.ask_at(Which::gate(3000), Stand::Drawn, Need::Ahead, &pool).unwrap();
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
    // (Eight at a time it is read as one by one.)
    let ways: Vec<_> = (0..100).map(|k| chart.way([f64::from(k) * 1.7 - 80.0, f64::from(k % 13) * 5.0 - 30.0], p.globe.radius)).collect();
    let mut high = [0.0; 100];
    ground.beds(p, &ways, &mut high);
    for (w, h) in ways.iter().zip(high) {
        let (one, held) = (ground.bed(p, *w), ground.bottoms(p, &[*w], 0.5)[0].under(f64::INFINITY, f64::NEG_INFINITY));
        assert!((h - one).abs() < 1e-3 && (held - one).abs() < 1e-3, "{h} and {held} m where it is {one}");
    }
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

/// A square's covers packed in the two numbers its tufts read, read back as those do (`grass/tuft.wgsl`): its two most, how far north, how many of its trees
/// are left, the first's share of the two at each corner; at a place of it, the one cover there.
#[test]
fn a_squares_covers_are_packed_whole() {
    use world::turf::pack_covers;
    use world::worlds::Covered;
    let mut random = base::stream::Stream::new(11, 1);
    for n in 0..200 {
        let (first, other) = ((random.share() * 32.0) as usize, (random.share() * 31.0) as usize);
        let second = if other >= first { other + 1 } else { other };
        let (north, thin) = (random.share() as f32, random.share() as f32);
        // (More of the first at every corner.)
        let at: [f32; 4] = core::array::from_fn(|_| 0.55 + 0.45 * random.share() as f32);
        let four = at.map(|v| {
            let mut c = Covered { shares: [0.0; 32], only: -1, north, thin, rock: 0.0, hump: 0.0 };
            (c.shares[first], c.shares[second]) = (v, 1.0 - v);
            c
        });
        let these = [&four[0], &four[1], &four[2], &four[3]];
        let [a, b] = pack_covers(these, None).map(|v| {
            assert!(v < 16_777_216.0 && v.fract() == 0.0, "square {n}: {v} is not kept whole");
            v as u32
        });
        assert_eq!([a & 31, (a >> 5) & 31], [first as u32, second as u32], "square {n}: its two most");
        assert!((((a >> 10) & 15) as f32 / 15.0 - north).abs() < 0.034 && ((b & 255) as f32 / 255.0 - thin).abs() < 0.0021, "square {n}");
        for (corner, (v, told)) in at.iter().zip([(a >> 14) & 31, (a >> 19) & 31, (b >> 8) & 31, (b >> 13) & 31]).enumerate() {
            assert!((told as f32 / 31.0 - v).abs() < 0.017, "square {n}, corner {corner}: {told} of 31 for {v}");
        }
        let there = pack_covers(these, Some([0.3, 0.6]))[0] as u32;
        assert_eq!([there & 31, (there >> 5) & 31], [first as u32; 2], "square {n}: the one cover there");
    }
}

/// A patch is left out of what the card is told only where neither of its covers has any grass: a cover alone, or one beside another, whichever has more.
#[test]
fn a_patch_none_of_whose_covers_has_grass_is_left_out() {
    use world::numbers::grass::GRASSY;
    use world::turf::{NUMBERS, grows, pack_covers};
    use world::worlds::Covered;
    let of = |shares: &[(usize, f32)]| {
        let mut c = Covered { shares: [0.0; 32], only: if shares.len() == 1 { shares[0].0 as i32 } else { -1 }, north: 0.4, thin: 1.0, rock: 0.0, hump: 0.0 };
        shares.iter().for_each(|(k, v)| c.shares[*k] = *v);
        let mut patch = [0f32; NUMBERS];
        [patch[NUMBERS - 2], patch[NUMBERS - 1]] = pack_covers([&c, &c, &c, &c], None);
        patch
    };
    let (grassy, bare): (Vec<usize>, Vec<usize>) = (0..32).partition(|k| GRASSY[*k] > 0.0);
    for a in 0..32 {
        assert_eq!(grows(&of(&[(a, 1.0)])), GRASSY[a] > 0.0, "cover {a} alone");
    }
    assert!(grows(&of(&[(bare[0], 0.8), (grassy[0], 0.2)])) && grows(&of(&[(bare[0], 0.2), (grassy[0], 0.8)])));
    assert!(!grows(&of(&[(bare[0], 0.6), (bare[1], 0.4)])));
}

/// Far from the gate its grass grows by its own place's climate (before 2026-12-22 by the gate's, read once a world: BUGS.md): its chart laid anew
/// where the eye is, the summer (as it would be at the gate's ground's height), rain and dry edge it is told are its middle's.
#[test]
fn the_grass_reads_its_own_place_s_climate() {
    use base::bytemuck::Zeroable;
    use world::given::Frame;
    use world::moment::{At, Chart, Under, View};
    let pool = Pool::for_this_computer();
    let mut worlds = Worlds::new(2, 128, pool.threads());
    let id = worlds.ask(Which::gate(3000), Need::Ahead, &pool).unwrap();
    until(&mut worlds, &[], &pool, |w| w.get(id).unwrap().ready());
    let p = worlds.get(id).unwrap().placed().unwrap().clone();
    let (r, lapse) = (p.globe.radius, p.globe.land[2] as f32);
    let (mut under, mut ground, mut f) = (Under::new(p.clone()), Ground::new(96), Box::new(Frame::zeroed()));
    let view = View { walks: true, wide: 1.0, tall: 0.6, across: 1280 };
    let told = |under: &mut Under, at: &At, squares: &_, f: &mut Frame| {
        under.read(at.up, squares);
        under.give(at, &view, None, squares, 0.0, f);
        [f.u_here.x, f.u_here.y, f.u_here.w]
    };
    let at = |flat: [f64; 2], chart: &Chart| At::on_chart(chart, flat, 2.0, 0.0, 0.0, r);
    let gate = at([0.0, 0.0], &Chart::default());
    let eye = |a: &At| [(id, Eye { at: p.globe.to_map(a.up), high: 0.0, reach: 0.4 })];
    let mut was = [0f32; 3];
    until(&mut worlds, &eye(&gate), &pool, |w| {
        was = told(&mut under, &gate, &w.get(id).unwrap().squares, &mut f);
        was != [0.0; 3] && ground.hold(&p, [0.0, 1.0, 0.0], |k| w.get(id).unwrap().squares.get(k))
    });
    let h = ground.here(&p, [0.0, 1.0, 0.0]);
    assert!((was[0] - (h.summer + lapse * h.bed as f32)).abs() < 1e-3 && was[1] == h.rain, "by the gate: {was:?} against {h:?}");
    // (Some 400 km off, the land's chart laid where the eye is as it would be on the way.)
    let mut far = at([400_000.0, 150_000.0], &Chart::default());
    let mut chart = Chart::default();
    chart.follow(&mut far, r);
    under.chart = chart;
    let mut now = [0f32; 3];
    until(&mut worlds, &eye(&far), &pool, |w| {
        now = told(&mut under, &far, &w.get(id).unwrap().squares, &mut f);
        now != was
    });
    let middle = under.grass.way([0.0, 0.0], r);
    let world = worlds.get(id).unwrap();
    assert!(ground.hold(&p, middle, |k| world.squares.get(k)));
    let h = ground.here(&p, middle);
    println!("the gate's summer, rain, dry edge {was:?}; 400 km off {now:?}");
    assert!((now[0] - (h.summer + lapse * h.bed as f32)).abs() < 1e-3 && now[1] == h.rain && (now[2] - (0.02 * (h.summer - h.half) + h.term)).abs() < 1e-5, "{now:?} against {h:?}");
}

/// A cell of the grass far off, made with squares of its own as a job makes it: each card in the cell, on the ground read there from the world's own squares.
#[test]
fn a_cell_of_far_grass_stands_on_its_ground() {
    use world::moment::Chart;
    use world::turf::{CARD, Turf, ring};
    let pool = Pool::for_this_computer();
    let mut worlds = Worlds::new(2, 128, pool.threads());
    let id = worlds.ask_at(Which::gate(3000), Stand::Drawn, Need::Ahead, &pool).unwrap();
    until(&mut worlds, &[], &pool, |w| w.get(id).unwrap().ready());
    let chart = Chart::default();
    let (mut turf, mut ground) = (Turf::new(96), Ground::new(96));
    let eye = Eye { at: worlds.get(id).unwrap().placed().unwrap().globe.to_map([0.0, 1.0, 0.0]), high: 0.0, reach: 0.4 };
    let (mut cards, mut took, mut cells) = (Vec::new(), Duration::ZERO, 0);
    for (r, off) in [(0, 0.12), (1, 0.25), (3, 1.0)] {
        let cell = ring(r).cell;
        for at in [(3, 2), (-4, 1), (2, -5)] {
            let from = Instant::now();
            let round = turf.cell(worlds.get(id).unwrap().placed().unwrap(), &chart, r, at, &mut cards).unwrap();
            (took, cells) = (took + from.elapsed(), cells + 1);
            assert_eq!(cards.len(), ring(r).cards() * CARD);
            for c in cards.chunks_exact(CARD) {
                let [x, z, y] = [c[0], c[1], c[2]].map(f64::from);
                assert_eq!(((x / cell).floor() as i32, (z / cell).floor() as i32), at, "a card out of its cell");
                let mut bed = f64::NAN;
                until(&mut worlds, &[(id, eye)], &pool, |w| {
                    let world = w.get(id).unwrap();
                    let p = world.placed().unwrap();
                    let way = chart.way([x, z], p.globe.radius);
                    let there = ground.hold(p, way, |k| world.squares.get(k));
                    if there {
                        bed = ground.bed(p, way);
                    }
                    there
                });
                assert!((y - bed).abs() < off, "ring {r}, cell {at:?}: a card at {y}, its ground at {bed}");
                assert!((x - round[0]).hypot(z - round[2]) < round[3], "a card past its cell's reach");
            }
        }
    }
    println!("{:.2} ms a cell", took.as_secs_f64() * 1000.0 / f64::from(cells));
}
