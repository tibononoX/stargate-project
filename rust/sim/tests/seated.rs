//! Sitting down in the puddle jumper and standing up against today's (`tools/today/answers/seats.ts`): the man, parked as `aboard.ts` parks it,
//! level and turned a little; each place, where he is seated, him set down into it from standing in the aisle by it at so many shares of the way,
//! where he stands up. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use forms::jumper::cabin::floor;
use forms::jumper::told::{Parked, turn_of};
use forms::person::FIGURES;
use forms::person::model::read_model;
use forms::person::pose::Spot;
use sim::aboard::{SPOT, SPOT_YAW, parked_on};
use sim::foot::{Ground, Mover};
use sim::person::body::walker_at;
use sim::person::holds::MAN;
use sim::seated::{Arms, SIT, Stood, pilot, places, seat_of, seated, stood_up};
use sim::ship::STANDS;
use today::Value;

const SHIFT: [f64; 2] = [0.0, 1000.0];
const SHARES: [f64; 8] = [-0.1, 0.0, 0.2, 0.5, 0.6, 0.9, 1.0, 1.4];
fn earth_of(x: f64, z: f64) -> f64 {
    0.02 * (x - 11.0) + 0.015 * (z - 2.0)
}
fn num(v: &Value) -> f64 {
    v.as_f64().unwrap_or_else(|| if v.as_str() == Some("-0") { -0.0 } else { panic!("not a number: {v}") })
}
fn nums(v: &Value) -> Vec<f64> {
    v.as_array().unwrap().iter().map(num).collect()
}
/// How far apart, as a share of the larger, or so much near nought.
fn rel(a: f64, b: f64) -> f64 {
    (a - b).abs() / a.abs().max(b.abs()).max(1.0)
}

#[test]
fn its_places_are_todays() {
    let Some(all) = today::lines("seats.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let t = &all[0];
    assert_eq!(t["pilot"].as_u64(), Some(pilot() as u64));
    assert_eq!(num(&t["sit"]), SIT);
    let theirs = t["places"].as_array().unwrap();
    assert_eq!(theirs.len(), places().len());
    for (p, q) in places().iter().zip(theirs) {
        assert_eq!(q["name"].as_str(), Some(p.name));
        let ours = [&p.hips[..], &p.way, &[p.feet], &p.spot.lo, &p.spot.hi, &p.up].concat();
        let all = [nums(&q["hips"]), nums(&q["way"]), vec![num(&q["feet"])], nums(&q["box"]["lo"]), nums(&q["box"]["hi"]), nums(&q["up"])].concat();
        assert_eq!(all.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), ours.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), "{}", p.name);
        assert_eq!(q["arms"].as_str(), Some(if p.arms == Arms::Desk { "desk" } else { "lap" }));
    }
    println!("its {} places, all today's to the bit", theirs.len());
}

#[test]
fn he_sits_as_today() {
    let (Some(seats), Some(poses), Some(skins), Some(rests)) =
        (today::list::<f64>("seats/seat.f64"), today::list::<f64>("seats/pose.f64"), today::list::<f32>("seats/skin.f32"), today::list::<f64>("seats/rest.f64"))
    else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let file = std::fs::read(std::path::Path::new(env!("CARGO_MANIFEST_DIR")).join("../../web/src/assets/characters").join(FIGURES[0].1)).unwrap();
    let model = read_model(&file).unwrap();
    let parked = parked_on(SPOT, SPOT_YAW, &earth_of);
    let turned = Parked { at: parked.at, turn: turn_of(std::f64::consts::PI + 0.12) };
    let (mut seat_far, mut seat_off, mut pose_far, mut pose_off, mut skin_far, mut skin_off, mut n) = (0f64, 0usize, 0f64, 0usize, 0u32, 0usize, 0usize);
    let mut skin_apart = 0f64;
    let (mut ours_seat, mut ours_rest) = (Vec::new(), Vec::new());
    for p in [parked, turned] {
        for (k, place) in places().iter().enumerate() {
            let s = seat_of(place, &p, STANDS, model.size, SHIFT);
            ours_seat.extend([s.at.x, s.at.y, s.at.z, s.at.facing, s.up]);
            for f in s.feet {
                ours_seat.extend([f.x, f.y, f.z, f.heading, f.slope, f.bend, f.grade[0], f.grade[1]]);
                ours_seat.extend(f.knee.unwrap());
            }
            let [x, y, z] = stood_up(place, &p, STANDS, floor());
            let flat = |_: f64, _: f64| y;
            let ground = Ground { earth: &flat, solids: &[], blocks: &[] };
            let m = Mover::standing([x + SHIFT[0], y, z + SHIFT[1]], 0.7 * k as f64);
            let w = walker_at(&m, &ground, &model, MAN, 1);
            let from = Stood::of(&w, Spot { x: m.x, y: m.y, z: m.z, facing: m.facing });
            for t in SHARES {
                let sat = seated(w.clone(), &model, &from, &s, t);
                let ours = sat.pose.turns.iter().flatten().chain(sat.pose.at.iter().flatten());
                for (a, b) in poses[n * 196..(n + 1) * 196].iter().zip(ours) {
                    pose_off += usize::from(a.to_bits() != b.to_bits());
                    pose_far = pose_far.max(rel(*a, *b));
                }
                let joints = sat.skin.len();
                for (a, b) in skins[n * joints..(n + 1) * joints].iter().zip(&sat.skin) {
                    skin_off += usize::from(a.to_bits() != b.to_bits());
                    // (A number near nought, made of two that cancel, is many of its own steps apart when one of its makers is a step off: held
                    // within 1e-8 of today's then, as `person_moves.rs` holds it.)
                    skin_far = skin_far.max(a.to_bits().abs_diff(b.to_bits()));
                    skin_apart = skin_apart.max((f64::from(*a) - f64::from(*b)).abs());
                }
                ours_rest.push(f64::from(u8::from(sat.at_rest)));
                n += 1;
            }
            ours_rest.extend([x, y, z]);
        }
    }
    assert_eq!(seats.len(), ours_seat.len());
    for (a, b) in seats.iter().zip(&ours_seat) {
        seat_off += usize::from(a.to_bits() != b.to_bits());
        seat_far = seat_far.max(rel(*a, *b));
    }
    assert_eq!(poses.len(), n * 196, "so many poses");
    assert_eq!(rests.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), ours_rest.iter().map(|v| v.to_bits()).collect::<Vec<_>>(), "at rest, and where he stands up");
    println!("where he is seated: {} numbers, {seat_off} not to the bit, the farthest {seat_far:e} of them apart", seats.len());
    println!("{n} poses set down: {} numbers, {pose_off} not to the bit, the farthest {pose_far:e} of them apart; their skins {} numbers, {skin_off} not to the bit, the farthest {skin_far} steps, {skin_apart:e} apart", poses.len(), skins.len());
    assert!(seat_far == 0.0 && pose_far <= 1e-9 && skin_apart <= 1e-8);
}

/// Every place sat in, but flown only from the cockpit's two front seats (today's `PILOTS`); one's eyes in each as over the pilot's hips,
/// turned as it faces: on a bench, across the cabin, over it.
#[test]
fn every_place_is_sat_in_and_two_fly() {
    let all = places();
    let flown: Vec<usize> = (0..all.len()).filter(|&k| sim::seated::flies_from(k)).collect();
    assert!(flown.len() == 2 && flown.contains(&pilot()) && flown.iter().all(|&k| k < 4 && all[k].way == [0.0, 1.0]), "{flown:?}");
    let pilots = [0.56, 1.4, 1.6];
    assert_eq!(sim::seated::eyes_of(pilot(), pilots), pilots);
    let p = all[pilot()].hips;
    for (k, place) in all.iter().enumerate() {
        let e = sim::seated::eyes_of(k, pilots);
        let ahead = (e[0] - place.hips[0]) * place.way[0] + (e[2] - place.hips[2]) * place.way[1];
        assert!((e[1] - place.hips[1] - (pilots[1] - p[1])).abs() < 1e-12 && (ahead - (pilots[2] - p[2])).abs() < 1e-12, "{k}: {e:?}");
    }
}
