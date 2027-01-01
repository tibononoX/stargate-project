//! The weather's map on the card (draw/src/weather_map.rs): it holds what the processor has, at its hours and between them; no world's number in a program.
mod common;
#[path = "../../world/examples/weather/png.rs"]
mod png;

use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

use base::bytemuck::Zeroable;
use base::jobs::{Need, Pool};
use desk::card::Card;
use desk::open;
use desk::told::By;
use draw::weather_map::{STAYS, WINDOWS, WeatherMap, asked};
use world::map::ways::V3;
use world::weather::Grounds;
use world::weather::cells::under;
use world::weather::round::Round;
use world::weather::systems::{Lows, Made, Systems, Systems_, over, way};
use world::worlds::{Placed, Which, Worlds};

const RAD: f64 = std::f64::consts::PI / 180.0;
const HOUR: f64 = 480_000.0;
const SIDE: u32 = 512;

fn placed(seed: u32, pool: &Pool) -> Arc<Placed> {
    let mut worlds = Worlds::new(1, 64, pool.threads());
    let id = worlds.ask(Which::gate(seed), Need::Ahead, pool).expect("room for it");
    while !worlds.get(id).is_some_and(|w| w.ready()) {
        worlds.beat(&[], pool);
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
    worlds.get(id).and_then(|w| w.placed()).expect("placed").clone()
}
fn map(card: &Card, pool: &Pool, p: &Placed) -> WeatherMap {
    let trust = open::trust(card, By::default(), &PathBuf::from("../cache"));
    WeatherMap::new(&card.device, &card.queue, pool, &trust, p, SIDE)
}
/// Beats till it is whole at a moment, seen from `eye`; how many faces and windows were made.
fn whole(card: &Card, m: &mut WeatherMap, of: (&Made, &Placed), at: (f64, V3)) -> usize {
    let (from, mut made) = (Instant::now(), 0);
    loop {
        let mut encoder = card.device.create_command_encoder(&Default::default());
        made += m.beat(&card.queue, &mut encoder, of, at, 1);
        card.queue.submit([encoder.finish()]);
        assert!(m.failed().is_none(), "{:?}", m.failed());
        if m.whole() {
            return made;
        }
        assert!(from.elapsed().as_secs() < 120, "its programs do not come");
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
}
/// The processor's own at the same places: low, middle, high, towers, rain.
fn own(p: &Placed, made: &Made, hours: f64, ways: &[[f32; 4]]) -> Vec<[f32; 5]> {
    let (mut room, mut all, mut told) = (Lows::new(), Systems::new(), Box::new(Systems_::zeroed()));
    let table = &p.mapped.plan.weather;
    made.at(table, hours, &mut room, &mut all);
    all.give(made, &mut told);
    let grounds = Grounds::new(table, made.tracks.clock.season_at(hours));
    let one = |w: &[f32; 4]| {
        let d = [w[0], w[1], w[2]].map(f64::from);
        let o = over(&p.numbers, &told, d, &grounds.at(d));
        [o.low, o.middle, o.high, o.tower, (o.rain / 100.0).sqrt()]
    };
    ways.iter().map(one).collect()
}
fn apart(a: &[[f32; 8]], b: &[[f32; 5]]) -> f32 {
    let of = |(a, b): (&[f32; 8], &[f32; 5])| (0..5).map(|k| (a[k] - b[k]).abs()).sum::<f32>() / 5.0;
    a.iter().zip(b).map(of).sum::<f32>() / a.len() as f32
}
/// Ways spread evenly all over it.
fn all_over(n: usize) -> Vec<[f32; 4]> {
    let one = |k: usize| {
        let d = way((1.0 - 2.0 * (k as f64 + 0.5) / n as f64).asin(), (k as f64 * 2.399_963).rem_euclid(std::f64::consts::TAU));
        [d[0] as f32, d[1] as f32, d[2] as f32, 1.0]
    };
    (0..n).map(one).collect()
}

/// At its hours it is the processor's own, but for what lies between two texels; between them, moved along the wind, nearer to it than one laid over the other
/// is; round the eye its windows are finer than all of it; and from one hour to the next only one half of it is made.
#[test]
fn it_holds_what_the_processor_has() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let (d, q) = (&card.device, &card.queue);
    let ways = all_over(20_000);
    for seed in [3000, 114] {
        let p = placed(seed, &pool);
        let made = p.weather();
        let (mut m, eye) = (map(&card, &pool, &p), way(52.0 * RAD, 0.4));
        assert_eq!(whole(&card, &mut m, (&made, &p), (HOUR, eye)), 16);
        let first = asked(d, q, &m, &ways).expect("asked");
        let at_first = apart(&first, &own(&p, &made, HOUR, &ways));
        assert_eq!(whole(&card, &mut m, (&made, &p), (HOUR + 0.5, eye)), 0, "made again within its hour");
        let half = asked(d, q, &m, &ways).expect("asked");
        assert_eq!(whole(&card, &mut m, (&made, &p), (HOUR + 1.0, eye)), 8, "only its next hour");
        let second = asked(d, q, &m, &ways).expect("asked");
        let truth = own(&p, &made, HOUR + 0.5, &ways);
        let laid: Vec<[f32; 8]> = first.iter().zip(&second).map(|(a, b)| std::array::from_fn(|k| (a[k] + b[k]) / 2.0)).collect();
        let (moved, laid) = (apart(&half, &truth), apart(&laid, &truth));
        // (Within its nearer window, a pixel a tenth of a kilometre.)
        let near: Vec<[f32; 4]> = (0..2000)
            .map(|k| {
                let (r, a) = (0.6 * WINDOWS[1] / p.mapped.map.radius_km * (f64::from(k) / 2000.0).sqrt(), f64::from(k) * 2.4);
                let d = way(52.0 * RAD + r * a.sin(), 0.4 + r * a.cos() / (52.0 * RAD).cos());
                [d[0] as f32, d[1] as f32, d[2] as f32, 0.05]
            })
            .collect();
        let near = apart(&asked(d, q, &m, &near).expect("asked"), &own(&p, &made, HOUR + 1.0, &near));
        println!("{seed}: {at_first:.4} apart at its hour, {moved:.4} half an hour on ({laid:.4} were one laid over the other), {near:.4} by the eye; {:.0} MB", m.bytes() as f64 / 1e6);
        assert!(at_first < 0.004 && moved < 0.004 && moved < laid && near < 0.002);
        if let Ok(file) = std::env::var("WEATHER_PICTURE") {
            let (wide, tall) = (1600, 800);
            let all: Vec<[f32; 4]> = (0..wide * tall)
                .map(|k| {
                    let d = way((0.5 - (k / wide) as f64 / tall as f64) * 180.0 * RAD, ((k % wide) as f64 / wide as f64 - 0.5) * 360.0 * RAD);
                    [d[0] as f32, d[1] as f32, d[2] as f32, 25.0]
                })
                .collect();
            let told = asked(d, q, &m, &all).expect("asked");
            let white = |o: &[f32; 8]| 1.0 - (1.0 - 0.85 * o[0]) * (1.0 - 0.95 * o[1]) * (1.0 - 0.55 * o[2]) * (1.0 - o[3]);
            let rgb: Vec<u8> = told.iter().flat_map(|o| [22.0, 46.0, 84.0].map(|c| (c + (245.0 - c) * white(o)) as u8)).collect();
            png::written(&format!("{file}-{seed}.png"), wide, tall, &rgb).expect("written");
        }
    }
}

/// An eye that flies off has a window made now and then, not at every beat, the map whole all the while; once it stands, they are round it.
#[test]
fn an_eye_that_flies_off_has_few_windows_made() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let p = placed(3000, &pool);
    let made = p.weather();
    let mut m = map(&card, &pool, &p);
    whole(&card, &mut m, (&made, &p), (HOUR, way(0.2, 0.0)));
    let mut beat = |lon: f64| {
        let mut encoder = card.device.create_command_encoder(&Default::default());
        let n = m.beat(&card.queue, &mut encoder, (&made, &p), (HOUR, way(0.2, lon)), 1);
        card.queue.submit([encoder.finish()]);
        assert!(m.whole());
        (n, m.late())
    };
    let flown: Vec<usize> = (1..=10 * STAYS).map(|k| beat(0.1 * f64::from(k)).0).collect();
    // (Each time a window for both its hours: one of them a beat.)
    assert!(flown.iter().all(|n| *n <= 2) && flown.iter().sum::<usize>() <= 4 * 11, "{flown:?}");
    let end = 0.1 * f64::from(10 * STAYS);
    let after: Vec<(usize, bool)> = (0..2 * STAYS).map(|_| beat(end)).collect();
    assert!(after.last() == Some(&(0, false)) && after.iter().map(|a| a.0).sum::<usize>() <= 4, "{after:?}");
    let eye = way(0.2, end);
    let near = [[eye[0] as f32, eye[1] as f32, eye[2] as f32, 0.05]];
    let told = asked(&card.device, &card.queue, &m, &near).expect("asked");
    assert!(apart(&told, &own(&p, &made, HOUR, &near)) < 0.004, "{told:?}");
}

/// Round the eye each shower stands on the card where the processor has it at that very moment, between the map's hours too; with none told, the map's towers.
#[test]
fn the_showers_stand_where_the_processor_has_them() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let (d, q) = (&card.device, &card.queue);
    let p = placed(3000, &pool);
    let of = Arc::new((p.clone(), p.weather()));
    let (hours, km) = (492_688.0 + 0.37, p.mapped.map.radius_km);
    // (Where most of it towers then.)
    let ways = all_over(2000);
    let towers = own(&p, &of.1, hours, &ways);
    let most = (0..ways.len()).max_by(|a, b| towers[*a][3].total_cmp(&towers[*b][3])).expect("some");
    let eye = world::map::ways::unit([ways[most][0], ways[most][1], ways[most][2]].map(f64::from));
    let (mut round, from) = (Round::default(), Instant::now());
    while !round.whole(hours) {
        round.beat(&pool, &of, (hours, eye));
        assert!(from.elapsed().as_secs() < 60, "they do not come");
        std::thread::sleep(std::time::Duration::from_millis(1));
    }
    let took = from.elapsed();
    let mut m = map(&card, &pool, &p);
    let near: Vec<[f32; 4]> = (0..4000)
        .map(|k| {
            let (r, a) = (190.0 / km * (f64::from(k) / 4000.0).sqrt(), f64::from(k) * 2.4);
            let east = world::map::ways::unit([eye[2], 0.0, -eye[0]]);
            let north = world::map::ways::cross(eye, east);
            let d = world::map::ways::unit(std::array::from_fn(|c| eye[c] + r * (a.cos() * east[c] + a.sin() * north[c])));
            [d[0] as f32, d[1] as f32, d[2] as f32, 0.05]
        })
        .collect();
    let from = Instant::now();
    let told = loop {
        let mut encoder = d.create_command_encoder(&Default::default());
        m.rained(q, &mut encoder, round.showers(), (hours, eye), 1.0);
        m.beat(q, &mut encoder, (&of.1, &p), (hours, eye), 6);
        q.submit([encoder.finish()]);
        assert!(m.failed().is_none(), "{:?}", m.failed());
        if m.whole() && m.showers_come() {
            break asked(d, q, &m, &near).expect("asked");
        }
        assert!(from.elapsed().as_secs() < 120, "its programs do not come");
        std::thread::sleep(std::time::Duration::from_millis(1));
    };
    let (mut apart, mut cover) = (0.0, 0.0);
    for (w, t) in near.iter().zip(&told) {
        let is = under(round.showers(), km, hours, [w[0], w[1], w[2]].map(f64::from))[0];
        apart += (is - f64::from(t[3])).abs() / near.len() as f64;
        cover += is / near.len() as f64;
    }
    println!("{} showers in {took:.0?}, {cover:.3} covered, {apart:.4} apart", round.showers().len());
    // (Where to go and look at them by day: over land where they stand apart, then where they crowd.)
    let grounds = Grounds::new(&p.mapped.plan.weather, of.1.tracks.clock.season_at(hours));
    let place = |k: usize| world::other_world::lat_lon_on_planet(p.mapped.facts.seed, [ways[k][0], ways[k][1], ways[k][2]].map(f64::from)).map(f64::to_degrees);
    let by_day = |k: &usize| (-150.0..-60.0).contains(&place(*k)[1]) && grounds.at([ways[*k][0], ways[*k][1], ways[*k][2]].map(f64::from)).land > 0.9;
    for much in [0.25_f32, 0.6] {
        let of = |k: usize| (towers[k][3] - much).abs();
        let k = (0..ways.len()).filter(by_day).min_by(|a, b| of(*a).total_cmp(&of(*b))).expect("some");
        println!("towers {:.2} at {:.2} {:.2}", towers[k][3], place(k)[0], place(k)[1]);
    }
    assert!(cover > 0.02 && apart < 0.01, "{apart} apart, {cover} covered");
}

/// No world's own number stands in a program's text: every text is the build's, and the only numbers given to one as it is made are the kind of a tile and
/// whether the screen brightens.
#[test]
fn no_world_s_number_is_in_a_program() {
    for p in draw::bound::made::PROGRAMS {
        for text in [p.corners, p.pixels, p.run].into_iter().flatten() {
            for line in text.lines().filter(|l| l.trim_start().starts_with("override ")) {
                assert!(["override KIND", "override BRIGHTENS"].iter().any(|k| line.trim_start().starts_with(k)), "{}: {line}", p.name);
            }
        }
    }
}

/// How long the card takes for a face of it and for a window: in a turn asked for with `--timing` alone.
#[test]
#[ignore = "a timing"]
fn how_long_it_takes() {
    let (Some(card), pool) = (common::card(false), Pool::for_this_computer()) else { return };
    let p = placed(3000, &pool);
    let made = p.weather();
    let (mut m, eye) = (map(&card, &pool, &p), way(52.0 * RAD, 0.4));
    whole(&card, &mut m, (&made, &p), (HOUR, eye));
    // (Many hours in one go, so that the card runs at its own pace: given one at a time it stays half asleep.)
    let mut took: Vec<(f64, usize)> = (0..12)
        .map(|round| {
            let mut encoder = card.device.create_command_encoder(&Default::default());
            let made: usize = (0..40).map(|k| m.beat(&card.queue, &mut encoder, (&made, &p), (HOUR + 1.0 + f64::from(40 * round + k), eye), 6)).sum();
            let from = Instant::now();
            card.queue.submit([encoder.finish()]);
            card.device.poll(wgpu::PollType::wait_indefinitely()).expect("done");
            (from.elapsed().as_secs_f64() * 1e3, made)
        })
        .collect();
    took.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (ms, n) = took[6];
    println!("a face or a window: {:.3} ms ({n} in {ms:.1} ms)", ms / n as f64);
}
