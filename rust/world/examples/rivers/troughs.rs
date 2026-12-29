//! Glaciers' valleys beside rivers' own (docs/rust-plan/25, ER4): how much of a U each is on the land as it is drawn, and where to stand to see them.
use world::map::valleys::width_of;
use world::map::ways::V3;
use world::other_world::{lat_lon_on_planet, way_on_planet};
use world::tiles::Cutter;
use world::worlds::Placed;

use crate::steep::{Found, middle_of};
use crate::walk::{Walker, apart, read_from};

/// How high up its sides a valley is measured, m over its river: a V twice as wide there as half as high, a U hardly.
const HIGH: [f64; 2] = [150.0, 600.0];
/// How far out, m, and how finely; along how many lines, so far apart, their middle one.
const OUT: (f64, f64) = (6000.0, 60.0);
const LINES: [f64; 5] = [-600.0, -300.0, 0.0, 300.0, 600.0];

struct Valley {
    lat_lon: [f64; 2],
    down: f64,
    high: f64,
    /// How far out its sides stand so high, m, the mean of all its lines that do.
    out: [f64; 2],
}
fn measured(w: &mut Walker<'_>, seed: u32, f: &Found) -> Option<Valley> {
    let (turn, radius) = (f.down.to_radians(), w.radius);
    let [lat, lon] = lat_lon_on_planet(seed, f.at);
    let to = |along: f64, side: f64| {
        let (east, north) = (along * turn.sin() + side * turn.cos(), along * turn.cos() - side * turn.sin());
        way_on_planet(seed, (lat + north / radius).to_degrees(), (lon + east / radius / lat.cos()).to_degrees())
    };
    let level = w.top(f.at);
    let (mut sum, mut many) = ([0.0; 2], 0.0);
    for along in LINES {
        for side in [-1.0, 1.0] {
            let mut met = [None; 2];
            for k in 1..=(OUT.0 / OUT.1) as i32 {
                let off = f64::from(k) * OUT.1;
                let up = w.top(to(along, side * off)) - level;
                (0..2).filter(|n| up >= HIGH[*n]).for_each(|n| drop(met[n].get_or_insert(off)));
                if met[1].is_some() {
                    break;
                }
            }
            if let [Some(a), Some(b)] = met {
                (sum[0], sum[1], many) = (sum[0] + a, sum[1] + b, many + 1.0);
            }
        }
    }
    (many >= 6.0).then(|| Valley { lat_lon: [lat, lon].map(f64::to_degrees), down: f.down, high: level, out: sum.map(|v| v / many) })
}

/// So many of a world's deepest valleys of each sort, their rivers' own and its glaciers'.
pub fn told(p: &Placed, seed: u32, many: usize) {
    let (v, w, map) = (&p.mapped.plan.valleys, &p.mapped.plan.water, &p.mapped.map);
    let cut = Cutter::of(&p.mapped.plan, map, &p.mapped.planes, 407.0, true);
    let mut walker = Walker::of(p);
    for (what, iced) in [("glaciers'", true), ("rivers' own", false)] {
        let deep = |c: usize| w.ground[c] - v.bed[c];
        let mut cells: Vec<usize> = (0..v.bed.len()).filter(|c| v.runs(*c) && w.lake_of(*c).is_none() && v.bed[*c] > 30.0 && deep(*c) > 400.0 && (v.trough[*c] > 0.0) == iced).collect();
        cells.sort_by(|a, b| deep(*b).total_cmp(&deep(*a)));
        let (mut bends, mut outs, mut told) = (Vec::new(), [Vec::new(), Vec::new()], 0);
        for c in cells {
            if told == many {
                break;
            }
            let Some(river) = cut.leaving(c) else { continue };
            let at: V3 = read_from(river.from, map.radius_km);
            let Some(found) = middle_of(&mut walker, seed, at).filter(|f| f.half() > (0.25 * width_of(f64::from(w.flow[c]))).max(4.0)) else { continue };
            let Some(k) = measured(&mut walker, seed, &found) else { continue };
            told += 1;
            // (Up its sides as a power of how far out: 1 a V, 2 a U.)
            let bend = (HIGH[1] / HIGH[0]).ln() / (k.out[1] / k.out[0]).ln().max(0.05);
            bends.push(bend);
            (0..2).for_each(|n| outs[n].push(k.out[n]));
            println!(
                "  {what} {:.5},{:.5} down it {:.0}, {:.0} m up, half its trough {:.0} m; {} m up its sides {:.0} m out, {} m up {:.0}: by the power {bend:.2}",
                k.lat_lon[0], k.lat_lon[1], k.down, k.high, v.trough[c], HIGH[0], k.out[0], HIGH[1], k.out[1]
            );
        }
        let middle = |of: &mut Vec<f64>| {
            of.sort_by(f64::total_cmp);
            of.get(of.len() / 2).copied().unwrap_or(f64::NAN)
        };
        let [near, far] = &mut outs;
        println!("world {seed}, {told} {what}: the middle one {} m up its sides {:.0} m out, {} m up {:.0}, by the power {:.2}", HIGH[0], middle(near), HIGH[1], middle(far), middle(&mut bends));
    }
}

/// How far along a valley its side streams' falls are looked for, each way, and how far up its sides, m, how finely; how steep they are at the least, m a m, half how wide, m.
const ALONG: (i32, i32, f64) = (20, 12, 250.0);
const FALLS: (f32, f32) = (0.2, 1.5);
/// The widest falls into so many of a world's deepest glaciers' valleys, to stand a picture by.
pub fn falls_told(p: &Placed, seed: u32, many: usize) {
    let (v, w, map) = (&p.mapped.plan.valleys, &p.mapped.plan.water, &p.mapped.map);
    let cut = Cutter::of(&p.mapped.plan, map, &p.mapped.planes, 407.0, true);
    let mut walker = Walker::of(p);
    let deep = |c: usize| w.ground[c] - v.bed[c];
    let mut cells: Vec<usize> = (0..v.bed.len()).filter(|c| v.runs(*c) && w.lake_of(*c).is_none() && v.trough[*c] > 400.0 && deep(*c) > 300.0).collect();
    cells.sort_by(|a, b| deep(*b).total_cmp(&deep(*a)));
    let (mut found, mut told) = (Vec::<(f64, String, V3)>::new(), 0);
    for c in cells {
        if told == many {
            break;
        }
        let Some(river) = cut.leaving(c) else { continue };
        let Some(valley) = middle_of(&mut walker, seed, read_from(river.from, map.radius_km)) else { continue };
        if valley.half() < (0.25 * width_of(f64::from(w.flow[c]))).max(4.0) {
            continue;
        }
        told += 1;
        let (level, radius, turn) = (walker.top(valley.at), walker.radius, valley.down.to_radians());
        let [lat, lon] = lat_lon_on_planet(seed, valley.at);
        for (i, j) in (-ALONG.0..=ALONG.0).flat_map(|i| (-ALONG.1..=ALONG.1).map(move |j| (i, j))) {
            let (along, side) = (f64::from(i) * ALONG.2, f64::from(j) * ALONG.2);
            let (east, north) = (along * turn.sin() + side * turn.cos(), along * turn.cos() - side * turn.sin());
            let at = way_on_planet(seed, (lat + north / radius).to_degrees(), (lon + east / radius / lat.cos()).to_degrees());
            let Some(runs) = walker.runs(at).filter(|r| r.fall > FALLS.0 && r.half > FALLS.1 && r.off.abs() < ALONG.2 as f32) else { continue };
            let Some(f) = middle_of(&mut walker, seed, at) else { continue };
            if found.iter().any(|o| apart(o.2, f.at, radius) < 900.0) {
                continue;
            }
            let [a, b] = lat_lon_on_planet(seed, f.at).map(f64::to_degrees);
            let high = walker.top(f.at);
            let line = format!(
                "  {a:.5},{b:.5} down it {:.0}, half {:.1} m, {:.2} m a m, {:.0} m over its valley's river, that one {:.0} m up, {:.0} m off, half its trough {:.0} m",
                f.down, f.half(), runs.fall, high - level, level, apart(f.at, valley.at, radius), v.trough[c]
            );
            found.push((f.half() * f64::from(runs.fall) * (high - level).clamp(0.0, 300.0), line, f.at));
        }
    }
    found.sort_by(|a, b| b.0.total_cmp(&a.0));
    println!("world {seed}, {told} glaciers' valleys, {} falls:", found.len());
    found.iter().take(16).for_each(|f| println!("{}", f.1));
}
