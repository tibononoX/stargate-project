//! A rock as whoever walks meets it: how it lies on a slope, its top, its outline, its mirror image.
#![allow(clippy::unwrap_used)]
use std::sync::Arc;

use forms::rocks::kinds::Turned;
use forms::rocks::shape::{SIDE, Shape};
use sim::met::{Lies, RockHere, laid, rocks_top, round_solid};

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

/// One stands on a rock's top, as high as its size makes it, and not past its edge; what stops a walker is its outline, within its box. A round post is round.
#[test]
fn a_rock_is_stood_on_and_stops_a_walker() {
    let across = |k: usize| (k as f64 + 0.5) / SIDE as f64 * 2.0 - 1.0;
    let dome = |x: f64, z: f64| if x * x + z * z < 0.8 { 0.6 * (1.0 - 0.7 * (x * x + z * z)) } else { -1.0 };
    let heights = (0..SIDE * SIDE).map(|k| dome(across(k % SIDE), across(k / SIDE)) as f32).collect();
    let outline: Vec<f32> = (0..6).map(|k| (f64::from(k) * std::f64::consts::PI / 3.0).sin_cos()).flat_map(|(s, c)| [0.45 * s, 0.0, 0.45 * c]).map(|v| v as f32).collect();
    let shape = Arc::new(Shape { pieces: vec![(outline, [0.0, 0.6, 0.0])], heights, half: 0.5, open: None });
    let (at, size) = ([3.5, 0.4, -2.25], 1.7);
    let r = Arc::new(RockHere { at, size, to: laid(Lies { turned: Turned::Alike, lean: 0.0 }, 0.0, [0.0, 1.0, 0.0]), shape });
    let top = r.top(at[0], at[2]);
    assert!((top - (at[1] + 0.6 * size)).abs() < 0.05, "its top {top} m");
    for k in 0..12 {
        let (s, c) = (f64::from(k) * std::f64::consts::PI / 6.0).sin_cos();
        let by = |far: f64| r.top(at[0] + far * c, at[2] + far * s);
        assert!(by(0.3) < top && by(0.3) > at[1] && !by(1.0).is_finite(), "{k}: {} on it, {} past it", by(0.3), by(1.0));
    }
    let mut solids = Vec::new();
    r.solids(&mut solids);
    let (one, post) = (&solids[0], round_solid(1.5, -0.5, 0.4));
    assert!(solids.len() == 1 && one.x0 < at[0] && one.x1 > at[0] && one.z0 < at[2] && one.z1 > at[2], "round its middle");
    for (s, wide, [x, z]) in [(one, 0.45 * size, [at[0], at[2]]), (&post, 0.4, [1.5, -0.5])] {
        for p in s.poly.as_deref().unwrap().chunks_exact(2) {
            assert!(((p[0] - x).hypot(p[1] - z) - wide).abs() < 1e-6, "a corner of its outline {p:?}, {wide} m from its middle");
            assert!((s.x0 - 1e-9..=s.x1 + 1e-9).contains(&p[0]) && (s.z0 - 1e-9..=s.z1 + 1e-9).contains(&p[1]), "within its box: {p:?}");
        }
    }
}

/// One walks in under an arch, its top no ground of his there; what holds it up stops him; from over it, its top is his ground.
#[test]
fn an_arch_is_walked_under_and_stood_on() {
    use forms::rocks::families::Family;
    use forms::rocks::kinds::{Place, Stone, Way};
    let place = Place { mean: 22.0, half: 8.0, wets: 0.2, share: 0.1 };
    for seed in 0..40 {
        let k = Stone::of(9200 + seed, (Family::Clastic, Way::Arch), &place, (true, true));
        let shape = Arc::new(forms::rocks::whole::form_of(&k, 0).shape);
        let (at, size) = ([3.5, 0.4, -2.25], 18.0);
        let r = Arc::new(RockHere { at, size, to: laid(Lies { turned: Turned::Upright, lean: 0.0 }, 0.7 * f64::from(seed), [0.05, 1.0, 0.02]), shape });
        let mut solids = Vec::new();
        r.solids(&mut solids);
        // (Through its middle, across it.)
        let line = |aside: f64, far: f64| [at[0] + aside * r.to[0] + far * r.to[6], at[1], at[2] + aside * r.to[2] + far * r.to[8]];
        let across = |far: f64| line(0.0, far);
        let stops = |[x, y, z]: [f64; 3]| solids.iter().any(|s| s.edge(x, z).within && s.top_near(x, z) > y + 0.5 && s.low.is_none_or(|low| low < y + 1.8));
        for far in (-24..=24).map(|k| 0.5 * f64::from(k)) {
            let p = across(far);
            let top = rocks_top(std::slice::from_ref(&r), p);
            // (What fell from it may lie there: 1.4 m high at the most.)
            assert!(top < p[1] + 1.6, "seed {seed}, {far} m across: he would stand at {top}");
        }
        // (By one side of what fell there, or by the other.)
        assert!((-6..=6).any(|a| (-24..=24).all(|k| !stops(line(0.5 * f64::from(a), 0.5 * f64::from(k))))), "seed {seed}: no way through");
        let along = |far: f64| [at[0] + far * r.to[0], at[1], at[2] + far * r.to[2]];
        assert!([-1.0, 1.0].iter().all(|side| (0..20).any(|k| stops(along(side * 0.45 * f64::from(k))))), "seed {seed}: nothing holds it up");
        // (Its back may lie a little aside of its middle.)
        let tops = (-16..=16).map(|k| across(0.5 * f64::from(k))).map(|[x, y, z]| rocks_top(std::slice::from_ref(&r), [x, y + 0.9 * size, z]));
        assert!(tops.fold(f64::NEG_INFINITY, f64::max) > at[1] + 3.0, "seed {seed}: one falls through it");
    }
}
