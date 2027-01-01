//! The small lakes no district has (rust-plan/24, RW7; `world/src/tiles/lakes/kinds.rs`): one in a caldera's bowl, a tarn where a stream begins in once icy mountains, one held up in such a valley.
//! Each found by the game's own placing on worlds of its gates, its water over no dry land beside it, whichever square tells it.
#![allow(clippy::unwrap_used)]
#[path = "common/frame.rs"]
#[allow(dead_code)]
mod frame;

use std::collections::BTreeMap;

use base::jobs::Pool;
use world::map::ways::{V3, aside, cell_of, face_way, unit, way_face};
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
        let stand: Vec<_> = lists.small_lakes().collect();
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
                sum[2] +=
                    usize::from((0..4).any(|n| a.water[4 * CELLS * n + one + 2] != b.water[4 * CELLS * n + two + 2]) || a.land[one] != b.land[two] || a.water[one] != b.water[two]);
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
/// Whether the square a lake's middle lies in tells it too, and whether it has water there: one was told by the square beside alone, a stream ran through where it should have lain (2026-12-29).
fn in_its_middle(m: &world::worlds::Mapped, level: u32, (d, r, high): (V3, f64, f64)) -> (bool, bool) {
    let across = f64::from(world::tiles::level_size(level));
    let (face, s, t) = way_face(d);
    let (x, y) = ((s * across) as u32, (t * across) as u32);
    let key = TileKey { level, face: face as u32, i: x / TILE, j: y / TILE };
    let (mut lists, mut a) = (Lists::default(), TileNumbers::default());
    make(&m.plan, &m.map, &m.planes, key, &mut lists, &mut a, true);
    let stands = lists.small_lakes().any(|l| l.1 == d && l.3 == high);
    let at = |dx: i32, dy: i32| 4 * (((y % TILE) as i32 + 1 + dy).clamp(0, SIDE as i32 - 1) as usize * SIDE + ((x % TILE) as i32 + 1 + dx).clamp(0, SIDE as i32 - 1) as usize);
    let wet = a.water[at(0, 0)] > a.land[at(0, 0)] && (f64::from(a.water[at(0, 0)]) - high).abs() < 1.0;
    if !(stands && wet) {
        println!("  {r:.0} m at {high:.0}, {key:?}: stands {stands}, wet {wet}; its land and its water round its middle:");
        for dy in -4..=4 {
            let row = |of: &[f32]| (-4..=4).map(|dx| format!("{:.0}", of[at(dx, dy)])).collect::<Vec<_>>().join(" ");
            println!("    {}   |   {}", row(&a.land), row(&a.water));
        }
        lists.small_lakes().for_each(|l| println!("    there: {l:.4?}"));
    }
    (stands, wet)
}
/// Where one stands to be at a place of the map: it is read aside of there.
fn stood(at: V3, radius_km: f64) -> V3 {
    (0..12).fold(at, |d, _| {
        let to = aside(d, radius_km);
        unit(core::array::from_fn(|k| d[k] + at[k] - to[k]))
    })
}
#[test]
fn mountains_and_calderas_hold_lakes_of_their_own() {
    let pool = Pool::for_this_computer();
    let mut all = BTreeMap::<LakeKind, usize>::new();
    for seed in [3000, 4, 7, 2500, 8] {
        let p = frame::world(Which::gate(seed), &pool).0;
        let m = &p.mapped;
        let (size, level) = (m.map.size, finest(m.map.radius_km));
        let at = |k: usize| (k as f64 + 0.5) / size as f64;
        let icy: Vec<usize> = (0..6 * size * size).filter(|c| m.plan.shapes.tarns[*c] > 0.15).collect();
        let mountains = icy.iter().step_by((icy.len() / MOUNTAINS).max(1)).map(|c| face_way(c / size / size, at(c % size), at(c / size % size)));
        let wet = |at: V3| m.map.cells[4 * cell_of(at, size)] > 0.0 && m.map.cells[4 * cell_of(at, size) + 2] > 0.45;
        let bowls = m.plan.volcanoes.iter().chain(&m.plan.craters).map(|v| (v.at, v.crater)).chain(m.map.fires.iter().map(|v| (v.at, v.crater)));
        let bowls: Vec<_> = bowls.filter(|v| (0.7..12.0).contains(&(v.1 * m.map.radius_km)) && wet(v.0)).map(|v| v.0).collect();
        let calderas = bowls.iter().copied().step_by((bowls.len() / 40).max(1));
        let mut keys = Vec::new();
        // (Each place alone: of many together it tells all the squares between them.)
        mountains.chain(calderas).for_each(|d| held::under_at(level, std::iter::once(d), &mut keys));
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
            // (One its old ice left lies where a glacier began or ended, not where none came.)
            if matches!(kind, LakeKind::Dammed | LakeKind::Tarn) {
                let off = lakes.iter().filter(|(d, _, level)| {
                    let [line, low] = m.plan.valleys.ice[cell_of(*d, size)].map(f64::from);
                    *level < low - 70.0 || (*kind == LakeKind::Dammed && *level > low + 660.0) || (*kind == LakeKind::Tarn && *level < line - 710.0)
                });
                assert_eq!(off.count(), 0, "world {seed}: {kind:?} where no glacier ended or began");
            }
            for (d, r, level) in lakes.iter().take(6) {
                let c = cell_of(*d, size);
                println!("  {kind:?} at {:.5?}, {r:.0} m, its water at {level:.0} m; its year {:.0} °C", deg(stood(*d, m.map.radius_km)), m.map.cells[4 * c + 1]);
            }
        }
        // (An island may stand in the middle of the ice's, a cone in a bowl's.)
        let (mut told_not, mut dry) = (0, 0);
        for (kind, lakes) in &parts.iter().flat_map(|p| p.0.iter()).fold(BTreeMap::<LakeKind, Lakes>::new(), |mut all, (k, l)| {
            all.entry(*k).or_default().extend(l);
            all
        }) {
            for l in lakes.iter().step_by((lakes.len() / 24).max(1)) {
                let (stands, wet) = in_its_middle(m, level, *l);
                told_not += usize::from(!stands);
                dry += usize::from(!wet && matches!(kind, LakeKind::Dammed | LakeKind::Tarn));
            }
        }
        println!("  {told_not} not told by the square their middle is in, {dry} dry there");
        assert!(told_not == 0 && dry == 0, "world {seed}: {told_not} not told in their middle, {dry} dry there");
        assert!(met == 0 && 200 * wrong <= water.max(200), "world {seed}: {met} told otherwise, {wrong} of {water} over what is beside them");
    }
    println!("{all:?}");
    assert!([LakeKind::Bowl, LakeKind::Dammed, LakeKind::Tarn].iter().all(|k| all.get(k).is_some_and(|n| *n > 4)), "{all:?}");
}
