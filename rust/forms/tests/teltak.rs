//! The Tel'tak's meshes (docs/TELTAK_PLAN.md): as big as it was measured, the same either side, every corner sound, coarser the further off it is seen.
use forms::jumper::hull::Jumper;
use forms::jumper::mesh::{STRIDE, mat};
use forms::jumper::pods::put;
use forms::teltak::moves::{Moves, place_of, stands_lower};
use forms::teltak::{make_teltak, size};

/// All its corners: its hull's, its inside's, its panes', its wings' and its hatch's.
fn corners(j: &Jumper) -> impl Iterator<Item = &[f32]> {
    [&j.outside, &j.fore, &j.glass].into_iter().chain(j.moved.iter().map(|m| &m.data)).flat_map(|d| d.chunks_exact(STRIDE))
}
fn triangles(j: &Jumper) -> usize {
    corners(j).count() / 3
}
#[test]
fn it_is_as_big_as_measured_and_the_same_either_side() {
    let all = [0, 1, 2, 3].map(make_teltak);
    println!("sizes {:?}, triangles {:?}", all.each_ref().map(size), all.each_ref().map(triangles));
    let [long, wide, high] = size(&all[0]);
    assert!((17.0..19.0).contains(&long) && (11.0..12.0).contains(&wide) && (8.0..9.2).contains(&high), "{long} {wide} {high}");
    for (k, j) in all.iter().enumerate() {
        assert!((j.lo[0] + j.hi[0]).abs() < 1e-3, "level {k}: as wide to port as to starboard");
        assert!(corners(j).all(|c| c.iter().all(|v| v.is_finite())), "level {k}");
        let out = |c: &[f32]| c[3].hypot(c[4]).hypot(c[5]);
        assert!(corners(j).all(|c| (out(c) - 1.0).abs() < 1e-3), "level {k}: every way out one long");
        let of = |m: f64| corners(j).any(|c| f64::from(c[13]) == m);
        assert!(of(mat::STONE) && of(mat::GOLD) && of(mat::SIGNS) && !j.glass.is_empty(), "level {k}: its hull, its gold, its windows");
    }
    let many = all.each_ref().map(triangles);
    assert!(many[0] < 150_000 && many.windows(2).all(|w| w[1] * 3 < w[0] * 2), "{many:?}");
}
/// Its gold covers as much of it whatever the level: nothing of an inlay is lost or laid twice as its net gets coarser.
#[test]
fn an_inlay_is_as_large_at_every_level() {
    let area = |j: &Jumper| {
        let corner = |t: &[f32], k: usize| [0, 1, 2].map(|n| f64::from(t[k * STRIDE + n]));
        let all: Vec<f32> = corners(j).flatten().copied().collect();
        all.chunks_exact(3 * STRIDE).filter(|t| f64::from(t[13]) == mat::GOLD).fold(0.0, |s, t| {
            let [a, b, c] = [0, 1, 2].map(|k| corner(t, k));
            let (p, q) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
            s + ((p[1] * q[2] - p[2] * q[1]).powi(2) + (p[2] * q[0] - p[0] * q[2]).powi(2) + (p[0] * q[1] - p[1] * q[0]).powi(2)).sqrt() / 2.0
        })
    };
    let all = [0, 1, 2, 3].map(|k| area(&make_teltak(k)));
    println!("gold, m²: {all:?}");
    assert!(all.iter().all(|a| (a / all[0] - 1.0).abs() < 0.12), "{all:?}");
}
/// Folded, its wings are clear of the ground its keel stands on and in under its hull; its hatch, open, is out of the hole it left, and the hole is there.
#[test]
fn it_stands_on_its_keel_its_wings_folded_and_its_hatch_opens() {
    let j = make_teltak(1);
    let at = |what: Moves, wings: f64, hatch: f64| -> Vec<[f64; 3]> {
        let place = place_of(what, wings, hatch);
        j.moved.iter().filter(|m| m.what == what).flat_map(|m| m.data.chunks_exact(STRIDE)).map(|c| put(&place, [0, 1, 2].map(|k| f64::from(c[k])))).collect()
    };
    let foot = stands_lower();
    let low = j.outside.chunks_exact(STRIDE).map(|c| f64::from(c[1])).fold(f64::INFINITY, f64::min);
    assert!((low - foot).abs() < 0.02, "its keel, {low}, is what it stands on, {foot}");
    for side in [1.0, -1.0] {
        let (out, folded) = (at(Moves::Wing(side), 1.0, 0.0), at(Moves::Wing(side), 0.0, 0.0));
        assert!(folded.iter().all(|p| p[1] > foot + 0.05 && p[0] * side > 0.0 && p[0] * side < 5.2), "port or starboard {side}");
        assert!(out.iter().any(|p| p[1] < 0.1) && out.iter().all(|p| p[0] * side > 3.0));
    }
    let (shut, open) = (at(Moves::Hatch, 1.0, 0.0), at(Moves::Hatch, 1.0, 1.0));
    let most = |of: &[[f64; 3]], k: usize| of.iter().map(|p| p[k]).fold(f64::NEG_INFINITY, f64::max);
    let least = |of: &[[f64; 3]], k: usize| of.iter().map(|p| p[k]).fold(f64::INFINITY, f64::min);
    assert!(!shut.is_empty() && most(&shut, 0) < -0.8 && most(&open, 2) < least(&shut, 2) + 0.05, "aft of its hole once open");
    // (Nothing left across the middle of the hole, from outside to the room.)
    let middle = [(least(&shut, 1) + most(&shut, 1)) / 2.0, (least(&shut, 2) + most(&shut, 2)) / 2.0];
    let across = |t: &[f32]| {
        let p = |k: usize| [f64::from(t[k * STRIDE + 1]) - middle[0], f64::from(t[k * STRIDE + 2]) - middle[1]];
        let side = |a: [f64; 2], b: [f64; 2]| a[0] * b[1] - a[1] * b[0];
        let s = [side(p(0), p(1)), side(p(1), p(2)), side(p(2), p(0))];
        (s.iter().all(|v| *v > 0.0) || s.iter().all(|v| *v < 0.0)) && f64::from(t[0]) < -0.9
    };
    assert!(![&j.outside, &j.fore].iter().any(|d| d.chunks_exact(3 * STRIDE).any(across)), "a hole through its hull and its wall");
}
