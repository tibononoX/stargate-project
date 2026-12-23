//! When a trip through the gate turns white at its end, as it is foretold the moment the world there is ready (`Trip::white_from`: the sound of its
//! end is to be timed by it), against when it does.
#![allow(clippy::unwrap_used)]
use sim::trip::{Trip, WORMHOLE, seed_of};

const FRAME: f64 = 1.0 / 60.0;

/// So late the white came against what was foretold, s, the world there ready so long after one stepped in.
fn late(way: &[[f64; 3]], seed: u32, expected: f64, ready: f64) -> f64 {
    let mut trip = Trip::new(way, seed, expected, &WORMHOLE, false);
    while trip.time < ready {
        trip.step(FRAME);
    }
    trip.ready();
    let told = trip.white_from().unwrap_or(f64::NAN);
    while trip.white_at.is_none() && trip.time < 120.0 {
        trip.step(FRAME);
    }
    trip.white_at.map_or(f64::NAN, |at| at - told)
}

/// Whenever the world is ready, from one's first second in it to the fortieth, along the real ways between four worlds (Abydos, Chulak, PbCHgD, Earth),
/// longer and shorter: foretold within a twentieth of a second. (Ticket 86: 0.2 s late in the web game; here never by more than 0.02 s, with the 8 s a trip
/// is expected to last, `EXPECTED` of desk/src/tunnelled.rs. Tried on 2026-12-23: from 14 s expected on, it comes seconds before it was foretold.)
#[test]
fn the_white_at_a_trip_s_end_comes_when_it_is_foretold() {
    let galaxy = rules::galaxy::Galaxy::new();
    let named = ["aGOfLd", "IBWOkT", "PbCHgD", "bZEjKc"];
    let (mut worst, mut off, mut many) = ((0.0f64, String::new()), Vec::new(), 0);
    for (from, to) in named.iter().flat_map(|a| named.iter().map(move |b| (*a, *b))).filter(|(a, b)| a != b) {
        let way = galaxy.wormhole_way(galaxy.place_of(from).unwrap(), to).unwrap();
        for tenth in 10..400 {
            let ready = f64::from(tenth) / 10.0;
            let (by, said) = (late(&way, seed_of(from, to), 8.0, ready), format!("{from}>{to} at {ready:.1}"));
            assert!(by.is_finite(), "{said}: no end");
            many += 1;
            if by.abs() > worst.0.abs() {
                worst = (by, said.clone());
            }
            if by.abs() > 0.05 {
                off.push(format!("{said}: {by:+.2}"));
            }
        }
    }
    println!("the worst: {:+.3} s, {}; {} of {many} over 0.05 s: {}", worst.0, worst.1, off.len(), off.join(", "));
    assert!(off.is_empty(), "{} off, the worst {:+.3} s", off.len(), worst.0);
}
