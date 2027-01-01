//! Real glaciers (9b, o; the owner, 2026-12-22: "Real glaciers"): the ground one stands on is their ice, its cover ice, its water under it.
#![allow(clippy::unwrap_used)]
use std::sync::Arc;
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use base::table::Id;
use world::numbers::{GLACIERS, stones};
use world::map::crew::Crew;
use world::numbers::covers::COVERS;
use world::patch::trees::What;
use world::strewn::Strewn;
use world::worlds::{Eye, Facts, Ground, Here, Mapped, Placed, Stand, Which, World, Worlds};

/// Beats, till it is so; a minute at most.
fn until(worlds: &mut Worlds, eyes: &[(Id<World>, Eye)], pool: &Pool, mut so: impl FnMut(&Worlds) -> bool) {
    let from = Instant::now();
    while !so(worlds) {
        assert!(from.elapsed() < Duration::from_secs(60), "it never came");
        worlds.beat(eyes, pool);
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// The ground over a square of land, 17 points a side so many metres apart, each with where it is, as a world of the game's has it and as the same without its glaciers (its
/// `glaciers_` none: its land otherwise the same, its mountains' ranges too).
fn grounds_of(seed: u32, landed: [f64; 2], at: [f64; 2], apart: f64, pool: &Pool) -> Vec<(Here, Here, [f64; 2])> {
    let mut worlds = Worlds::new(1, 256, pool.threads());
    let id = worlds.ask_at(Which::gate(seed), Stand::Landing(landed), Need::Ahead, pool).unwrap();
    until(&mut worlds, &[], pool, |w| w.get(id).unwrap().ready());
    let mut none = Placed::new(worlds.get(id).unwrap().placed().unwrap().mapped.clone(), Stand::Landing(landed), Crew(Some(pool)));
    none.numbers.glaciers_ = 0.0;
    let mut ground = Ground::new(96);
    let mut all = Vec::new();
    let radius = f64::from(none.numbers.R_);
    let m = none.globe.from_map(world::other_world::way_on_planet(seed, at[0], at[1]));
    for i in -8..=8 {
        for j in -8..=8 {
            let (x, z) = (f64::from(i) * apart / radius, f64::from(j) * apart / radius);
            let d = [m[0] + x, m[1], m[2] + z];
            let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
            let d = d.map(|v| v / l);
            let eye = Eye { at: none.globe.to_map(d), high: 0.0, reach: 0.4 };
            until(&mut worlds, &[(id, eye)], pool, |w| {
                let world = w.get(id).unwrap();
                ground.hold(world.placed().unwrap(), d, |k| world.squares.get(k))
            });
            let world = worlds.get(id).unwrap();
            let now = ground.here(world.placed().unwrap(), d);
            assert!(ground.hold(&none, d, |k| world.squares.get(k)));
            all.push((now, ground.here(&none, d), world::other_world::lat_lon_on_planet(seed, none.globe.to_map(d)).map(f64::to_degrees)));
        }
    }
    all
}

fn grounds(landed: [f64; 2], at: [f64; 2], apart: f64, pool: &Pool) -> Vec<(Here, Here, [f64; 2])> {
    grounds_of(3000, landed, at, apart, pool)
}

/// A glacier's ice floats where the sea over its floor is deep, and has broken off: none lies over a fjord of world 28's some 420 m deep (ticket 300: it was told there as dry ice level with the
/// sea, its edges and its open cracks seen on the water); and where a tongue thins out its ground is raised as ice or not at all (up to 1.3 m of bare ground stood between its blocks,
/// at 13 of these points; its very edge has a few).
#[test]
fn ice_ends_over_a_deep_sea_and_where_it_is_thin() {
    let pool = Pool::for_this_computer();
    let sea = grounds_of(28, [-51.595_842, 124.526_905], [-51.645_842, 124.476_905], 90.0, &pool);
    let over = sea.iter().filter(|(a, b, _)| b.water > 200.0 && (a.cover == COVERS[0] || a.water < 200.0)).count();
    let thin = grounds_of(28, [-51.8432, 124.5427], [-51.8932, 124.4927], 12.0, &pool);
    let raised = thin.iter().filter(|(a, b, _)| a.bed > b.bed + 0.3 && a.cover != COVERS[0]).count();
    println!("{} points of a deep sea, {over} with ice on its floor; of {} by a thin tongue, {raised} raised with no ice", sea.len(), thin.len());
    assert!(sea.iter().filter(|(_, b, _)| b.water > 200.0).count() > 200, "no deep sea there");
    assert!(over == 0 && raised < 5, "{over} points of a deep sea with a glacier on its floor, {raised} by a thin tongue raised with no ice");
}

/// On world 3000's wet range by the equator (-6.97, 47.32: its rain some 1.9 m a year), its valleys hold glaciers (55 of these 289 points, up to
/// 124 m thick):
/// where the ground stands over the same world's without them, it is ice, no water on it, and no thicker than its ice may be over its trough's floor;
/// elsewhere it is as it was or worn lower into a trough, by 80 m at most.
#[test]
fn the_ground_on_a_glacier_is_its_ice() {
    let pool = Pool::for_this_computer();
    let all = grounds([-6.9653, 47.3204], [-6.9653, 47.3204], 1000.0, &pool);
    let (mut iced, mut worn, mut thickest, mut deepest) = (0, 0, 0f64, 0f64);
    for (a, b, _) in &all {
        let over = a.bed - b.bed;
        if over > 2.0 {
            iced += 1;
            thickest = thickest.max(over);
            assert_eq!(a.cover, COVERS[0], "ground {over:.1} m over the ground without it is not ice");
            assert!(a.water <= -59.0, "water on the ice");
        } else if over < -0.01 {
            worn += 1;
            deepest = deepest.max(-over);
        }
    }
    println!("of {} points, {iced} on ice (at most {thickest:.0} m over the ground without it), {worn} worn lower (at most {deepest:.0} m)", all.len());
    assert!(iced >= 3, "no glacier there");
    assert!(thickest < GLACIERS + 80.0 && deepest <= 80.5);
}

#[test]
fn a_crack_is_told_by_the_finest_land_s_true_step() {
    let half = format!("const FINEST_: f32 = {}.0;", 2u64 << world::pieces::nodes::LEAF);
    assert!(include_str!("../rules/iceOpens.wgsl").contains(&half), "the finest land has changed its depth: {half}");
}

/// A crack open in a glacier's ice (docs/rust-plan/20, part 15, I7): over 40 m of world 3000's, some 8 m deep at least between its lips, ice from its top to its
/// floor, never cut into the ground the ice lies on.
#[test]
fn a_crack_is_open_in_the_ice_alone() {
    let pool = Pool::for_this_computer();
    let all = grounds([-6.9153, 47.2704], [-6.947_181, 47.313_827], 2.5, &pool);
    let beds = all.iter().map(|(a, ..)| a.bed).fold([f64::INFINITY, f64::NEG_INFINITY], |m, h| [m[0].min(h), m[1].max(h)]);
    println!("from {:.1} to {:.1} m; at most {:.1} m into the ground", beds[0], beds[1], all.iter().map(|(a, b, _)| b.bed - a.bed).fold(0.0, f64::max));
    assert!(beds[1] - beds[0] > 8.0, "no crack there");
    for (a, b, at) in &all {
        assert_eq!(a.cover, COVERS[0], "no ice at {at:?}");
        assert!(a.water <= -59.0 && a.bed > b.bed - 0.5, "at {at:?}: {:.1} m, the ground under its ice {:.1} m", a.bed, b.bed);
    }
}

/// Where to stand to look at a tongue's bare ice: the barest points of one, far from its sides (`--ignored --nocapture`; `ICE_AT` a place, latitude then longitude).
#[test]
#[ignore = "a look for a spot"]
fn where_the_ice_is_bare() {
    let pool = Pool::for_this_computer();
    let at: Vec<f64> = std::env::var("ICE_AT").unwrap_or("1.334,48.831".into()).split(',').filter_map(|n| n.parse().ok()).collect();
    // (Landed some way off: none stands within 500 m of where one lands, and it is thinner within 1,500.)
    let mut all = grounds([1.3, 48.8], [at[0], at[1]], 90.0, &pool);
    // (Its ice's water is told 60 m under it at its snow line, 64 at its snout; how far across it, from side to side, as its salt: world/rules/glaciers.wgsl.)
    all.retain(|(a, ..)| a.cover == COVERS[0] && a.water < -60.1);
    all.sort_by(|a, b| a.0.salt.abs().total_cmp(&b.0.salt.abs()));
    // (And six of its edges, to look along them.)
    let edge = all.iter().rev().filter(|(a, ..)| a.salt.abs() < 0.97).take(6);
    for (a, b, at) in all.iter().take(16).chain(edge) {
        println!("{:.4},{:.4}: bare {:.2}, across {:.2}, slope {:.2}; without it, its water {:.1} m", at[0], at[1], 0.25 * (-60.0 - a.water), a.salt, a.slope, b.water);
    }
    assert!(!all.is_empty(), "no bare ice round there");
}

/// Where cracks are, to look at one or to stand a test by (landed where this one lands: they lie by the gate's place): the most steep steps met along lines on ice, over the glaciers round `ICE_AT` (`--ignored --nocapture`).
#[test]
#[ignore = "a look for a spot"]
fn where_cracks_are() {
    let pool = Pool::for_this_computer();
    let at: Vec<f64> = std::env::var("ICE_AT").unwrap_or("-6.9653,47.3204".into()).split(',').filter_map(|n| n.parse().ok()).collect();
    let landed = [at[0] + 0.05, at[1] - 0.05];
    let iced: Vec<[f64; 2]> = grounds(landed, [at[0], at[1]], 400.0, &pool).into_iter().filter(|(a, b, _)| a.cover == COVERS[0] && a.bed > b.bed + 2.0).map(|g| g.2).collect();
    println!("{} of 289 points on ice", iced.len());
    let mut worlds = Worlds::new(1, 256, pool.threads());
    let id = worlds.ask_at(Which::gate(3000), Stand::Landing(landed), Need::Ahead, &pool).unwrap();
    until(&mut worlds, &[], &pool, |w| w.get(id).unwrap().ready());
    let mut ground = Ground::new(96);
    let mut found: Vec<(usize, f64, [f64; 2])> = Vec::new();
    for on in iced {
        // (A line of 320 m each way through it, looked at every metre: a crack is a fall of some metres in one or two of them.)
        for turned in [false, true] {
            let mut was: Vec<f64> = Vec::new();
            let (mut walls, mut fall, mut first) = (0, 0f64, None);
            for k in -160..160 {
                let (d, map) = {
                    let p = worlds.get(id).unwrap().placed().unwrap();
                    let (m, r) = (p.globe.from_map(world::other_world::way_on_planet(3000, on[0], on[1])), f64::from(p.numbers.R_));
                    let (x, z) = if turned { (0.0, f64::from(k)) } else { (f64::from(k), 0.0) };
                    let d = [m[0] + x / r, m[1], m[2] + z / r];
                    let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
                    let d = d.map(|v| v / l);
                    (d, p.globe.to_map(d))
                };
                until(&mut worlds, &[(id, Eye { at: map, high: 0.0, reach: 0.4 })], &pool, |w| {
                    let world = w.get(id).unwrap();
                    ground.hold(world.placed().unwrap(), d, |k| world.squares.get(k))
                });
                let bed = ground.bed(worlds.get(id).unwrap().placed().unwrap(), d);
                if let Some(before) = was.len().checked_sub(2).map(|k| was[k]) {
                    if (bed - before).abs() > 5.0 {
                        walls += 1;
                        fall = fall.max((bed - before).abs());
                        first.get_or_insert(world::other_world::lat_lon_on_planet(3000, map).map(f64::to_degrees));
                    }
                }
                was.push(bed);
            }
            if let Some(first) = first {
                found.push((walls, fall, first));
            }
        }
    }
    found.sort_by(|a, b| b.0.cmp(&a.0));
    for (walls, fall, [lat, lon]) in found.iter().take(12) {
        println!("{lat:.6},{lon:.6}: {walls} steep steps along its line, {fall:.1} m at the most");
    }
    assert!(!found.is_empty(), "no crack round there");
}

/// No crack is shut by a sheer wall, across it or at its ends: one who fell in walks out (found by reading, 2026-12-25: where fewer cracks may be, and along the sides
/// of their lattice's cells, one stopped at once, up to 32 m deep). Over 160 m of a glacier with several, by lines both ways: wherever the ground falls fast it still
/// falls by degrees, looked at every centimetre.
#[test]
fn no_crack_is_shut_by_a_sheer_wall() {
    let pool = Pool::for_this_computer();
    let mut worlds = Worlds::new(1, 256, pool.threads());
    let id = worlds.ask_at(Which::gate(3000), Stand::Landing([-6.9153, 47.2704]), Need::Ahead, &pool).unwrap();
    until(&mut worlds, &[], &pool, |w| w.get(id).unwrap().ready());
    let globe = |w: &Worlds| { let p = w.get(id).unwrap().placed().unwrap(); (f64::from(p.numbers.R_), p.globe.from_map(world::other_world::way_on_planet(3000, -6.947_181, 47.313_827))) };
    let (radius, m) = globe(&worlds);
    let mut ground = Ground::new(96);
    let mut bed = |x: f64, z: f64| {
        let d = [m[0] + x / radius, m[1], m[2] + z / radius];
        let l = (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        let d = d.map(|v| v / l);
        let eye = Eye { at: worlds.get(id).unwrap().placed().unwrap().globe.to_map(d), high: 0.0, reach: 0.4 };
        until(&mut worlds, &[(id, eye)], &pool, |w| {
            let world = w.get(id).unwrap();
            ground.hold(world.placed().unwrap(), d, |k| world.squares.get(k))
        });
        ground.bed(worlds.get(id).unwrap().placed().unwrap(), d)
    };
    let (mut walls, mut sheer) = (0, 0f64);
    for line in -20..=20 {
        for turned in [false, true] {
            let mut high = |s: f64| { let across = 4.0 * f64::from(line); if turned { bed(across, s) } else { bed(s, across) } };
            let mut was = high(-80.0);
            for i in 1..=800 {
                let s = -80.0 + 0.2 * f64::from(i);
                let now = high(s);
                if (now - was).abs() > 2.0 {
                    walls += 1;
                    let mut last = was;
                    for k in 1..=20 {
                        let h = high(s - 0.2 + 0.01 * f64::from(k));
                        sheer = sheer.max((h - last).abs());
                        last = h;
                    }
                }
                was = now;
            }
        }
    }
    println!("{walls} walls met, at the most {sheer:.2} m of fall in a centimetre");
    assert!(walls > 20, "no crack there");
    assert!(sheer < 1.2, "a sheer wall: {sheer:.1} m of fall in a centimetre");
}

/// Ice stands only where it lasts, in icy land (the owner, 2026-12-25: "ice towers etc should only be in icy biomes, places constantly iced, and not on frozen rivers"): none on a
/// tongue that has run down into a green valley, where five stood that day; some on the ice of a cold land.
#[test]
fn ice_stands_only_in_icy_land() {
    let pool = Pool::for_this_computer();
    let p = Placed::new(Arc::new(Mapped::new(Arc::new(Facts::new(Which::gate(3000)).unwrap()), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
    let kinds = p.mapped.stones();
    let mut strewn = Strewn::new(What::Big);
    let mut stood = |lat: f64, lon: f64| {
        strewn.hold(&p, p.globe.from_map(world::other_world::way_on_planet(3000, lat, lon)), 120.0, 99);
        strewn.lying().filter(|t| stones::which(&p.numbers, t.kind).is_some_and(|k| ["tower", "blade", "block"].contains(&kinds[k].way.name()))).count()
    };
    let (green, icy) = (stood(1.318_675, 48.798_849), stood(69.781_95, 50.937_044));
    println!("{green} over a green valley, {icy} on a cold land's ice");
    assert!(green == 0 && icy > 5, "{green} over a green valley, {icy} on a cold land's ice");
}
