//! On foot, what stands in one's way stops one.
#![allow(clippy::unwrap_used)]

use sim::foot::{Ground, Input, Mover, Pace, Solid, moved};

/// He runs from `from` towards `to` for three seconds over level ground `high` m up, among `blocks`: where he went, and how near he came to `to`.
fn run_at(blocks: &[Solid], high: f64, from: [f64; 2], to: [f64; 2]) -> ([f64; 2], f64) {
    let earth = move |_: f64, _: f64| high;
    let ground = Ground { earth: &earth, solids: &[], blocks };
    let (dx, dz) = (to[0] - from[0], to[1] - from[1]);
    let l = dx.hypot(dz);
    let input = Input { x: dx / l, z: dz / l, pace: Pace::Run, jump: false, crouch: false, faces: None };
    let mut m = Mover::standing([from[0], high, from[1]], 0.0);
    let mut nearest = f64::INFINITY;
    for _ in 0..360 {
        m = moved(&m, &input, &ground, 1.0 / 120.0, 1.0);
        nearest = nearest.min((m.x - to[0]).hypot(m.z - to[1]));
    }
    ([m.x, m.z], nearest)
}

/// The owner's play-through, 2026-12-21: "missing collision with gate, dhd and trees". As today's: the ring's feet and the DHD stop him, its event
/// horizon too till the wormhole is calm, and a tree's trunk, on whatever ground it stands (today's posts were 99 m over the gate's ground: higher up
/// one went through them).
#[test]
fn the_gate_its_dhd_and_the_trees_stop_him() {
    use sim::met::{gate_built, round_post, round_solid};
    let [x, z, _] = forms::dhd::told::SPOT;
    let dhd = [x, z];
    let (mut gate, mut shut) = (Vec::new(), Vec::new());
    gate_built(false, &mut gate);
    gate_built(true, &mut shut);
    // (Run at the DHD from beside it, and at each of the ring's feet from in front: kept off them, his own width away.)
    let (_, near) = run_at(&gate, 0.0, [dhd[0] + 4.0, dhd[1] + 1.0], dhd);
    assert!(near > 0.5 + 0.2, "into the DHD: {near} m from its middle");
    for x in [-2.75, 2.75] {
        let ([_, z], _) = run_at(&gate, 0.0, [x, 4.0], [x, -4.0]);
        assert!(z > 0.3 + 0.2, "through the ring's foot at {x}: at z {z}");
    }
    // (Through the ring's middle while it is empty; not while its wormhole forms.)
    let ([_, z], _) = run_at(&gate, 0.0, [0.0, 4.0], [0.0, -4.0]);
    assert!(z < -3.0, "the empty ring is gone through: at z {z}");
    let ([_, z], _) = run_at(&shut, 0.0, [0.0, 4.0], [0.0, -4.0]);
    assert!(z > 0.06 + 0.2, "into the forming wormhole: at z {z}");
    // (A trunk 0.4 m thick at its foot, on ground 500 m up: it stops him; a post 99 m over the gate's ground did not.)
    let (_, near) = run_at(&[round_post(0.0, 0.0, 0.4, 500.0)], 500.0, [0.0, 4.0], [0.0, 0.0]);
    assert!(near > 0.4 + 0.2, "into the trunk: {near} m from its middle");
    let (_, near) = run_at(&[round_solid(0.0, 0.0, 0.4)], 500.0, [0.0, 4.0], [0.0, 0.0]);
    assert!(near < 0.1, "today's post this high: {near}");
}
