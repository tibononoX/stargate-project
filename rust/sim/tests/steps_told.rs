//! What his feet are told to do against what is drawn of them: a foot is told down (and so heard) as its boot comes to the ground, at each of his paces.
#![allow(clippy::unwrap_used)]
use forms::person::FIGURES;
use forms::person::model::read_model;
use forms::person::pack::unpacked;
use forms::person::skeleton::{Sided, reference, sided};
use sim::beat::BEAT;
use sim::foot::{Ground, Input, Mover, Pace, STILL, moved};
use sim::person::body::{Cue, Who, driven, point_of, walked, walker_at};
use sim::person::holds::MAN;
use sim::person::motion::motion_of;
use sim::person::recorded::JOGS;

/// A boot's heel behind his ankle, its tip ahead of his toes' joint, m, in the man standing straight.
const SOLE: [f64; 2] = [-0.07, 0.06];
/// A boot is down so near the ground, m; it was up so far from it.
const DOWN: f64 = 0.01;
const UP: f64 = 0.02;

fn file(name: &str) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/assets/characters").join(name)).unwrap()
}

#[test]
fn a_foot_is_told_down_as_its_boot_comes_to_the_ground() {
    let (model, motion) = (read_model(&file(FIGURES[0].1)).unwrap(), motion_of(&unpacked(&file(FIGURES[0].2)).unwrap()).unwrap());
    let who = Who { model: &model, motion: Some(&motion), jogs: JOGS, own_eyes: false };
    let ground = Ground { earth: &|_, _| 0.0, solids: &[], blocks: &[] };
    for (name, much, pace) in [("a slow walk", 0.35, Pace::Walk), ("a walk", 1.0, Pace::Walk), ("a run", 1.0, Pace::Run), ("a sprint", 1.0, Pace::Sprint)] {
        let mut m = Mover::standing([0.0; 3], 0.0);
        let mut w = walker_at(&m, &ground, &model, MAN, 1);
        // Each boot: whether it is up, when it last came down; ms from that to its being told.
        let (mut up, mut came, mut off) = ([false; 2], [0.0; 2], Vec::new());
        let mut told = [true; 2];
        for beat in 0..(8.0 / BEAT) as usize {
            m = moved(&driven(&m, &w, &model), &Input { z: much, pace, ..STILL }, &ground, BEAT, 1.0);
            w = walked(w, &m, &ground, BEAT, &who);
            let ms = beat as f64 * BEAT * 1000.0;
            for side in 0..2 {
                let at = |b: Sided, off: f64| {
                    let r = reference(sided(b, side));
                    point_of(&w, &model, sided(b, side), [r[0], 0.0, r[2] + off])[1]
                };
                let low = at(Sided::Foot, SOLE[0]).min(at(Sided::Toes, SOLE[1]));
                if low > UP {
                    (up[side], told[side]) = (true, false);
                } else if up[side] && low < DOWN {
                    (up[side], came[side]) = (false, ms);
                }
                // (Not as he sets off; the first of each step.)
                if w.did.iter().any(|d| d.kind == Cue::Step && d.side == side) && !told[side] {
                    told[side] = true;
                    if ms > 3000.0 {
                        assert!(!up[side], "{name}: told down {:.1} cm over the ground", low * 100.0);
                        off.push(ms - came[side]);
                    }
                }
            }
        }
        off.sort_by(f64::total_cmp);
        println!("{name}: {} steps in 5 s, told so many ms after the boot is within {DOWN} m: {off:.0?}", off.len());
        assert!(off.len() > 5 && off.iter().all(|ms| *ms < 30.0), "{name}: {off:.0?}");
    }
}
