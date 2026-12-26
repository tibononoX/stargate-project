//! What the card is told of the kawoosh: its meshes whole, nothing where there is none of it.
#![allow(clippy::unwrap_used)]
use forms::gate::told::Footing;
use sim::horizon::HORIZON_DEFAULTS;
use sim::horizon::told::Now;
use sim::vortex::told::{
    Room, Seen, out_now, vortex,
};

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
