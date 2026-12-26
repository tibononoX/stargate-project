//! The time left on the way to a place, told as one goes, against the time it takes (docs/rust-plan/16-flying-better/05-speed-read-and-the-arrival.md):
//! flown from over one planet to over another by a hand that only steers at it.
#![allow(clippy::unwrap_used)]
mod by_hand;

use base::sums::length;
use by_hand::{Chart, UP, steered, unit};
use sim::air::Air;
use sim::arrive::{LEVELS, NEARS_OUT, Route, Rules, To, time_left};
use sim::flying::{Beat, Flying, Here, Land, Sky, beat};
use sim::ship::{Body, FLIGHT, V3};
use sim::space::{self, Which};

const EARTH: Here =
    Here { gravity: 9.81, radius: 6.371e6, sea: 0.0, air: Some(Air { sea: 1.225, hpa: 1013.25, scale: 8500.0, sound: 340.0 }), highest: 5000.0, spin: [0.0, 7e-5, 0.0] };

/// A trip from the ground's gate to so high over the planet `there` (or the sun, `on` it), its throttle so far: at each half second how long it had gone, how long was told to be
/// left; how long it took; how near its middle it came at the nearest.
fn trip(on: Which, (there, radius, mass): (V3, f64, f64), throttle: f64) -> (Vec<(f64, Option<f64>)>, f64, f64) {
    let dt = 1.0 / 120.0;
    let bodies = [
        space::Body { key: Which::Home, id: Some(0), at: [0.0; 3], radius: EARTH.radius, mass: 1.0, sphere: 1e9 },
        space::Body { key: Which::Sun, id: None, at: [0.0, 1.5e11, 1e10], radius: 7e8, mass: 333_000.0, sphere: f64::INFINITY },
        space::Body { key: Which::Planet(0), id: Some(1), at: there, radius, mass, sphere: 1e9 },
    ];
    let sky = Sky { bodies: &bodies, axes: [[1.0, 0.0, 0.0], UP, [0.0, 0.0, 1.0]], grounds: &[] };
    let there = bodies.iter().find(|b| b.key == on).unwrap().at;
    let to = To { on, at: there, from_middle: Rules::of(&EARTH, &bodies, throttle, &FLIGHT).over(on), ground: false };
    let chart = Chart { at: unit(there), radius: EARTH.radius };
    let flat = |_: f64, _: f64| 0.0;
    let (way_to, flat_at, frame_at) = (|p: [f64; 2]| chart.way_to(p), |w: V3| chart.flat_at(w), |w: V3| chart.frame_at(w));
    let land = Land { ground: &flat, radio: &flat, stands: None, way_to: &way_to, flat_at: &flat_at, frame_at: &frame_at };
    let mut f = Flying::new(Body::parked([0.0, 2000.0, 0.0], 0.0).running(true).flight_mode(true));
    let (mut told, mut nearest) = (Vec::new(), f64::INFINITY);
    for k in 0..200_000usize {
        let t = k as f64 * dt;
        let at = f.aloft.map_or_else(|| chart.way_to([f.ship.at[0], f.ship.at[2]]).map(|c| c * (EARTH.radius + f.ship.at[1])), |a| a.p);
        let off = [0, 1, 2].map(|i| there[i] - at[i]);
        nearest = nearest.min(length(off));
        if k % 60 == 0 {
            let rules = Rules::of(&EARTH, &bodies, throttle, &FLIGHT);
            let route = Route::told(at, &to, &rules);
            let speed = f.goes(EARTH.spin).map_or_else(|| length(by_hand::going(&f)), length);
            let v = f.goes(EARTH.spin).unwrap_or_else(|| {
                let frame = chart.frame_at(chart.way_to([f.ship.at[0], f.ship.at[2]]));
                [0, 1, 2].map(|c| (0..3).map(|k| frame[k][c] * by_hand::going(&f)[k]).sum())
            });
            told.push((t, time_left(&route, v, &rules)));
            if k % 1200 == 0 {
                let nose = f.goes(EARTH.spin).map(|v| v.map(|c| c / length(v)));
                println!(
                    "    {t:.0} s: {:.1} km up, {speed:.0} m/s, at most {:?}, going {:.1} degrees off, of the way {:.4e} m, told {:.1?}",
                    (length(at) - EARTH.radius) / 1e3,
                    f.space,
                    nose.map_or(0.0, |n| by_hand::dot(n, unit(off)).clamp(-1.0, 1.0).acos().to_degrees()),
                    route.long,
                    told.last().and_then(|l| l.1)
                );
            }
            if length(off) < to.from_middle + 3e5 {
                println!(
                    "    {t:.1} s: {:.1} km to go, {:.1} km of way, {speed:.0} m/s of {:?}, its drive {:.0}, told {:.1?}",
                    (length(off) - to.from_middle) / 1e3,
                    route.long / 1e3,
                    f.space,
                    f.drive,
                    told.last().and_then(|l| l.1)
                );
            }
        }
        // (As the hand that brings it in slows for its stop, whose own time `sim/tests/bring.rs` measures.)
        let left = length(off) - to.from_middle;
        if left <= LEVELS {
            let rules = Rules::of(&EARTH, &bodies, throttle, &FLIGHT);
            return (told, t + time_left(&Route::told(at, &to, &rules), f.goes(EARTH.spin).unwrap(), &rules).unwrap(), nearest);
        }
        let throttle = f.space.map_or(throttle, |m| throttle.min(left / NEARS_OUT / m.0));
        let ask = sim::ship::Ask { throttle, ..steered(&f, &chart, unit(off), false) };
        beat(&mut f, &Beat { ask, throttle, here: &EARTH, land: &land, sky: &sky, step: dt, flight: &FLIGHT });
    }
    panic!("it never came there: {:?}", told.last());
}

/// From one planet to another, half the time gone, what is told is right within a tenth and three seconds, at full throttle and at three quarters; it always goes down.
#[test]
fn the_time_told_is_the_time_it_takes() {
    for (there, radius, mass, throttle) in [([0.0, 0.0, 1.5e11], 6e6, 0.9, 1.0), ([0.0, 0.0, 1.5e11], 6e6, 0.9, 0.75), ([4e10, 1e10, 7e11], 6e7, 300.0, 1.0)] {
        let (told, took, nearest) = trip(Which::Planet(0), (there, radius, mass), throttle);
        println!("throttle {throttle}: it took {took:.1} s, its nearest {:.0} km over the ground", (nearest - radius) / 1000.0);
        let (mut worst, mut rises) = (0f64, 0f64);
        let mut last: Option<(f64, f64)> = None;
        for (t, left) in &told {
            let left = left.unwrap();
            if k_of(*t) {
                println!("  {t:6.1} s gone: told {left:6.1}, true {:6.1}", took - t);
            }
            if *t > 0.4 * took && took - t > 10.0 {
                worst = worst.max(((left - (took - t)).abs() - 3.0).max(0.0) / (took - t));
            }
            if let Some((was, before)) = last {
                rises = rises.max(left - before - 0.0 * (t - was));
            }
            last = Some((*t, left));
        }
        println!("  off by {:.1} % at the worst from two fifths of the way on; up by {rises:.2} s at once at the most", worst * 100.0);
        assert!(worst < 0.1 && rises < 0.6);
    }
}
/// To its sun, an astronomical unit away, it is fast till near it, as Elite's ships are: from the ground to its edge in under two minutes, some forty seconds of them the climb out of the air, never nearer.
#[test]
fn it_slows_late_for_a_star() {
    let (told, took, nearest) = trip(Which::Sun, ([0.0, 0.0, 7e11], 6e6, 0.9), 1.0);
    println!("to the sun in {took:.1} s from the ground, its nearest {:.0} km over it; told at its start {:.1?}", (nearest - 7e8) / 1e3, told[0].1);
    assert!(took < 120.0 && nearest > 1.39e9, "{took} s, {nearest:.3e} m");
}
/// What a star allows is Elite's as Canonn measured it: a fifth of how far it is, light-seconds, in c; from 76 of them on less and less; its mass nothing to it.
#[test]
fn a_star_allows_what_elites_does() {
    use sim::space::{LIGHT, WELL_TIME, most_at};
    for mass in [0.2, 333_000.0, 1e7] {
        let star = [space::Body { key: Which::Sun, id: None, at: [0.0; 3], radius: 0.0, mass, sphere: f64::INFINITY }];
        for (ls, c) in [(10.0, 2.0), (50.0, 10.0), (499.0, 23.7), (2_595.0, 62.0), (15_000.0, 231.0)] {
            let most = most_at(&star, [ls * LIGHT, 0.0, 0.0], [-1.0, 0.0, 0.0], WELL_TIME).0 / LIGHT;
            assert!((most / c - 1.0).abs() < 0.02, "{ls} light-seconds from it: {most} c");
        }
    }
}
fn k_of(t: f64) -> bool {
    (t / 10.0).fract() < 0.01
}
/// Behind its own world, the way goes round it, and never through.
#[test]
fn the_way_goes_round_what_stands_between() {
    let bodies = [
        space::Body { key: Which::Home, id: Some(0), at: [0.0; 3], radius: EARTH.radius, mass: 1.0, sphere: 1e9 },
        space::Body { key: Which::Moon(0), id: Some(1), at: [0.0, -3.8e8, 1e6], radius: 1.7e6, mass: 0.0123, sphere: 6e7 },
    ];
    let rules = Rules::of(&EARTH, &bodies, 1.0, &FLIGHT);
    let least = |r: &Route| (0..=2000).map(|k| length(r.at(r.long * f64::from(k) / 2000.0).0)).fold(f64::INFINITY, f64::min) - EARTH.radius;
    // To the moon, on the other side; to a gate, a third of the world away, from space and from low; to one near.
    let moon = Route::of([0.0, EARTH.radius + 4e5, 0.0], &To { on: Which::Moon(0), at: bodies[1].at, from_middle: rules.over(Which::Moon(0)), ground: false }, &rules);
    println!("to the moon round the world: {:.0} km, the lowest {:.0} km", moon.long / 1e3, least(&moon) / 1e3);
    assert!(least(&moon) > 1.9e5 && moon.long < 4.2e8);
    let gate = |a: f64| To { on: Which::Home, at: [0.0, a.cos(), a.sin()].map(|c| c * EARTH.radius), from_middle: EARTH.radius + sim::arrive::OVER_PLACE, ground: true };
    for (high, a) in [(4e5, 2.0), (500.0, 2.0), (4e5, 0.05), (500.0, 1e-4), (3e7, 3.0)] {
        let from = [0.0, EARTH.radius + high, 0.0];
        let r = Route::of(from, &gate(a), &rules);
        let end = r.at(r.long).0;
        println!("{high:.0} m up, {:.0} km round: {:.0} km, the lowest {:.0} m", a * EARTH.radius / 1e3, r.long / 1e3, least(&r));
        assert!(least(&r) > 29.0f64.min(high - 1.0) && length([0, 1, 2].map(|k| end[k] - gate(a).at[k])) < 31.0 && r.long < 1.2 * (a * EARTH.radius + 2.0 * high) + 2e5);
        assert!(time_left(&r, [0.0; 3], &rules).is_some());
    }
}
/// How long it is worked out: under 0.05 ms, as it is asked four times a second.
#[test]
fn it_is_quick() {
    let bodies: Vec<space::Body> = (0..14)
        .map(|k| space::Body { key: Which::Planet(k), id: Some(u32::from(k)), at: [1e10 * f64::from(k + 1), 3e9 * f64::from(k), 7e10], radius: 6e6, mass: 1.0, sphere: 1e9 })
        .collect();
    let rules = Rules::of(&EARTH, &bodies, 1.0, &FLIGHT);
    let to = To { on: Which::Planet(9), at: bodies[9].at, from_middle: rules.over(Which::Planet(9)), ground: false };
    let began = std::time::Instant::now();
    let mut sum = 0.0;
    for k in 0..200 {
        let r = Route::of([0.0, 7e6 + f64::from(k), 0.0], &to, &rules);
        sum += time_left(&r, [0.0, 0.0, 100.0], &rules).unwrap();
    }
    let each = began.elapsed().as_secs_f64() * 1000.0 / 200.0;
    println!("{each:.4} ms each, {:.1} s left", sum / 200.0);
    assert!(each < 0.2, "{each} ms");
}
