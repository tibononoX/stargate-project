//! Facing where he looks, whichever way he goes (`Input::faces`), as he does through his own eyes: how fast he goes each way, his chest kept to where he looks, his
//! boots not sliding, no step of his body a jump.
#![allow(clippy::unwrap_used)]
use forms::person::FIGURES;
use forms::person::math::{turn, turn_to};
use forms::person::model::read_model;
use forms::person::pack::unpacked;
use forms::person::skeleton::{Sided, bone, sided};
use sim::beat::BEAT;
use sim::foot::{Ground, Input, Mover, Pace, STILL, moved};
use sim::person::body::{Walker, Who, driven, walked, walker_at};
use sim::person::holds::MAN;
use sim::person::motion::motion_of;
use sim::person::recorded::JOGS;

fn file(name: &str) -> Vec<u8> {
    std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/assets/characters").join(name)).unwrap()
}
/// Him asked, beat by beat, a way (degrees to the right of where he looks; none: nothing), a pace, where he looks (degrees).
fn goes(looks_there: bool, asked: impl Fn(f64) -> (Option<f64>, Pace, f64), seconds: f64, mut each: impl FnMut(f64, &Mover, &Walker)) {
    let (model, motion) = (read_model(&file(FIGURES[0].1)).unwrap(), motion_of(&unpacked(&file(FIGURES[0].2)).unwrap()).unwrap());
    let who = Who { model: &model, motion: Some(&motion), jogs: JOGS, own_eyes: false };
    let ground = Ground { earth: &|_, _| 0.0, solids: &[], blocks: &[] };
    let mut m = Mover::standing([0.0; 3], 0.0);
    let mut w = walker_at(&m, &ground, &model, MAN, 1);
    for beat in 0..(seconds / BEAT) as usize {
        let t = beat as f64 * BEAT;
        let (way, pace, looks) = asked(t);
        // (To his right is less of an angle: 0 along z, a quarter turn along x.)
        let to = way.map(|w| (looks - w).to_radians());
        let input = Input { x: to.map_or(0.0, f64::sin), z: to.map_or(0.0, f64::cos), pace, faces: looks_there.then_some(looks.to_radians()), ..STILL };
        m = moved(&driven(&m, &w, &model), &input, &ground, BEAT, 1.0);
        w = walked(w, &m, &ground, BEAT, &who);
        each(t, &m, &w);
    }
}
fn faces(w: &Walker, b: usize) -> f64 {
    let z = turn(w.pose.turns[b], [0.0, 0.0, 1.0]);
    z[0].atan2(z[2])
}

#[test]
fn he_goes_every_way_facing_where_he_looks() {
    for (pace, name) in [(Pace::Walk, "walking"), (Pace::Run, "running"), (Pace::Sprint, "sprinting")] {
        for way in [0.0, 45.0, 90.0, 135.0, 180.0, -135.0, -90.0, -45.0] {
            let (mut fast, mut n, mut off, mut head, mut slid) = (0.0, 0.0, 0.0_f64, 0.0_f64, Vec::new());
            let mut was: Option<Walker> = None;
            goes(true, |_| (Some(way), pace, 30.0), 5.0, |t, m, w| {
                if t > 2.0 {
                    (fast, n) = (fast + m.vx.hypot(m.vz), n + 1.0);
                    off = off.max(turn_to(30.0_f64.to_radians(), faces(w, bone::UPPER_CHEST)).abs());
                    head = head.max((w.pose.at[bone::HEAD][0] - m.x).hypot(w.pose.at[bone::HEAD][2] - m.z));
                    if let Some(p) = &was {
                        for side in 0..2 {
                            let toes = sided(Sided::Toes, side);
                            if w.feet[side].planted && p.feet[side].planted {
                                slid.push((w.pose.at[toes][0] - p.pose.at[toes][0]).hypot(w.pose.at[toes][2] - p.pose.at[toes][2]) / BEAT);
                            }
                        }
                    }
                }
                was = Some(w.clone());
            });
            fast /= n;
            slid.sort_by(f64::total_cmp);
            let slid = [slid[slid.len() / 2], slid[slid.len() * 9 / 10], slid[slid.len() - 1]];
            println!("{name} {way:4.0}: {fast:.2} m/s, his chest {:.0} degrees off at most, his head {head:.2} m from over his feet, a boot down slides {slid:.2?} m/s, the middle, the 90th, the most", off.to_degrees());
            let top = match pace { Pace::Walk => 1.5, Pace::Sprint if way.abs() < 50.0 => 6.2, _ => 3.8 };
            let share = if way.abs() < 50.0 { 1.0 } else if way.abs() < 100.0 { 0.75 } else { 0.5 };
            assert!((fast / (top * share) - 1.0).abs() < 0.05, "{name} {way}: {fast:.2} m/s for {:.2}", top * share);
            assert!(slid[1] < 0.9, "{name} {way}: his boots slide, {slid:.2?} m/s");
            assert!(off.to_degrees() < 35.0, "{name} {way}: his chest {:.0} degrees from where he looks", off.to_degrees());
        }
    }
}

/// Round every way, stopping, turning the view quickly the while: no bone jumps from one beat to the next much more than as he turns to go each of those ways.
#[test]
fn from_one_way_to_another_nothing_of_him_jumps() {
    let ways = [Some(0.0), Some(90.0), Some(-90.0), Some(180.0), Some(0.0), Some(135.0), None, Some(-90.0), Some(-135.0), Some(45.0), Some(180.0), None];
    let bones = [("his head", bone::HEAD), ("his hips", bone::HIPS), ("a foot", sided(Sided::Foot, 0))];
    let most = |looks_there: bool| {
        let mut was: Option<(Walker, Mover)> = None;
        let mut worst = [(0.0_f64, 0.0); 3];
        let asked = |t: f64| (ways[(t / 0.9) as usize % ways.len()], if t < 11.0 { Pace::Walk } else { Pace::Run }, if t < 11.0 { 0.0 } else { (t - 11.0) * 140.0 });
        goes(looks_there, asked, 22.0, |t, m, w| {
            if let Some((p, pm)) = &was {
                for (k, (_, b)) in bones.iter().enumerate() {
                    let (own, had) = (w.pose.at[*b], p.pose.at[*b]);
                    let gone = (own[0] - had[0] - (m.x - pm.x)).hypot(own[1] - had[1]).hypot(own[2] - had[2] - (m.z - pm.z)) / BEAT;
                    if gone > worst[k].0 {
                        worst[k] = (gone, t);
                    }
                }
            }
            was = Some((w.clone(), *m));
        });
        worst
    };
    let (now, turning) = (most(true), most(false));
    for (k, (name, _)) in bones.iter().enumerate() {
        println!("{name}: {:.2} m/s over his own way at the most (at {:.2} s), {:.2} turning to each way ({:.2})", now[k].0, now[k].1, turning[k].0, turning[k].1);
    }
    assert!((0..3).all(|k| now[k].0 < 1.5 * turning[k].0), "{now:?} against {turning:?}");
}
