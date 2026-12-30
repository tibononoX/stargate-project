//! Orbit mode (docs/systems/play.md, "Space"; the owner, 2026-12-26: "the jumper then shouldn't slow down but maintain its velocity, with the current hover mode
//! accelleration for fine tuning").
#![allow(clippy::unwrap_used)]
mod by_hand;

use base::sums::length;
use by_hand::{Chart, UP};
use sim::aloft::Aloft;
use sim::flying::{Beat, Flying, Here, Land, Sky, beat};
use sim::ship::{Ask, Body, FLIGHT, V3, Way};
use sim::space::{self, Which};

const DT: f64 = 1.0 / 120.0;
const EARTH: Here = Here { gravity: 9.81, radius: 6.371e6, sea: 0.0, air: None, highest: 5000.0, spin: [0.0; 3] };
const MU: f64 = EARTH.gravity * EARTH.radius * EARTH.radius;

/// Flown for so long, s, asked so; what is looked at each beat.
fn go(f: &mut Flying, ask: Ask, seconds: f64, look: &mut dyn FnMut(&Flying)) {
    go_round(f, ask, seconds, &EARTH, look);
}
/// The same round a world of its own turning.
fn go_round(f: &mut Flying, ask: Ask, seconds: f64, here: &Here, look: &mut dyn FnMut(&Flying)) {
    let bodies = [space::Body { key: Which::Home, id: Some(0), at: [0.0; 3], radius: EARTH.radius, mass: 1.0, sphere: 1e9 }];
    let sky = Sky { bodies: &bodies, axes: [[1.0, 0.0, 0.0], UP, [0.0, 0.0, 1.0]], grounds: &[] };
    let chart = Chart { at: UP, radius: EARTH.radius };
    let flat = |_: f64, _: f64| 0.0;
    let (way_to, flat_at, frame_at) = (|p: [f64; 2]| chart.way_to(p), |w: V3| chart.flat_at(w), |w: V3| chart.frame_at(w));
    let land = Land { ground: &flat, radio: &flat, stands: None, way_to: &way_to, flat_at: &flat_at, frame_at: &frame_at };
    for _ in 0..(seconds / DT) as usize {
        beat(f, &Beat { ask, throttle: ask.throttle.max(0.0), here, land: &land, sky: &sky, step: DT, flight: &FLIGHT });
        look(f);
    }
}
/// In space mode so high, going so, its drive carrying it along its nose (level, on ahead), a moment before its pilot changes its mode.
fn up_there(high: f64, v: V3, drive: f64) -> Flying {
    let mut f = Flying::new(Body { pods: Way { at: 1.0, speed: 0.0 }, ..Body::parked([0.0, high, 0.0], 0.0) }.running(true).flight_mode(true));
    f.aloft = Some(Aloft { p: [0.0, EARTH.radius + high, 0.0], v, q: [1.0, 0.0, 0.0, 0.0], w: [0.0; 3] });
    f.drive = drive;
    go(&mut f, Ask::default(), DT * 1.5, &mut |_| {});
    assert!(f.space.is_some());
    f
}
fn worth(f: &Flying) -> f64 {
    let a = f.aloft.unwrap();
    length(a.v).powi(2) / 2.0 - MU / length(a.p)
}

/// Low over a star it stays over the same ground, though the star turns by the worlds' clock: by the ground, not by the stars; from a radius over it, by the stars.
#[test]
fn a_star_carries_it() {
    let (sun, far, rate) = (6.96e8, [1.5e11, 0.0, 0.0], 1.7e-4_f64);
    let bodies = [
        space::Body { key: Which::Home, id: Some(0), at: [0.0; 3], radius: EARTH.radius, mass: 1.0, sphere: 1e9 },
        space::Body { key: Which::Sun, id: Some(1), at: far, radius: sun, mass: 333_000.0, sphere: f64::INFINITY },
    ];
    let chart = Chart { at: UP, radius: EARTH.radius };
    let flat = |_: f64, _: f64| 0.0;
    let (way_to, flat_at, frame_at) = (|p: [f64; 2]| chart.way_to(p), |w: V3| chart.flat_at(w), |w: V3| chart.frame_at(w));
    let land = Land { ground: &flat, radio: &flat, stands: None, way_to: &way_to, flat_at: &flat_at, frame_at: &frame_at };
    // (How far it went over the ground in two seconds, by where its ground was under it, beside how far the ground went by the stars.)
    let slid = |high: f64| {
        let mut f = Flying::new(Body { pods: Way { at: 1.0, speed: 0.0 }, ..Body::parked([0.0, 1e6, 0.0], 0.0) }.running(true).flight_mode(true));
        let p = [-(sun * (1.0 + high)), 0.0, 0.0];
        f.aloft = Some(Aloft { p: [far[0] + p[0], 0.0, 0.0], v: [0.0; 3], q: [1.0, 0.0, 0.0, 0.0], w: [0.0; 3] });
        f.far = Some(sim::drive::Far { of: Which::Sun, a: Aloft { p, ..f.aloft.unwrap() } });
        let mut at = Vec::new();
        for i in 0..240 {
            let (s, c) = (rate * f64::from(i) * DT).sin_cos();
            let ground = [[c, 0.0, -s], [-s, 0.0, -c], UP];
            let sky = Sky { bodies: &bodies, axes: [[1.0, 0.0, 0.0], UP, [0.0, 0.0, 1.0]], grounds: &[(Which::Sun, ground)] };
            beat(&mut f, &Beat { ask: Ask::default(), throttle: 0.0, here: &EARTH, land: &land, sky: &sky, step: DT, flight: &FLIGHT });
            let p = f.far.unwrap().a.p;
            at.push(ground.map(|g| (g[0] * p[0] + g[1] * p[1] + g[2] * p[2]) / length(p)));
        }
        let (a, b) = (at[1], at[239]);
        length([a[0] - b[0], a[1] - b[1], a[2] - b[2]]) / (rate * 238.0 * DT)
    };
    let all = [0.001, 0.09, 0.3, 1.0].map(slid);
    println!("over the ground, a share of its turning: {all:?}");
    assert!(all[0] < 0.01 && all[1] < 0.01 && (0.2..0.8).contains(&all[2]) && (all[3] - 1.0).abs() < 0.01, "{all:?}");
}

/// Out of flight mode in space its pods come in and it goes on as it went, for a quarter of an hour, round the world: what its drive gave it is its own.
#[test]
fn it_keeps_its_speed() {
    let round = (MU / (EARTH.radius + 4.0e5)).sqrt();
    let mut f = up_there(4.0e5, [0.0, 0.0, round], 0.0);
    let (own, drive) = (length(f.aloft.unwrap().v), f.drive);
    f.other_mode(true);
    assert!(f.orbits && !f.ship.flies);
    // (What its drive had given it by then is its own from the first beat.)
    go(&mut f, Ask::default(), DT * 1.5, &mut |_| {});
    let (was, had) = (worth(&f), length(f.aloft.unwrap().v));
    println!("{own:.2} m/s its own and {drive:.2} by its drive, a beat on {had:.2}");
    assert!((own + drive - had).abs() < 0.5);
    let mut off = 0.0_f64;
    go(&mut f, Ask::default(), 900.0, &mut |f| off = off.max((length(f.aloft.unwrap().v) - had).abs()));
    println!(
        "round at {had:.1} m/s: {off:.2} m/s off at the most in 900 s, its worth {:.2e} of itself off, {:.1} km up",
        worth(&f) / was - 1.0,
        (length(f.aloft.unwrap().p) - EARTH.radius) / 1e3
    );
    assert!(f.orbits && off < 5.0 && (worth(&f) / was - 1.0).abs() < 1e-4 && f.ship.pods.at < 0.01);
    // (Its drive's part with it, at once and all of it: faster than any orbit there holds.)
    let mut f = up_there(4.0e5, [0.0, 0.0, 1000.0], 30_000.0);
    let had = length(f.goes(EARTH.spin).unwrap());
    f.other_mode(true);
    go(&mut f, Ask::default(), 5.0, &mut |_| {});
    let has = length(f.goes(EARTH.spin).unwrap());
    println!("{had:.0} m/s with its drive, 5 s on {has:.0}");
    assert!(f.drive == 0.0 && (has - had).abs() < 20.0);
}
/// With a fine hand on its throttle (the owner, 2026-12-27: "it should damp your accelleration from your main thrusters") it comes to an orbit's speed in half a
/// minute or more, not at once, the more slowly the less it is open, and slows as evenly; from a trip's speed it is slowed to near an orbit's as ever.
#[test]
fn a_fine_hand_on_its_throttle() {
    let round = (MU / (EARTH.radius + 1.0e6)).sqrt();
    let of = |fine: bool, throttle: f64, drive: f64, seconds: f64| {
        let mut f = up_there(1.0e6, [0.0, 0.0, 1_000.0], drive);
        f.fine = fine;
        let mut most = (0.0_f64, length(f.goes(EARTH.spin).unwrap()));
        go(&mut f, Ask { throttle, ..Ask::default() }, seconds, &mut |f| {
            let v = length(f.goes(EARTH.spin).unwrap());
            most = (most.0.max((v - most.1).abs() / DT), v);
        });
        [most.1, most.0]
    };
    let [[fast, _], [fine, hard], [less, soft]] = [of(false, 1.0, 0.0, 10.0), of(true, 1.0, 0.0, 10.0), of(true, 0.2, 0.0, 10.0)];
    println!("a round orbit {round:.0} m/s; 10 s on: {fast:.0} m/s as ever; {fine:.0} finely, {:.0} m/s² at the most; at a fifth {less:.0}, {soft:.0} m/s²", hard);
    assert!(fast > 3.0 * round && fine < 0.6 * round && fine > 1_000.0 + 0.1 * round && less < fine);
    let [slowed, hard] = of(true, 0.0, 6_000.0, 5.0);
    println!("let go at 7,000 m/s: 5 s on {slowed:.0} m/s, {hard:.0} m/s² at the most");
    assert!(slowed > 4_500.0 && slowed < 6_900.0);
    let [came, _] = of(true, 0.0, 3.0e6, 15.0);
    println!("from 3,000 km/s, let go: 15 s on {came:.0} m/s");
    assert!(came < 3.0 * round);
}
/// Asked ahead for a second it gains what hover's push gives in one, and keeps it once let go.
#[test]
fn a_push_is_kept() {
    let round = (MU / (EARTH.radius + 4.0e5)).sqrt();
    let of = |throttle: f64| {
        let mut f = up_there(4.0e5, [0.0, 0.0, round], 0.0);
        f.other_mode(true);
        go(&mut f, Ask::default(), 6.0, &mut |_| {});
        go(&mut f, Ask { throttle, ..Ask::default() }, 1.0, &mut |_| {});
        go(&mut f, Ask::default(), 1.0, &mut |_| {});
        let soon = length(f.aloft.unwrap().v);
        go(&mut f, Ask::default(), 5.0, &mut |_| {});
        [soon, length(f.aloft.unwrap().v)]
    };
    let ([none, _], [soon, late], [back, _]) = (of(0.0), of(1.0), of(-1.0));
    println!("ahead for a second: {:.1} m/s more, 5 s on {:.1}; back: {:.1}", soon - none, late - none, back - none);
    assert!((10.0..80.0).contains(&(soon - none)) && (late - soon).abs() < 2.0 && back < none - 5.0);
}
/// Its mode changed in the air it hovers, and slows; bringing itself in, it hovers in space too.
#[test]
fn in_the_air_it_hovers() {
    let mut f = Flying::new(Body { v: [0.0, 0.0, 400.0], ..Body::parked([0.0, 3000.0, 0.0], 0.0) }.running(true).flight_mode(true));
    f.ship.asleep = false;
    go(&mut f, Ask { throttle: 0.8, ..Ask::default() }, 6.0, &mut |_| {});
    f.other_mode(true);
    assert!(!f.orbits);
    go(&mut f, Ask::default(), 15.0, &mut |_| {});
    assert!(length(f.ship.v) < 5.0, "{:?}", f.ship.v);
    let mut f = up_there(4.0e5, [0.0; 3], 0.0);
    f.other_mode(false);
    go(&mut f, Ask::default(), 20.0, &mut |_| {});
    assert!(!f.orbits && length(f.aloft.unwrap().v) < 5.0);
}
/// Going straight at a world, however fast, it is not driven into it: it comes into its air no faster than it can stop from, and hovers there.
#[test]
fn it_does_not_run_into_a_world() {
    for (high, fast) in [(1.0e8, 2.0e7), (2.0e6, 6.0e4), (3.0e5, 6.0e4)] {
        let mut f = up_there(high, [0.0, -fast, 0.0], 0.0);
        f.other_mode(true);
        let (mut lowest, mut came) = (f64::INFINITY, 0.0);
        go(&mut f, Ask::default(), 400.0, &mut |f| {
            let speed = f.goes(EARTH.spin).map_or(length(f.ship.v), length);
            if f.orbits {
                came = speed;
            }
            lowest = lowest.min(f.ship.at[1]);
        });
        println!("from {:.0} km up at {fast:.0} m/s: into the air at {came:.0} m/s, the lowest {:.1} km, then {:.1} m/s", high / 1e3, lowest / 1e3, length(f.ship.v));
        assert!(lowest > 1000.0 && length(f.ship.v) < 100.0);
    }
}
/// However fast it goes, wherever its nose points and however its world turns, nobody pushing it: it gains no speed but by falling.
#[test]
fn it_gains_no_speed_by_itself() {
    let mut worst = (0.0, String::new());
    for spin in [0.0, 5.3e-5] {
        let here = Here { spin: [0.0, 0.0, spin], ..EARTH };
        for tilt in [-0.6, -0.1, -0.02, 0.0, 0.02, 0.1, 0.6_f64] {
            for fast in [500.0, 3000.0, 6700.0, 9000.0, 23_000.0, 70_000.0] {
                let mut f = up_there(4.0e5, [0.0, 0.0, fast], 0.0);
                f.other_mode(true);
                let (s, c) = (tilt / 2.0).sin_cos();
                f.aloft.as_mut().unwrap().q = [c, s, 0.0, 0.0];
                go_round(&mut f, Ask::default(), DT * 1.5, &here, &mut |_| {});
                let was = worth(&f);
                go_round(&mut f, Ask::default(), 4.0, &here, &mut |_| {});
                let more = (worth(&f) - was) / fast;
                let told = format!("turning {spin:.0e}, its nose {tilt} up or down, at {fast:.0} m/s: {more:.1} m/s more in 4 s");
                if more > 10.0 {
                    println!("{told}");
                }
                if more > worst.0 {
                    worst = (more, told);
                }
            }
        }
    }
    assert!(worst.0 < 25.0, "{}", worst.1);
}
/// Slowed in flight mode and its mode changed as it slows: what its engines did as its drive let go of it is over at once.
#[test]
fn its_slowing_ends_with_its_mode() {
    let mut most = 0.0_f64;
    for (slows, asks) in [(0.5, 0.0), (1.0, 0.0), (2.0, 0.02), (0.3, 0.3)] {
        let mut f = up_there(4.0e5, [0.0, 0.0, 180.0], 0.0);
        go(&mut f, Ask { throttle: 0.3, ..Ask::default() }, 8.0, &mut |_| {});
        let fast = length(f.goes(EARTH.spin).unwrap());
        go(&mut f, Ask { throttle: asks, ..Ask::default() }, slows, &mut |_| {});
        f.other_mode(true);
        go(&mut f, Ask::default(), DT * 1.5, &mut |_| {});
        let (was, had) = (worth(&f), length(f.aloft.unwrap().v));
        go(&mut f, Ask::default(), 5.0, &mut |_| {});
        let more = (worth(&f) - was) / had;
        println!("{fast:.0} m/s, asked {asks} for {slows} s: {had:.0} m/s as its mode changed, {more:.1} m/s more 5 s on");
        most = most.max(more.abs());
    }
    assert!(most < 25.0);
}
/// Come fast at a world in orbit mode, turned away from it and put back in flight mode: it is not run into, whatever its throttle.
#[test]
fn turned_round_it_does_not_run_into_a_world() {
    // (Turned right round, and only so far as past its side, or short of it.)
    let ways = [(1.0e7, 0.0), (1.0e7, 1.0), (1.0e8, 0.0), (1.0e8, 1.0), (3.0e6, 1.0)].into_iter().flat_map(|(h, t)| [180.0_f64, 110.0, 75.0].map(|a| (h, t, a)));
    for (high, throttle, turned) in ways {
        // (As fast as it may come there, and somewhat more.)
        let mut f = up_there(high, [0.0, -high / 6.0, 0.0], 0.0);
        f.other_mode(true);
        go(&mut f, Ask::default(), 0.5, &mut |_| {});
        // (Its nose from straight down, -90 of pitch, so far round.)
        let (s, c) = ((turned - 90.0).to_radians() / 2.0).sin_cos();
        f.aloft.as_mut().unwrap().q = [c, -s, 0.0, 0.0];
        go(&mut f, Ask::default(), 0.1, &mut |_| {});
        let came = length(f.aloft.unwrap().v);
        f.other_mode(true);
        let mut lowest = f64::INFINITY;
        go(&mut f, Ask { throttle, ..Ask::default() }, 90.0, &mut |f| lowest = lowest.min(f.aloft.map_or(f.ship.at[1], |a| length(a.p) - EARTH.radius)));
        println!("from {:.0} km up at {:.0} km/s, turned {turned}, throttle {throttle}: the lowest {:.1} km", high / 1e3, came / 1e3, lowest / 1e3);
        assert!(lowest > 2000.0);
    }
}
/// Going by a world it does not meet, however fast, it keeps its speed but for what the pull does.
#[test]
fn going_by_a_world_it_keeps_its_speed() {
    let mut f = up_there(9.0 * EARTH.radius, [3.0e4, -9.5e4, 0.0], 0.0);
    f.other_mode(true);
    go(&mut f, Ask::default(), DT * 1.5, &mut |_| {});
    let (was, had, mut lowest) = (worth(&f), length(f.aloft.unwrap().v), f64::INFINITY);
    go(&mut f, Ask::default(), 1300.0, &mut |f| lowest = lowest.min(length(f.aloft.unwrap().p) / EARTH.radius));
    println!("by at {lowest:.2} radii, {:.0} m/s before and {:.0} after", had, length(f.aloft.unwrap().v));
    assert!((2.0..4.0).contains(&lowest) && (worth(&f) / was - 1.0).abs() < 1e-3);
}
