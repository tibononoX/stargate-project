//! The weather a place has of its own (docs/rust-weather-plan/04, "The place's own"): its day's clouds, its nights' fog, what its land lifts; its climate's share kept.
#![allow(clippy::unwrap_used)]
use std::sync::Arc;

use base::bytemuck::Zeroable;
use base::jobs::{Need, Pool};
use world::given::Systems_;
use world::map::ways::V3;
use world::weather::Grounds;
use world::weather::systems::{Lows, Made, Over, Systems, over, way};
use world::worlds::{Placed, Which, Worlds};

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
    let made = p.weather();
    (p, made)
}
/// The hour of the day at a place, 0 to 24, its noon 12, by where its sun stands.
fn hour_of(p: &Placed, sun: V3, d: V3) -> f64 {
    let turns = f64::from(p.numbers.windBelts_.z);
    let past = (turns * (d[0] * sun[2] - d[2] * sun[0])).atan2(d[0] * sun[0] + d[2] * sun[2]);
    (past / std::f64::consts::TAU * 24.0 + 12.0).rem_euclid(24.0)
}
fn all_over(n: usize) -> Vec<V3> {
    (0..n).map(|k| way((1.0 - 2.0 * (k as f64 + 0.5) / n as f64).asin(), (k as f64 * 2.399_963).rem_euclid(std::f64::consts::TAU))).collect()
}

/// Its sun goes round it once in its day, the way the world turns under it; one locked to its sun has no hours.
#[test]
fn its_sun_goes_round_with_its_day() {
    for seed in [3000, 114, 107, 86] {
        let (p, made) = world(seed);
        let Some(sun) = &made.sun else {
            println!("{seed}: locked to its sun");
            assert!(p.mapped.plan.sunward.is_some());
            continue;
        };
        let (day, d) = (sun.day, way(0.3, 1.0));
        let hours = [0.0, 0.25, 0.5, 0.75, 1.0].map(|k| hour_of(&p, sun.way(FROM + k * day), d));
        println!("{seed}: a day of {day:.2} h (its body's {:.2}), its hours a quarter apart {hours:.2?}", made.tracks.day);
        for w in hours.windows(2) {
            let gone = (w[1] - w[0]).rem_euclid(24.0);
            assert!((gone - 6.0).abs() < 0.8, "{seed}: {gone} of its 24 hours in a quarter of its day");
        }
    }
}

/// Over warm land towers stand late in the day and heaps after noon, fog lies before dawn; over a whole day each place has its climate's.
#[test]
fn a_day_has_its_own_clouds() {
    let (p, made) = world(3000);
    let table = &p.mapped.plan.weather;
    let sun = made.sun.as_ref().unwrap();
    let ways = all_over(3000);
    let (mut room, mut all, mut told) = (Lows::new(), Systems::new(), Box::new(Systems_::zeroed()));
    // By land and sea: by eight parts of the day, its low clouds, its towers, its rain, its fog, its warmth; and what its climate has.
    let mut by = [[[0.0f64; 6]; 8]; 2];
    let mut has = [[0.0f64; 3]; 2];
    let mut lifted = [[0.0f64; 3]; 2];
    // (Fog by what it lies on, damp land not warm, a cold sea's coast, a cold land: how many looks, how many with fog, those of them before dawn.)
    let mut fogs = [[0.0f64; 4]; 3];
    let moments = 160;
    for m in 0..moments {
        let hours = FROM + made.tracks.clock.hours() * f64::from(m) * 1.618_034;
        made.at(table, hours, &mut room, &mut all);
        all.give(&made, &mut told);
        let grounds = Grounds::new(table, made.tracks.clock.season_at(hours));
        let to = sun.way(hours);
        for d in &ways {
            let on = grounds.at(*d);
            let o: Over = over(&p.numbers, &told, *d, &on);
            let side = usize::from(on.land > 0.5);
            let part = (hour_of(&p, to, *d) / 3.0) as usize % 8;
            let foggy = f64::from(u8::from(o.fog > 0.5));
            for (k, is) in [on.land > 0.5 && (0.0..15.0).contains(&on.warmth) && on.dry < 8.0, on.place[2] > 0.3 || (on.land < 0.5 && on.heaped < 0.1), on.land > 0.5 && on.warmth < -20.0].iter().enumerate() {
                if *is {
                    let dawn = f64::from(u8::from(part == 1));
                    fogs[k] = [fogs[k][0] + 1.0, fogs[k][1] + foggy, fogs[k][2] + dawn, fogs[k][3] + dawn * foggy];
                }
            }
            if on.land > 0.5 && o.lift.abs() > 0.25 {
                let w = usize::from(o.lift > 0.0);
                let falls = (on.falls[0] * on.falls[2] + on.falls[1] * on.falls[3]).max(0.002);
                lifted[w] = [lifted[w][0] + 1.0, lifted[w][1] + f64::from(o.middle / on.skies[1].max(0.01)), lifted[w][2] + f64::from(o.rain / falls)];
            }
            if d[1].abs() > 0.7 || on.warmth < 15.0 {
                continue;
            }
            let own = [1.0, o.low, o.tower, o.rain, f32::from(u8::from(o.fog > 0.5)), o.warmth - on.warmth].map(f64::from);
            (0..6).for_each(|c| by[side][part][c] += own[c]);
            has[side] = [has[side][0] + 1.0, has[side][1] + f64::from(on.skies[0]), has[side][2] + f64::from(on.skies[3])];
        }
    }
    for (side, name) in ["sea", "land"].iter().enumerate() {
        println!("{name}, by three hours from midnight: low, towers, rain mm/h, hours of fog, warmer than its mean");
        let mean = |c: usize| by[side].iter().map(|b| b[c]).sum::<f64>() / by[side].iter().map(|b| b[0]).sum::<f64>();
        by[side].iter().for_each(|b| println!("   {:.3} {:.3} {:.3} {:.3} {:+.1}", b[1] / b[0], b[2] / b[0], b[3] / b[0], b[4] / b[0], b[5] / b[0]));
        let [low, tower] = [1, 2].map(|c| has[side][c] / has[side][0]);
        println!("   in all low {:.3} for {low:.3}, towers {:.3} for {tower:.3}, fog {:.3}", mean(1), mean(2), mean(4));
        assert!((mean(1) - low).abs() < 0.015 + 0.06 * low && (mean(2) - tower).abs() < 0.01 + 0.1 * tower);
    }
    println!("its climate's times: down a lee {:.2?}, up a slope {:.2?}, of {:?} looks", lifted[0].map(|v| v / lifted[0][0]), lifted[1].map(|v| v / lifted[1][0]), lifted.map(|v| v[0]));
    for (f, name) in fogs.iter().zip(["damp land", "a cold sea and its coast", "cold land"]) {
        println!("fog over {name}: {:.3} of its hours, {:.3} before dawn, of {} looks", f[1] / f[0].max(1.0), f[3] / f[2].max(1.0), f[0]);
    }
    let of = |side: usize, part: usize, c: usize| by[side][part][c] / by[side][part][0];
    assert!(of(1, 5, 2) > 2.0 * of(1, 1, 2), "towers late in the day over land");
    assert!(of(1, 4, 1) > of(1, 1, 1), "heaps after noon");
    assert!(of(0, 1, 2) > of(0, 5, 2), "the sea's before dawn");
    assert!(fogs[0][3] / fogs[0][2] > 2.0 * fogs[0][1] / fogs[0][0], "fog before dawn");
    assert!((0.005..0.15).contains(&(fogs[0][1] / fogs[0][0])), "fog now and then");
    assert!(lifted[1][1] / lifted[1][0] > 1.2 * lifted[0][1] / lifted[0][0], "more cloud up a slope than down it");
}

/// A cell's land rises where the map's does.
#[test]
fn its_land_rises_as_the_map_s_does() {
    let (p, _) = world(3000);
    let table = &p.mapped.plan.weather;
    let grounds = Grounds::new(table, 0.3);
    let steep = table.rises.iter().map(|r| r[0].hypot(r[1])).fold(0.0f32, f32::max);
    println!("its steepest cell rises {steep:.4} m a m, of {} cells; at its gate {:?}", table.rises.len(), grounds.at(p.globe.to_map([0.0, 1.0, 0.0])).place);
    assert_eq!(table.rises.len(), table.land.len());
    assert!((0.002..0.1).contains(&steep));
}
