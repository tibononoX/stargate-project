//! Someone on foot by a thing: his hands are kept clear of it.
#![allow(clippy::unwrap_used)]
use forms::person::FIGURES;
use forms::person::model::{Model, read_model};
use forms::person::pack::unpacked;
use sim::foot::{Ground, Mover};
use sim::person::body::{Who, walked, walker_at};
use sim::person::holds::MAN;
use sim::person::motion::{Motion, motion_of};
use sim::person::recorded::JOGS;

fn file(name: &str) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/assets/characters").join(name)).unwrap()
}
fn models() -> Vec<Model> {
    FIGURES.iter().map(|f| read_model(&file(f.1)).unwrap()).collect()
}
fn motions() -> Vec<Motion> {
    FIGURES.iter().map(|f| motion_of(&unpacked(&file(f.2)).unwrap()).unwrap()).collect()
}

/// Today's `clearOfWalls`: standing by a rock or a wall, his hand is kept out of it (on his side, 5 cm off), not through it.
#[test]
fn his_hands_are_kept_clear_of_what_he_stands_by() {
    use forms::person::skeleton::{Sided, sided};
    use sim::foot::Solid;
    let (models, motions) = (models(), motions());
    let who = Who { model: &models[0], motion: Some(&motions[0]), jogs: JOGS };
    let earth = |_: f64, _: f64| 0.0;
    let stood = Mover::standing([0.0; 3], 0.0);
    let hands = |blocks: &[Solid]| {
        let ground = Ground { earth: &earth, solids: &[], blocks };
        let mut w = walker_at(&stood, &ground, &models[0], MAN, 1);
        for _ in 0..120 {
            w = walked(w, &stood, &ground, 1.0 / 60.0, &who);
        }
        [0, 1].map(|side| w.pose.at[sided(Sided::Hand, side)])
    };
    let free = hands(&[]);
    // (A wall as high as his shoulders, its near side 3 cm inside where his outer hand hangs.)
    let side = if free[0][0].abs() > free[1][0].abs() { 0 } else { 1 };
    let (h, s) = (free[side], free[side][0].signum());
    let edge = h[0] - 0.03 * s;
    let wall = if s > 0.0 { Solid::boxed([edge, edge + 1.0], [-1.0, 1.0], 1.5) } else { Solid::boxed([edge - 1.0, edge], [-1.0, 1.0], 1.5) };
    let by = hands(std::slice::from_ref(&wall));
    // (Out of it as far as his own thigh lets it: it pushes the hand back out as today's does, `clear_of_him`.)
    let (moved, within) = ((h[0] - by[side][0]) * s, (by[side][0] - edge) * s);
    assert!(moved > 0.02 && within < 0.005, "his hand out of the wall: {:?} by {edge}, free {h:?}", by[side]);
    assert!((by[1 - side][0] - free[1 - side][0]).abs() < 0.02, "his other hand much as it was");
}
/// His hand put out to what he uses comes to it, a finger or its flat, either hand, him and her, standing and walking by; it goes there and back with no jump of his elbow; what is out of his
/// reach is said to be; and with no hand out nothing of him is other than it was.
#[test]
fn his_hand_comes_to_what_he_uses() {
    use forms::person::math::{add_k, length, sub, unit};
    use forms::person::skeleton::{Sided, sided};
    use sim::person::reaches::{Reach, reached, within};
    use sim::used::{Hand, Touch};
    let (models, motions) = (models(), motions());
    let earth = |_: f64, _: f64| 0.0;
    for (model, motion) in models.iter().zip(&motions) {
        let who = Who { model, motion: Some(motion), jogs: JOGS };
        let ground = Ground { earth: &earth, solids: &[], blocks: &[] };
        let stood = Mover::standing([0.0; 3], 0.0);
        let mut w = walker_at(&stood, &ground, model, MAN, 1);
        for _ in 0..60 {
            w = walked(w, &stood, &ground, 1.0 / 60.0, &who);
        }
        let pose = w.pose;
        for (side, at, way, hand) in [
            (1, [-0.1, 0.98, 0.55], [0.0, -0.55, 0.83], Hand::Finger),
            (1, [-0.35, 1.35, 0.6], [0.0, 0.0, 1.0], Hand::Flat),
            (1, [0.1, 1.1, 0.5], [0.0, -0.4, 0.9], Hand::Finger),
            (0, [0.4, 1.2, 0.5], [0.3, 0.0, 0.95], Hand::Finger),
            (0, [0.3, 1.1, 0.4], [0.0, 0.0, 1.0], Hand::Flat),
            (1, [-0.2, 1.0, 0.72], [0.0, -0.4, 0.9], Hand::Finger),
        ] {
            let touch = Touch { side, at, way: unit(way), hand };
            assert!(within(model, &pose, &touch), "{at:?} is in reach");
            assert_eq!(reached(model, &pose, &Reach { touch, share: 0.0 }), pose);
            let [arm, fore, wrist, fingers] = [Sided::UpperArm, Sided::LowerArm, Sided::Hand, Sided::Fingers].map(|b| sided(b, side));
            let there = reached(model, &pose, &Reach { touch, share: 1.0 });
            // (His knuckles behind it by a finger's length, or by half his hand's thickness.)
            let by = if hand == Hand::Finger { unit(sub(there.at[fingers], there.at[wrist])) } else { unit(way) };
            let long = if hand == Hand::Finger { 0.088 } else { 0.022 } * model.size;
            let off = length(sub(add_k(there.at[fingers], by, long), at));
            assert!(off < 0.02, "{hand:?} of {side} comes to {at:?}: {off} m off");
            // (His arm's bones keep their lengths, his feet where they are.)
            for (a, b) in [(arm, fore), (fore, wrist)] {
                assert!((length(sub(there.at[a], there.at[b])) - length(sub(pose.at[a], pose.at[b]))).abs() < 1e-6);
            }
            assert!([0, 1].iter().all(|s| there.at[sided(Sided::Foot, *s)] == pose.at[sided(Sided::Foot, *s)]));
            let mut last = pose;
            for k in 1..=60 {
                let now = reached(model, &pose, &Reach { touch, share: f64::from(k) / 60.0 });
                for b in [fore, wrist] {
                    let went = length(sub(now.at[b], last.at[b]));
                    assert!(went < 0.06, "{hand:?} of {side} to {at:?} at {k}: joint {b} jumps {went} m");
                }
                last = now;
            }
        }
        let far = Touch { side: 1, at: [0.0, 1.0, 1.6], way: [0.0, 0.0, 1.0], hand: Hand::Finger };
        assert!(!within(model, &pose, &far));
        // (Walking by it too: the walk goes on under it.)
        let mut m = stood;
        for k in 0..60 {
            m.z += 1.4 / 60.0;
            m.vz = 1.4;
            let touch = Touch { side: 1, at: [-0.3, 1.1, 1.8], way: [0.0, 0.0, 1.0], hand: Hand::Finger };
            w.reach = within(model, &w.pose, &touch).then_some(Reach { touch, share: 1.0 });
            w = walked(w, &m, &ground, 1.0 / 60.0, &who);
            assert!(w.pose.at.iter().flatten().all(|v| v.is_finite()), "beat {k}");
        }
    }
}
