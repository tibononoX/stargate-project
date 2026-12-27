//! The small lakes no district has (rust-plan/24, RW7; `world/src/tiles/lakes/kinds.rs`): one in a caldera's bowl, a tarn where a stream begins in once icy mountains, one held up in such a valley.
//! Each found by the game's own placing on worlds of its gates, its water over no dry land beside it, whichever square tells it.
#![allow(clippy::unwrap_used)]
#[path = "common/frame.rs"]
#[allow(dead_code)]
mod frame;

use std::collections::BTreeMap;

use base::jobs::Pool;
use world::map::ways::{V3, face_way};
use world::other_world::lat_lon_on_planet;
use world::patch::held;
use world::tiles::{CELLS, LakeKind, Lists, SIDE, TILE, TileKey, TileNumbers, finest, make};
use world::worlds::Which;

/// How many squares of a world's once icy mountains are read.
const MOUNTAINS: usize = 60;
type Lakes = Vec<(V3, f64, f64)>;

/// A square's lakes of each kind, its cells of water, those of them over what is beside them by over a metre, the worst.
fn told(m: &world::worlds::Mapped, keys: &[TileKey]) -> (BTreeMap<LakeKind, Lakes>, [usize; 3], (f32, V3)) {
    let (mut lists, mut a, mut b) = (Lists::default(), TileNumbers::default(), TileNumbers::default());
    let (mut found, mut sum, mut worst) = (BTreeMap::<LakeKind, Lakes>::new(), [0; 3], (0.0f32, [0.0; 3]));
    let at = |x: usize, y: usize| 4 * (y * SIDE + x);
    for key in keys {
        make(&m.plan, &m.map, &m.planes, *key, &mut lists, &mut a, true);
        let stand: Vec<_> = lists.small_lakes().filter(|l| l.0 < LakeKind::Ice).collect();
        if stand.is_empty() {
            continue;
        }
        for (kind, d, r, level) in stand {
            let all = found.entry(kind).or_default();
            if !all.iter().any(|l| l.0 == d) {
                all.push((d, r, level));
            }
        }
        // (The square beside it tells the two columns they share the same.)
        if key.i % (world::tiles::level_size(key.level) / TILE) + 1 < world::tiles::level_size(key.level) / TILE {
            make(&m.plan, &m.map, &m.planes, TileKey { i: key.i + 1, ..*key }, &mut lists, &mut b, true);
            for (x, y) in (0..SIDE).flat_map(|y| [(0, y), (1, y)]) {
                let (one, two) = (at(x + TILE as usize, y), at(x, y));
                sum[2] += usize::from((0..4).any(|n| a.water[4 * CELLS * n + one + 2] != b.water[4 * CELLS * n + two + 2]) || a.land[one] != b.land[two] || a.water[one] != b.water[two]);
            }
        }
        let wet = |c: usize| a.water[c] > a.land[c] && a.water[c] > 0.5;
        let across = f64::from(world::tiles::level_size(key.level));
        for (x, y) in (1..TILE as usize).flat_map(|y| (1..TILE as usize).map(move |x| (x, y))) {
            let c = at(x, y);
            sum[0] += usize::from(wet(c));
            for (c, d) in [at(x + 1, y), at(x, y + 1)].into_iter().flat_map(|d| [(c, d), (d, c)]).filter(|p| wet(p.0)) {
                let over = a.water[c] - if wet(d) { a.water[d] } else { a.land[d] };
                sum[1] += usize::from(over > 1.0);
                if over > worst.0 {
                    worst = (over, face_way(key.face as usize, (f64::from(key.i * TILE) + x as f64 - 0.5) / across, (f64::from(key.j * TILE) + y as f64 - 0.5) / across));
                }
            }
        }
    }
    (found, sum, worst)
}
#[test]
fn mountains_and_calderas_hold_lakes_of_their_own() {
    let pool = Pool::for_this_computer();
    let mut all = BTreeMap::<LakeKind, usize>::new();
    for seed in [3000, 4, 14, 201] {
        let p = frame::world(Which::gate(seed), &pool).0;
        let m = &p.mapped;
        let (size, level) = (m.map.size, finest(m.map.radius_km));
        let at = |k: usize| (k as f64 + 0.5) / size as f64;
        let icy: Vec<usize> = (0..6 * size * size).filter(|c| m.plan.shapes.tarns[*c] > 0.15).collect();
        let mountains = icy.iter().step_by((icy.len() / MOUNTAINS).max(1)).map(|c| face_way(c / size / size, at(c % size), at(c / size % size)));
        let calderas = m.map.fires.iter().filter(|f| f.crater * m.map.radius_km > 1.0).map(|f| f.at).take(40);
        let mut keys = Vec::new();
        held::under(level, mountains.chain(calderas), &mut keys);
        keys.sort_unstable_by_key(|k| (k.face, k.j, k.i));
        keys.dedup();
        let parts: Vec<_> = std::thread::scope(|s| {
            let each: Vec<_> = keys.chunks(keys.len().div_ceil(6).max(1)).map(|k| s.spawn(move || told(m, k))).collect();
            each.into_iter().map(|t| t.join().unwrap()).collect()
        });
        let [water, wrong, met]: [usize; 3] = core::array::from_fn(|n| parts.iter().map(|p| p.1[n]).sum());
        let worst = parts.iter().map(|p| p.2).max_by(|a, b| a.0.total_cmp(&b.0)).unwrap_or_default();
        let deg = |d: V3| lat_lon_on_planet(seed, d).map(f64::to_degrees);
        println!(
            "world {seed}: {} cells of icy mountains, {} squares; {water} cells of water, {wrong} over what is beside them, {:.1} m at most at {:.5?}; {met} told otherwise by the square beside",
            icy.len(),
            keys.len(),
            worst.0,
            deg(worst.1)
        );
        for (kind, lakes) in parts.iter().flat_map(|p| p.0.iter()) {
            *all.entry(*kind).or_default() += lakes.len();
            lakes.iter().take(4).for_each(|(d, r, level)| println!("  {kind:?} at {:.5?}, {r:.0} m, its water at {level:.0} m", deg(*d)));
        }
        assert!(met == 0 && 200 * wrong <= water.max(200), "world {seed}: {met} told otherwise, {wrong} of {water} over what is beside them");
    }
    println!("{all:?}");
    assert!([LakeKind::Bowl, LakeKind::Dammed, LakeKind::Tarn].iter().all(|k| all.get(k).is_some_and(|n| *n > 4)), "{all:?}");
}
