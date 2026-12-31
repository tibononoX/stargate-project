//! Each climate's share of clouds and rain (docs/rust-weather-plan/04, "The cut by the climate"): what falls and what covers a place over its years is what its climate has,
//! wherever it lies; what a world has in all is near the Earth's figures; most cloudy hours under a storm track are its systems'.
#![allow(clippy::unwrap_used)]
use std::sync::Arc;

use base::bytemuck::Zeroable;
use base::jobs::{Need, Pool};
use world::given::Systems_;
use world::map::ways::{RAD, V3};
use world::weather::systems::{Lows, Made, Systems, over, way};
use world::weather::{Grounds, Table, falls_in};
use world::worlds::{Placed, Which, Worlds};

/// Hours since the epoch, long past it and unlike those its table was made at.
const FROM: f64 = 1_234_567.0;

fn world(seed: u32) -> (Arc<Placed>, Made) {
    let pool = Pool::for_this_computer();
    let mut worlds = Worlds::new(1, 64, pool.threads());
    let id = worlds.ask(Which::gate(seed), Need::Ahead, &pool).unwrap();
    while !worlds.get(id).unwrap().ready() {
        worlds.beat(&[], &pool);
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let p = worlds.get(id).unwrap().placed().unwrap().clone();
    let began = std::time::Instant::now();
    let made = p.weather();
    println!("{seed}: its weather made in {:.2} s", began.elapsed().as_secs_f64());
    (p, made)
}
/// Its skies at so many moments of so many years, each at its own places: what its climate has there, what there was.
fn looked(p: &Placed, made: &Made, moments: usize, ways: &[V3], mut each: impl FnMut(usize, [f64; 6], [f64; 6])) {
    let table: &Table = &p.mapped.plan.weather;
    let (mut room, mut all, mut told) = (Lows::new(), Systems::new(), Box::new(Systems_::zeroed()));
    let year = made.tracks.clock.hours();
    // (A season's grounds eight times a year.)
    let grounds: Vec<Grounds> = (0..8).map(|k| Grounds::new(table, f64::from(k) / 8.0)).collect();
    for m in 0..moments {
        let hours = FROM + year * (m as f64 * 1.618_034);
        made.at(table, hours, &mut room, &mut all);
        all.give(made, &mut told);
        let season = &grounds[(made.tracks.clock.phase_at(hours) * 8.0).round() as usize % 8];
        for (k, d) in ways.iter().enumerate() {
            let on = season.at(*d);
            let o = over(&p.numbers, &told, *d, &on);
            let rain = f64::from(on.falls[0] * on.falls[2] + on.falls[1] * on.falls[3]);
            let has = [on.skies[0], on.skies[1], on.skies[2], on.skies[3]].map(f64::from);
            each(k, [has[0], has[1], has[2], has[3], rain, f64::from(on.falls[0] + on.falls[1])], [f64::from(o.low), f64::from(o.middle), f64::from(o.high), f64::from(o.tower), f64::from(o.rain), f64::from(u8::from(o.rain > 0.0))]);
        }
    }
}
/// Ways spread evenly all over a world.
fn all_over(n: usize) -> Vec<V3> {
    (0..n).map(|k| way((1.0 - 2.0 * (k as f64 + 0.5) / n as f64).asin(), (k as f64 * 2.399_963).rem_euclid(std::f64::consts::TAU))).collect()
}

/// Over its years each belt of each kind of world has the clouds and the rain its climate says, and no place much more or less than its own.
#[test]
fn each_place_has_its_climate_s_share() {
    for seed in [3000, 114, 107] {
        let (p, made) = world(seed);
        let ways = all_over(400);
        let mut sums = vec![[[0.0f64; 6]; 2]; ways.len()];
        let moments = 1200;
        looked(&p, &made, moments, &ways, |k, has, was| (0..6).for_each(|c| (sums[k][0][c], sums[k][1][c]) = (sums[k][0][c] + has[c], sums[k][1][c] + was[c])));
        for belt in 0..6 {
            let own: Vec<usize> = (0..ways.len()).filter(|k| (((ways[*k][1].asin() / RAD + 90.0) / 30.0) as usize).min(5) == belt).collect();
            let of = |w: usize, c: usize| own.iter().map(|k| sums[*k][w][c]).sum::<f64>() / own.len() as f64 / moments as f64;
            println!("{seed}, {:>3} to {:>3} N: low, middle, high, towers, rain mm/h, hours of it", 30 * belt as i32 - 90, 30 * belt as i32 - 60);
            let (has, was) = ((0..6).map(|c| of(0, c)).collect::<Vec<_>>(), (0..6).map(|c| of(1, c)).collect::<Vec<_>>());
            println!("   its climate's {has:.3?}\n   what there was {was:.3?}");
            for c in 0..5 {
                assert!((was[c] - has[c]).abs() < 0.012 + 0.12 * has[c], "belt {belt}, layer {c}: {} for {}", was[c], has[c]);
            }
        }
        // (By place: low cloud, of those that have some.)
        let mut by: Vec<f64> = sums.iter().filter(|s| s[0][0] / moments as f64 > 0.15).map(|s| s[1][0] / s[0][0]).collect();
        by.sort_by(f64::total_cmp);
        if !by.is_empty() {
            println!("{seed}: a place has {:.2} to {:.2} of its low cloud, nine in ten {:.2} to {:.2}", by[0], by[by.len() - 1], by[by.len() / 20], by[by.len() * 19 / 20]);
            assert!(by[by.len() / 20] > 0.75 && by[by.len() * 19 / 20] < 1.3);
        }
    }
}

/// An Earth-like world's sky is covered some two thirds, more at sea than on land; in few places does it rain a third of the time.
#[test]
fn a_world_s_sky_is_near_the_earth_s() {
    let (p, _) = world(3000);
    let table = &p.mapped.plan.weather;
    let (mut room, began) = (Grounds::default(), std::time::Instant::now());
    (0..10).for_each(|k| room.turned(table, f64::from(k) / 10.0));
    println!("a season's grounds in {:.2} ms", began.elapsed().as_secs_f64() * 100.0);
    let ways = all_over(4000);
    let mut sums = [[0.0f64; 3]; 2];
    for k in 0..4 {
        let g = Grounds::new(table, 0.32 + 0.25 * f64::from(k));
        for d in &ways {
            let on = g.at(*d);
            let clear: f64 = on.skies.iter().map(|s| 1.0 - f64::from(*s)).product();
            let side = usize::from(on.land > 0.5);
            sums[side] = [sums[side][0] + 1.0, sums[side][1] + 1.0 - clear, sums[side][2] + f64::from(on.falls[0] + on.falls[1])];
            assert!(on.falls[0] <= on.skies[1] && on.falls[1] <= on.skies[3].max(1e-4), "rain with no cloud for it: {on:?}");
        }
    }
    let [sea, land] = sums.map(|s| [s[1] / s[0], s[2] / s[0]]);
    println!("covered: sea {:.2} (the Earth's 0.72), land {:.2} (0.55); it rains {:.3} and {:.3} of the hours", sea[0], land[0], sea[1], land[1]);
    assert!((0.6..0.8).contains(&sea[0]) && (0.4..0.66).contains(&land[0]) && sea[0] > land[0]);
}

/// Under a storm track most of the thick cloud lies near its lows and their fronts, not where a noise has it.
#[test]
fn its_systems_decide_its_cloudy_hours() {
    let (p, made) = world(3000);
    let table = &p.mapped.plan.weather;
    let (mut room, mut all, mut told) = (Lows::new(), Systems::new(), Box::new(Systems_::zeroed()));
    let on = world::weather::Ground { skies: [0.45, 0.3, 0.3, 0.03], falls: [0.08, 0.01, 0.7, 2.0], ..Default::default() };
    let (mut n, mut cloudy, mut near) = (0.0, 0.0, 0.0);
    let mut low = [0.0; 2];
    for m in 0..600 {
        let hours = FROM + f64::from(m) * 131.0;
        made.at(table, hours, &mut room, &mut all);
        all.give(&made, &mut told);
        for k in 0..36 {
            let r = &made.tracks.rings[k % 2];
            let o = over(&p.numbers, &told, way(r.steep(&made.tracks, hours), k as f64 * 0.7), &on);
            let by = f64::from(u8::from(o.front.abs() < 900.0 || o.press < -6.0));
            (n, low) = (n + 1.0, [low[0] + by, low[1] + 1.0]);
            if o.middle > 0.5 {
                (cloudy, near) = (cloudy + 1.0, near + by);
            }
        }
    }
    println!("cloudy {:.2} of the hours under its tracks, {:.2} of those by a low or a front, {:.2} of all hours are", cloudy / n, near / cloudy, low[0] / low[1]);
    assert!(near / cloudy > 0.8 && near / cloudy > 1.25 * low[0] / low[1]);
}

/// What falls in a season is its climate's, never under nought, and a year's of it whole.
#[test]
fn a_season_s_rain_is_whole() {
    for four in [[1.0f32, 0.0, 0.0, 0.0], [0.2, 0.7, 1.4, 0.1]] {
        let all: Vec<f64> = (0..4000).map(|k| falls_in(four, f64::from(k) / 4000.0)).collect();
        assert!(all.iter().all(|v| *v >= 0.0));
        assert!((all.iter().sum::<f64>() / 4000.0 - f64::from(four.iter().sum::<f32>()) / 4.0).abs() < 1e-3);
    }
}

/// Worked out a share at a time, a season's grounds are those worked out in one go, and no share is more than its part.
#[test]
fn in_shares_they_are_the_same() {
    let (p, _) = world(3000);
    let table = &p.mapped.plan.weather;
    let (mut coming, mut goes, mut longest) = (world::weather::Coming::new(table, 0.37), 1, 0.0f64);
    loop {
        let began = std::time::Instant::now();
        let whole = coming.go(table, 128);
        longest = longest.max(began.elapsed().as_secs_f64() * 1000.0);
        if whole {
            break;
        }
        goes += 1;
    }
    println!("{} cells, {goes} shares, the longest {longest:.2} ms", table.land.len());
    assert!((120..=128).contains(&goes), "{goes} shares");
    assert_eq!(coming.had().of, Grounds::new(table, 0.37).of);
}
