//! Flying low (docs/systems/flying-low.md; ticket 137), over made-up ground: bumps are not felt, hills are gone over with no jolt and never touched, straight on, turning
//! and speeding; beside it, today's flight in the web game, as measured when the ticket was opened.
#![allow(clippy::unwrap_used)]
use std::cell::Cell;
use std::f64::consts::TAU;

use base::sums::length;
use sim::ship::{Ask, Body, FLIGHT, Flight, STANDS, Way, World, flown};

const DT: f64 = 1.0 / 120.0;

/// Waves so high, m, so long, from and to, m, so many of them, laid any way.
fn waves(high: f64, long: [f64; 2], many: usize, seed: u32) -> impl Fn(f64, f64) -> f64 {
    let mut s = seed;
    let mut any = move || {
        s = s.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        f64::from(s) / 4_294_967_296.0
    };
    let all: Vec<[f64; 3]> = (0..many)
        .map(|_| {
            let k = TAU / (long[0] * (long[1] / long[0]).powf(any()));
            let way = any() * TAU;
            [k * way.cos(), k * way.sin(), any() * TAU]
        })
        .collect();
    let each = high / (many as f64 / 2.0).sqrt();
    move |x, z| each * all.iter().map(|[a, b, c]| (a * x + b * z + c).sin()).sum::<f64>()
}

/// What it is like over such ground, pressed down to it, for a minute: its up and down, m/s² (in the middle of all beats, one beat in a hundred, the most); the least height it
/// keeps, m, and the mean; how many looks at the land a beat.
struct Ride {
    mean: f64,
    rough: f64,
    most: f64,
    least: f64,
    height: f64,
    looks: f64,
}
/// In flight, 9 m over the ground, going so fast.
fn begun(land: &dyn Fn(f64, f64) -> f64, speed: f64) -> Body {
    Body {
        at: [0.0, land(0.0, 0.0) + STANDS + 9.0, 0.0],
        v: [0.0, 0.0, speed],
        flies: true,
        on: true,
        drive: 1.0,
        pods: Way { at: 1.0, speed: 0.0 },
        asleep: false,
        touching: false,
        ..Body::parked([0.0; 3], 0.0)
    }
}
fn ride(land: &dyn Fn(f64, f64) -> f64, f: &Flight, speed: &dyn Fn(f64) -> f64, turn: &dyn Fn(f64) -> f64) -> Ride {
    let looks = Cell::new(0_u32);
    let radio = |x: f64, z: f64| {
        looks.set(looks.get() + 1);
        land(x, z)
    };
    let world = World { radio: Some(&radio), ..World::plain(9.81, land) };
    let mut b = begun(land, speed(0.0));
    let (mut pushes, mut least, mut height) = (Vec::new(), f64::INFINITY, 0.0);
    let beats = 60 * 120;
    for k in 0..beats {
        let t = f64::from(k) * DT;
        let was = b.v[1];
        let throttle = ((speed(t) - f.least) / (f.open.forward - f.least)).clamp(0.0, 1.0);
        b = flown(&b, &Ask { throttle, yaw: turn(t), lift: -0.5, ..Ask::default() }, &world, DT, f);
        if t > 5.0 {
            pushes.push(((b.v[1] - was) / DT).abs());
            let over = b.height_over(land);
            least = least.min(over);
            height += over;
        }
    }
    pushes.sort_by(f64::total_cmp);
    let n = pushes.len();
    assert!(length(b.v).is_finite());
    Ride {
        mean: pushes.iter().sum::<f64>() / n as f64,
        rough: pushes[n * 99 / 100],
        most: pushes[n - 1],
        least,
        height: height / n as f64,
        looks: f64::from(looks.get()) / f64::from(beats),
    }
}

#[test]
fn low_over_rough_ground_it_does_not_jolt() {
    let (bumps, hills, small) = (waves(0.7, [10.0, 60.0], 24, 3), waves(25.0, [300.0, 1500.0], 14, 5), waves(12.0, [120.0, 500.0], 14, 9));
    let rolling = |x: f64, z: f64| hills(x, z) + bumps(x, z);
    let rough = |x: f64, z: f64| rolling(x, z) + small(x, z);
    let ridges = |x: f64, z: f64| 40.0 * (1.0 - (((z + 0.4 * x).rem_euclid(700.0)) - 350.0).abs() / 60.0).max(0.0);
    let lands: [(&str, &dyn Fn(f64, f64) -> f64); 4] = [("bumps of 1 m", &bumps), ("rolling hills", &rolling), ("rough hills", &rough), ("ridges", &ridges)];
    let speeds: [(&str, &dyn Fn(f64) -> f64); 3] = [("54 m/s", &|_| 54.0), ("200 m/s", &|_| 200.0), ("30 to 400 m/s", &|t| 215.0 - 185.0 * (t * 0.25).cos())];
    let turns: [(&str, &dyn Fn(f64) -> f64); 3] = [("straight on", &|_| 0.0), ("round", &|_| 0.25), ("from side to side", &|t| 0.5 * (t * 0.9).sin())];
    let (mut wrong, mut hilly) = (Vec::new(), [[0.0; 2]; 2]);
    for (land, g) in lands {
        for (fast, speed) in speeds {
            for (way, turn) in turns {
                let [now, was] = [FLIGHT, FLIGHT.stiff()].map(|f| ride(g, &f, speed, turn));
                let say = |r: &Ride| format!("{:.1} {:.0} {:.0}, {:.1} m at the least, {:.0} in the middle, {:.0} looks", r.mean, r.rough, r.most, r.least, r.height, r.looks);
                println!("{:<46} {:<62} today's {}", format!("{land}, {fast}, {way}:"), say(&now), say(&was));
                let flat = land.starts_with("bumps");
                if !flat {
                    hilly = [[hilly[0][0] + now.mean, hilly[0][1] + now.rough], [hilly[1][0] + was.mean, hilly[1][1] + was.rough]];
                }
                // (Over bumps 3 m/s² but one beat in a hundred; the ground never touched, nor come nearer to than today's comes.)
                if now.least < was.least.min(4.0).max(1.0) || flat && (now.mean > 0.8 || now.rough > 3.5) {
                    wrong.push(format!("{land}, {fast}, {way}"));
                }
            }
        }
    }
    println!("over all the hills, the mean of what each is like: {:.1?}, today's {:.1?}", hilly[0].map(|x| x / 27.0), hilly[1].map(|x| x / 27.0));
    assert!(wrong.is_empty(), "{wrong:?}");
    assert!(hilly[0][0] < 0.8 * hilly[1][0] && hilly[0][1] < 0.8 * hilly[1][1], "over hills it is gentler than today's");
}

/// Flight begun half a second before a rise of 20 m, which nothing had told of: over it, and not thrown far up.
#[test]
fn a_rise_seen_late_does_not_throw_it_up() {
    for ahead in [27.0, 54.0, 100.0] {
        let land = |_: f64, z: f64| 20.0 * ((z - ahead) / 4.0).clamp(0.0, 1.0);
        let world = World::plain(9.81, &land);
        let [now, was] = [FLIGHT, FLIGHT.stiff()].map(|f| {
            let mut b = begun(&land, 54.0);
            let (mut least, mut most) = (f64::INFINITY, 0.0_f64);
            for _ in 0..8 * 120 {
                b = flown(&b, &Ask { throttle: 0.025, lift: -0.5, ..Ask::default() }, &world, DT, &f);
                (least, most) = (least.min(b.height_over(&land)), most.max(b.at[1] - STANDS - 20.0));
            }
            [least, most]
        });
        println!("a rise of 20 m, {ahead} m ahead: {:.1} m at the least, {:.1} over it at the most; today's {:.1}, {:.1}", now[0], now[1], was[0], was[1]);
        assert!(now[0] > 1.0_f64.min(was[0]) && now[1] < 40.0, "{ahead} m ahead: {now:?}");
    }
}

/// Braked from 400 m/s to 30 over rims one behind another, each a little lower: none is hidden by the one before it.
#[test]
fn braked_hard_it_sees_each_rim() {
    let land = |_: f64, z: f64| {
        let k = (z / 75.0).round();
        (40.0 - 0.5 * k.rem_euclid(5.0)) * (1.0 - (z - 75.0 * k).abs() / 14.0).max(0.0)
    };
    let world = World::plain(9.81, &land);
    let [now, was] = [FLIGHT, FLIGHT.stiff()].map(|f| {
        let mut least = f64::INFINITY;
        for fast in 0..12 {
            let mut b = begun(&land, 400.0);
            b.at[1] += 60.0;
            for k in 0..30 * 120 {
                let throttle = if k < 360 + 7 * fast { 0.38 } else { 0.0 };
                b = flown(&b, &Ask { throttle, lift: if k < 360 { 0.0 } else { -1.0 }, ..Ask::default() }, &world, DT, &f);
                least = least.min(b.height_over(&land));
            }
        }
        least
    });
    println!("braked over rims: {now:.1} m at the least, today's {was:.1}");
    assert!(now > 3.0, "{now}");
}
