//! The phase's measure, for the jumper: from the ground by its gate up through the air, into space mode, out among the stars, to a moon that
//! carries it, over to that moon's own frame, down and landed on it; a hand that only steers at where it wants to go (`Pilot`). Flown twice,
//! it ends at the same place to the bit.
#![allow(clippy::unwrap_used)]
use base::sums::{acos, atan2, cos, length, sin};
use sim::air::Air;
use sim::drive::{GM_EARTH, ground_frame_of, turned_about};
use sim::flying::{Beat, Flying, Here, Land, Sky, beat};
use sim::near::{May, Near, Own, worlds_near};
use sim::ship::{Ask, Body, FLIGHT, V3, matrix_of};
use sim::space::{self, Which};

const UP: V3 = [0.0, 1.0, 0.0];
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
fn unit(a: V3) -> V3 {
    a.map(|c| c / length(a))
}
/// A chart laid where a way from the planet's middle comes out (`at`), as today's: as far from its middle as on the planet, the same way round.
struct Chart {
    at: V3,
    radius: f64,
}
impl Chart {
    /// A way of the chart at the pole carried to this one's middle, or back.
    fn turned(&self, v: V3, back: bool) -> V3 {
        let axis = cross(UP, self.at);
        if length(axis) < 1e-12 {
            return v;
        }
        turned_about(v, unit(axis), if back { -1.0 } else { 1.0 } * acos(dot(UP, self.at).clamp(-1.0, 1.0)))
    }
    fn way_to(&self, [x, z]: [f64; 2]) -> V3 {
        let off = length([x, z]);
        if off < 1e-6 {
            return self.at;
        }
        let a = off / self.radius;
        self.turned([(x / off) * sin(a), cos(a), (z / off) * sin(a)], false)
    }
    fn flat_at(&self, way: V3) -> [f64; 2] {
        let d = self.turned(way, true);
        let flat = length([d[0], d[2]]);
        if flat < 1e-12 {
            return [0.0; 2];
        }
        let off = self.radius * atan2(flat, d[1]);
        [(d[0] / flat) * off, (d[2] / flat) * off]
    }
    fn frame_at(&self, way: V3) -> [V3; 3] {
        let d = self.turned(way, true);
        let axis = cross(UP, d);
        let carried = |v: V3| if length(axis) < 1e-12 { v } else { turned_about(v, unit(axis), acos(dot(UP, d).clamp(-1.0, 1.0))) };
        [[1.0, 0.0, 0.0], UP, [0.0, 0.0, 1.0]].map(|v| self.turned(carried(v), false))
    }
}
/// A hand that steers its nose at a way (the land's frame) and levels its wings when asked.
fn steered(f: &Flying, chart: &Chart, to: V3, level: bool) -> Ask {
    // (Its turn and the way up, both in the frame its turn is told in: the land's high up, the chart's near the ground.)
    let (q, d, up) = match f.aloft {
        Some(a) => (a.q, to, unit(a.p)),
        None => {
            let frame = chart.frame_at(chart.way_to([f.ship.at[0], f.ship.at[2]]));
            (f.ship.q, [dot(frame[0], to), dot(frame[1], to), dot(frame[2], to)], UP)
        }
    };
    let r = matrix_of(q);
    let own = |v: V3| [r[0] * v[0] + r[1] * v[1] + r[2] * v[2], r[3] * v[0] + r[4] * v[1] + r[5] * v[2], r[6] * v[0] + r[7] * v[1] + r[8] * v[2]];
    let (d, up) = (own(d), own(up));
    let clamp = |v: f64| v.clamp(-1.0, 1.0);
    Ask { yaw: clamp(-2.0 * atan2(d[0], d[2])), pitch: clamp(2.0 * atan2(d[1], length([d[0], d[2]]))), roll: if level { clamp(-2.0 * up[0]) } else { 0.0 }, ..Ask::default() }
}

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
        let land = Land { ground: &flat, radio: &flat, way_to: &way_to, flat_at: &flat_at, frame_at: &frame_at };
        // The hand.
        let high = f.aloft.map_or(f.ship.at[1], |a| length(a.p) - here.radius);
        let mut ask = Ask::default();
        if k == 60 {
            f.ship = f.ship.powered(true);
        }
        if !on_moon {
            if !f.ship.flies {
                ask.lift = 1.0;
                f.ship = f.ship.flight_mode(true, &flat, &FLIGHT);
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
            f.ship = f.ship.flight_mode(false, &flat, &FLIGHT);
            let p = chart.way_to([f.ship.at[0], f.ship.at[2]]);
            ask = Ask { lift: -1.0, ..steered(&f, &chart, unit(cross(p, cross([0.3, 0.1, 0.9], p))), true) };
            throttle = 0.0;
            if f.ship.touching && f.ship.on {
                f.ship = f.ship.powered(false);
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
            worlds_near(a.p, sim::drive::nose_of(a.q), &own, &bodies, &May { land: &|_| false, big_as: 2e5, least: 0.0, per_radian: 1000.0, target: None }, &mut near);
            if let Some(to) = near.iter().find(|n| n.takes) {
                let jumper = f.seen_from(&to.b, &sky, &here).unwrap();
                (on_moon, here) = (true, luna);
                chart = Chart { at: unit(jumper.p), radius: luna.radius };
                let (way_to, flat_at, frame_at) = (|p: [f64; 2]| chart.way_to(p), |w: V3| chart.flat_at(w), |w: V3| chart.frame_at(w));
                f.gone_over(jumper, &here, &axes, &Land { ground: &flat, radio: &flat, way_to: &way_to, flat_at: &flat_at, frame_at: &frame_at });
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
