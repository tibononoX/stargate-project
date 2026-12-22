//! Banks, reefs and tidal flats (9b, p; the owner, 2026-12-22: "Add banks, reefs, flats"): new sea floor in warm shallow seas.
#![allow(clippy::unwrap_used)]
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use base::table::Id;
use world::map::crew::Crew;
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

/// On world 3000's warm shelf off its coast at 1.5 N, 50.8 W (its sea's coldest month some 29 °C, its shelf some 5 to 25 m deep): its sea floor is
/// raised in banks and reefs and levelled in flats, never lowered, and only under its sea or as low as a tidal flat lies (1.5 m over it at most).
/// Measured on 2026-12-22, 289 points 4 km apart: 131 raised, up to 14.8 m (a shelf 15.3 m deep to 1.3 m), none lowered.
#[test]
fn warm_shallow_seas_have_banks_reefs_and_flats() {
    let pool = Pool::for_this_computer();
    let all = grounds([1.497, -50.776], 4000.0, &pool);
    let (mut raised, mut most) = (0, 0.0_f64);
    for (now, then) in &all {
        assert!(now.bed >= then.bed - 0.05, "lowered: {:.1} m from {:.1}", now.bed, then.bed);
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
