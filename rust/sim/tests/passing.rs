//! Stepping through the gate: today's rules (`CameraTrial.tsx` line 2189, `voyage.ts` `stepsOut`).
use sim::passing::{STEPS_OUT, aside, steps_in, steps_in_behind, steps_out};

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
