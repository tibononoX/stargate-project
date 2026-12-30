//! The phase's measure, for the jumper: from the ground by its gate up through the air, into space mode, out among the stars, to a moon that
//! carries it, over to that moon's own frame, down and landed on it; a hand that only steers at where it wants to go (`Pilot`). Flown twice,
//! it ends at the same place to the bit.
#![allow(clippy::unwrap_used)]
mod by_hand;

use base::sums::length;
use by_hand::{Chart, UP, cross, steered, unit};
use sim::air::Air;
use sim::aloft::Aloft;
use sim::drive::{GM_EARTH, ground_frame_of, turned_about};
use sim::flying::{Beat, Flying, Here, Land, Sky, beat};
use sim::near::{May, Near, Own, worlds_near};
use sim::ship::{Ask, Body, FLIGHT, V3};
use sim::space::{self, Which};

struct Flown {
    last: Body,
    stages: [bool; 5],
    beats: usize,
    said: Vec<String>,
}
fn flight() -> Flown {
    let dt = 1.0 / 120.0;
    let earth = Here { gravity: 9.81, radius: 6.371e6, sea: -10.0, air: Some(Air { sea: 1.225, hpa: 1013.25, scale: 8500.0, sound: 340.0 }), highest: 5000.0, spin: [1e-5, 7e-5, 0.0] };
    let moon_mass = 0.0123;
    let luna = Here { gravity: (GM_EARTH * moon_mass) / (1.737e6 * 1.737e6), radius: 1.737e6, sea: 0.0, air: None, highest: 0.0, spin: [0.0, 2.6e-6, 0.0] };
    let axes = [[1.0, 0.0, 0.0], UP, [0.0, 0.0, 1.0]];
    let (moon_from, moon_goes) = (unit([0.5, 0.8, 0.33]).map(|c| c * 3.0e8), [300.0, -100.0, 800.0]);
    let moon_at = |t: f64| [0, 1, 2].map(|k| moon_from[k] + moon_goes[k] * t);
    let sun = space::Body { key: Which::Sun, id: None, at: [1.5e11, 2e10, 0.0], radius: 7e8, mass: 333_000.0, sphere: f64::INFINITY };
    let grounds = [(Which::Moon(0), ground_frame_of(UP, [1.0, 0.0, 0.0]))];
    let mut chart = Chart { at: UP, radius: earth.radius };
    let flat = |_: f64, _: f64| 0.0;
    let mut f = Flying::new(Body::parked([0.0; 3], 0.3));
    let (mut here, mut throttle, mut on_moon) = (earth, 0.0, false);
    let mut out = Flown { last: f.ship, stages: [false; 5], beats: 0, said: Vec::new() };
    let mut near: Vec<Near> = Vec::with_capacity(8);
    for k in 0..400_000usize {
        let t = k as f64 * dt;
        let moon = moon_at(t);
        let bodies = if on_moon {
            vec![space::Body { key: Which::Home, id: Some(1), at: [0.0; 3], radius: luna.radius, mass: moon_mass, sphere: 6e7 }, space::Body { at: [sun.at[0] - moon[0], sun.at[1] - moon[1], sun.at[2] - moon[2]], ..sun }, space::Body { key: Which::Planet(0), id: Some(0), at: moon.map(|c| -c), radius: earth.radius, mass: 1.0, sphere: 1e9 }]
        } else {
            vec![space::Body { key: Which::Home, id: Some(0), at: [0.0; 3], radius: earth.radius, mass: 1.0, sphere: 1e9 }, sun, space::Body { key: Which::Moon(0), id: Some(1), at: moon, radius: luna.radius, mass: moon_mass, sphere: 0.0 }]
        };
        let sky = Sky { bodies: &bodies, axes, grounds: if on_moon { &[] } else { &grounds } };
        let (way_to, flat_at, frame_at) = (|p: [f64; 2]| chart.way_to(p), |w: V3| chart.flat_at(w), |w: V3| chart.frame_at(w));
        let land = Land { ground: &flat, radio: &flat, stands: None, way_to: &way_to, flat_at: &flat_at, frame_at: &frame_at };
        // The hand.
        let high = f.aloft.map_or(f.ship.at[1], |a| length(a.p) - here.radius);
        let mut ask = Ask::default();
        if k == 60 {
            f.ship = f.ship.running(true);
        }
        if !on_moon {
            if !f.ship.flies {
                ask.lift = 1.0;
                f.ship = f.ship.flight_mode(true);
            } else {
                let from = f.aloft.map_or_else(|| chart.way_to([f.ship.at[0], f.ship.at[2]]).map(|c| c * (here.radius + high)), |a| a.p);
                ask = steered(&f, &chart, unit([moon[0] - from[0], moon[1] - from[1], moon[2] - from[2]]), false);
                throttle = 1.0;
            }
        } else if f.ship.flies && high > 150.0 {
            // (Down at its middle; from three kilometres up, along its ground, wings level.)
            let p = f.aloft.map_or_else(|| chart.way_to([f.ship.at[0], f.ship.at[2]]), |a| unit(a.p));
            let ahead = unit(cross(p, cross([0.3, 0.1, 0.9], p)));
            (ask, throttle) = if high > 3000.0 { (steered(&f, &chart, p.map(|c| -c), false), 1.0) } else { (steered(&f, &chart, [0, 1, 2].map(|i| ahead[i] - 0.15 * p[i]), true), 0.0) };
        } else {
            f.ship = f.ship.flight_mode(false);
            let p = chart.way_to([f.ship.at[0], f.ship.at[2]]);
            ask = Ask { lift: -1.0, ..steered(&f, &chart, unit(cross(p, cross([0.3, 0.1, 0.9], p))), true) };
            throttle = 0.0;
            if f.ship.touching && f.ship.on {
                f.ship = f.ship.running(false);
            }
        }
        if f.ship.flies {
            ask.throttle = throttle;
        }
        beat(&mut f, &Beat { ask, throttle, here: &here, land: &land, sky: &sky, step: dt, flight: &FLIGHT });
        out.stages[0] |= f.aloft.is_some();
        out.stages[1] |= f.space.is_some() && f.drive > 10_000.0;
        out.stages[2] |= f.far.is_some();
        out.stages[3] |= f.carry.is_some_and(|c| c.share >= 1.0);
        if k % 3600 == 0 || (f.ship.asleep && k > 120) {
            let v = f.far.map_or_else(|| f.aloft.map_or(f.ship.v, |a| a.v), |far| far.a.v);
            out.said.push(format!("{:6.0} s: {:.3e} m up, {:.3e} m/s its own, drive {:.3e}, {}{}{}", t, high, length(v), f.drive, if f.far.is_some() { "far " } else if f.aloft.is_some() { "aloft " } else { "chart " }, f.carry.map_or(String::new(), |c| format!("carried {:.2} ", c.share)), if f.ship.touching { "touching" } else { "" }));
        }
        // Another world's frame takes it.
        if !on_moon && let Some(a) = f.aloft {
            let own = Own { moon: None, round: None, sphere: 1e9 };
            worlds_near(a.p, sim::drive::nose_of(a.q), &own, &bodies, &May { land: &|_| false, big_as: 2e5, least: 0.0, per_radian: 1000.0, target: None, mine: [false; 2] }, &mut near);
            if let Some(to) = near.iter().find(|n| n.takes) {
                let jumper = f.seen_from(&to.b, &sky, &here).unwrap();
                (on_moon, here) = (true, luna);
                chart = Chart { at: unit(jumper.p), radius: luna.radius };
                let (way_to, flat_at, frame_at) = (|p: [f64; 2]| chart.way_to(p), |w: V3| chart.flat_at(w), |w: V3| chart.frame_at(w));
                f.gone_over(jumper, &here, &axes, &Land { ground: &flat, radio: &flat, stands: None, way_to: &way_to, flat_at: &flat_at, frame_at: &frame_at });
                out.said.push(format!("{t:6.0} s: taken by the moon, {:.3e} m from its middle", length(jumper.p)));
            }
        }
        (out.last, out.beats) = (f.ship, k);
        if on_moon && f.ship.asleep {
            out.stages[4] = true;
            break;
        }
    }
    out
}

#[test]
fn it_flies_from_the_ground_to_a_moon_and_lands_on_it() {
    let a = flight();
    println!("{}", a.said.join("\n"));
    assert_eq!(a.stages, [true; 5], "kept from the middle, in space mode, out among the stars, carried by the moon, landed: {:?}", a.last);
    assert!(a.last.touching && a.last.at[1] < 0.5 && a.last.v == [0.0; 3], "{:?}", a.last);
    let b = flight();
    assert_eq!((a.beats, a.last.at.map(f64::to_bits), a.last.q.map(f64::to_bits)), (b.beats, b.last.at.map(f64::to_bits), b.last.q.map(f64::to_bits)), "flown again, it ends elsewhere");
}

/// A planet and two moons near it, each turning on itself: its radius, its mass, its turning; where it is among the stars and how fast it goes there.
const NEAR: [(f64, f64, V3, V3, V3); 3] = [
    (6.371e6, 1.0, [1e-5, 7e-5, 0.0], [0.0; 3], [0.0; 3]),
    (1.737e6, 0.0123, [0.0, 2.6e-6, 0.0], [1.6e8, 0.0, 0.0], [0.0, 0.0, 1000.0]),
    (1.737e6, 0.0123, [0.0, 2.6e-6, 0.0], [0.3e8, 1.2e8, 0.0], [900.0, 0.0, 0.0]),
];
/// How fast a ship adrift by one of them (`by`) goes as that one sees it among the stars, m/s: kept by the world `from`, then once the world `to` has taken it.
fn handed([from, to, by]: [usize; 3]) -> [f64; 2] {
    let (dt, mut t) = (1.0 / 120.0, 0.0);
    let star = |k: usize, t: f64| -> V3 { [0, 1, 2].map(|i| NEAR[k].3[i] + NEAR[k].4[i] * t) };
    let axes = |home: usize, t: f64| [[1.0, 0.0, 0.0], UP, [0.0, 0.0, 1.0]].map(|e| turned_about(e, unit(NEAR[home].2), length(NEAR[home].2) * t));
    let into = |axes: &[V3; 3], v: V3| axes.map(|a| a[0] * v[0] + a[1] * v[1] + a[2] * v[2]);
    let out = |axes: &[V3; 3], v: V3| -> V3 { [0, 1, 2].map(|i| (0..3).map(|k| axes[k][i] * v[k]).sum()) };
    let less = |a: V3, b: V3| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
    let sky = |home: usize, t: f64| -> Vec<space::Body> {
        let key = |k: usize| match (k == home, k, home) {
            (true, ..) => Which::Home,
            (_, 0, _) => Which::Planet(0),
            (_, _, 0) => Which::Moon(k as u8 - 1),
            _ => Which::PlanetMoon(0, k as u8 - 1),
        };
        let at = |of: V3| into(&axes(home, t), less(of, star(home, t)));
        let mut all: Vec<_> = (0..3).map(|k| space::Body { key: key(k), id: Some(k as u32), at: at(star(k, t)), radius: NEAR[k].0, mass: NEAR[k].1, sphere: if k == 0 { 1e9 } else { 2.5e7 } }).collect();
        all.push(space::Body { key: Which::Sun, id: None, at: at([1.5e11, 2e10, 0.0]), radius: 7e8, mass: 333_000.0, sphere: f64::INFINITY });
        all
    };
    let here = |k: usize| Here { gravity: GM_EARTH * NEAR[k].1 / (NEAR[k].0 * NEAR[k].0), radius: NEAR[k].0, sea: 0.0, air: None, highest: 0.0, spin: NEAR[k].2 };
    let flat = |_: f64, _: f64| 0.0;
    let first = Aloft { p: less([star(by, 0.0)[0], star(by, 0.0)[1] + 1.2e7, star(by, 0.0)[2]], star(from, 0.0)), v: [200.0, 0.0, 0.0], q: [1.0, 0.0, 0.0, 0.0], w: [0.0; 3] };
    let mut f = Flying::new(Body::parked([0.0; 3], 0.0));
    let (mut speeds, mut home) = ([0.0; 2], from);
    for (k, speed) in speeds.iter_mut().enumerate() {
        let jumper = if k == 0 {
            first
        } else {
            let bodies = sky(from, t);
            f.seen_from(&bodies[to], &Sky { bodies: &bodies, axes: axes(from, t), grounds: &[] }, &here(from)).unwrap()
        };
        home = if k == 0 { home } else { to };
        let chart = Chart { at: unit(into(&axes(home, t), jumper.p)), radius: NEAR[home].0 };
        let (way_to, flat_at, frame_at) = (|p: [f64; 2]| chart.way_to(p), |w: V3| chart.flat_at(w), |w: V3| chart.frame_at(w));
        let land = Land { ground: &flat, radio: &flat, stands: None, way_to: &way_to, flat_at: &flat_at, frame_at: &frame_at };
        f.gone_over(jumper, &here(home), &axes(home, t), &land);
        if k == 0 && from == 0 {
            // (As it is flown there from the ground: in the planet's land's frame, carried by the moon.)
            (f.far, f.aloft) = (None, Some(first));
        }
        let mut seen = [[0.0; 3]; 2];
        for n in 0..120 {
            t += dt;
            let bodies = sky(home, t);
            beat(&mut f, &Beat { ask: Ask::default(), throttle: 0.0, here: &here(home), land: &land, sky: &Sky { bodies: &bodies, axes: axes(home, t), grounds: &[] }, step: dt, flight: &FLIGHT });
            assert!(k > 0 || from > 0 || f.far.is_none(), "kept in the planet's land's frame till then");
            if n % 60 == 59 {
                let (p, a, b) = (out(&axes(home, t), f.aloft.unwrap().p), star(home, t), star(by, t));
                seen[n / 60] = [0, 1, 2].map(|i| p[i] + a[i] - b[i]);
            }
        }
        *speed = length(less(seen[1], seen[0])) / (60.0 * dt);
    }
    speeds
}
/// A ship by a moon near its planet goes as fast once another world has taken it as it went (ticket 240: 2,241 m/s before, 3,537 after): by that moon itself,
/// from the planet's land's frame; by another moon, the planet back from the first.
#[test]
fn a_near_moon_s_world_takes_it_as_fast_as_it_went() {
    for way in [[0, 1, 1], [1, 0, 2]] {
        let [before, after] = handed(way);
        println!("{way:?}: {before:.1} m/s, then {after:.1}");
        assert!((after - before).abs() < 3.0, "{way:?}: {before} m/s, then {after}");
    }
}
