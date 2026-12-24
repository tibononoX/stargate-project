//! The trees of world 3000 by its gate as whoever walks meets them.
#![allow(clippy::unwrap_used)]
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use desk::flown::Flown;
use desk::open;
use desk::round::There;
use desk::start::From;
use desk::told::By;
use sim::beat::Asked;
use sound::place::{Around, Trees};
use world::worlds::Which;

/// What a bird is given to sing from round him (`desk::between::tree`) is a tree the game stands there, as high as it is drawn, and the nearest one.
fn sung_from(f: &Flown) {
    let there = There::of(f);
    let ([ex, ey, ez], chart, place) = (there.listener.at, f.over.under.chart, f.over.place());
    let (mut given, mut none, mut later) = (Vec::new(), 0, 0);
    for k in 0..60 {
        let (a, d) = (f64::from(k) * 2.4, 18.0 + 100.0 * f64::from(k % 11) / 10.0);
        let (east, north) = (a.sin() * d, a.cos() * d);
        match there.land.tree([east as f32, north as f32], 12.0) {
            Trees::Tree(foot, high) => {
                let at = [ex + f64::from(foot.x), ez - f64::from(foot.z)];
                let off = |t: &world::woods::Standing, p: [f64; 2]| {
                    let [x, z] = t.on(place, &chart).0;
                    (x - p[0]).hypot(z - p[1])
                };
                let is = |t: &&world::woods::Standing| off(t, at) < 0.01 && (t.foot - ey - f64::from(foot.y)).abs() < 0.01;
                let (trees, its) = f.forest().tiles().find_map(|(_, trees)| Some((trees, trees.iter().find(is)?))).expect("a tree of the game's");
                let (_, m, _) = f.forest().model(its.tree).expect("grown");
                assert!((m.top * its.size - f64::from(high)).abs() < 0.01 && !m.lies);
                // (None of its tile that stands, as high as a bird's, is nearer to the place asked.)
                let asked = [ex + east, ez - north];
                let least = off(its, asked);
                let nearer = trees.iter().filter(|t| off(t, asked) < least - 0.01 && f.forest().model(t.tree).is_some_and(|(_, m, _)| !m.lies && m.top * t.size > 3.0)).count();
                assert!(nearer == 0 && least < 12.0, "{nearer} nearer than {least:.1} m");
                given.push(high);
            }
            Trees::None => none += 1,
            // (A window so small has few of the woods' tiles near.)
            Trees::Later => later += 1,
            Trees::Untold => panic!("the game knows its trees"),
        }
    }
    let (least, most) = (given.iter().copied().fold(f32::MAX, f32::min), given.iter().copied().fold(0.0, f32::max));
    println!("of 60 places round him, {} have a tree for a bird, {least:.0} to {most:.0} m high; {none} none, {later} are farther than its near tiles", given.len());
    assert!(given.len() > 10, "{} trees", given.len());
}

/// Run at the ancient tree nearest the gate of world 3000, he stops at its trunk as it is drawn, not inside it: its post is its model's trunk at its
/// foot (`forms::mesh::tree::made`), which today's numbers had at half that (the owner, 2026-12-22: "some bigger trees have collision issues";
/// video 5, 0:09, 0:16).
#[test]
fn he_stops_at_an_ancient_trunk_as_it_is_drawn() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    f.step(&Asked { walks: true, ..Asked::default() });
    f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
    sung_from(&f);
    // (The ancient one nearest him, where the game stands it, and its trunk at its foot as its model is grown.)
    let (place, chart) = (f.over.place().clone(), f.over.under.chart);
    let mut woods = world::woods::Woods::new(place.mapped.map.size);
    assert!(woods.hold(&place, f.at.up, 80.0, 9), "its woods");
    let feet = f.walking.feet().expect("on foot");
    let ancient = |t: &&world::woods::Standing| t.tree % world::woods::AGES == 4;
    let away = |t: &world::woods::Standing| {
        let [x, z] = t.on(&place, &chart).0;
        (x - feet[0]).hypot(z - feet[2])
    };
    let tree = *woods.standing().filter(ancient).min_by(|a, b| away(a).total_cmp(&away(b))).expect("an ancient tree near the gate");
    let trees = place.mapped.trees().expect("its trees");
    let k = trees.species.iter().position(|(kind, _)| *kind as usize == tree.tree / world::woods::AGES).expect("its species");
    let drawn = forms::mesh::tree::made(&trees.wholes[k], 0, forms::age::Age::Ancient).foot * tree.size;
    let [tx, tz] = tree.on(&place, &chart).0;
    println!("an ancient tree {:.1} m off, its trunk drawn {drawn:.3} m thick at its foot, today's number {:.3}", away(&tree), world::woods::trunk_of(&trees.foot, tree.tree) * tree.size);
    // (Run at it, turned to its middle every beat, till he stops: as long as it is off, wherever the climate has it stand, and two seconds more.)
    let beats = (away(&tree) / 4.0 * 120.0) as u32 + 240;
    let mut nearest = f64::INFINITY;
    for _ in 0..beats {
        let [x, _, z] = f.walking.feet().expect("on foot");
        nearest = nearest.min((x - tx).hypot(z - tz));
        f.step(&Asked { walks: true, foot: [0.0, -1.0], yaw: (-(tx - x)).atan2(-(tz - z)), pace: 2, ..Asked::default() });
        f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
    }
    // (Then still: pushed clear of what he ran into.)
    for _ in 0..120 {
        f.step(&Asked { walks: true, ..Asked::default() });
        f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
    }
    let [x, _, z] = f.walking.feet().expect("on foot");
    let (stood, want) = ((x - tx).hypot(z - tz), drawn + sim::foot::RADIUS);
    println!("he came within {nearest:.3} m of its middle, and stood {stood:.3} m from it; its trunk and he {want:.3} m");
    assert!(stood > want - 0.03 && stood < want + 0.3 && nearest > want - 0.2, "stopped at its trunk as drawn: {stood:.3} m from its middle, {nearest:.3} at the nearest, {want:.3} wanted");
}

/// The shadows of what stands switched off (the Ascended Editor's Light and layers) stay off beat after beat, the sun's maps neither drawn nor
/// read, though each beat sets their switch again; on again, they are drawn and read.
#[test]
fn the_shadows_stay_off_across_beats() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let from = From { hour: Some(14.0), now: Some(1_765_000_000_000.0), ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(3000), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
    assert!(f.moment.frame.u_shaded == 1.0, "read in the game");
    f.shadows = false;
    for k in 0..20 {
        f.step(&Asked { yaw: 0.05 * f64::from(k), ..Asked::default() });
        f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
        assert!(f.moment.frame.u_shaded == 0.0 && f.over.suns.draws.iter().all(Option::is_none), "beat {k}: none drawn nor read");
    }
    f.shadows = true;
    f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
    assert!(f.moment.frame.u_shaded == 1.0, "read again");
}

/// Where one stands 15 m from the grown bamboo nearest to a place of world 35, its latitude and its longitude, degrees.
fn a_grown_grove(card: &desk::card::Card, pool: &Pool, on: [f64; 2]) -> [f64; 2] {
    let from = From { place: [0.0, 0.0, 1.7, 0.0, 0.0], on: Some(on), ..From::default() };
    let trust = open::trust(card, By::default(), &PathBuf::from("../cache"));
    let mut f = Flown::new(card, pool, Which::gate(35), &from, ([320, 180], common::PLAIN), trust).expect("a world").0;
    let (place, chart) = (f.over.place().clone(), f.over.under.chart);
    let mut woods = world::woods::Woods::new(place.mapped.map.size);
    let grown = |t: &&world::woods::Standing| t.tree / world::woods::AGES == world::numbers::kinds::Kind::Bamboo as usize && t.tree % world::woods::AGES == 2;
    for reach in [100.0, 300.0, 1000.0, 2500.0] {
        assert!(woods.hold(&place, f.at.up, reach, usize::MAX), "its woods");
        let off = |t: &world::woods::Standing| t.on(&place, &chart).0;
        if let Some([x, z]) = woods.standing().filter(grown).map(off).min_by(|a, b| a[0].hypot(a[1]).total_cmp(&b[0].hypot(b[1]))) {
            println!("a grown grove {x:.0}, {z:.0} m from where one stood");
            f.at.up = chart.way([x + 15.0, z], place.globe.radius);
            return desk::spot::Spot::of(&f).on;
        }
    }
    panic!("no grown bamboo within 2.5 km")
}

/// In a grove of world 35's bamboo (the plant maker's slice 3): each culm a post of its own where it comes up, as its model has it, turned and sized as
/// it stands, none in the grove's empty middle; run at one, he stops at it; run between two, he goes through.
#[test]
fn a_grove_s_culms_stop_him_one_by_one() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    // (A grown grove wherever the climate has one now, looked for from where one stood; then he stands 15 m from it.)
    let near = [15.5902545, -76.8731329];
    let on = a_grown_grove(&card, &pool, near);
    let from = From { place: [0.0, 0.0, 1.7, 0.0, 0.0], on: Some(on), hour: Some(18.0), now: Some(1_766_332_504_044.0), ..From::default() };
    let trust = open::trust(&card, By::default(), &PathBuf::from("../cache"));
    let (mut f, mut scene) = Flown::new(&card, &pool, Which::gate(35), &from, ([320, 180], common::PLAIN), trust).expect("a world");
    f.settled(&card, &pool, &mut scene).expect("settled");
    f.step(&Asked { walks: true, ..Asked::default() });
    f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
    let (place, chart) = (f.over.place().clone(), f.over.under.chart);
    let trees = place.mapped.trees().expect("its trees");
    let k = trees.species.iter().position(|(kind, _)| *kind == world::numbers::kinds::Kind::Bamboo).expect("its bamboo");
    let mut woods = world::woods::Woods::new(place.mapped.map.size);
    assert!(woods.hold(&place, f.at.up, 60.0, 9), "its woods");
    let him = f.walking.feet().expect("on foot");
    let off = |t: &world::woods::Standing| {
        let [x, z] = t.on(&place, &chart).0;
        (x - him[0]).hypot(z - him[2])
    };
    let bamboo = |t: &&world::woods::Standing| t.tree / world::woods::AGES == world::numbers::kinds::Kind::Bamboo as usize && t.tree % world::woods::AGES == 2;
    let tree = *woods.standing().filter(bamboo).min_by(|a, b| off(a).total_cmp(&off(b))).expect("a grown grove near");
    let made = forms::mesh::tree::made_in(&trees.wholes[k], 0, forms::age::Age::Grown, trees.world.gravity);
    let ([tx, tz], (s, c)) = (tree.on(&place, &chart).0, tree.turn.sin_cos());
    let culms: Vec<[f64; 3]> = made.feet.iter().map(|[x, z, r]| [tx + (x * c - z * s) * tree.size, tz + (x * s + z * c) * tree.size, r * tree.size]).collect();
    let mut posts = Vec::new();
    f.forest().trunks(&place, &chart, [tx, tz], 6.0, |x, z, r, _| posts.push([x, z, r]));
    println!("a grove {:.1} m off, {} culms, {} posts within 6 m of its middle", off(&tree), culms.len(), posts.len());
    // (A clump's are many, a grove's come up one by one, each a tree of its own: which it is hangs on what the climate gives it.)
    assert!(!culms.is_empty(), "no culm");
    for c in &culms {
        assert!(posts.iter().any(|p| (0..3).all(|k| (p[k] - c[k]).abs() < 1e-3)), "no post at the culm {c:?}: {posts:?}");
    }
    assert!(posts.iter().all(|p| p[2] < 0.3), "one post for the whole grove: {posts:?}");

    // (The culm farthest from every other post, so that nothing else stops him; run at from 2 m off, on its clear side.)
    let clear = |c: &[f64; 3]| posts.iter().filter(|p| (p[0] - c[0]).hypot(p[1] - c[1]) > 1e-3).map(|p| (p[0] - c[0]).hypot(p[1] - c[1])).fold(f64::INFINITY, f64::min);
    let culm = *culms.iter().max_by(|a, b| clear(a).total_cmp(&clear(b))).expect("culms");
    let mut nearest = f64::INFINITY;
    for _ in 0..600 {
        let [x, _, z] = f.walking.feet().expect("on foot");
        nearest = nearest.min((x - culm[0]).hypot(z - culm[1]));
        f.step(&Asked { walks: true, foot: [0.0, -1.0], yaw: (-(culm[0] - x)).atan2(-(culm[1] - z)), pace: 1, ..Asked::default() });
        f.frame(&card, &pool, &mut scene, 1.0 / 60.0).expect("a frame");
    }
    let want = culm[2] + sim::foot::RADIUS;
    println!("he came within {nearest:.3} m of the culm's middle; it and he {want:.3} m, the next post {:.2} m from it", clear(&culm));
    assert!(nearest > want - 0.15 && nearest < want + 0.5, "stopped at the culm: {nearest:.3} m at the nearest, {want:.3} wanted");
}
