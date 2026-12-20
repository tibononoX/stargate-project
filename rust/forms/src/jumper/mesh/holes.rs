//! Polygons with holes as one outline (today's `ships/mesh.ts` `withHole`, `withHoles`).
use super::super::P2;
use base::sums::length;

/// A polygon with a hole in it as one outline, through a cut from the hole's corner furthest right to the outline's nearest corner.
pub fn with_hole(outer: &[P2], hole: &[P2]) -> Vec<P2> {
    let mut o = outer.to_vec();
    if !(super::super::relief::area2(outer) > 0.0) {
        o.reverse();
    }
    let mut h = hole.to_vec();
    if super::super::relief::area2(hole) > 0.0 {
        h.reverse();
    }
    let mut hi = 0;
    for i in 1..h.len() {
        if h[i][0] > h[hi][0] {
            hi = i;
        }
    }
    let (mut oi, mut best) = (0, f64::INFINITY);
    for (i, p) in o.iter().enumerate() {
        if p[0] < h[hi][0] {
            continue;
        }
        let d = length([p[0] - h[hi][0], p[1] - h[hi][1]]);
        if d < best {
            (best, oi) = (d, i);
        }
    }
    let mut all = o[..=oi].to_vec();
    all.extend(&h[hi..]);
    all.extend(&h[..=hi]);
    all.extend(&o[oi..]);
    all
}
/// The same with several: from the one reaching furthest right on, so that no cut runs through another hole.
pub fn with_holes(outer: &[P2], holes: &[Vec<P2>]) -> Vec<P2> {
    let right = |h: &Vec<P2>| super::super::relief::most(h.iter().map(|p| p[0]));
    let mut sorted: Vec<&Vec<P2>> = holes.iter().collect();
    sorted.sort_by(|a, b| (right(b) - right(a)).partial_cmp(&0.0).unwrap_or(std::cmp::Ordering::Equal));
    sorted.into_iter().fold(outer.to_vec(), |o, h| with_hole(&o, h))
}
