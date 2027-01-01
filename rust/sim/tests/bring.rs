//! It brings itself in to the target kept (docs/rust-plan/16-flying-better/05-speed-read-and-the-arrival.md): to a stop over a planet, level; from
//! orbit to beside a gate, over a ridge, hovering 30 m up.
#![allow(clippy::unwrap_used)]
mod by_hand;

use base::sums::length;
use by_hand::{Chart, UP, unit};
use sim::air::Air;
use sim::arrive::{OVER_PLACE, Route, Rules, To, time_left};
use sim::bring::{Bring, Sees, Stands, heads};
use sim::flying::{Beat, Flying, Here, Land, Sky, beat};
use sim::craft::{ALL, Craft};
use sim::ship::{Body, V3};
use sim::space::{self, Which};
use sim::views::ways_in;

const EARTH: Here =
    Here { gravity: 9.81, radius: 6.371e6, sea: 0.0, air: Some(Air { sea: 1.225, hpa: 1013.25, scale: 8500.0, sound: 340.0 }), highest: 5000.0, spin: [0.0, 7e-5, 0.0] };

struct Came {
    took: f64,
    stands: Stands,
    /// Where it is from its planet's middle, how fast it goes, how upright it is (1: level), the least it was over the ground.
    at: V3,
    speed: f64,
    upright: f64,
    least: f64,
    /// Each half second, how long was told to be left, s.
    told: Vec<(f64, f64)>,
}
impl Came {
    /// How far off the time told was at the most, of what was left, past four seconds: from a tenth of the way on, till it says it is there; it is then
    /// so soon still and level.
    fn off(&self) -> f64 {
        let there = self.told.iter().position(|(_, l)| *l <= 0.0).unwrap_or(self.told.len());
        assert!(there == self.told.len() || self.took - self.told[there].0 < 6.0, "there, and still not");
        let of = |(t, l): &(f64, f64)| ((l - (self.took - t)).abs() - 4.0) / (self.took - t).max(1.0);
        let off = self.told[..there].iter().filter(|(t, _)| *t > 0.1 * self.took).map(of).fold(0.0, f64::max);
        let worst = self.told[..there].iter().filter(|(t, _)| *t > 0.1 * self.took).max_by(|a, b| of(a).total_cmp(&of(b))).unwrap();
        println!("the time told, off by {:.0} % at the most past four seconds: at {:.0} s, told {:.1}, true {:.1}", 100.0 * off, worst.0, worst.1, self.took - worst.0);
        off
    }
}
/// That ship brought from so high over the chart's middle to `to`, its throttle set so far, over that ground.
fn brought(craft: Craft, from: V3, to: &To, bodies: &[space::Body], set: f64, ground: &dyn Fn(f64, f64) -> f64) -> Came {
    let dt = 1.0 / 120.0;
    let sky = Sky { bodies, axes: [[1.0, 0.0, 0.0], UP, [0.0, 0.0, 1.0]], grounds: &[] };
    let chart = Chart { at: unit(to.at), radius: EARTH.radius };
    let (way_to, flat_at, frame_at) = (|p: [f64; 2]| chart.way_to(p), |w: V3| chart.flat_at(w), |w: V3| chart.frame_at(w));
    let land = Land { ground, radio: ground, stands: None, way_to: &way_to, flat_at: &flat_at, frame_at: &frame_at };
    let [x, z] = chart.flat_at(unit(from));
    let mut f = Flying::new(Body::parked_as(craft, [x, length(from) - EARTH.radius, z], 0.0).running(true).flight_mode(true));
    let mut hand = Bring::new(set);
    let (mut least, mut told) = (f64::INFINITY, Vec::new());
    let under = |way: V3| {
        let [x, z] = chart.flat_at(way);
        ground(x, z)
    };
    for k in 0..400_000usize {
        let way = chart.way_to([f.ship.at[0], f.ship.at[2]]);
        let frame = chart.frame_at(way);
        let out = |v: V3| [0, 1, 2].map(|c| frame[0][c] * v[0] + frame[1][c] * v[1] + frame[2][c] * v[2]);
        let (at, v) = match f.aloft {
            Some(a) => (a.p, f.goes(EARTH.spin).unwrap()),
            None => (way.map(|c| c * (EARTH.radius + f.ship.at[1])), out(by_hand::going(&f))),
        };
        let high = f.ship.at[1] - ground(f.ship.at[0], f.ship.at[2]);
        least = least.min(high);
        let rules = Rules::of(&EARTH, bodies, set, craft.flight());
        let (gives, stands) = hand.beat(&Sees { flying: &f, at, v, frame, high, ground: &under, rules: &rules, to }, dt);
        if k % 60 == 0 {
            let route = Route::told(at, to, &rules);
            told.push((k as f64 * dt, time_left(&route, v, &rules).unwrap()));
        }
        if k % 600 == 0 {
            println!(
                "{:.2}:{:5.0} s: {:.3e} m to go, {:.1} m/s, {:.0} m up, flies {}, throttle {:.2}, told {:.1}",
                set + to.at[2] / 1e11,
                k as f64 * dt,
                length([0, 1, 2].map(|c| to.at[c] - at[c])),
                length(v),
                high,
                f.ship.flies,
                gives.throttle,
                told.last().unwrap().1
            );
        }
        if stands != Stands::Goes {
            let q = f.aloft.map_or(f.ship.q, |a| a.q);
            let middle = bodies.iter().find(|b| b.key == to.on).unwrap().at;
            let up = if f.aloft.is_some() { unit([0, 1, 2].map(|c| at[c] - middle[c])) } else { UP };
            return Came {
                took: k as f64 * dt,
                stands,
                at,
                speed: length(v),
                upright: {
                    let own = ways_in(q)[1];
                    own[0] * up[0] + own[1] * up[1] + own[2] * up[2]
                },
                least,
                told,
            };
        }
        if gives.mode {
            f.ship = f.ship.flight_mode(!f.ship.flies);
        }
        // (As in the game, `Piloting::brings`.)
        beat(&mut f, &Beat { ask: gives.ask, throttle: gives.throttle, here: &EARTH, land: &land, sky: &sky, step: dt, flight: &craft.flight().brought() });
    }
    panic!("it never came there");
}
fn home() -> [space::Body; 2] {
    [
        space::Body { key: Which::Home, id: Some(0), at: [0.0; 3], radius: EARTH.radius, mass: 1.0, sphere: 1e9 },
        space::Body { key: Which::Sun, id: None, at: [0.0, 1.5e11, 1e10], radius: 7e8, mass: 333_000.0, sphere: f64::INFINITY },
    ]
}

/// From near the ground to over another planet, and round its own world to its moon: stopped 100 km over it, level.
#[test]
fn it_stops_over_a_body() {
    let there = [0.0, 0.0, 1.5e11];
    let planet = space::Body { key: Which::Planet(0), id: Some(1), at: there, radius: 6e6, mass: 0.9, sphere: 1e9 };
    let [a, b] = home();
    let bodies = [a, b, planet];
    for craft in ALL {
        let over = Rules::of(&EARTH, &bodies, 1.0, craft.flight()).over(planet.key);
        let to = To { on: Which::Planet(0), at: there, from_middle: over, ground: false };
        let came = brought(craft, [0.0, 0.0, EARTH.radius + 2000.0], &to, &bodies, 1.0, &|_, _| 0.0);
        let high = length([0, 1, 2].map(|k| came.at[k] - there[k])) - planet.radius;
        println!("{}: in {:.0} s, {:.1} km over it, at {:.2} m/s, upright {:.4}", craft.spec().name, came.took, high / 1000.0, came.speed, came.upright);
        assert_eq!(came.stands, Stands::There);
        // (Each goes by its place once and comes back; the heavier one takes some 15 s for that, told only once it is by: that much too soon there.)
        assert!(came.off() < if craft == Craft::Jumper { 0.2 } else { 0.6 });
        assert!((high - (over - planet.radius)).abs() < 5_000.0 && came.upright > 0.995, "{high}");
    }
}
/// From orbit, a third of the way round, to a gate behind a ridge 1,500 m high, at full throttle and at three quarters; from low, behind that ridge, and
/// behind one close by, higher than it flies: beside it, 30 m up, still, level, and never on the ground.
#[test]
fn it_comes_to_a_gate_from_orbit() {
    let [a, b] = home();
    let gate = [0.0, 0.0, EARTH.radius];
    let to = To { on: Which::Home, at: gate, from_middle: EARTH.radius + OVER_PLACE, ground: true };
    let (far, near) = ([5000.0, 1500.0, 1200.0], [2500.0, 800.0, 700.0]);
    let orbit = [0.0, 0.87 * 6.8e6, 0.5 * 6.8e6];
    let ways = [(orbit, 1.0, far), (orbit, 0.75, far), ([3.0e4, 0.0, EARTH.radius + 3000.0], 1.0, far), ([4.5e3, 0.0, EARTH.radius + 150.0], 1.0, near)];
    for (craft, (from, set, [off, high, wide])) in ALL.into_iter().flat_map(|c| ways.map(|w| (c, w))) {
        let ridge = |x: f64, z: f64| high * (-((x.hypot(z) - off) / wide).powi(2)).exp();
        let came = brought(craft, from, &to, &[a, b], set, &ridge);
        let aside = length([came.at[0], came.at[1]]);
        println!(
            "{}: in {:.0} s, {aside:.1} m from it, {:.1} m up, at {:.2} m/s, upright {:.4}, never under {:.1} m",
            craft.spec().name,
            came.took,
            length(came.at) - EARTH.radius,
            came.speed,
            came.upright,
            came.least
        );
        let off = came.off();
        assert_eq!(came.stands, Stands::There);
        assert!(off < 0.2 && aside < 30.0 && (length(came.at) - EARTH.radius - 30.0).abs() < 3.0 && came.upright > 0.995 && came.least > 5.0);
    }
}
/// To a place told by its world's whole map 120 m lower than the ground really there: it hovers as high over that ground, not under it (ticket 235).
#[test]
fn it_hovers_over_the_ground_really_there() {
    let [a, b] = home();
    let to = To { on: Which::Home, at: [0.0, 0.0, EARTH.radius], from_middle: EARTH.radius + OVER_PLACE, ground: true };
    let hill = |x: f64, z: f64| 120.0 * (-(x.hypot(z) / 900.0).powi(2)).exp();
    for craft in ALL {
        let came = brought(craft, [2.4e4, 0.0, EARTH.radius + 400.0], &to, &[a, b], 1.0, &hill);
        let up = length(came.at) - EARTH.radius - 120.0;
        println!("{}: {up:.1} m over it, never under {:.1} m", craft.spec().name, came.least);
        assert_eq!(came.stands, Stands::There);
        assert!((up - OVER_PLACE).abs() < 3.0 && came.least > 5.0);
    }
}
/// Low over the ground, a place picked so far round the world: its nose level and straight towards it, it begins, however far; not with the nose well aside,
/// nor up past the way or away from it; and it brings it there (ticket 279).
#[test]
fn it_begins_with_a_level_nose_however_far_the_place() {
    let [a, b] = home();
    let bodies = [a, b];
    let at = [0.0, EARTH.radius + 120.0, 0.0];
    let chart = Chart { at: UP, radius: EARTH.radius };
    let frame = chart.frame_at(UP);
    let begins = |apart: f64, yaw: f64| {
        let f = Flying::new(Body::parked_as(Craft::Jumper, [0.0, 120.0, 0.0], yaw).running(true).flight_mode(true));
        // (Where a nose at no turn points, on the ground so far round.)
        let nose = sim::ship::matrix_of(Body::parked_as(Craft::Jumper, [0.0; 3], 0.0).q);
        let ahead: V3 = [0, 1, 2].map(|c| frame[0][c] * nose[6] + frame[1][c] * nose[7] + frame[2][c] * nose[8]);
        let place = [0, 1, 2].map(|c| (UP[c] * apart.cos() + ahead[c] * apart.sin()) * EARTH.radius);
        let to = To { on: Which::Home, at: place, from_middle: EARTH.radius + OVER_PLACE, ground: true };
        let rules = Rules::of(&EARTH, &bodies, 1.0, Craft::Jumper.flight());
        heads(&Sees { flying: &f, at, v: [0.0; 3], frame, high: 120.0, ground: &|_| 0.0, rules: &rules, to: &to })
    };
    for degrees in [0.5_f64, 2.0, 10.0, 25.0, 57.0, 90.0, 140.0] {
        let far = degrees.to_radians();
        println!("{degrees} degrees round: {:?}", [0.0, 0.1, 0.3, -0.3, 1.5, 3.1].map(|yaw| begins(far, yaw)));
        assert!(begins(far, 0.0) && begins(far, 0.1), "{degrees} degrees round");
        assert!([0.3, -0.3, 1.5, 3.1].iter().all(|yaw| !begins(far, *yaw)), "its nose aside, {degrees} degrees round");
    }
    let far = 57.0_f64.to_radians();
    let to = To { on: Which::Home, at: [0.0, 0.0, EARTH.radius], from_middle: EARTH.radius + OVER_PLACE, ground: true };
    let came = brought(Craft::Jumper, [far.sin() * (EARTH.radius + 120.0), 0.0, far.cos() * (EARTH.radius + 120.0)], &to, &bodies, 1.0, &|_, _| 0.0);
    println!("in {:.0} s, never under {:.1} m", came.took, came.least);
    assert!(came.stands == Stands::There && came.least > 5.0);
}
