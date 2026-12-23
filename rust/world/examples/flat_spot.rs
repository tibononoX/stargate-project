//! Finds where in its relief's pattern every gate of the game's own land stands (world/src/map/own.rs `CARVED_AT`): the spot whose hills, ranges, spurs and
//! gullies are gentlest at once within 20 m, however mountainous, cut and gullied its land is, and its finest bumps with them within 300. The relief is the same round every gate, so this is done once,
//! here, not for each world: done again when a rule of the relief changes. Spots drawn at random, the best of them each refined by smaller and smaller
//! steps, kept where they are gentler. No game, no card: `flat_spot <threads> [tries]`.
use std::f64::consts::PI;

use base::jobs::Pool;
use base::stream::Stream;
use world::map::crew::Crew;
use world::map::own::{Carved, Own};
use world::map::ways::V3;
use world::numbers::{RANGES, SPURS};

/// A planet of the Earth's size: its pattern is every other's.
const RADIUS_KM: f64 = 6371.0;
/// How far from the pattern's own middle it looks, m.
const BOX: f64 = 40_000.0;
/// The lands a spot is judged on: how mountainous, how cut; and how gullied: with water, dry, without air.
const BELTS: [f64; 8] = [0.0, 0.0, 0.05, 0.1, 0.2, 0.35, 0.6, 1.0];
const RUGGED: [f64; 8] = [0.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0, 1.0];
const GULLIES: [f64; 3] = [1.0, 0.6, 0.0];
const OWN: [f64; 3] = [5.0, 10.0, 20.0];

/// How steep it is round a spot on each land, degrees: over those radii, so many ways each, so gullied.
fn steepest(at: V3, gullies: f64, radii: &[f64], ways: usize) -> [f64; 8] {
    let own = Own::standing(RADIUS_KM, Carved { ranges: RANGES, spurs: SPURS, gullies }, at);
    let middle = own.bare(0.0, 0.0, &BELTS, &RUGGED);
    let mut most = [0.0f64; 8];
    for r in radii {
        for k in 0..ways {
            let (z, x) = (2.0 * PI * k as f64 / ways as f64).sin_cos();
            let high = own.bare(r * x, r * z, &BELTS, &RUGGED);
            most = std::array::from_fn(|i| most[i].max((high[i] - middle[i]).abs() / r));
        }
    }
    most.map(|s| s.atan() * 180.0 / PI)
}
/// Its worst over the lands, against what each may have: half a degree on plains, one in the highest mountains.
fn worst(steep: &[f64; 8]) -> f64 {
    (0..8).map(|i| steep[i] / (0.5 + 0.5 * BELTS[i])).fold(0.0, f64::max)
}
fn own(at: V3) -> f64 {
    GULLIES.iter().map(|g| worst(&steepest(at, *g, &OWN, 16))).fold(0.0, f64::max)
}
/// How steep its region is on each land, degrees, its finest bumps on it: they are evened out within 50 m of a gate alone.
fn region(at: V3) -> [f64; 8] {
    let land = Own::standing(RADIUS_KM, Carved { ranges: RANGES, spurs: SPURS, gullies: 1.0 }, at);
    let (middle, fine) = (land.bare(0.0, 0.0, &BELTS, &RUGGED), land.fine());
    let mut most = [0.0f64; 8];
    for r in [60.0, 100.0, 200.0, 300.0] {
        for k in 0..16 {
            let (z, x) = (2.0 * PI * f64::from(k) / 16.0).sin_cos();
            let (high, bump) = (land.bare(r * x, r * z, &BELTS, &RUGGED), land.fine_at(r * x, r * z) - fine);
            most = std::array::from_fn(|i| most[i].max((high[i] - middle[i] + bump).abs() / r));
        }
    }
    most.map(|s| s.atan() * 180.0 / PI)
}
/// The worse of the two: its region may have three degrees on plains, eight in the highest mountains.
fn whole(at: V3) -> f64 {
    let steep = region(at);
    (0..8).map(|i| steep[i] / (3.0 + 5.0 * BELTS[i])).fold(own(at), f64::max)
}
fn refined(first: V3, random: &mut Stream) -> (V3, f64) {
    let (mut here, mut now, mut size) = (first, whole(first), 300.0);
    while size > 0.05 {
        for _ in 0..24 {
            let to: V3 = here.map(|v| v + (2.0 * random.share() - 1.0) * size);
            let s = whole(to);
            if s < now {
                (here, now) = (to, s);
            }
        }
        size *= 0.6;
    }
    (here, now)
}
/// How much higher the land stands on the whole so far round it, m, on each land.
fn round(at: V3, r: f64) -> [f64; 8] {
    let own = Own::standing(RADIUS_KM, Carved { ranges: RANGES, spurs: SPURS, gullies: 1.0 }, at);
    let middle = own.bare(0.0, 0.0, &BELTS, &RUGGED);
    let mut sum = [0.0; 8];
    for k in 0..24 {
        let (z, x) = (2.0 * PI * f64::from(k) / 24.0).sin_cos();
        let high = own.bare(r * x, r * z, &BELTS, &RUGGED);
        sum = std::array::from_fn(|i| sum[i] + (high[i] - middle[i]) / 24.0);
    }
    sum
}

fn main() {
    let said: Vec<usize> = std::env::args().skip(1).filter_map(|a| a.parse().ok()).collect();
    let (threads, tries) = (said.first().copied().unwrap_or(2), said.get(1).copied().unwrap_or(120_000));
    let pool = Pool::new(threads);
    let crew = Crew(Some(&pool));
    let was = whole([38_962.22, -9259.59, -13_103.65]);
    println!("where today's gates stand: {was:.2} times what it may have");
    let drawn = |k: usize| {
        let mut random = Stream::new(2026_1223 + k as u32, 1);
        core::array::from_fn(|_| (2.0 * random.share() - 1.0) * BOX)
    };
    let mut first: Vec<(f64, usize)> = crew.fill(tries, |k| (worst(&steepest(drawn(k), 1.0, &[12.0], 8)), k));
    first.sort_by(|a, b| a.0.total_cmp(&b.0));
    first.truncate(320);
    let mut best: Vec<(V3, f64)> = crew.fill(first.len(), |k| refined(drawn(first[k].1), &mut Stream::new(first[k].1 as u32, 2)));
    best.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (at, score) in best.iter().take(16) {
        let tell = |v: [f64; 8], n: usize| v.map(|s| format!("{s:.n$}")).join(" ");
        println!("[{:.2}, {:.2}, {:.2}]  {score:.3}", at[0], at[1], at[2]);
        println!("   own {}   region {}", tell(steepest(*at, 1.0, &OWN, 16), 2), tell(region(*at), 1));
        println!("   the land 1 km round higher by {}   3 km {}   8 km {}", tell(round(*at, 1000.0), 0), tell(round(*at, 3000.0), 0), tell(round(*at, 8000.0), 0));
    }
}
