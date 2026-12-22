//! Real glaciers (9b, o; the owner, 2026-12-22: "Real glaciers"): the ground one stands on is their ice, its cover ice, its water under it.
#![allow(clippy::unwrap_used)]
use std::time::{Duration, Instant};

use base::jobs::{Need, Pool};
use base::table::Id;
use world::numbers::GLACIERS;
use world::map::crew::Crew;
use world::numbers::covers::COVERS;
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

/// The ground over a square of land 16 km a side, a point every km, as a world of the game's has it and as the same without its glaciers (its
/// `glaciers_` none: its land otherwise the same, its mountains' ranges too).
fn grounds(at: [f64; 2], pool: &Pool) -> Vec<(Here, Here)> {
    let mut worlds = Worlds::new(1, 256, pool.threads());
    let id = worlds.ask_at(Which::gate(3000), Stand::Landing(at), Need::Ahead, pool).unwrap();
    until(&mut worlds, &[], pool, |w| w.get(id).unwrap().ready());
    let mut none = Placed::new(worlds.get(id).unwrap().placed().unwrap().mapped.clone(), Stand::Landing(at), Crew(Some(pool)));
    none.numbers.glaciers_ = 0.0;
    let mut ground = Ground::new(96);
    let mut all = Vec::new();
    let radius = f64::from(none.numbers.R_);
    for i in -8..=8 {
        for j in -8..=8 {
            let (x, z) = (f64::from(i) * 1000.0 / radius, f64::from(j) * 1000.0 / radius);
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
            all.push((now, ground.here(&none, d)));
        }
    }
    all
}

/// On world 3000's wet range by the equator (-7.96, 47.69: its rain some 1.9 m a year), its valleys hold glaciers (8 of these 289 points, up to
/// 184 m thick, a tongue some 2.5 km long at 47.629 east coming down to its lake):
/// where the ground stands over the same world's without them, it is ice, no water on it, and no thicker than its ice may be over its trough's floor;
/// elsewhere it is as it was or worn lower into a trough, by 80 m at most.
#[test]
fn the_ground_on_a_glacier_is_its_ice() {
    let pool = Pool::for_this_computer();
    let all = grounds([-7.96, 47.69], &pool);
    let (mut iced, mut worn, mut thickest, mut deepest) = (0, 0, 0f64, 0f64);
    for (a, b) in &all {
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
