//! Space: whose frame the ship is in.
#![allow(clippy::unwrap_used)]
use sim::space::{Body, Which};

/// A small moon close to its planet, its sphere of pull under its own radius (12.2 km round, 30,800 km out, some 28 km): its frame takes the ship
/// within so many of its radii as one is told, never at none.
#[test]
fn a_small_moon_s_frame_takes_the_ship() {
    use sim::near::{May, Near, Own, worlds_near};
    let planet = Body { key: Which::Planet(0), id: Some(1), at: [0.0, -3.08e7, 0.0], radius: 6.4e6, mass: 6e24, sphere: 0.0 };
    let moon = Body { key: Which::PlanetMoon(0, 0), id: Some(2), at: [0.0; 3], radius: 12_200.0, mass: 1.5e16, sphere: 0.0 };
    let bodies = [planet, moon];
    let own = Own { moon: None, round: None, sphere: 1e12 };
    let near = |from: f64, least: f64| {
        let mut out: Vec<Near> = Vec::with_capacity(4);
        worlds_near([from, 0.0, 0.0], [-1.0, 0.0, 0.0], &own, &bodies, &May { land: &|_| false, big_as: 0.0, least, per_radian: 1000.0, target: None, mine: [false; 2] }, &mut out);
        out.into_iter().find(|n| n.id == 2).unwrap()
    };
    assert!(near(5.0 * 12_200.0, 0.0).over < 3.0 && !near(5.0 * 12_200.0, 0.0).takes);
    assert!(near(5.0 * 12_200.0, 6.0).takes && !near(7.0 * 12_200.0, 6.0).takes);
}
