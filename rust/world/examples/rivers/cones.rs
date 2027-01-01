//! How far under its land a world's rivers run by its volcanoes (docs/rust-plan/24, ticket 214): a valley no wider than 2 km has walls there where that is much.
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use world::map::ways::{V3, cross, face_way, laid, unit};
use world::patch::held;
use world::tiles::{CELLS, SIDE, TILE, finest, level_size};
use world::worlds::Placed;

/// How near a river its land is asked, m; how far under it counts, m.
const NEAR: f32 = 600.0;
const DEEP: [f32; 4] = [400.0, 700.0, 1500.0, 3000.0];
const UNDER: f32 = 60.0;
/// How much of a river it has to be there, of 127.
const WHOLE: f32 = 20.0;

/// So many of a world's volcanoes looked at.
pub struct Looked {
    pub stand: usize,
    pub some: usize,
    pub land: usize,
    /// Cells by a river; of these those whose land stands so far over it (`DEEP`).
    pub by: usize,
    pub deep: [usize; 4],
    /// Those whose land lies so far under it (`UNDER`): it stands on a wall.
    pub under: usize,
    /// The worst of each: how far, where, the river's number, how high it is.
    pub worst: Vec<(f32, V3, i32, f64)>,
    /// The same of the furthest under.
    pub lowest: Vec<(f32, V3, i32, f64)>,
}
pub fn looked(p: &Placed, threads: usize, many: usize) -> Looked {
    let radius_km = p.mapped.map.radius_km;
    let mut all: Vec<_> = p.mapped.planes.cones.all.iter().filter(|c| c.of.high > 800.0 && c.of.wide * radius_km > 4.0).collect();
    let stand = all.len();
    all.sort_by(|a, b| b.of.high.total_cmp(&a.of.high));
    let some: Vec<_> = all.iter().step_by((all.len() / many.max(1)).max(1)).take(many).collect();
    let sum = Mutex::new(([0usize; 7], Vec::<(f32, V3, i32, f64)>::new(), Vec::new()));
    let next = AtomicUsize::new(0);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                while let Some(c) = some.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let at = c.of.at;
                    let u = unit(cross(at, if at[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }));
                    let v = cross(at, u);
                    let way = |far: f64, turn: f64| unit(core::array::from_fn(|i| at[i] + far * c.of.wide * (turn.cos() * u[i] + turn.sin() * v[i])));
                    let mut keys = Vec::new();
                    #[allow(clippy::approx_constant, reason = "a sixth of a turn: the exact one could ask other pieces, and its counts are compared from run to run")]
                    held::under(finest(radius_km), [0.2, 0.45, 0.7].into_iter().flat_map(|f| (0..6).map(move |k| (f, f64::from(k) * 1.0472))).map(|(f, t)| way(f, t)), &mut keys);
                    keys.sort_unstable_by_key(|k| (k.face, k.j, k.i));
                    keys.dedup();
                    let (mut n, mut worst) = ([0usize; 7], (0.0f32, at, 0, c.of.high));
                    let mut low = worst;
                    for key in keys {
                        let tile = p.mapped.square(key);
                        let across = f64::from(level_size(key.level));
                        for k in 0..CELLS {
                            let land = tile.land[4 * k];
                            n[0] += usize::from(land > 5.0);
                            let deep = (1..=3).filter_map(|r| {
                                let v = &tile.water[4 * (r * CELLS + k)..][..4];
                                let wide = (v[1] / 128.0).floor();
                                (v[3] as i32 & 2047 != 0 && wide > 0.0 && v[1] - 128.0 * wide > WHOLE && v[0].abs() < NEAR)
                                    .then(|| (land - ((v[2] / 64.0).floor() / 8.0 - 12000.0), v[3] as i32 & 2047))
                            });
                            let Some((deep, which)) = deep.filter(|_| land > 5.0).max_by(|a, b| a.0.total_cmp(&b.0)) else { continue };
                            n[1] += 1;
                            n[6] += usize::from(deep < -UNDER);
                            (0..4).for_each(|d| n[2 + d] += usize::from(deep > DEEP[d]));
                            if deep > worst.0 || deep < low.0 {
                                let on = |i: u32, x: usize| (f64::from(i * TILE) + x as f64 - 0.5) / across;
                                *(if deep > worst.0 { &mut worst } else { &mut low }) =
                                    (deep, face_way(key.face as usize, on(key.i, k % SIDE), on(key.j, k / SIDE)), which, c.of.high);
                            }
                        }
                    }
                    let mut sum = sum.lock().unwrap_or_else(|e| e.into_inner());
                    (0..7).for_each(|i| sum.0[i] += n[i]);
                    sum.1.push(worst);
                    sum.2.push(low);
                }
            });
        }
    });
    let (n, mut worst, mut lowest) = sum.into_inner().unwrap_or_else(|e| e.into_inner());
    worst.sort_by(|a, b| b.0.total_cmp(&a.0));
    lowest.sort_by(|a, b| a.0.total_cmp(&b.0));
    Looked { stand, some: some.len(), land: n[0], by: n[1], deep: [n[2], n[3], n[4], n[5]], under: n[6], worst, lowest }
}
pub fn told(p: &Placed, seed: u32, threads: usize, many: usize, told: impl Fn(u32, V3) -> String) {
    let l = looked(p, threads, many);
    println!(
        "world {seed}: {} of its {} volcanoes: {} cells of land, {} by a river, whose land stands over it by over {DEEP:?} m: {:?}; lies over {UNDER} m under it: {}",
        l.some, l.stand, l.land, l.by, l.deep, l.under
    );
    for (deep, at, which, high) in l.worst.iter().take(4).chain(l.lowest.iter().take(3)) {
        println!("  {deep:.0} m over river {which} at {}, on one {high:.0} m high", told(seed, laid(*at, p.mapped.map.radius_km)));
    }
}
