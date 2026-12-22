//! Walking against today's (`walked.jsonl`, `tools/today/answers/walk.ts`): the same made-up ground (a slope with a ledge to bump onto, a post, a
//! low beam, a rock with an outline and a sloping top), the same asks by the same seeded chance, 6000 beats of 1/120 s, the second half under a
//! lighter world's pull. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use std::sync::Arc;

use base::stream::Stream;
use sim::foot::{Ground, Input, Mover, Pace, Solid, moved};

const FAR: f64 = 1000.0;

#[test]
fn he_walks_as_today() {
    let Some(all) = today::lines("walked.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let earth = |x: f64, z: f64| 0.03 * x + 0.02 * (z - FAR) + if x > 6.0 { 0.25 } else { 0.0 };
    let rock = Solid {
        x0: -4.2,
        x1: -1.8,
        z0: FAR + 3.0,
        z1: FAR + 5.0,
        top0: 1.2,
        top1: 1.2,
        low: None,
        poly: Some(Arc::from([-4.0, FAR + 3.0, -2.0, FAR + 3.2, -1.8, FAR + 5.0, -4.2, FAR + 4.8])),
        surface: Some(Arc::new(|x, z| 0.6 + 0.3 * (x + 3.0) + 0.0 * z)),
    };
    let blocks = [Solid::boxed([2.0, 2.6], [FAR - 3.0, FAR - 2.4], 99.0), Solid { low: Some(1.5), ..Solid::boxed([-3.0, 3.0], [FAR + 7.0, FAR + 7.4], 3.0) }, rock];
    let ground = Ground { earth: &earth, solids: &[], blocks: &blocks };
    let mut random = Stream::new(99, 7);
    let mut m = Mover::standing([0.0, earth(0.0, FAR), FAR], 0.0);
    let mut input = Input { x: 0.0, z: 0.0, pace: Pace::Run, jump: false, crouch: false };
    let (mut worst, mut wrong) = (0f64, Vec::new());
    for beat in 0..6000usize {
        if beat % 40 == 0 {
            let (tx, tz) = (8.0 * random.share() - 4.0 - m.x, FAR + 10.0 * random.share() - 3.0 - m.z);
            let far = match base::sums::length([tx, tz]) {
                0.0 => 1.0,
                far => far,
            };
            let much = if random.share() < 0.15 { 0.0 } else { 0.3 + 0.7 * random.share() };
            let pace = [Pace::Walk, Pace::Run, Pace::Sprint][(random.share() * 3.0).floor() as usize];
            input = Input { x: (tx / far) * much, z: (tz / far) * much, pace, jump: random.share() < 0.25, crouch: random.share() < 0.12 };
        }
        m = moved(&m, &input, &ground, 1.0 / 120.0, if beat < 3000 { 1.0 } else { 0.4 });
        if beat % 20 == 19 {
            let line = &all[beat / 20];
            let real = |k: &str| line[k].as_f64().unwrap();
            let ours = [m.x, m.y, m.z - FAR, m.vx, m.vy, m.vz, m.facing, m.landed, m.wind];
            let off = ["x", "y", "z", "vx", "vy", "vz", "facing", "landed", "wind"].iter().zip(ours).map(|(k, v)| (real(k) - v).abs()).fold(0.0, f64::max);
            worst = worst.max(off);
            if off > 1e-9 || line["grounded"].as_bool() != Some(m.grounded) || line["crouched"].as_bool() != Some(m.crouched) {
                wrong.push((beat, off));
            }
        }
    }
    println!("{} of {} moments are not today's; the farthest off by {worst:e}", wrong.len(), all.len());
    assert!(wrong.is_empty(), "the first: {:?}", &wrong[..wrong.len().min(3)]);
}

/// He runs from `from` towards `to` for three seconds over level ground `high` m up, among `blocks`: where he went, and how near he came to `to`.
fn run_at(blocks: &[Solid], high: f64, from: [f64; 2], to: [f64; 2]) -> ([f64; 2], f64) {
    let earth = move |_: f64, _: f64| high;
    let ground = Ground { earth: &earth, solids: &[], blocks };
    let (dx, dz) = (to[0] - from[0], to[1] - from[1]);
    let l = dx.hypot(dz);
    let input = Input { x: dx / l, z: dz / l, pace: Pace::Run, jump: false, crouch: false };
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
