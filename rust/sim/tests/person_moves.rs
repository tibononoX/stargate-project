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
    let who = Who { model: &models[0], motion: Some(&motions[0]), jogs: JOGS, own_eyes: false };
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
