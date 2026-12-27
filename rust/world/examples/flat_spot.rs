//! Finds where in its relief's pattern every gate of the game's own land stands (world/src/map/own.rs `CARVED_AT`): the spot whose hills, ranges, spurs and
//! gullies are gentlest at once within 20 m, however mountainous, cut and gullied its land is, and its finest bumps with them within 300. The relief is the same round every gate, so this is done once,
//! here, not for each world: done again when a rule of the relief changes. Spots drawn at random, the best of them each refined by smaller and smaller
//! steps, kept where they are gentler. Then a dozen spots as unlike one another as they can be, as level under the gate, the land round them freer (docs/rust-plan/29,
//! GP5): a ledge, a low rise, a slope's foot, an open flat. No game, no card: `flat_spot <threads> [tries]`.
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
    let own = Own::standing(RADIUS_KM, Carved { ranges: RANGES, spurs: SPURS, gullies, spot: 0 }, at);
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
    let land = Own::standing(RADIUS_KM, Carved { ranges: RANGES, spurs: SPURS, gullies: 1.0, spot: 0 }, at);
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
/// The same where the land round it may fall or rise: six degrees on plains, ten in the highest mountains, but one way at least open (`shut`).
fn freer(at: V3) -> f64 {
    let steep = region(at);
    (0..8).map(|i| steep[i] / (6.0 + 4.0 * BELTS[i])).fold(own(at).max(shut(at)), f64::max)
}
/// One comes out of a gate to see far: the land may rise over one's eyes, m, no more than so much, degrees, so far off, m, over so many of 24 ways side by side; on every land.
const EYES: f64 = 1.7;
const OPEN: [(f64, f64); 8] = [(40.0, 1.5), (70.0, 1.5), (110.0, 1.5), (170.0, 1.5), (240.0, 1.5), (300.0, 1.5), (700.0, 2.0), (1_600.0, 2.0)];
const ARC: usize = 8;
/// How shut in it is there, one: as much as it may be.
fn shut(at: V3) -> f64 {
    let land = Own::standing(RADIUS_KM, Carved { ranges: RANGES, spurs: SPURS, gullies: 1.0, spot: 0 }, at);
    let (middle, fine) = (land.bare(0.0, 0.0, &BELTS, &RUGGED), land.fine());
    let ways: Vec<[f64; 8]> = (0..24)
        .map(|k| {
            let (z, x) = (2.0 * PI * f64::from(k) / 24.0).sin_cos();
            OPEN.iter().fold([0.0f64; 8], |most, (r, may)| {
                let (high, bump) = (land.bare(r * x, r * z, &BELTS, &RUGGED), land.fine_at(r * x, r * z) - fine);
                std::array::from_fn(|i| most[i].max(((high[i] - middle[i] + bump - EYES) / r).atan() * 180.0 / PI / may))
            })
        })
        .collect();
    let arc = |from: usize| (0..ARC).flat_map(|k| ways[(from + k) % 24]).fold(0.0, f64::max);
    (0..24).map(arc).fold(f64::MAX, f64::min)
}
/// How far off the land round a spot is told, m, and on which of the lands: hills, neither a plain nor the highest mountains.
const SEEN: [f64; 4] = [150.0, 400.0, 1_000.0, 2_500.0];
const HILLS: [usize; 2] = [3, 5];
/// The slope to the land round a spot, over all of `SEEN`, eight ways round, the way it falls the most first: a gate is turned, so that way matters not.
fn shape(at: V3) -> Vec<f64> {
    let land = Own::standing(RADIUS_KM, Carved { ranges: RANGES, spurs: SPURS, gullies: 1.0, spot: 0 }, at);
    let told = |x: f64, z: f64| {
        let high = land.bare(x, z, &BELTS, &RUGGED);
        HILLS.iter().map(|i| high[*i]).sum::<f64>() / HILLS.len() as f64
    };
    let middle = told(0.0, 0.0);
    let ways: Vec<[f64; SEEN.len()]> = (0..8)
        .map(|k| {
            let (z, x) = (2.0 * PI * f64::from(k) / 8.0).sin_cos();
            SEEN.map(|r| (told(r * x, r * z) - middle) / r)
        })
        .collect();
    let falls = |k: &usize| ways[*k][1] + ways[*k][2];
    let first = (0..8).min_by(|a, b| falls(a).total_cmp(&falls(b))).unwrap_or(0);
    (0..8).flat_map(|k| ways[(first + k) % 8]).collect()
}
/// So many of them, each the most unlike those before it; the first the one every gate stood on.
fn unlike(all: &[(V3, f64)], from: V3, many: usize) -> Vec<(V3, f64)> {
    let shapes: Vec<Vec<f64>> = all.iter().map(|a| shape(a.0)).collect();
    let far = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| (a - b) * (a - b)).sum::<f64>().sqrt();
    let (mut kept, mut told) = (vec![shape(from)], Vec::new());
    while told.len() < many.min(all.len()) {
        let least = |k: usize| kept.iter().map(|o| far(&shapes[k], o)).fold(f64::MAX, f64::min);
        let Some((next, apart)) = (0..all.len()).map(|k| (k, least(k))).max_by(|a, b| a.1.total_cmp(&b.1)) else { break };
        kept.push(shapes[next].clone());
        told.push((all[next].0, apart));
    }
    told
}
fn refined(first: V3, random: &mut Stream, whole: fn(V3) -> f64) -> (V3, f64) {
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
    let own = Own::standing(RADIUS_KM, Carved { ranges: RANGES, spurs: SPURS, gullies: 1.0, spot: 0 }, at);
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
    first.truncate(480);
    let mut best: Vec<(V3, f64)> = crew.fill(first.len(), |k| refined(drawn(first[k].1), &mut Stream::new(first[k].1 as u32, 2), whole));
    best.sort_by(|a, b| a.1.total_cmp(&b.1));
    for (at, score) in best.iter().take(16) {
        let tell = |v: [f64; 8], n: usize| v.map(|s| format!("{s:.n$}")).join(" ");
        println!("[{:.2}, {:.2}, {:.2}]  {score:.3}", at[0], at[1], at[2]);
        println!("   own {}   region {}", tell(steepest(*at, 1.0, &OWN, 16), 2), tell(region(*at), 1));
        println!("   the land 1 km round higher by {}   3 km {}   8 km {}", tell(round(*at, 1000.0), 0), tell(round(*at, 3000.0), 0), tell(round(*at, 8000.0), 0));
    }
    let mut free: Vec<(V3, f64)> = crew.fill(first.len(), |k| refined(drawn(first[k].1), &mut Stream::new(first[k].1 as u32, 3), freer));
    free.retain(|f| f.1 <= 1.0);
    println!("\nlevel under the gate, freer round it: {} spots; those most unlike one another, and how unlike", free.len());
    for (at, apart) in unlike(&free, world::map::own::Carved { ranges: RANGES, spurs: SPURS, gullies: 1.0, spot: 0 }.at(), 16) {
        println!("[{:.2}, {:.2}, {:.2}]  {apart:.3}  shut {:.2}  own {:.2}  region {:.1}", at[0], at[1], at[2], shut(at), steepest(at, 1.0, &OWN, 16)[5], region(at)[5]);
        let s = shape(at);
        for (k, r) in SEEN.iter().enumerate() {
            println!("   {r:5} m: {}", (0..8).map(|w| format!("{:6.0}", s[w * SEEN.len() + k] * r)).collect::<String>());
        }
    }
}
