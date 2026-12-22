//! The trees of world 3000 by its gate as whoever walks meets them.
#![allow(clippy::unwrap_used)]
mod common;

use std::path::PathBuf;

use base::jobs::Pool;
use desk::flown::Flown;
use desk::open;
use desk::start::From;
use desk::told::By;
use sim::beat::Asked;
use world::worlds::Which;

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
    // (Run at it, turned to its middle every beat, till he stops.)
    let mut nearest = f64::INFINITY;
    for _ in 0..900 {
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
