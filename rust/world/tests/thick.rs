//! How thick a world's own things stand, counted where the game's lists stand them.
use std::sync::Arc;

use base::jobs::Pool;
use world::map::crew::Crew;
use world::patch::trees::What;
use world::strewn::Strewn;
use world::worlds::{Facts, Mapped, Placed, Stand, Which};

/// How many of a world's big low cacti stand a hectare of its deserts, counted as the game lists them (world 66: a barrel, a cholla, pads, globes):
/// some tens, as its columns, where the plan asks some 10 cacti a hectare and 44 to 156 in a stand (biomes-plan/08, flora/08). Measured on
/// 2026-12-22 over 24 deserts each, 150 m round: world 66's 40 (6 to 69) with 25 columns, world 6's 37 (0 to 71) with 24.
#[test]
fn a_desert_s_big_low_cacti_stand_some_tens_a_hectare() {
    let pool = Pool::for_this_computer();
    let facts = Facts::new(Which::gate(66)).expect("known");
    let p = Placed::new(Arc::new(Mapped::new(Arc::new(facts), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
    let (r, reach) = (p.globe.radius, 150.0);
    let hectares = std::f64::consts::PI * reach * reach / 1e4;
    let mut stood = Vec::new();
    for [latitude, longitude] in [[-48.39553, -8.22035], [-0.62333, -48.28757], [-50.67755, 4.68224], [-40.90956, 82.42005]] {
        let mut at = world::moment::At { up: p.globe.from_map(world::other_world::way_on_planet(66, latitude, longitude)), y: 0.0, yaw: 0.0, pitch: 0.0, roll: 0.0 };
        let mut chart = world::moment::Chart::default();
        chart.follow(&mut at, r);
        let mut strewn = Strewn::new(p.mapped.map.size, What::Big);
        assert!(strewn.hold(&p, at.up, reach, 99));
        let middle = chart.flat(at.up, r);
        let near = |[x, z]: [f64; 2]| (x - middle[0]).hypot(z - middle[1]) < reach;
        let low = strewn.lying().filter(|t| t.kind >= world::numbers::trees::LOW_AT && near(t.on(&p, &chart).0)).count();
        stood.push(low as f64 / hectares);
    }
    let mean = stood.iter().sum::<f64>() / stood.len() as f64;
    println!("a hectare of world 66's deserts: {stood:.0?} big low cacti, {mean:.0} on the mean");
    assert!((10.0..100.0).contains(&mean) && stood.iter().all(|s| *s > 3.0), "{stood:?}");
}
