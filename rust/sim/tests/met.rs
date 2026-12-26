//! A rock as whoever walks meets it, against today's (`rocksMet.jsonl`, `tools/today/answers/walk.ts`): a made-up shape lying on a slope in three
//! ways; how it lies, its top over sixty places, its outline and its box; a round post. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use std::sync::Arc;

use forms::rocks::kinds::Turned;
use forms::rocks::shape::{SIDE, Shape};
use sim::met::{Lies, RockHere, laid, round_solid};

#[test]
fn a_rock_is_met_as_today() {
    let Some(all) = today::lines("rocksMet.jsonl") else {
        println!("today's answers are not at hand: nothing held");
        return;
    };
    let mut heights = vec![0f32; SIDE * SIDE];
    for j in 0..SIDE {
        for i in 0..SIDE {
            let (x, z) = (((i as f64 + 0.5) / SIDE as f64) * 2.0 - 1.0, ((j as f64 + 0.5) / SIDE as f64) * 2.0 - 1.0);
            heights[j * SIDE + i] = if x * x + z * z < 0.8 { 0.6 * (1.0 - 0.7 * (x * x + z * z)) + 0.1 * x } else { -1.0 } as f32;
        }
    }
    let outline: Vec<f32> = vec![0.45, 0.0, 0.0, 0.2, 0.1, 0.4, -0.25, 0.0, 0.38, -0.44, 0.05, 0.0, -0.2, 0.0, -0.4, 0.25, 0.2, -0.36];
    let shape = Arc::new(Shape { pieces: vec![(outline, [0.02, 0.6, 0.01])], heights, half: 0.5 });
    let reals = |v: &serde_json::Value| -> Vec<f64> { v.as_array().unwrap().iter().map(|x| x.as_f64().unwrap()).collect() };
    let near = |a: &[f64], b: &[f64]| a.len() == b.len() && a.iter().zip(b).all(|(x, y)| (x - y).abs() < 1e-12);
    let way = |turned, lean| Lies { turned, lean };
    for (k, (line, lies)) in all.iter().zip([way(Turned::Any, 0.16), way(Turned::Alike, 0.0), way(Turned::Any, 0.0)]).enumerate() {
        let to = laid(lies, 1.3, [-0.12, 1.0, 0.2]);
        assert!(near(&to, &reals(&line["to"])), "{lies:?}: laid {to:?}");
        let r = Arc::new(RockHere { at: [3.5, 0.4, -2.25], size: 1.7 + 0.1 * k as f64, to, shape: shape.clone() });
        for t in line["tops"].as_array().unwrap() {
            let (x, z, ours) = (t[0].as_f64().unwrap(), t[1].as_f64().unwrap(), r.top(t[0].as_f64().unwrap(), t[1].as_f64().unwrap()));
            match t[2].as_f64() {
                Some(top) => assert!((top - ours).abs() < 1e-9, "{lies:?} at {x}, {z}: {ours}, today's {top}"),
                None => assert!(!ours.is_finite(), "{lies:?} at {x}, {z}: {ours}, today's none"),
            }
        }
        let mut solids = Vec::new();
        r.solids(&mut solids);
        let s = &solids[0];
        assert!(near(&[s.x0, s.x1, s.z0, s.z1, s.top0], &reals(&line["box"])) && near(s.poly.as_deref().unwrap(), &reals(&line["poly"])), "{lies:?}: its outline");
    }
    let post = round_solid(1.5, -0.5, 0.4);
    assert!(near(&[post.x0, post.x1, post.z0, post.z1, post.top0], &reals(&all[3]["post"])) && near(post.poly.as_deref().unwrap(), &reals(&all[3]["poly"])));
}

/// Every other stone is its form's mirror image, the bedrock never; a mirrored one's middle, its upright and the way its length lies as they were; what stops a
/// walker is mirrored with it.
#[test]
fn every_other_stone_is_its_mirror_image() {
    let step = std::f64::consts::TAU / 1024.0;
    let across = |t: [f64; 9]| (t[1] * t[5] - t[2] * t[4]) * t[6] + (t[2] * t[3] - t[0] * t[5]) * t[7] + (t[0] * t[4] - t[1] * t[3]) * t[8];
    for turned in [Turned::Any, Turned::UpSlope, Turned::DownSlope, Turned::Alike] {
        for k in 0..1024 {
            // (As the card reads it too, in half as many digits.)
            let to = laid(Lies { turned, lean: 0.1 }, f64::from((f64::from(k) * step) as f32), [0.2, 1.0, -0.1]);
            let mirrored = turned != Turned::Alike && k % 2 == 1;
            assert!((across(to) - if mirrored { -1.0 } else { 1.0 }).abs() < 1e-6, "{turned:?} {k}: {}", across(to));
        }
    }
    let text = include_str!("../../draw/shaders/stones/kinds.wgsl");
    assert!(text.contains("turned != 1 && (i32(turn_in * 162.97466 + 0.5) & 1) == 1") && (1024.0 / std::f64::consts::TAU - 162.97466).abs() < 1e-5);
}

/// A stone that came down its slope lies along it, and a river's dips up it, its upper end down the slope; on the level any way. Each a frame still
/// square, its ground's way up its own but for its lean.
#[test]
fn a_stone_lies_as_its_slope_has_it() {
    let turns = || (0..64).map(|i| (f64::from(i) + 0.5) / 64.0 * std::f64::consts::TAU);
    let down = [0.3f64, 0.4];
    let ground = [down[0], 1.0, down[1]];
    for (turned, lean) in [(Turned::UpSlope, 0.0), (Turned::DownSlope, 0.12)] {
        let mut ends = [0, 0];
        for t in turns() {
            let to = laid(Lies { turned, lean }, t, ground);
            for (a, b) in [(0, 3), (3, 6), (0, 6)] {
                assert!((0..3).map(|k| to[a + k] * to[b + k]).sum::<f64>().abs() < 1e-9 && ((0..3).map(|k| to[a + k].powi(2)).sum::<f64>() - 1.0).abs() < 1e-9);
            }
            let along = (to[0] * down[0] + to[2] * down[1]) / 0.5;
            assert!(along.abs() > 0.7, "{turned:?} at {t}: {along}");
            ends[usize::from(along > 0.0)] += 1;
        }
        assert!(if turned == Turned::UpSlope { ends == [0, 64] } else { ends[0] > 20 && ends[1] > 20 }, "{turned:?}: {ends:?}");
        let level: Vec<f64> = turns().map(|t| laid(Lies { turned, lean }, t, [0.0, 1.0, 0.0])[0]).collect();
        assert!(level.iter().any(|x| *x < -0.9) && level.iter().any(|x| *x > 0.9), "{turned:?}: any way on the level");
    }
}

/// A tower of ice stands upright on the steep end of its glacier, any way round: lying as its ground did, a crowd of them stuck out of it like planks.
#[test]
fn a_tower_of_ice_stands_upright_on_a_steep_slope() {
    let all: Vec<[f64; 9]> = (0..32).map(|i| laid(Lies { turned: Turned::Upright, lean: 0.0 }, f64::from(i) / 32.0 * std::f64::consts::TAU, [0.8, 1.0, 0.4])).collect();
    assert!(all.iter().all(|to| to[4] > 7f64.to_radians().cos()), "{:?}", all[0]);
    assert!(all.iter().any(|to| to[0] < -0.9) && all.iter().any(|to| to[0] > 0.9));
}
