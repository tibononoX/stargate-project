//! From the ground to space and back down (docs/systems/play.md, "Space"; the owner, 2026-12-25: "speed changes from ground to orbit are way too abrupt and
//! going up or down from a planet takes too much time"): its speed grows and falls by an even share of itself, all the way.
#![allow(clippy::unwrap_used)]
mod by_hand;

use base::sums::length;
use by_hand::{Chart, UP, steered};
use sim::air::Air;
use sim::drive::{helps_from, longer};
use sim::flying::{Beat, Flying, Here, Land, Sky, beat};
use sim::ship::{Body, FLIGHT, V3};
use sim::space::{self, Which};

const DT: f64 = 1.0 / 120.0;
/// The Earth; a small world with no air, a third as wide.
const EARTH: Here =
    Here { gravity: 9.81, radius: 6.371e6, sea: 0.0, air: Some(Air { sea: 1.225, hpa: 1013.25, scale: 8500.0, sound: 340.0 }), highest: 5000.0, spin: [0.0, 7e-5, 0.0] };
const SMALL: Here = Here { gravity: 2.4, radius: 2.0e6, sea: 0.0, air: None, highest: 3000.0, spin: [0.0, 2e-5, 0.0] };

/// A way gone: at each tenth of a second how long it had gone, s, how high it was, m, and how fast it went, its drive's part with it, m/s.
type Gone = Vec<[f64; 4]>;

/// At full throttle straight up from low over the ground to so high, or straight down from there.
fn gone(here: &Here, mass: f64, up: bool, far: f64) -> Gone {
    let bodies = [
        space::Body { key: Which::Home, id: Some(0), at: [0.0; 3], radius: here.radius, mass, sphere: 1e9 },
        space::Body { key: Which::Sun, id: None, at: [0.0, 1.0e10, 1.5e11], radius: 7e8, mass: 333_000.0, sphere: f64::INFINITY },
    ];
    let sky = Sky { bodies: &bodies, axes: [[1.0, 0.0, 0.0], UP, [0.0, 0.0, 1.0]], grounds: &[] };
    let chart = Chart { at: UP, radius: here.radius };
    let flat = |_: f64, _: f64| 0.0;
    let (way_to, flat_at, frame_at) = (|p: [f64; 2]| chart.way_to(p), |w: V3| chart.flat_at(w), |w: V3| chart.frame_at(w));
    let land = Land { ground: &flat, radio: &flat, stands: None, way_to: &way_to, flat_at: &flat_at, frame_at: &frame_at };
    let mut f = Flying::new(Body::parked([0.0, if up { 50.0 } else { far }, 0.0], 0.0).running(true).flight_mode(true));
    let mut out = Gone::new();
    for k in 0..60_000usize {
        let way = f.aloft.map_or_else(|| chart.way_to([f.ship.at[0], f.ship.at[2]]), |a| by_hand::unit(a.p));
        // (Turned that way first, at no throttle.)
        let turning = k < 720;
        let throttle = if turning { 0.0 } else { 1.0 };
        let ask = sim::ship::Ask { throttle, ..steered(&f, &chart, way.map(|c| if up { c } else { -c }), false) };
        beat(&mut f, &Beat { ask, throttle, here, land: &land, sky: &sky, step: DT, flight: &FLIGHT });
        let high = f.ship.at[1];
        if !turning && k % 12 == 0 {
            let speed = f.goes(here.spin).map_or_else(|| length(by_hand::going(&f)), length);
            out.push([(k - 720) as f64 * DT, high, speed, f.drive]);
        }
        if !turning && if up { high > far } else { high < 100.0 } {
            break;
        }
    }
    out
}
/// How long it took between two heights, s; the most its speed changed by in a second, as a share of itself (a natural logarithm), past so fast.
fn told(way: &Gone, [low, high]: [f64; 2]) -> (f64, f64) {
    let within: Vec<&[f64; 4]> = way.iter().filter(|w| w[1] >= low && w[1] <= high).collect();
    let took = within.last().unwrap()[0] - within[0][0];
    let most = way.windows(11).filter(|w| w[0][2].min(w[10][2]) > 1000.0 && w[0][1].max(w[10][1]) < 4.0e5).map(|w| (w[10][2] / w[0][2]).ln().abs()).fold(0.0, f64::max);
    (took, most)
}

#[test]
fn up_to_space_and_down_its_speed_changes_evenly() {
    for (name, here, mass) in [("the Earth", &EARTH, 1.0), ("a small world", &SMALL, 0.024)] {
        for up in [true, false] {
            let way = gone(here, mass, up, 1.0e6);
            println!("{name}, {}:", if up { "up" } else { "down" });
            let mut marks = vec![100.0, 1e3, 5e3, 1e4, 2e4, 5e4, 8e4, 1e5, 1.5e5, 2e5, 4e5, 9.9e5];
            if !up {
                marks.reverse();
            }
            for m in marks {
                if let Some(w) = way.iter().find(|w| if up { w[1] >= m } else { w[1] <= m }) {
                    println!("  {:7.1} km at {:5.1} s: {:9.0} m/s", w[1] / 1e3, w[0], w[2]);
                }
            }
            let (took, most) = told(&way, [150.0, 2.0e5]);
            println!("  between the ground and 200 km {took:.1} s; its speed times {:.2} in a second at the most", most.exp());
            assert!(took < 35.0 && most.exp() < 1.8, "{took} {most}");
            assert!(way.iter().all(|w| w[1] > 5.0));
            // (How soon it is down, as the glass tells it: against how long it was, from where it gains no more on the way.)
            if !up {
                let (end, mut off) = (way.last().map_or(0.0, |w| w[0]), [f64::INFINITY, 0.0f64]);
                for w in way.iter().filter(|w| (6_000.0..7.0e5).contains(&w[1])) {
                    let told = w[1] / w[2] * longer([w[1], 0.0], [w[2] - w[3], w[3]], helps_from(here.highest, here.radius), &FLIGHT);
                    let is = told / (end - w[0]);
                    off = [off[0].min(is), off[1].max(is)];
                }
                println!("  how soon it is down, told: {:.2} to {:.2} times what it was", off[0], off[1]);
                assert!(off[0] > 0.6 && off[1] < 1.4, "{off:?}");
            }
        }
    }
}
/// Its engine cut on its way up or down, high in the air: what its drive carried is its own at once, no faster than an orbit; it comes down as anything
/// thrown does, and the ground stops it.
#[test]
fn its_engine_cut_on_the_way_it_falls_and_the_ground_stops_it() {
    let bodies = [space::Body { key: Which::Home, id: Some(0), at: [0.0; 3], radius: EARTH.radius, mass: 1.0, sphere: 1e9 }];
    let sky = Sky { bodies: &bodies, axes: [[1.0, 0.0, 0.0], UP, [0.0, 0.0, 1.0]], grounds: &[] };
    let chart = Chart { at: UP, radius: EARTH.radius };
    let flat = |_: f64, _: f64| 0.0;
    let (way_to, flat_at, frame_at) = (|p: [f64; 2]| chart.way_to(p), |w: V3| chart.flat_at(w), |w: V3| chart.frame_at(w));
    let land = Land { ground: &flat, radio: &flat, stands: None, way_to: &way_to, flat_at: &flat_at, frame_at: &frame_at };
    let mut f = Flying::new(Body { v: [0.0, 0.0, 800.0], ..Body::parked([0.0, 40_000.0, 0.0], 0.0) }.running(true).flight_mode(true));
    // (Its nose down by 30 degrees.)
    f.ship.q = [15f64.to_radians().cos(), 15f64.to_radians().sin(), 0.0, 0.0];
    f.ship.asleep = false;
    let go = |f: &mut Flying, throttle: f64| {
        beat(f, &Beat { ask: sim::ship::Ask { throttle, ..Default::default() }, throttle, here: &EARTH, land: &land, sky: &sky, step: DT, flight: &FLIGHT });
    };
    (0..360).for_each(|_| go(&mut f, 1.0));
    let before = length(by_hand::going(&f));
    assert!(f.drive > 500.0 && f.helped.is_some(), "its drive helps it there: {}", f.drive);
    f.ship = f.ship.running(false);
    go(&mut f, 0.0);
    let after = length(f.ship.v);
    println!("cut at {before:.0} m/s, {:.1} km up: {after:.0} m/s, its drive {}", f.ship.at[1] / 1e3, f.drive);
    assert!(f.drive == 0.0 && (after - before).abs() < 25.0, "{before} {after}");
    let mut low = f64::INFINITY;
    for _ in 0..24_000 {
        go(&mut f, 0.0);
        f.ship = sim::struck::grounded(&f.ship, &flat).0;
        low = low.min(f.ship.height_over(&flat));
    }
    println!("  the lowest {low:.2} m, then {:.2} m up at {:.2} m/s", f.ship.at[1], length(f.ship.v));
    assert!(low > -0.7 && f.ship.at[1] < 1.0 && length(f.ship.v) < 0.1);
}
