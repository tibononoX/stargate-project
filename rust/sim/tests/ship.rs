//! Flight mode is entered at any height.
#![allow(clippy::unwrap_used)]
use sim::ship::{Ask, Body, FLIGHT, World, flown};

/// Put in flight mode set down, or a metre up: it leaves the ground by itself, never goes back to it, and is at the height flight keeps within a few seconds.
#[test]
fn flight_mode_is_entered_at_any_height() {
    let ground = |x: f64, _: f64| 0.05 * x;
    let world = World::plain(9.81, &ground);
    for up in [0.0, 1.0] {
        let mut b = Body::parked([0.0; 3], 0.0).running(true);
        for _ in 0..600 {
            let lift = if b.height_over(&ground) < up { 0.3 } else { 0.0 };
            b = flown(&b, &Ask { lift, ..Ask::default() }, &world, 1.0 / 120.0, &FLIGHT);
        }
        assert!(!b.flight_mode(false).flies && !b.running(false).flight_mode(true).flies);
        b = b.flight_mode(true);
        let (mut left, mut there) = (None, None);
        for beat in 0..1200 {
            b = flown(&b, &Ask::default(), &world, 1.0 / 120.0, &FLIGHT);
            let high = b.height_over(&ground);
            left = left.or((!b.touching).then_some(beat));
            there = there.or((high > 0.95 * FLIGHT.high[0]).then_some(beat));
            assert!(left.is_none() || high > 0.0, "back on the ground at beat {beat}, from {up} m");
        }
        println!("from {up} m: off the ground after {left:?} beats of 120 a second, at its height after {there:?}, {:.1} m up at last", b.height_over(&ground));
        assert!(b.flies && left.is_some_and(|k| k < 90) && there.is_some_and(|k| k < 480), "{left:?}, {there:?}");
    }
}
