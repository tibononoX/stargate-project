//! Stepping through the gate (`sim::passing`): through its water, back out of it or taken; out of the gate there; where the camera is meanwhile.
use sim::passing::{CLOSE, STEPS_OUT, TAKES, aside, close_by, eye_held, eye_within, goes_through, steps_in_behind, steps_out, takes};

#[test]
fn one_goes_through_it_from_before_it_only() {
    assert!(goes_through(0.5, 0.1, -0.01), "through its plane");
    assert!(!goes_through(0.5, 0.3, 0.02), "not yet");
    assert!(!goes_through(0.5, -0.1, 0.11) && !goes_through(0.5, -0.2, -0.3), "coming out of it, or behind it");
    assert!(!goes_through(2.5, 0.3, -0.1), "aside of it");
    assert!(steps_in_behind(0.5, -0.2, -0.1, 1.0) && !steps_in_behind(0.5, -0.2, -0.1, 0.0) && !steps_in_behind(0.5, 0.2, 0.3, 1.0), "by its back, going on");
}

#[test]
fn it_takes_one_only_further_in() {
    assert!(!takes(-1.0, -1.0), "a step or two in, one may step back");
    assert!(takes(-TAKES - 0.01, -TAKES - 0.01), "through one's own eyes");
    assert!(!takes(0.8, -1.6) && takes(-1.4, -3.7), "seen from behind, once the camera is in too");
    assert!(takes(2.0, -4.3), "or far in, wherever the camera is");
}

#[test]
fn one_comes_out_as_far_aside_and_stops_right_outside() {
    assert_eq!([aside(0.7), aside(-2.0), aside(3.0)], [0.7, -1.4, 1.4]);
    assert!(steps_out(STEPS_OUT.from, 0.0) && STEPS_OUT.from < 0.0, "from behind the water");
    assert!(steps_out(-0.2, 0.5) && steps_out(0.3, 1.0), "none stops in the water, nor at it");
    assert!(!steps_out(0.71, 1.0), "right outside");
    assert!(!steps_out(0.6, 2.7), "something in the way");
}

/// The camera behind one who goes in at a walk, then out: never a jump, through the water before one is taken, out of it once one stands outside.
#[test]
fn the_camera_goes_through_after_one() {
    const CENTRE: f64 = 2.4;
    for far in [4.0, 6.5, 11.7] {
        // (`back`: how much of the way to the camera is before the gate, the rest of it aside where it looks along the gate.)
        let walk = |from: i32, to: i32, back: f64| {
            let side = if back.abs() < 0.5 { (1.0 - back * back).sqrt() } else { 0.3 };
            let steps = (to - from).abs();
            let mut last: Option<[f64; 3]> = None;
            let mut fastest = 0f64;
            for k in 0..=steps {
                let own = [0.4, 1.68, f64::from(from + (to - from).signum() * k) * 0.01];
                let e = eye_held(own, [0.4 + side * far, 1.68 + 0.2 * far, own[2] + back * far * 0.93], CENTRE);
                if let Some(l) = last {
                    fastest = fastest.max(base::sums::length([e[0] - l[0], e[1] - l[1], e[2] - l[2]]) / 0.01);
                }
                last = Some(e);
            }
            (last.unwrap_or_default(), fastest)
        };
        let (deep, fastest) = walk(300, -400, 1.0);
        assert!(takes(deep[2], -4.0) && eye_within([0.4, 1.68, -4.0], deep, CENTRE), "in after one: {deep:?}");
        assert!(fastest < 1.0 + far * 1.2, "with no jump: {fastest:.1} m a metre walked, from {far} m");
        let (out, fastest) = walk(-130, 70, -1.0);
        assert!(out[2] >= 0.19 && !eye_within([0.4, 1.68, 0.7], out, CENTRE), "out after one: {out:?}");
        assert!(fastest < 7.0, "with no jump: {fastest:.1} m a metre walked, from {far} m");
        let (_, fastest) = walk(-130, 1300, -1.0);
        assert!(fastest < 7.0, "nor further on, as it leaves the water: {fastest:.1} m a metre walked, from {far} m");
        for (from, to) in [(-130, 300), (300, -300)] {
            let (_, fastest) = walk(from, to, 0.08);
            assert!(fastest < 1.0 + far * 1.2, "nor looking along the gate: {fastest:.1} m a metre walked, from {far} m");
        }
    }
    let own = [0.0, 1.68, 3.0];
    let aside_of_it = [6.0, 3.0, -2.0];
    assert_eq!(eye_held(own, aside_of_it, CENTRE), aside_of_it, "past the ring, not through it: left alone");
    assert!(!eye_within(own, aside_of_it, CENTRE));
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
