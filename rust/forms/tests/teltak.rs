//! The Tel'tak's meshes (docs/TELTAK_PLAN.md): as big as it was measured, the same either side, every corner sound, coarser the further off it is seen.
use forms::jumper::hull::Jumper;
use forms::jumper::mesh::{STRIDE, mat};
use forms::teltak::{make_teltak, size};

fn triangles(j: &Jumper) -> usize {
    (j.outside.len() + j.glass.len()) / STRIDE / 3
}
#[test]
fn it_is_as_big_as_measured_and_the_same_either_side() {
    let all = [0, 1, 2, 3].map(make_teltak);
    println!("sizes {:?}, triangles {:?}", all.each_ref().map(size), all.each_ref().map(triangles));
    let [long, wide, high] = size(&all[0]);
    assert!((17.0..19.0).contains(&long) && (11.0..12.0).contains(&wide) && (8.0..9.2).contains(&high), "{long} {wide} {high}");
    for (k, j) in all.iter().enumerate() {
        assert!((j.lo[0] + j.hi[0]).abs() < 1e-3, "level {k}: as wide to port as to starboard");
        assert!(j.outside.chunks_exact(STRIDE).chain(j.glass.chunks_exact(STRIDE)).all(|c| c.iter().all(|v| v.is_finite())), "level {k}");
        let out = |c: &[f32]| c[3].hypot(c[4]).hypot(c[5]);
        assert!(j.outside.chunks_exact(STRIDE).all(|c| (out(c) - 1.0).abs() < 1e-3), "level {k}: every way out one long");
        let of = |m: f64| j.outside.chunks_exact(STRIDE).any(|c| f64::from(c[13]) == m);
        assert!(of(mat::STONE) && of(mat::GOLD) && of(mat::SIGNS) && !j.glass.is_empty(), "level {k}: its hull, its gold, its windows");
    }
    let many = all.each_ref().map(triangles);
    assert!(many[0] < 120_000 && many.windows(2).all(|w| w[1] * 3 < w[0] * 2), "{many:?}");
}
/// Its gold covers as much of it whatever the level: nothing of an inlay is lost or laid twice as its net gets coarser.
#[test]
fn an_inlay_is_as_large_at_every_level() {
    let area = |j: &Jumper| {
        let corner = |t: &[f32], k: usize| [0, 1, 2].map(|n| f64::from(t[k * STRIDE + n]));
        j.outside.chunks_exact(3 * STRIDE).filter(|t| f64::from(t[13]) == mat::GOLD).fold(0.0, |s, t| {
            let [a, b, c] = [0, 1, 2].map(|k| corner(t, k));
            let (p, q) = ([b[0] - a[0], b[1] - a[1], b[2] - a[2]], [c[0] - a[0], c[1] - a[1], c[2] - a[2]]);
            s + ((p[1] * q[2] - p[2] * q[1]).powi(2) + (p[2] * q[0] - p[0] * q[2]).powi(2) + (p[0] * q[1] - p[1] * q[0]).powi(2)).sqrt() / 2.0
        })
    };
    let all = [0, 1, 2, 3].map(|k| area(&make_teltak(k)));
    println!("gold, m²: {all:?}");
    assert!(all.iter().all(|a| (a / all[0] - 1.0).abs() < 0.12), "{all:?}");
}
