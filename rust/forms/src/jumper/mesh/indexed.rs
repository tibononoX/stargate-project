//! A mesh as the card is handed it (today's `ships/mesh.ts` `indexed`).
use super::{STRIDE, cross};
use base::sums::length;
use std::collections::HashMap;

/// Triangles as they are drawn: each corner once (the same in every float as another, it is that one), and which corners each triangle is; those
/// with no area left out.
pub fn indexed(data: &[f32]) -> (Vec<f32>, Vec<u32>) {
    let count = data.len() / STRIDE;
    let mut seen: HashMap<[u32; STRIDE], u32> = HashMap::new();
    let mut index = Vec::with_capacity(count);
    let mut corners: Vec<f32> = Vec::new();
    for corner in data.chunks_exact(STRIDE) {
        let mut bits = [0u32; STRIDE];
        for (b, v) in bits.iter_mut().zip(corner) {
            *b = v.to_bits();
        }
        let next = (corners.len() / STRIDE) as u32;
        let at = *seen.entry(bits).or_insert(next);
        if at == next {
            corners.extend_from_slice(corner);
        }
        index.push(at);
    }
    let mut out = Vec::new();
    let p = |i: u32, k: usize| f64::from(corners[i as usize * STRIDE + k]);
    for t in index.chunks_exact(3) {
        let (a, b, c) = (t[0], t[1], t[2]);
        if a == b || b == c || a == c {
            continue;
        }
        let (u, v) = ([p(b, 0) - p(a, 0), p(b, 1) - p(a, 1), p(b, 2) - p(a, 2)], [p(c, 0) - p(a, 0), p(c, 1) - p(a, 1), p(c, 2) - p(a, 2)]);
        if length(cross(u, v)) < 1e-12 {
            continue;
        }
        out.extend([a, b, c]);
    }
    (corners, out)
}
