//! A rock as whoever walks meets it, against today's (`rocksMet.jsonl`, `tools/today/answers/walk.ts`): a made-up shape lying on a slope in three
//! ways; how it lies, its top over sixty places, its outline and its box; a round post. Where today's answers are not at hand, nothing is held.
#![allow(clippy::unwrap_used)]
use std::sync::Arc;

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
    for (k, (line, lies)) in all.iter().zip([Lies::Leaning, Lies::Slab, Lies::Flat]).enumerate() {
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
