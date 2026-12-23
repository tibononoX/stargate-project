//! Where a world's mountains stand (`map/belts.rs`, `map/edges.rs`; docs/rust-plan/18): no two of its belts alike, and the map's land the squares' own.
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use base::jobs::Pool;
use base::num::{V3, V4};
use world::map::belts::{Edge, Pair};
use world::map::crew::Crew;
use world::map::plates::Finer;
use world::map::ways::{angle, map_at, unit};
use world::tile::one;
use world::tiles::{Lists, TileKey, set_up};
use world::worlds::{Facts, Mapped, Which};

fn mapped(seed: u32) -> Mapped {
    Mapped::new(Arc::new(Facts::new(Which::gate(seed)).unwrap()), Crew(Some(&Pool::for_this_computer())))
}

/// No two of a world's belts as wide and as high as each other, to a tenth; a young and a worn one, a wide plateau, a narrow one.
#[test]
fn no_two_belts_of_a_world_are_alike() {
    for (seed, least) in [(3000, 10), (12, 15), (14, 15), (1, 8), (9, 2)] {
        let belts = mapped(seed).plan.ground.belts;
        println!("world {seed}: {} belts, {} draws more", belts.met.len(), belts.draws.iter().max().unwrap());
        assert!(belts.met.len() >= least, "world {seed}: {} belts", belts.met.len());
        assert_eq!(belts.wanting(), 0, "world {seed}");
    }
}

/// How far a place is from the edge of two plates, however near their middles are: what it is on the globe, to a hundredth near it; and how far along it.
#[test]
fn an_edge_is_as_far_as_it_is() {
    let at = |lat: f64, lon: f64| {
        let (a, o) = (lat.to_radians(), lon.to_radians());
        [a.cos() * o.cos(), a.sin(), a.cos() * o.sin()]
    };
    for apart in [8.0, 30.0, 60.0] {
        let (a, b) = (at(0.0, apart), at(0.0, -apart));
        for (lat, lon) in [(0.0, 2.0), (12.0, 3.0), (-30.0, 1.0)] {
            let w = at(lat, lon);
            let e = Edge::of([a, b], w, angle(w, b) - angle(w, a), 6371.0);
            let real = 6371.0 * (lat.to_radians().cos() * lon.to_radians().sin()).asin();
            println!("middles {apart} degrees off, at {lat} {lon}: {:.0} km off, {real:.0} km; {:.0} km along", e.off, e.along);
            assert!((e.off - real).abs() < 0.03 * real, "{} km for {real}", e.off);
            assert!((e.along.abs() - 6371.0 * lat.abs().to_radians()).abs() < 30.0, "{} km along at {lat}", e.along);
        }
    }
    // Three plates' parts are one together, and the second and the third may change places with no step.
    let parts = |off: [f64; 3]| Pair::three([0, 1, 2], off, 6371.0).map(|p| p.part);
    let (x, y) = (parts([0.1, 0.2, 0.2 + 1e-9]), parts([0.1, 0.2, 0.2 - 1e-9]));
    assert!((x.iter().sum::<f64>() - 1.0).abs() < 1e-12 && x.iter().zip(y).all(|(a, b)| (a - b).abs() < 1e-6), "{x:?} {y:?}");
    assert!((x[0] - x[1]).abs() < 1e-6, "{x:?}");
}

/// The squares' rule (`rules/tilePlates.wgsl`, `tileBelts.wgsl`) and the map's (`Ground::shape`) make the same land, to a few metres, at the same sizes of
/// noise: a square goes on from its map, only finer.
#[test]
fn the_map_s_land_is_the_squares_own() {
    for seed in [3000, 12, 14] {
        let m = mapped(seed);
        let (ground, shelves) = (&m.plan.ground, &m.plan.shelves);
        let mut lists = Lists::default();
        let mut t = set_up(&m.plan, &m.map, &m.planes, TileKey { level: 1, face: 0, i: 0, j: 0 }, &mut lists);
        t.finer.iter_mut().for_each(|f| f.x = 0);
        let mut rule = one::State::new(&t, &m.planes.cells, &lists.texels, &m.plan.summers);
        let (many, mut off, mut most) = (6000, [0; 2], [0.0f64; 2]);
        for k in 0..many {
            let (y, a) = (1.0 - (2.0 * f64::from(k) + 1.0) / f64::from(many), f64::from(k) * 2.399_963_229_728_653);
            let d = unit([(1.0 - y * y).sqrt() * a.cos(), y, (1.0 - y * y).sqrt() * a.sin()]);
            let deep = f64::from(map_at(shelves, m.map.size, d)[3]);
            let map = ground.shape(d, Some(&ground.round(ground.swerved(d, 0))), deep, &Finer::default());
            let at = V3::new(d[0] as f32, d[1] as f32, d[2] as f32);
            let mut n = [0.5f32; 9];
            for (q, (k, octaves, salt)) in [(2.2, 3, 41), (2.2, 3, 42), (2.2, 3, 43), (2.4, 5, 51), (4.0, 3, 52), (6.0, 2, 53), (12.0, 2, 55)].into_iter().enumerate() {
                n[q] = rule.fbm(at, k, octaves, t.own + salt, 0);
            }
            let (mut who, mut offs, mut raw, mut mount) = (V4::new(0, 0, 0, -1), V4::all(1e30f32), 0.0, 0.0);
            rule.roundOf(at, n, &mut who, &mut offs);
            rule.landAt(at, n, who, offs, deep as f32, &mut raw, &mut mount);
            for (i, apart, little) in [(0, (f64::from(raw) - map.raw).abs(), 5.0), (1, (f64::from(mount) - map.mount).abs(), 0.005)] {
                off[i] += usize::from(apart > little);
                most[i] = most[i].max(apart);
            }
        }
        println!("world {seed}: {} of {many} places over 5 m apart, {:.1} m at most; {} over 0.005 of mountains, {:.3} at most", off[0], most[0], off[1], most[1]);
        assert!(off[0] * 200 < many as usize && off[1] * 200 < many as usize, "world {seed}: {off:?} of {many}, {most:?} at most");
    }
}

/// Its old belts (its older plates' edges) are its continents' alone: they raise some of its land, none of its sea's floor, and end at its coasts.
#[test]
fn old_belts_stand_on_continents_alone() {
    for seed in [3000, 12, 14] {
        let mut m = mapped(seed);
        let many = 6000;
        let land = |m: &Mapped| -> Vec<(f64, f64)> {
            (0..many)
                .map(|k| {
                    let (y, a) = (1.0 - (2.0 * f64::from(k) + 1.0) / f64::from(many), f64::from(k) * 2.399_963_229_728_653);
                    let d = unit([(1.0 - y * y).sqrt() * a.cos(), y, (1.0 - y * y).sqrt() * a.sin()]);
                    let ground = &m.plan.ground;
                    let deep = f64::from(map_at(&m.plan.shelves, m.map.size, d)[3]);
                    let s = ground.shape(d, Some(&ground.round(ground.swerved(d, 0))), deep, &Finer::default());
                    (s.raw, s.crust)
                })
                .collect()
        };
        let with = land(&m);
        assert!((6..=16).contains(&m.plan.ground.belts.olds.len()));
        m.plan.ground.belts.olds.iter_mut().for_each(|p| p.spin = [0.0; 3]);
        let without = land(&m);
        let (mut raised, mut on) = (0, 0);
        for ((a, crust), (b, _)) in with.iter().zip(&without) {
            assert!(*crust > 0.0 || a == b, "world {seed}: {} m of an old belt on its sea's floor", a - b);
            on += usize::from(*crust > 0.5);
            raised += usize::from(a - b > 100.0);
        }
        println!("world {seed}: {raised} of {on} places of its continents raised over 100 m by its old belts");
        assert!(raised * 50 > on && raised * 2 < on, "world {seed}: {raised} of {on}");
    }
}
