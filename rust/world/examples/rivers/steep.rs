//! Where a world's rivers run steep (docs/rust-plan/24, RW5): how much of them is as steep as each kind of bed asks, and the widest of each kind, to look at.
use std::sync::Mutex;
use std::sync::atomic::{AtomicUsize, Ordering};

use world::map::ways::{V3, cross, face_way, unit};
use world::other_world::lat_lon_on_planet;
use world::worlds::{Placed, Runs};

use crate::walk::{Walker, moved};

/// The kinds of bed by how steep they are, m a km: where each begins.
const KINDS: [(f32, &str); 6] =
    [(0.0, "pools and fords"), (15.0, "plain beds"), (30.0, "steps and pools"), (65.0, "cascades"), (150.0, "steep cascades"), (400.0, "falls")];
/// How far round a place it is looked for, each way, and how far apart, m; how near one lies to be counted there, m.
const ROUND: f64 = 9000.0;
const APART: f64 = 300.0;
const NEAR: f32 = 150.0;

struct Found {
    at: V3,
    down: f64,
    runs: Runs,
    high: f64,
}
/// Two ways along the ground at `c`: some way, and square to it.
fn ways_at(c: V3) -> [V3; 2] {
    let u = unit(cross(c, if c[1].abs() < 0.9 { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] }));
    [u, cross(c, u)]
}
fn round_at(c: V3, turn: f64, far: f64, radius: f64) -> V3 {
    let [u, v] = ways_at(c);
    moved(c, core::array::from_fn(|i| turn.cos() * u[i] + turn.sin() * v[i]), [far, 0.0], radius)
}
/// The middle of the river nearest `c`, and which way it goes down there (degrees from north, round by east).
fn middle_of(w: &mut Walker, seed: u32, c: V3) -> Option<Found> {
    let mut at = c;
    let mut runs = w.runs(at)?;
    let which = runs.which;
    let mut by = f64::from(runs.off.abs());
    while by > 0.2 && runs.off.abs() > 0.1 * runs.half {
        for k in 0..12 {
            let to = round_at(at, f64::from(k) * std::f64::consts::TAU / 12.0, by, w.radius);
            if let Some(r) = w.runs(to).filter(|r| r.which == which && r.off.abs() < runs.off.abs()) {
                (at, runs) = (to, r);
            }
        }
        by *= 0.6;
    }
    let (long, radius) = (30.0, w.radius);
    let to = (0..48)
        .map(|k| round_at(at, f64::from(k) * std::f64::consts::TAU / 48.0, long, radius))
        .filter_map(|to| w.runs(to).filter(|r| r.which == which && r.far < runs.far).map(|r| (r.off.abs(), to)))
        .min_by(|a, b| a.0.total_cmp(&b.0))?
        .1;
    let [a, b] = [at, to].map(|v| lat_lon_on_planet(seed, v));
    let down = ((b[1] - a[1]) * a[0].cos()).atan2(b[0] - a[0]).to_degrees().rem_euclid(360.0);
    let high = w.top(at) - w.top(to);
    (runs.off.abs() < runs.half).then_some(Found { at, down, runs, high })
}

pub fn told(p: &Placed, seed: u32, threads: usize, many: usize, name: fn(u32, V3) -> String) {
    let (map, size) = (&p.mapped.map, p.mapped.map.size);
    let at = |k: usize| (k as f64 + 0.5) / size as f64;
    let mut starts: Vec<V3> = (0..6 * size * size)
        .filter(|c| (20.0..4000.0).contains(&map.cells[4 * c]) && map.cells[4 * c + 3] > 0.35 && map.water[4 * c + 2] > 0.7)
        .map(|c| face_way(c / size / size, at(c % size), at(c / size % size)))
        .collect();
    starts.retain(|w| lat_lon_on_planet(seed, *w)[0].to_degrees().abs() < 40.0);
    let starts: Vec<V3> = starts.iter().step_by((starts.len() / many).max(1)).copied().collect();
    let (next, all) = (AtomicUsize::new(0), Mutex::new((vec![0usize; KINDS.len()], Vec::<(usize, Found)>::new())));
    let kind = |fall: f32| KINDS.iter().rposition(|k| 1000.0 * fall >= k.0).unwrap_or(0);
    std::thread::scope(|s| {
        for _ in 0..threads {
            s.spawn(|| {
                let mut w = Walker::of(p);
                while let Some(start) = starts.get(next.fetch_add(1, Ordering::Relaxed)) {
                    let mut counts = vec![0; KINDS.len()];
                    let mut best: Vec<Option<(f32, V3)>> = vec![None; KINDS.len()];
                    let n = (ROUND / APART) as i32;
                    let [u, _] = ways_at(*start);
                    for (i, j) in (-n..=n).flat_map(|i| (-n..=n).map(move |j| (i, j))) {
                        let c = moved(*start, u, [f64::from(i) * APART, f64::from(j) * APART], w.radius);
                        let Some(r) = w.runs(c).filter(|r| r.off.abs() - r.half < NEAR && r.half > 0.5) else { continue };
                        let k = kind(r.fall);
                        counts[k] += 1;
                        if best[k].is_none_or(|b| r.half > b.0) {
                            best[k] = Some((r.half, c));
                        }
                    }
                    let found: Vec<_> = best.into_iter().enumerate().filter_map(|(k, b)| Some((k, middle_of(&mut w, seed, b?.1)?))).collect();
                    let mut all = all.lock().unwrap_or_else(|e| e.into_inner());
                    all.0.iter_mut().zip(counts).for_each(|(a, c)| *a += c);
                    all.1.extend(found);
                }
            });
        }
    });
    let (counts, mut found) = all.into_inner().unwrap_or_default();
    let whole = counts.iter().sum::<usize>().max(1);
    found.sort_by(|a, b| b.1.runs.half.total_cmp(&a.1.runs.half));
    println!("{} mountain places, rivers by how steep they are:", starts.len());
    for (k, (from, what)) in KINDS.iter().enumerate() {
        println!("  from {from:3.0} m a km, {what}: {:.1} %", 100.0 * counts[k] as f64 / whole as f64);
        for (_, f) in found.iter().filter(|f| f.0 == k && kind(f.1.runs.fall) == k).take(6) {
            println!(
                "      {}  down it {:3.0}: half as wide {:4.1} m, {:4.0} m a km, {:.1} m a second; its water {:.1} m lower 30 m on",
                name(seed, f.at),
                f.down,
                f.runs.half,
                1000.0 * f.runs.fall,
                f.runs.speed,
                f.high
            );
        }
    }
}
