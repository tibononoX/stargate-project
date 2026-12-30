//! What of the ships bears the weather (`draw/shaders/ship_worn.wgsl`): their outsides alone.
use forms::jumper::hull::{Jumper, make_jumper};
use forms::jumper::mesh::{STRIDE, cross, dot, mat, sub};
use forms::jumper::pods::PodPart;
use forms::jumper::ramp::hinge;
use forms::jumper::shape::SHAPE;
use forms::jumper::weapons::WeaponKind;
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

type Tri = ([[f64; 3]; 3], f64);
fn triangles(data: &[f32]) -> impl Iterator<Item = Tri> + '_ {
    data.chunks_exact(3 * STRIDE).map(|t| ([0, 1, 2].map(|k| [0, 1, 2].map(|i| f64::from(t[k * STRIDE + i]))), f64::from(t[13])))
}
/// How far along `way` from `eye` a triangle is met, by its back too (a ship is drawn so): 1 at the way's end.
fn met(eye: [f64; 3], way: [f64; 3], [a, b, c]: &[[f64; 3]; 3]) -> Option<f64> {
    let (e, f) = (sub(*b, *a), sub(*c, *a));
    let p = cross(way, f);
    let det = dot(e, p);
    if det.abs() < 1e-12 {
        return None;
    }
    let t = sub(eye, *a);
    let u = dot(t, p) / det;
    let q = cross(t, e);
    let v = dot(way, q) / det;
    (u >= 0.0 && v >= 0.0 && u + v <= 1.0).then(|| dot(f, q) / det).filter(|k| *k > 1e-6)
}

/// Looked for from where one stands in the jumper's aft cabin, its ramp shut: moss grew across its floor, by the ramp's hinge, on what is of its outside and is seen from there.
#[test]
fn from_its_cabin_nothing_weathered_is_seen_round_the_shut_ramp() {
    let j = make_jumper(&SHAPE, 0);
    let all: Vec<Tri> = [&j.outside, &j.ramp, &j.fore, &j.aft].into_iter().flat_map(|d| triangles(d)).collect();
    let [y, z] = hinge();
    for eye in [[0.0, y + 1.65, z + 1.2], [0.0, y + 1.65, z + 3.0], [0.4, y + 1.2, z + 2.0], [0.0, y + 0.6, z + 1.0]] {
        let mut seen: Vec<String> = Vec::new();
        for (t, m) in all.iter().filter(|(_, m)| mat::WEATHERED.contains(m)) {
            for by in [[0.34, 0.33, 0.33], [0.9, 0.05, 0.05], [0.05, 0.9, 0.05], [0.05, 0.05, 0.9]] {
                let at: [f64; 3] = std::array::from_fn(|i| t[0][i] * by[0] + t[1][i] * by[1] + t[2][i] * by[2]);
                let way = sub(at, eye);
                if way[2] > 0.0 || at[1] > y + 2.3 || at[0].abs() > 1.1 || met(eye, way, t).is_none() {
                    continue;
                }
                if !all.iter().any(|(o, _)| met(eye, way, o).is_some_and(|k| k < 1.0 - 1e-6)) {
                    seen.push(format!("{m} at {at:.3?}, {t:.3?}"));
                }
            }
        }
        assert!(seen.is_empty(), "from {eye:.2?}: {} places, {:#?}", seen.len(), &seen[..seen.len().min(8)]);
    }
}

/// The owner, 2026-12-30: "The jumper seems to have gotten weathering in its pods arms and inside of the pods, which shouldn't be the case as they're closed when landed": what is folded away is told
/// apart from the hull, the panels' outer sides still the hull's.
#[test]
fn what_is_folded_away_is_told_apart() {
    for level in 0..4 {
        let j = make_jumper(&SHAPE, level);
        let of = |data: &[f32]| -> Vec<(f64, f64, [f64; 3])> {
            data.chunks_exact(STRIDE).map(|c| (f64::from(c[13]), mat::plain(f64::from(c[13])), [0, 1, 2].map(|i| f64::from(c[i])))).filter(|c| mat::WEATHERED.contains(&c.1)).collect()
        };
        for p in &j.pods {
            let all = of(&p.data);
            let shut = all.iter().filter(|c| c.0 == c.1 + mat::IN_POD).count();
            assert!(if p.part == PodPart::Panel { shut > 0 && shut < all.len() } else { shut == all.len() }, "{:?}, level {level}: {shut} of {}", p.part, all.len());
        }
        for w in &j.weapons {
            let all = of(&w.data);
            let shut = all.iter().filter(|c| c.0 == c.1 + mat::IN_BAY).count();
            assert!(if w.part == WeaponKind::Outer { shut > 0 && shut < all.len() } else { shut == all.len() }, "{:?}, level {level}: {shut} of {}", w.part, all.len());
        }
        // (The bays, cut in the hull: their backs, and nothing of its roof or its belly.)
        for behind in [mat::IN_POD, mat::IN_BAY] {
            let bay: Vec<_> = of(&j.outside).into_iter().filter(|c| c.0 == c.1 + behind).collect();
            assert!(!bay.is_empty() && bay.iter().all(|(_, _, p)| p[0].abs() > 0.6 && p[1] > 0.0 && p[1] < 2.0), "level {level}: {:?}", bay.iter().find(|c| c.2[0].abs() <= 0.6 || c.2[1] >= 2.0));
        }
    }
}
