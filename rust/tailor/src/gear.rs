//! What is carried on him: the vest's pouches, the belt, the holster, the wrist's device, the pack.
use std::f32::consts::{PI, TAU};

use crate::measured::{Measured, round_limb};
use crate::pouch::{Make, Size, belted, boxed, face, on_sheet, strap};
use crate::sheet::{Sheet, Stuff};
use crate::v::{P, Q, add_k, cross, dot, length, mix, sub, unit};

pub const NYLON: [P; 2] = [[0.105, 0.108, 0.112], [0.235, 0.235, 0.235]];
const WEB: [P; 2] = [[0.085, 0.087, 0.09], [0.21, 0.21, 0.205]];
const HARD: [P; 2] = [[0.075, 0.076, 0.08], [0.3, 0.3, 0.3]];

/// All that is on him already, as triangles in the air: how far out it goes.
pub struct Worn<'a>(pub Vec<(&'a [P], &'a [[u32; 3]])>);
impl Worn<'_> {
    /// Along a line from `from`: the last thing it leaves within `reach`, m.
    pub fn out(&self, from: P, way: P, reach: f32) -> f32 {
        let (x, y) = { let a = if way[1].abs() > 0.8 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }; let x = unit(cross(a, way)); (x, cross(way, x)) };
        let mut last = 0.0f32;
        for (at, triangles) in &self.0 {
            for t in *triangles {
                let p = t.map(|i| sub(at[i as usize], from));
                let q = p.map(|d| [dot(d, x), dot(d, y)]);
                if q.iter().all(|q| q[0] > 0.0) || q.iter().all(|q| q[0] < 0.0) || q.iter().all(|q| q[1] > 0.0) || q.iter().all(|q| q[1] < 0.0) {
                    continue;
                }
                let by = crate::sewn::shares(q, [0.0, 0.0]);
                if by.iter().all(|v| *v >= -1e-4) {
                    let d = (0..3).map(|k| by[k] * dot(p[k], way)).sum::<f32>();
                    if d > last && d < reach {
                        last = d;
                    }
                }
            }
        }
        last
    }
}

/// A pouch with its flap: wide, high, deep.
#[allow(clippy::too_many_arguments)]
fn flapped<'a>(out: &mut Vec<Sheet<'a>>, of: &'static str, base: impl Fn(Q) -> (P, P) + Sync + Send + Clone + 'a, [w, h, d]: P, flap: f32, colours: [P; 2], studs: &[f32], seed: u32) {
    let make = Make { stitched: 0.005, stud: None, worn: 0.22, seed };
    out.push(boxed(of, (Stuff::Nylon, colours), Size { wide: w, high: h, deep: d, round: 0.008, corner: 0.012, full: 0.006 }, make, base.clone()));
    let size = Size { wide: w + 0.007, high: h * flap, deep: d + 0.0055, round: 0.009, corner: 0.014, full: 0.005 };
    out.push(boxed(of, (Stuff::Nylon, colours), size, Make { stud: None, seed: seed + 1, ..make }, on_sheet(base.clone(), [0.0, h * 0.5 - size.high * 0.5 + 0.005], 0.0)));
    for (k, x) in studs.iter().enumerate() {
        let on = on_sheet(base.clone(), [w * x, h * 0.5 - size.high + 0.018], 0.0);
        let lifted = move |q: Q| { let (p, n) = on(q); (add_k(p, n, d + 0.009), n) };
        out.push(boxed(of, (Stuff::Hard, HARD), Size { wide: 0.013, high: 0.013, deep: 0.003, round: 0.002, corner: 0.0062, full: 0.0 }, Make { stitched: 0.0, stud: None, worn: 0.35, seed: seed + 5 + k as u32 }, lifted));
    }
}
/// What the vest bears. `on`: where a place of it is and the way out: ahead, across from its zip (his left over 0) and up; behind, across to his left.
pub fn on_the_vest<'a>(on: impl Fn(bool, Q) -> (P, P) + Sync + Send + Clone + 'a, high: f32, s: f32) -> Vec<Sheet<'a>> {
    let mut out = Vec::new();
    let ahead = { let on = on.clone(); move |q: Q| on(true, q) };
    let behind = move |q: Q| on(false, q);
    // Two broad ones low on each side, two smaller over them, a radio high on his left.
    for (k, side) in [1.0f32, -1.0].into_iter().enumerate() {
        let n = 40 + 10 * k as u32;
        flapped(&mut out, "vest", on_sheet(ahead.clone(), [side * 0.093 * s, 0.076 * s], 0.0), [0.128 * s, 0.125 * s, 0.034], 0.48, NYLON, &[0.0], n);
        flapped(&mut out, "vest", on_sheet(ahead.clone(), [side * 0.095 * s, 0.214 * s], 0.0), [0.112 * s, 0.098 * s, 0.022], 0.5, NYLON, &[0.0], n + 3);
    }
    let radio = on_sheet(ahead.clone(), [0.105 * s, high - 0.155 * s], 0.12);
    out.push(boxed("vest", (Stuff::Nylon, NYLON), Size { wide: 0.05, high: 0.085, deep: 0.026, round: 0.006, corner: 0.008, full: 0.0 }, Make { stitched: 0.004, stud: None, worn: 0.2, seed: 71 }, radio.clone()));
    let top = { let r = on_sheet(radio.clone(), [0.0, 0.05], 0.0); move |q: Q| { let (p, n) = r(q); (add_k(p, n, 0.004), n) } };
    out.push(boxed("vest", (Stuff::Hard, HARD), Size { wide: 0.042, high: 0.05, deep: 0.02, round: 0.004, corner: 0.006, full: 0.0 }, Make { stitched: 0.0, stud: None, worn: 0.2, seed: 72 }, top.clone()));
    let mast = { let r = on_sheet(top, [0.012, 0.062], 0.0); move |q: Q| { let (p, n) = r(q); (add_k(p, n, 0.006), n) } };
    out.push(boxed("vest", (Stuff::Rubber, HARD), Size { wide: 0.009, high: 0.085, deep: 0.009, round: 0.0044, corner: 0.0044, full: 0.0 }, Make { stitched: 0.0, stud: None, worn: 0.15, seed: 73 }, mast));
    // Webbing across the back, and a loop to pull him by.
    for (i, v) in [0.09, 0.16, 0.23].into_iter().enumerate() {
        let b = behind.clone();
        let path: Vec<(P, P)> = (0..=14).map(|k| b([(k as f32 / 7.0 - 1.0) * 0.16 * s, v * s])).collect();
        out.push(strap("vest", (Stuff::Webbing, WEB), path, [0.026, 0.0022], 2, 80 + i as u32, None));
    }
    out
}
/// The belt round his waist, its buckle ahead and two small pouches behind.
pub fn belt<'a>(worn: &Worn, m: &Measured, high: f32) -> Vec<Sheet<'a>> {
    let middle = [0.0, high, m.leg[0][2]];
    let at = |t: f32| {
        let (s, c) = (t * TAU).sin_cos();
        let way = [s, 0.0, c];
        let r = [-0.018, 0.0, 0.018].map(|d| worn.out([0.0, high + d, middle[2]], way, 0.24)).into_iter().fold(0.0, f32::max);
        add_k(middle, way, r)
    };
    let path = belted(at, [0.0, 1.0, 0.0], 64, 0.001);
    let mut out = Vec::new();
    let place = path.clone();
    let on = move |q: Q| {
        // (Across: round him, to his left over 0.)
        let round: f32 = place.windows(2).map(|w| length(sub(w[1].0, w[0].0))).sum();
        let a = (q[0] / round).rem_euclid(1.0) * 64.0;
        let (i, f) = (a as usize % 64, a.fract());
        (add_k(mix(place[i].0, place[i + 1].0, f), [0.0, 1.0, 0.0], q[1]), unit(mix(place[i].1, place[i + 1].1, f)))
    };
    out.push(strap("belt", (Stuff::Webbing, WEB), path, [0.05 * m.size, 0.004], 4, 90, None));
    let up = |d: f32| { let on = on.clone(); move |q: Q| { let (p, n) = on(q); (add_k(p, n, d), n) } };
    out.push(boxed("belt", (Stuff::Hard, HARD), Size { wide: 0.055, high: 0.052, deep: 0.009, round: 0.004, corner: 0.008, full: 0.002 }, Make { stitched: 0.0, stud: None, worn: 0.25, seed: 91 }, up(0.003)));
    flapped(&mut out, "belt", on_sheet(up(0.003), [0.185 * m.size, -0.006], 0.0), [0.062, 0.085, 0.028], 0.45, NYLON, &[0.0], 92);
    flapped(&mut out, "belt", on_sheet(up(0.003), [0.36 * m.size, -0.004], 0.0), [0.1, 0.09, 0.034], 0.45, NYLON, &[0.0], 95);
    out
}
/// The holster on his right thigh: hung from the belt, two straps round the leg, the pistol in it.
pub fn holster<'a>(worn: &Worn, m: &Measured, belt: f32) -> Vec<Sheet<'a>> {
    let [hip, knee, _] = m.leg;
    let right = |p: P| [-p[0], p[1], p[2]];
    let (hip, knee) = (right(hip), right(knee));
    let mut out = Vec::new();
    let along = |y: f32| mix(hip, knee, (hip[1] - y) / (hip[1] - knee[1]));
    let axis = unit(sub(hip, knee));
    let leg = |y: f32| {
        let c = along(y);
        let at = move |t: f32| {
            let (s, k) = (t * TAU).sin_cos();
            // (From his outer side, on ahead.)
            let way = unit(add_k([-k, 0.0, s], axis, -dot([-k, 0.0, s], axis)));
            let r = worn.out(c, way, if way[0] > 0.5 { (c[0].abs() - 0.004).max(0.03) } else { 0.15 }).max(0.05);
            add_k(c, way, r)
        };
        belted(at, axis, 40, 0.0015)
    };
    let (high, low) = (hip[1] - 0.135 * m.size, hip[1] - 0.225 * m.size);
    for (i, y) in [high, low].into_iter().enumerate() {
        out.push(strap("holster", (Stuff::Webbing, WEB), leg(y), [0.036, 0.003], 2, 100 + i as u32, None));
    }
    let mid = leg((high + low) * 0.5 + 0.01);
    let (at, n) = mid[1];
    let n = unit([n[0], 0.0, n[2]]);
    let on = face(add_k(at, n, 0.003), n, axis);
    let nylon = |w: f32, h: f32, d: f32, round: f32, corner: f32| Size { wide: w, high: h, deep: d, round, corner, full: 0.002 };
    let make = |seed| Make { stitched: 0.005, stud: None, worn: 0.22, seed };
    out.push(boxed("holster", (Stuff::Nylon, NYLON), nylon(0.118, 0.2, 0.008, 0.004, 0.022), make(103), on.clone()));
    let lift = |d: f32, q: Q, turn: f32| { let on = on_sheet(on.clone(), q, turn); move |q: Q| { let (p, n) = on(q); (add_k(p, n, d), n) } };
    out.push(boxed("holster", (Stuff::Leather, NYLON), nylon(0.068, 0.165, 0.036, 0.013, 0.02), make(104), lift(0.006, [0.004, -0.018], 0.0)));
    out.push(boxed("holster", (Stuff::Nylon, NYLON), nylon(0.034, 0.105, 0.026, 0.008, 0.008), make(105), lift(0.006, [0.054, -0.03], 0.0)));
    // The pistol's back and grip over it, the strap that holds it.
    let steel = |w, h, d, r| Size { wide: w, high: h, deep: d, round: r, corner: r * 0.9, full: 0.0 };
    let bare = |seed| Make { stitched: 0.0, stud: None, worn: 0.2, seed };
    out.push(boxed("holster", (Stuff::Hard, HARD), steel(0.034, 0.05, 0.024, 0.005), bare(106), lift(0.011, [0.006, 0.08], 0.0)));
    out.push(boxed("holster", (Stuff::Rubber, HARD), steel(0.036, 0.1, 0.027, 0.011), bare(107), lift(0.01, [-0.03, 0.083], 1.15)));
    out.push(boxed("holster", (Stuff::Webbing, WEB), Size { wide: 0.024, high: 0.075, deep: 0.041, round: 0.006, corner: 0.004, full: 0.0 }, make(108), lift(0.004, [0.0, 0.052], 0.35)));
    // What it hangs by.
    let from = add_k(at, axis, 0.095);
    let top = [hip[0] - 0.02, belt - 0.01, at[2]];
    let way = unit(sub(top, [0.0, top[1], m.leg[0][2]]));
    let out_there = worn.out([0.0, top[1], m.leg[0][2]], way, 0.26);
    let end = add_k([0.0, top[1], m.leg[0][2]], way, out_there + 0.004);
    let path: Vec<(P, P)> = (0..=8)
        .map(|i| {
            let t = i as f32 / 8.0;
            let p = mix(add_k(from, n, 0.006), end, t);
            // (Never in what is under it.)
            let c = [0.0, p[1], m.leg[0][2]];
            let w = unit(sub(p, c));
            let r = worn.out(c, w, 0.26) + 0.004;
            (if length(sub(p, c)) < r { add_k(c, w, r) } else { p }, unit(mix(n, w, t)))
        })
        .collect();
    out.push(strap("holster", (Stuff::Webbing, WEB), path, [0.044, 0.003], 4, 109, None));
    out
}
/// The device on his left wrist: a block with its keys on two straps.
pub fn device<'a>(worn: &Worn, m: &Measured) -> Vec<Sheet<'a>> {
    let arm = &m.arm;
    let long = length(sub(arm[1], arm[0])) + length(sub(arm[2], arm[1]));
    let (elbow, wrist) = (arm[1], arm[2]);
    let axis = unit(sub(elbow, wrist));
    let ring = |down: f32| {
        let c = mix(wrist, elbow, down / length(sub(elbow, wrist)));
        let at = move |t: f32| {
            let p = round_limb(arm, long - down, t * TAU, 1.0);
            let way = unit(sub(p, round_limb(arm, long - down, t * TAU, 0.0)));
            add_k(c, way, worn.out(c, way, 0.085).max(0.03))
        };
        belted(at, axis, 32, 0.001)
    };
    let mut out = Vec::new();
    for (i, d) in [0.075, 0.125].into_iter().enumerate() {
        out.push(strap("gdo", (Stuff::Webbing, WEB), ring(d * m.size), [0.024, 0.0025], 2, 110 + i as u32, None));
    }
    let mid = ring(0.1 * m.size);
    let (at, n) = mid[0];
    let n = unit(add_k(n, axis, -dot(n, axis)));
    let on = face(add_k(at, n, 0.002), n, axis);
    let make = |seed| Make { stitched: 0.0, stud: None, worn: 0.2, seed };
    out.push(boxed("gdo", (Stuff::Hard, HARD), Size { wide: 0.056, high: 0.092, deep: 0.02, round: 0.004, corner: 0.007, full: 0.0 }, make(112), on.clone()));
    let up = |q: Q, d: f32| { let on = on_sheet(on.clone(), q, 0.0); move |q: Q| { let (p, n) = on(q); (add_k(p, n, d), n) } };
    out.push(boxed("gdo", (Stuff::Leather, [[0.2, 0.3, 0.25], [0.35, 0.5, 0.42]]), Size { wide: 0.04, high: 0.022, deep: 0.002, round: 0.001, corner: 0.002, full: 0.0 }, make(113), up([0.0, 0.028], 0.0195)));
    for k in 0..12 {
        let q = [(k % 3) as f32 * 0.0145 - 0.0145, 0.006 - (k / 3) as f32 * 0.0125];
        out.push(boxed("gdo", (Stuff::Rubber, [[0.3, 0.31, 0.32], [0.45, 0.45, 0.45]]), Size { wide: 0.0105, high: 0.0085, deep: 0.003, round: 0.0012, corner: 0.002, full: 0.0 }, make(114 + k), up(q, 0.0195)));
    }
    out
}
/// The pack on his back: a tall bag with its lid, a pocket, two at its sides, its straps over his shoulders.
pub fn pack<'a>(on: impl Fn(Q) -> (P, P), worn: &Worn, m: &Measured, high: f32, colours: [P; 2]) -> Vec<Sheet<'a>> {
    let s = m.size;
    let mid = high * 0.5 + 0.005;
    let (at, n) = on([0.0, mid]);
    let n = unit([0.0, 0.0, n[2]]);
    // (Off the farthest of his back under it.)
    let far = (0..30).map(|i| on([(i % 5) as f32 * 0.05 - 0.1, 0.05 + (i / 5) as f32 * 0.07])).map(|(p, _)| -p[2]).fold(-at[2], f32::max);
    let back = face([0.0, at[1], -far - 0.002], n, [0.0, 1.0, 0.07]);
    let up = |q: Q, d: f32| { let on = on_sheet(back.clone(), q, 0.0); move |q: Q| { let (p, n) = on(q); (add_k(p, n, d), n) } };
    let size = |w: f32, h: f32, d: f32, r: f32, full: f32| Size { wide: w * s, high: h * s, deep: d * s, round: r, corner: r * 1.6, full };
    let make = |seed| Make { stitched: 0.007, stud: None, worn: 0.25, seed };
    let mut out = vec![
        boxed("pack", (Stuff::Nylon, colours), size(0.29, 0.42, 0.13, 0.035, 0.012), make(130), back.clone()),
        boxed("pack", (Stuff::Nylon, colours), size(0.3, 0.12, 0.145, 0.035, 0.012), make(131), up([0.0, 0.165 * s], 0.0)),
        boxed("pack", (Stuff::Nylon, colours), size(0.21, 0.17, 0.045, 0.018, 0.008), make(132), up([0.0, -0.085 * s], 0.125 * s)),
        boxed("pack", (Stuff::Nylon, colours), size(0.215, 0.075, 0.05, 0.018, 0.004), make(133), up([0.0, -0.035 * s], 0.126 * s)),
    ];
    for (i, side) in [1.0f32, -1.0].into_iter().enumerate() {
        let k = 134 + 10 * i as u32;
        out.push(boxed("pack", (Stuff::Nylon, colours), size(0.055, 0.21, 0.09, 0.02, 0.005), make(k), up([side * 0.16 * s, -0.075 * s], 0.012)));
        out.push(boxed("pack", (Stuff::Webbing, WEB), size(0.022, 0.13, 0.152, 0.02, 0.0), make(k + 1), up([side * 0.075 * s, 0.13 * s], 0.0)));
        // A strap: from the bag's top over the shoulder, down his chest and back under his arm.
        let (x, z) = (side * 0.118 * s, m.arm[0][2]);
        let c = [x, m.neck[1] - 0.13 * s, z];
        let path: Vec<(P, P)> = (0..=22)
            .map(|i| {
                let a = crate::v::lerp(-0.32, 1.12, i as f32 / 22.0) * PI;
                let c = add_k(c, [side, 0.0, 0.0], 0.05 * s * crate::v::soft(0.5, 1.0, i as f32 / 22.0));
                let way = [0.0, a.cos(), a.sin()];
                (add_k(c, way, worn.out(c, way, 0.24).max(0.09) + 0.003), way)
            })
            .collect();
        out.push(strap("pack", (Stuff::Nylon, colours), evened(path), [0.05, 0.008], 2, k + 2, None));
    }
    // (All of it one with his back but the straps.)
    out.iter_mut().filter(|s| s.stiff.is_some()).for_each(|s| s.stiff = Some(at));
    out
}
fn evened(mut path: Vec<(P, P)>) -> Vec<(P, P)> {
    for _ in 0..4 {
        let was = path.clone();
        for i in 1..path.len() - 1 {
            let m = mix(was[i - 1].0, was[i + 1].0, 0.5);
            // (Drawn tight, never into what it lies on.)
            let to = mix(was[i].0, m, 0.5);
            path[i].0 = if dot(sub(to, was[i].0), was[i].1) > 0.0 { to } else { was[i].0 };
        }
    }
    path
}
