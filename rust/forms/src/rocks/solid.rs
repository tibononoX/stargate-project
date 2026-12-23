//! Solids of flat sides: what is inside all of them, as its faces.
use base::sums::{atan2, length};

use super::{V3, add, cross, dot, mix, mul, sub, unit};

/// A flat side: what is inside has dot(n, p) <= d.
#[derive(Clone, Copy, Debug)]
pub struct Side {
    pub n: V3,
    pub d: f64,
}
/// A side as all the others leave it: its corners in order, against the clock seen from outside.
#[derive(Clone, Debug)]
pub struct Face {
    pub n: V3,
    pub round: Vec<V3>,
}
const FAR: f64 = 6.0;
const CLOSE: f64 = 1e-7;

/// What is inside all the sides, as its faces.
pub fn solid(sides: &[Side]) -> Vec<Face> {
    let mut faces = Vec::new();
    for k in 0..3 {
        for s in [1.0, -1.0] {
            let n: V3 = core::array::from_fn(|i| if i == k { s } else { 0.0 });
            let u: V3 = core::array::from_fn(|i| if i == (k + 1) % 3 { 1.0 } else { 0.0 });
            let v = cross(n, u);
            let round = [[-1.0, -1.0], [1.0, -1.0], [1.0, 1.0], [-1.0, 1.0]].iter().map(|[a, b]| mul(add(n, add(mul(u, *a), mul(v, *b))), FAR)).collect();
            faces.push(Face { n, round });
        }
    }
    for side in sides {
        faces = cut(&faces, *side);
    }
    faces
}
fn cut(faces: &[Face], Side { n, d }: Side) -> Vec<Face> {
    let mut out: Vec<Face> = Vec::new();
    let mut rim: Vec<V3> = Vec::new();
    fn met(rim: &mut Vec<V3>, p: V3) {
        if !rim.iter().any(|q| length(sub(p, *q)) < 1e-6) {
            rim.push(p);
        }
    }
    for f in faces {
        let mut round = Vec::new();
        for (i, a) in f.round.iter().copied().enumerate() {
            let b = f.round[(i + 1) % f.round.len()];
            let (da, db) = (dot(n, a) - d, dot(n, b) - d);
            if da <= CLOSE {
                round.push(a);
            }
            if da.abs() <= CLOSE {
                met(&mut rim, a);
            }
            if (da < -CLOSE && db > CLOSE) || (da > CLOSE && db < -CLOSE) {
                let p = mix(a, b, da / (da - db));
                round.push(p);
                met(&mut rim, p);
            }
        }
        if round.len() >= 3 {
            out.push(Face { n: f.n, round });
        }
    }
    if rim.len() >= 3 {
        let middle = mul(rim.iter().fold([0.0; 3], |sum, p| add(sum, *p)), 1.0 / rim.len() as f64);
        let u = unit(cross(n, if n[1].abs() > 0.9 { [1.0, 0.0, 0.0] } else { [0.0, 1.0, 0.0] }));
        let v = cross(n, u);
        let turn = |p: &V3| atan2(dot(sub(*p, middle), v), dot(sub(*p, middle), u));
        // (As today's sort has it: by the difference of the two, those that are level left as they came.)
        rim.sort_by(|a, b| {
            let by = turn(a) - turn(b);
            if by < 0.0 {
                core::cmp::Ordering::Less
            } else if by > 0.0 {
                core::cmp::Ordering::Greater
            } else {
                core::cmp::Ordering::Equal
            }
        });
        out.push(Face { n, round: rim });
    }
    out
}

/// Faces whose corners closer than `least` are one (no splinter of a face left): each corner by its place among those kept.
pub struct Joined {
    pub kept: Vec<V3>,
    pub faces: Vec<(V3, Vec<usize>)>,
}
pub fn joined(faces: &[Face], least: f64) -> Joined {
    let mut kept: Vec<V3> = Vec::new();
    let mut out = Vec::new();
    for f in faces {
        let all: Vec<usize> = f
            .round
            .iter()
            .map(|p| {
                kept.iter().position(|q| length(sub(*p, *q)) < least).unwrap_or_else(|| {
                    kept.push(*p);
                    kept.len() - 1
                })
            })
            .collect();
        let round: Vec<usize> = (0..all.len()).filter(|i| all[*i] != all[(i + 1) % all.len()]).map(|i| all[i]).collect();
        let mut own = round.clone();
        own.sort_unstable();
        own.dedup();
        if own.len() >= 3 {
            out.push((f.n, round));
        }
    }
    Joined { kept, faces: out }
}
