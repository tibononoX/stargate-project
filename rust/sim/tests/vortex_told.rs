//! What the card is told of the kawoosh: its meshes whole, nothing where there is none of it.
#![allow(clippy::unwrap_used)]
use forms::gate::told::Footing;
use sim::horizon::HORIZON_DEFAULTS;
use sim::horizon::told::Now;
use sim::vortex::told::{Room, Seen, out_now, picture_size, vortex};

/// Nothing is told where there is none of it, past the gate's first frames.
#[test]
fn none_of_it() {
    let now = Now {
        ms: 5000.0,
        horizon: &HORIZON_DEFAULTS,
        look: &sim::vortex::VORTEX_DEFAULTS,
        passage: None,
        vortex: None,
        ripples: &[],
        sea: true,
        footing: Footing::Buried,
        sheen: [0.0, 0.0],
    };
    assert_eq!(out_now(&now), None);
    let seen = Seen { see: &[0.0; 16], w: 800.0, h: 600.0, px: 500.0, across: 200.0, eye: [0.0, 2.0, 5.0], bent: [0.0, 0.0, 1.0], first: false };
    vortex(&mut Room::new(), &now, None, &seen, &mut |step| panic!("{step:?}"));
}

/// Walked up to, its picture has a few sizes, not one a step: each is made anew. Never smaller than its share of the view asks, nor a sixteenth more.
#[test]
fn its_picture_keeps_its_size_for_some_steps() {
    let size = |across: f64| {
        let seen = Seen { see: &[0.0; 16], w: 1280.0, h: 720.0, px: 720.0, across, eye: [0.0, 2.0, 5.0], bent: [0.0, 0.0, 1.0], first: false };
        picture_size(&seen).0
    };
    let mut sizes = Vec::new();
    for step in 0..2000 {
        let across = f64::from(step);
        let asked = 1280.0 * (1.3 - 0.75 * (across / 720.0 - 0.4).max(0.0)).clamp(0.45, 1.0);
        let [w, _] = size(across);
        assert!(w as f64 >= asked - 1.0 && w as f64 <= asked + 81.0, "{across}: {w} for {asked}");
        sizes.push(w);
    }
    sizes.dedup();
    assert_eq!(size(250.0), [1280, 720]);
    assert!(sizes.len() <= 10, "{sizes:?}");
}
