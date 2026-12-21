//! A small moon's shape against today's (web/src/tuner/camera/rock.ts `rockShape`, `rockRadius` without its craters; written down from it on 2026-12-21, as
//! today's answers keep none): its axes and how far its ground is along seven ways, for five moons of three systems. Then its land as the generator makes it
//! stands where its shape has it: its map, and its squares at each of its levels.
#![allow(clippy::unwrap_used)]

use std::sync::Arc;

use base::jobs::Pool;
use world::map::crew::Crew;
use world::map::rock::RockShape;
use world::map::ways::{face_way, map_at};
use world::tiles::{Lists, SIDE, TILE, TileKey, TileNumbers, finest, level_size};
use world::worlds::{Facts, Mapped, Which};

/// The ways asked, in the moon's own (its prime meridian, east, its axis): any length.
const WAYS: [[f64; 3]; 7] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0], [-1.0, 0.0, 0.0], [0.3, -0.5, 0.8], [-0.6, 0.2, -0.7], [0.1, 0.9, -0.4]];

struct Today {
    seed: u32,
    which: &'static str,
    own: u32,
    radius: f64,
    axes: [f64; 3],
    /// How far its ground is from its middle along each of `WAYS`, m.
    base: [f64; 7],
}
#[rustfmt::skip]
const TODAY: [Today; 5] = [
    Today { seed: 3000, which: "planet-3000-1-1", own: 242_640_242, radius: 12_200.0,
        axes: [1.2119591545260826, 1.007108047929485, 0.8192867854605064],
        base: [14564.07144054833, 11677.201363613707, 9828.029222561596, 13916.164587868767, 10593.98819150735, 10687.334686184458, 11198.952648209417] },
    Today { seed: 3000, which: "planet-3000-2-1", own: 1_771_589_511, radius: 23_700.0,
        axes: [1.2243057560388255, 0.9583643683606495, 0.8522744130087171],
        base: [29671.728994403187, 22191.287830540394, 20362.58061914211, 30060.845317355783, 21636.49163168781, 23222.326132488986, 21613.995820541404] },
    Today { seed: 3000, which: "planet-3000-7-2", own: 582_557_099, radius: 125_000.0,
        axes: [1.1185248000695949, 0.9880133972393065, 0.9048811653137366],
        base: [138457.13747301698, 121351.60267776494, 111252.87643940894, 137212.9199231028, 115372.45087331408, 120128.14017705417, 120166.05387150087] },
    Today { seed: 107, which: "planet-107-3-moon-3", own: 1_220_201_774, radius: 180_000.0,
        axes: [1.089958379073732, 0.9881576917264675, 0.9284613510382527],
        base: [192642.76014619868, 177183.16691668506, 167078.23471027758, 195777.0515644887, 171281.2463679931, 175993.0716724971, 174476.1607664218] },
    Today { seed: 66, which: "planet-66-6-2", own: 2_122_966_021, radius: 18_100.0,
        axes: [1.1883181447780817, 1.0075053104626077, 0.8352566221106656],
        base: [20659.9888045813, 17513.755207648057, 15056.774756965968, 20953.385788664862, 16062.58020641229, 16255.072241891152, 16410.12989527343] },
];

#[test]
fn a_small_moon_s_shape_is_today_s() {
    for t in &TODAY {
        let facts = Facts::new(Which::named(t.seed, t.which).unwrap()).unwrap();
        assert_eq!((facts.seed, facts.body.radius_km * 1000.0), (t.own, t.radius), "{}", t.which);
        let rock = RockShape::new(facts.seed, t.radius);
        for (ours, today) in rock.axes.iter().zip(t.axes) {
            assert!((ours - today).abs() < 1e-12, "{}: axes {:?}", t.which, rock.axes);
        }
        for (way, today) in WAYS.iter().zip(t.base) {
            let ours = rock.radius * rock.base_of(*way);
            assert!((ours - today).abs() < 1e-9 * today, "{} along {way:?}: {ours} m, today {today} m", t.which);
        }
    }
}

/// Its map and its squares, each so far from its middle as its shape has it there: its heights over its lowest place, its sphere's radius there.
#[test]
fn a_small_moon_s_land_stands_where_its_shape_has_it() {
    let pool = Pool::for_this_computer();
    let (mut lists, mut tile) = (Lists::default(), TileNumbers::default());
    for (which, levels) in [("planet-3000-1-1", 0), ("planet-3000-7-2", 2)] {
        let m = Mapped::new(Arc::new(Facts::new(Which::named(3000, which).unwrap()).unwrap()), Crew(Some(&pool)));
        let rock = m.plan.ground.rock.unwrap();
        let (sphere, want) = (m.map.radius_km * 1000.0, |d| rock.radius + rock.height(d));
        let mut worst = 0.0f64;
        for k in 0..400 {
            let z = 2.0 * (f64::from(k) + 0.5) / 400.0 - 1.0;
            let (a, s) = (f64::from(k) * 2.399_963, (1.0 - z * z).sqrt());
            let d = [s * a.cos(), s * a.sin(), z];
            worst = worst.max((sphere + f64::from(map_at(&m.map.cells, m.map.size, d)[0]) - want(d)).abs());
        }
        // (Read between its cells: on a lumpy moon of 12 km, cells of 200 m, some metres.)
        assert!(worst < 1e-3 * rock.radius, "{which}: its map {worst} m off its shape");
        assert_eq!(finest(m.map.radius_km), levels, "{which}");
        let mut apart = 0.0f64;
        for level in 1..=levels {
            let key = TileKey { level, face: 2, i: level_size(level) / TILE / 2, j: 1 };
            m.tile(key, &mut lists, &mut tile);
            for (row, col) in (0..SIDE).flat_map(|r| (0..SIDE).map(move |c| (r, c))) {
                let at = |k: u32, c: usize| (f64::from(k * TILE) + c as f64 - 0.5) / f64::from(level_size(level));
                let d = face_way(2, at(key.i, col), at(key.j, row));
                let over = f64::from(tile.land[4 * (row * SIDE + col)]) - (want(d) - sphere);
                apart = apart.max(over.abs());
            }
        }
        assert!(apart < 1.0, "{which}: its squares {apart} m off its shape");
        println!("{which}: its map {worst:.1} m off its shape at most, its squares {apart:.3} m");
    }
}
