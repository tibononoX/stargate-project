//! A square is the same whichever were made before it (`world/src/tiles/streams.rs`): its rivers' pieces are what its own lists would tell, whoever told them.
#![allow(clippy::unwrap_used)]
#[path = "common/frame.rs"]
#[allow(dead_code)]
mod frame;

use base::jobs::Pool;
use world::map::crew::Crew;
use world::map::ways::way_face;
use world::tiles::{Planes, TILE, TileKey, TileNumbers, level_size};
use world::worlds::{Mapped, Which};

/// The same map, nothing of its squares kept.
fn bare(m: &Mapped, pool: &Pool) -> Planes {
    Planes::new(&m.map, &m.plan, Crew(Some(pool)))
}
#[test]
fn a_square_is_the_same_whichever_were_made_before_it() {
    let pool = Pool::for_this_computer();
    let p = frame::world(Which::gate(3000), &pool).0;
    let (m, gate) = (p.mapped.clone(), way_face(p.globe.to_map([0.0, 1.0, 0.0])));
    let square = |planes: &Planes, key: TileKey| {
        let mut out = TileNumbers::default();
        world::tiles::make(&m.plan, &m.map, planes, key, &mut world::tiles::Lists::default(), &mut out, true);
        [out.land, out.water, out.lies, out.runs].map(|v| v.into_iter().map(f32::to_bits).collect::<Vec<u32>>())
    };
    let runs = |s: &[Vec<u32>; 4]| s[3].iter().filter(|v| **v != 0).count();
    let shared = bare(&m, &pool);
    let mut many = 0;
    for level in 2..=4 {
        let side = level_size(level) / TILE;
        // (By its gate, and at a face's edge, where they reach over it: the first there with a river.)
        let at = |v: f64| ((v * f64::from(side)) as u32).min(side - 1);
        let edge = (0..6 * side).map(|k| TileKey { level, face: k / side, i: side - 1, j: k % side }).find(|k| runs(&square(&shared, *k)) > 0);
        for key in [TileKey { level, face: gate.0 as u32, i: at(gate.1), j: at(gate.2) }, edge.unwrap()] {
            let shared = bare(&m, &pool);
            for [a, b] in [[-1, 0], [0, -1], [1, 0], [0, 1]] {
                let (i, j) = (key.i.checked_add_signed(a), key.j.checked_add_signed(b));
                if let (Some(i), Some(j)) = (i.filter(|i| *i < side), j.filter(|j| *j < side)) {
                    square(&shared, TileKey { i, j, ..key });
                }
            }
            let kept = shared.streams.held();
            let one = square(&shared, key);
            println!("{key:?}: {} numbers of its streams, {} KB kept by those beside it", runs(&one), kept / 1024);
            assert!(kept > 0 && runs(&one) > 0, "{key:?}: no streams to compare");
            assert!(one == square(&bare(&m, &pool), key), "{key:?} is another once those beside it were made");
            many += 1;
        }
    }
    assert_eq!(many, 6);
}
