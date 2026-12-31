//! What would grow in a world's cells, each worked out once and lent to the tiles round it (`world/src/grown.rs`).
#![allow(clippy::unwrap_used)]
use std::sync::Arc;

use base::jobs::Pool;
use world::grown::Grower;
use world::map::crew::Crew;
use world::patch::stand::{Cell, Maker, grown};
use world::patch::trees::{BORDER, TILE, Tile, What};
use world::woods::Woods;
use world::worlds::{Facts, Ground, Mapped, Placed, Stand, Which};

/// A tile's cells and its rim's as its neighbours have them are what its own rule says of them all: its own to the last bit; its rim's but for the last
/// bits, as they are counted from another middle. Whoever asks, and in whichever order, is told the same.
#[test]
fn a_rim_is_as_its_tile_would_have_it() {
    let pool = Pool::for_this_computer();
    let p = Placed::new(Arc::new(Mapped::new(Arc::new(Facts::new(Which::gate(3000)).unwrap()), Crew(Some(&pool)))), Stand::Drawn, Crew(Some(&pool)));
    let mut near = Vec::new();
    Woods::round(&p, [0.0, 1.0, 0.0], 2500.0, &mut near);
    let tiles: Vec<Tile> = near.iter().copied().step_by(near.len() / 8).collect();
    let around = |t: &Tile| {
        let mut out = Vec::new();
        assert!(Grower::default().trees(&p, *t, BORDER, &mut out));
        out
    };
    let told = Crew(Some(&pool)).few(tiles.len(), |k| around(&tiles[k]));
    let (side, rim) = ((TILE + 2 * BORDER) as usize, BORDER as usize);
    let (mut other, mut rims, mut stand) = (0, 0, 0);
    for (t, told) in tiles.iter().zip(&told) {
        assert_eq!(told, &around(t), "{t:?} asked for again");
        let (mut ground, mut keys, mut maker, mut alone) = (Ground::new(p.mapped.map.size), Vec::new(), Maker::default(), Vec::new());
        p.lattice.reads(*t, &mut keys);
        let squares: Vec<_> = keys.iter().map(|k| (*k, p.mapped.square(*k))).collect();
        assert!(ground.hold_for(&p, *t, |k| squares.iter().find(|s| s.0 == k).map(|s| &*s.1)));
        let middle = |v: i32| (f64::from(v) + 0.5) * f64::from(TILE);
        maker.give(&p.globe, Tile { what: What::Trees, ..*t }, p.high(p.globe.from_map(p.lattice.way(t.face, middle(t.i), middle(t.j)))));
        grown(&maker.frame, &maker.lattices, ground.read(&p), BORDER, &mut alone);
        assert_eq!(told.len(), alone.len());
        for (k, (a, b)) in told.iter().zip(&alone).enumerate() {
            let own = [k % side, k / side].iter().all(|v| (rim..side - rim).contains(v));
            stand += usize::from(a.w != 0);
            if own {
                assert!(a == b || a.w == 0 && b.w == 0, "{t:?}, its cell {k}: {a:?}, alone {b:?}");
                continue;
            }
            rims += 1;
            let foot = |c: &Cell| f32::from_bits(c.y);
            let same = (a.w == 0) == (b.w == 0) && (a.w == 0 || a.x == b.x && (a.z >> 7) & 511 == (b.z >> 7) & 511 && (foot(a) - foot(b)).abs() < 0.02);
            other += usize::from(!same);
        }
    }
    println!("{stand} cells where one may stand; of {rims} of the rims, {other} otherwise");
    assert!(stand > 5000 && other * 500 < rims, "{other} of {rims}");
}
