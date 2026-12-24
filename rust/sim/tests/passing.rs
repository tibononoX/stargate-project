//! Stepping through the gate: today's rules (`CameraTrial.tsx` line 2189, `voyage.ts` `stepsOut`).
use sim::passing::{CLOSE, STEPS_OUT, aside, close_by, steps_in, steps_in_behind, steps_out};

#[test]
fn one_goes_in_from_before_it_only() {
    assert!(steps_in(0.5, 0.3, 0.1, 0.0), "past its plane's lip, going in");
    assert!(!steps_in(0.5, 0.3, 0.2, 0.0), "not yet");
    assert!(steps_in(0.5, 0.5, 0.4, 1.0), "sooner through one's own eyes");
    assert!(!steps_in(0.5, 0.1, 0.11, 0.0), "coming out of it");
    assert!(!steps_in(0.5, -0.2, -0.3, 0.0), "from behind it");
    assert!(!steps_in(2.5, 0.3, 0.1, 0.0), "aside of it");
    assert!(steps_in_behind(0.5, -0.2, -0.1, 1.0) && !steps_in_behind(0.5, -0.2, -0.1, 0.0) && !steps_in_behind(0.5, 0.2, 0.3, 1.0), "by its back, going on");
}

#[test]
fn one_comes_out_as_far_aside_and_stops_in_front() {
    assert_eq!([aside(0.7), aside(-2.0), aside(3.0)], [0.7, -1.4, 1.4]);
    assert!(steps_out(STEPS_OUT.from, 0.0, false));
    assert!(!steps_out(STEPS_OUT.from, 0.5, true), "the player asks: at once");
    assert!(!steps_out(1.1, 0.5, false), "right in front");
    assert!(!steps_out(0.6, 1.21, false), "something in the way");
}

#[test]
fn one_is_close_to_the_event_horizon_within_a_few_metres_of_it() {
    assert!(close_by(0.0, STEPS_OUT.stops, 1.7), "where one comes out");
    assert!(close_by(0.0, CLOSE - 0.1, 1.7) && close_by(0.0, 0.1 - CLOSE, 1.7), "before it and behind it");
    assert!(!close_by(0.0, CLOSE + 0.1, 1.7) && !close_by(0.0, -CLOSE - 0.1, 1.7));
    assert!(close_by(5.0, 0.5, 1.7) && !close_by(7.0, 0.5, 1.7), "by its side, past its edge");
    assert!(!close_by(0.0, 0.0, 30.0), "far over it");
}

/// Whoever is at the DHD, anywhere its keys can be reached from, does not keep the gate open.
#[test]
fn nobody_at_the_dhd_is_close_to_the_event_horizon() {
    let dhd = forms::dhd::told::place_at(0.0);
    let mut reached = 0;
    for (i, k) in (-20..=20).flat_map(|i| (-20..=20).map(move |k| (i, k))) {
        let (x, z) = (dhd.x + 0.1 * f64::from(i), dhd.z + 0.1 * f64::from(k));
        if forms::dhd::place::at_dhd(&dhd, [x, 0.0, z]) {
            reached += 1;
            assert!(!close_by(x, z, 1.7), "at {x:.1}, {z:.1}");
        }
    }
    assert!(reached > 300, "{reached}");
}
