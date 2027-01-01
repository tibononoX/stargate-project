//! Banks, reefs and tidal flats (9b, p; the owner, 2026-12-22: "Add banks, reefs, flats"): new sea floor in warm shallow seas.
#![allow(clippy::unwrap_used)]
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use base::table::Id;
use world::map::crew::Crew;
use world::other_world::way_on_planet;
use world::worlds::{Eye, Ground, Here, Placed, Stand, Which, World, Worlds};

/// Beats, till it is so; a minute at most.
fn until(worlds: &mut Worlds, eyes: &[(Id<World>, Eye)], pool: &Pool, mut so: impl FnMut(&Worlds) -> bool) {
    let from = Instant::now();
    while !so(worlds) {
        assert!(from.elapsed() < Duration::from_secs(60), "it never came");
        worlds.beat(eyes, pool);
        std::thread::sleep(Duration::from_millis(1));
    }
}

/// The ground over a square 16 points a side, so far apart (m), as a world of the game's has it and as the same without its shallows (its
/// `shallows_` none: its land otherwise the same).
fn grounds(at: [f64; 2], apart: f64, pool: &Pool) -> Vec<(Here, Here)> {
    let mut worlds = Worlds::new(1, 256, pool.threads());
    let id = worlds.ask_at(Which::gate(3000), Stand::Landing(at), Need::Ahead, pool).unwrap();
    until(&mut worlds, &[], pool, |w| w.get(id).unwrap().ready());
    let mut none = Placed::new(worlds.get(id).unwrap().placed().unwrap().mapped.clone(), Stand::Landing(at), Crew(Some(pool)));
    none.numbers.shallows_ = 0.0;
    let mut ground = Ground::new(96);
    let mut all = Vec::new();
    let radius = f64::from(none.numbers.R_);
    for i in -8..=8 {
        for j in -8..=8 {
            let (x, z) = (f64::from(i) * apart / radius, f64::from(j) * apart / radius);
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
            let then = ground.here(&none, d);
            all.push((now, then));
        }
    }
    all
}

/// On world 3000's warm shelf off its coast at 1.9 S, 46.8 W (its sea's coldest month some 29 °C): its sea floor is
/// raised in banks and reefs and levelled in flats, lowered nowhere but there, and only under its sea or as low as a tidal flat lies (1.5 m over it at most).
/// Measured on 2026-12-24, 289 points 4 km apart: 152 raised, up to 53 m, none lowered.
#[test]
fn warm_shallow_seas_have_banks_reefs_and_flats() {
    let pool = Pool::for_this_computer();
    let all = grounds([-1.88767, -46.77009], 4000.0, &pool);
    let (mut raised, mut most) = (0, 0.0_f64);
    for (now, then) in &all {
        // (A tidal flat, levelled to 0.4 m under its surface, may have been higher.)
        let flat = now.water < 0.45 && then.water > -1.6;
        assert!(flat || now.bed >= then.bed - 0.05, "lowered: {:.1} m from {:.1}", now.bed, then.bed);
        if now.bed > then.bed + 0.05 {
            raised += 1;
            most = most.max(now.bed - then.bed);
            assert!(now.water > 0.2 || then.water < 1.6, "new land: {:.1} m deep from {:.1}", now.water, then.water);
            assert!(now.water > -1.6, "{:.1} m over its sea", -now.water);
        }
    }
    println!("of {} points, {raised} raised, up to {most:.1} m", all.len());
    assert!(raised >= 60, "{raised} raised");
    assert!(most > 8.0, "at most {most:.1} m");
}

/// A tidal flat's shore is a slope one walks down, no wall (ticket 104: teeth and black triangles along a bank of world 53, its land falling at once where the
/// flat ended): four lines over the shore of a flat of world 8, a coast of mangroves (the ticket's own coast is a sand beach since 2027-01-01, `shores.wgsl`, and has no flat), the nearest to a place in its water, a step each half metre.
#[test]
fn a_tidal_flat_ends_in_a_slope() {
    let pool = Pool::for_this_computer();
    let mut worlds = Worlds::new(1, 256, pool.threads());
    // (Its land round where one lands, so that it stays as it is when the world's gate is drawn elsewhere.)
    let id = worlds.ask_at(Which::gate(8), Stand::Landing([-7.01813, -23.88681]), Need::Ahead, &pool).unwrap();
    until(&mut worlds, &[], &pool, |w| w.get(id).unwrap().ready());
    let mut ground = Ground::new(96);
    let (place, radius) = {
        let p = worlds.get(id).unwrap().placed().unwrap();
        (p.globe.from_map(way_on_planet(8, -7.01813, -23.88681)), f64::from(p.numbers.R_))
    };
    let across = |a: [f64; 3], b: [f64; 3]| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let one = |v: [f64; 3]| v.map(|c| c / v.iter().map(|c| c * c).sum::<f64>().sqrt());
    let east = one(across([0.0, 1.0, 0.0], place));
    let north = across(place, east);
    let mut here_at = |d: [f64; 3]| {
        let eye = Eye { at: worlds.get(id).unwrap().placed().unwrap().globe.to_map(d), high: 0.0, reach: 0.4 };
        until(&mut worlds, &[(id, eye)], &pool, |w| {
            let world = w.get(id).unwrap();
            ground.hold(world.placed().unwrap(), d, |k| world.squares.get(k))
        });
        ground.here(worlds.get(id).unwrap().placed().unwrap(), d)
    };
    // (Its flat and its shore move with the land: looked for from there, eight ways, 20 m further each time, a place with some of both within 40 m, its water under a metre deep.)
    let far = |from: [f64; 3], (way, m): (u32, f64)| {
        let (sin, cos) = (f64::from(way) * std::f64::consts::FRAC_PI_4).sin_cos();
        one(core::array::from_fn(|i| from[i] + m / radius * (cos * east[i] + sin * north[i])))
    };
    let mut a_shore = |c: [f64; 3]| {
        let deep: Vec<f64> = (0..16).map(|k| here_at(far(c, (k % 8, 20.0 * f64::from(1 + k / 8)))).water).collect();
        (5..12).contains(&deep.iter().filter(|w| **w > 0.0).count()) && deep.iter().all(|w| *w < 1.0)
    };
    let (way, m) = (0..150).flat_map(|ring| (0..8).map(move |way| (way, 20.0 * f64::from(ring)))).find(|by| a_shore(far(place, *by))).expect("a shore within 3 km");
    let middle = far(place, (way, m));
    println!("its shore {m} m away");
    let (mut steepest, mut wet, mut dry) = (0.0_f64, 0, 0);
    for line in 0..4 {
        let (sin, cos) = (f64::from(line) * std::f64::consts::FRAC_PI_4).sin_cos();
        let mut last: Option<f64> = None;
        for k in -160..=160 {
            let off = 0.5 * f64::from(k) / radius;
            let d = one(core::array::from_fn(|i| middle[i] + off * (cos * east[i] + sin * north[i])));
            let here = here_at(d);
            (wet, dry) = (wet + usize::from(here.water > 0.0), dry + usize::from(here.water <= 0.0));
            steepest = steepest.max(last.map_or(0.0, |was| (here.bed - was).abs()));
            last = Some(here.bed);
        }
    }
    println!("{wet} places under water, {dry} over it; the most it falls in half a metre {steepest:.2} m");
    assert!(wet > 50 && dry > 50, "its shore is there: {wet} wet, {dry} dry");
    // (The creeks that drain it have banks some 1.5 m high, up to 0.54 m in half a metre.)
    assert!(steepest < 0.6, "a wall in its shore: {steepest:.2} m in half a metre");
}
