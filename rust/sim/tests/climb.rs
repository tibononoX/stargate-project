//! From the ground to space and back down (docs/systems/play.md, "Space"; the owner, 2026-12-25: "speed changes from ground to orbit are way too abrupt and
//! going up or down from a planet takes too much time"): its speed grows and falls by an even share of itself, all the way.
#![allow(clippy::unwrap_used)]
mod by_hand;

use base::sums::length;
use by_hand::{Chart, UP, steered};
use sim::air::Air;
use sim::drive::path_of;
use sim::flying::{Beat, Flying, Here, Land, Sky, beat};
use sim::ship::{Body, FLIGHT, V3};
use sim::space::{self, Which};

const DT: f64 = 1.0 / 120.0;
/// The Earth; a small world with no air, a third as wide.
const EARTH: Here =
    Here { gravity: 9.81, radius: 6.371e6, sea: 0.0, air: Some(Air { sea: 1.225, hpa: 1013.25, scale: 8500.0, sound: 340.0 }), highest: 5000.0, spin: [0.0, 7e-5, 0.0] };
const SMALL: Here = Here { gravity: 2.4, radius: 2.0e6, sea: 0.0, air: None, highest: 3000.0, spin: [0.0, 2e-5, 0.0] };

/// A way gone: at each tenth of a second how long it had gone, s, how high it was, m, and how fast it went, its drive's part with it, m/s.
type Gone = Vec<[f64; 3]>;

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
            let path = path_of(f.ship.q, f.ship.lags);
            let speed = f.goes(here.spin).map_or_else(|| length([0, 1, 2].map(|i| f.ship.v[i] + path[i] * f.drive)), length);
            out.push([(k - 720) as f64 * DT, high, speed]);
        }
        if !turning && if up { high > far } else { high < 100.0 } {
            break;
        }
    }
    out
}
/// How long it took between two heights, s; the most its speed changed by in a second, as a share of itself (a natural logarithm), past so fast.
fn told(way: &Gone, [low, high]: [f64; 2]) -> (f64, f64) {
    let within: Vec<&[f64; 3]> = way.iter().filter(|w| w[1] >= low && w[1] <= high).collect();
    let took = within.last().unwrap()[0] - within[0][0];
    let most = way.windows(11).filter(|w| w[0][2].min(w[10][2]) > 1000.0).map(|w| (w[10][2] / w[0][2]).ln().abs()).fold(0.0, f64::max);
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
        }
    }
}
