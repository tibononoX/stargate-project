//! What a gate's state shows as its parts move.
use rules::address::{DialMode, PlanetInfo};
use rules::gate::{IrisState, resting_gate};
use rules::timings::TIMINGS;
use sim::gating::Gating;
use sim::gating::motion::{IRIS_CLOSED, IRIS_MS};

/// An iris told to shut goes there little by little, never back on its way, and stays; told to open, it is out of the way again.
#[test]
fn an_iris_shuts_and_opens_little_by_little() {
    let planet = PlanetInfo { id: 1, address: "gfESQk".into(), poo: 1, dial_mode: DialMode::Earth, has_iris: true, hidden: false, leads_nowhere: false };
    let (mut gate, mut gating, mut now) = (resting_gate(&planet), Gating::default(), 1000.0);
    gating.step(Some(&gate), DialMode::Earth, &TIMINGS, now, now);
    let open = gating.pose(now).iris;
    for (closed, from, to) in [(true, open, IRIS_CLOSED), (false, IRIS_CLOSED, open)] {
        gate.iris = Some(IrisState { closed, moving_until: Some(now + IRIS_MS) });
        let (mut was, mut between) = (0.0, 0);
        for _ in 0..(IRIS_MS / 16.0) as usize + 2 {
            now += 16.0;
            assert_eq!(gating.step(Some(&gate), DialMode::Earth, &TIMINGS, now, now).iris_closed, closed);
            let share = (gating.pose(now).iris - from) / (to - from);
            assert!(share >= was - 1e-9 && share < was + 0.1, "from {was} of its way to {share}");
            between += usize::from(share > 0.01 && share < 0.99);
            was = share;
        }
        assert!(gating.pose(now).iris == to && between > 50, "at {} after {between} steps on its way", gating.pose(now).iris);
    }
}
