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

/// The bands stand straight above and below while the stars spread, and the last stars go as the way's bends come back, with no jump (the owner, 2026-12-25, by the
/// 1994 film).
#[test]
fn the_way_is_straight_while_the_stars_spread_and_bends_as_they_go() {
    let galaxy = rules::galaxy::Galaxy::new();
    let way = galaxy.wormhole_way(galaxy.place_of("bZEjKc").unwrap(), "IBWOkT").unwrap();
    let mut trip = Trip::new(&way, seed_of("bZEjKc", "IBWOkT"), 60.0, &WORMHOLE, false);
    // (How far aside of straight on its middle is, some 24 radii ahead; how that goes from a frame to the next.)
    let (mut spread, mut after, mut jump, mut was, mut stream) = (0.0f64, 0.0f64, 0.0f64, None::<f64>, Vec::new());
    while trip.time < 30.0 {
        trip.step(FRAME);
        let v = trip.view(FRAME);
        let goes = v.goes.map(f64::from);
        let ring = v.rings.chunks_exact(4).find(|r| r[3] > 24.0).unwrap();
        let on: f64 = (0..3).map(|j| f64::from(ring[j]) * goes[j]).sum();
        let aside = (0..3).map(|j| (f64::from(ring[j]) - on * goes[j]).powi(2)).sum::<f64>().sqrt();
        if v.slit > -1.0 && v.slit < 9.0 {
            jump = was.map_or(jump, |w| jump.max((aside - w).abs()));
            was = Some(aside);
        }
        match v.slit {
            s if (0.5..4.7).contains(&s) => {
                assert_eq!(v.lean, 0.0, "the slit lies level");
                spread = spread.max(aside);
            }
            s if (7.5..9.0).contains(&s) => after = after.max(aside),
            _ => {}
        }
        if v.slit > 3.0 {
            stream.push((v.slit, v.stream));
        }
    }
    println!("aside: {spread:.4} radii while they spread, {after:.2} after; {jump:.3} from a frame to the next at the most");
    // (Told which way one goes as it was a step before: a little aside by that alone.)
    assert!(spread < 0.06 && after > 1.0 && jump < 0.3, "{spread} {after} {jump}");
    assert!(stream.iter().all(|(s, much)| (*s > 3.5 || *much > 0.99) && (*s < 4.95 || *s > 14.0 || *much < 1e-6)), "{:?}", stream.iter().step_by(12).collect::<Vec<_>>());
}
