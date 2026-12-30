//! What of the ships bears the weather (`draw/shaders/ship_worn.wgsl`): their outsides alone.
use forms::jumper::hull::{Jumper, make_jumper};
use forms::jumper::mesh::{STRIDE, mat};
use forms::jumper::shape::SHAPE;
use forms::teltak::make_teltak;

/// The materials of some triangles that bear it, how many corners of each, and where one is.
fn weathered(data: &[f32]) -> Vec<(f64, usize, [f32; 3])> {
    let mut all: Vec<(f64, usize, [f32; 3])> = Vec::new();
    for c in data.chunks_exact(STRIDE) {
        let m = f64::from(c[13]);
        if mat::WEATHERED.contains(&m) {
            match all.iter_mut().find(|a| a.0 == m) {
                Some(a) => a.1 += 1,
                None => all.push((m, 1, [c[0], c[1], c[2]])),
            }
        }
    }
    all
}

/// The owner, 2026-12-30: "the new weathering layers can bleed INSIDE the model sometimes": moss grew in the jumper's dashboard, whose slots were of its hull's own seams' material.
#[test]
fn nothing_in_a_ship_s_rooms_bears_the_weather() {
    for level in 0..4 {
        for (ship, j) in [("the jumper", make_jumper(&SHAPE, level)), ("the Tel'tak", make_teltak(level))] {
            let Jumper { outside, fore, aft, leaves, .. } = &j;
            assert!(!weathered(outside).is_empty(), "{ship}: its hull bears it");
            for (room, data) in [("fore", fore), ("aft", aft)].into_iter().chain(leaves.iter().map(|l| ("a leaf", &l.data))) {
                assert_eq!(weathered(data), [], "{ship}, {room}, level {level}");
            }
        }
    }
}
