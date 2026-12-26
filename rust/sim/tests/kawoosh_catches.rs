//! Whom the kawoosh catches as the gate opens.
use forms::gate::told::{Footing, centre_for};
use sim::vortex::VORTEX_DEFAULTS;
use sim::vortex::own::{caught, own_of};
use sim::vortex::plume::reach_at;

/// At its full reach it has whoever stands before the gate's middle; none behind the gate, past its end, well aside of it, or before it began.
#[test]
fn it_catches_who_stands_before_the_gate_and_no_other() {
    let centre = centre_for(Footing::Buried);
    for at in [0.0, 1_797_000_000_123.0, 5_000.0] {
        let own = own_of(at, &VORTEX_DEFAULTS);
        let far = |ms: f64| reach_at(ms, own.shape.length);
        let full = (0..400).map(|k| f64::from(k) * 10.0).max_by(|a, b| far(*a).total_cmp(&far(*b))).unwrap_or(0.0);
        assert!(far(full) > 3.0, "it reaches {} m", far(full));
        for z in [0.0, 1.0, 2.0] {
            assert!(caught([0.0, 0.0, z], centre, full, &own), "{z} m before it, {full} ms on");
        }
        for (what, [x, z], ms) in [("behind", [0.0, -1.0], full), ("past its end", [0.0, far(full) + 0.5], full), ("aside", [6.0, 1.0], full), ("not begun", [0.0, 1.0], 0.0)] {
            assert!(!caught([x, 0.0, z], centre, ms, &own), "{what}: {x}, {z}, {ms} ms on");
        }
    }
}
