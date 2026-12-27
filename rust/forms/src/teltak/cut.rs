//! Finished triangles cut by planes: what of the Tel'tak's hull goes with a part that moves parted from what stays, and holes through a wall. A cut's two sides are
//! the very piece that was there, so that nothing of either can part from the other.
use crate::jumper::mesh::{STRIDE, cross, sub, unit};
use crate::jumper::{P2, V3};
use base::sums::length;

/// One corner as it is written.
pub type At = [f32; STRIDE];

fn place(c: &At) -> V3 {
    [f64::from(c[0]), f64::from(c[1]), f64::from(c[2])]
}
/// The part of a convex piece on the side of a plane where `side` is over 0.
fn kept(piece: &[At], side: &dyn Fn(V3) -> f64) -> Vec<At> {
    let mut out = Vec::new();
    for (k, a) in piece.iter().enumerate() {
        let b = &piece[(k + 1) % piece.len()];
        let (da, db) = (side(place(a)), side(place(b)));
        if da >= 0.0 {
            out.push(*a);
        }
        if (da > 0.0 && db < 0.0) || (da < 0.0 && db > 0.0) {
            let t = (da / (da - db)) as f32;
            let mut c: At = std::array::from_fn(|i| a[i] + (b[i] - a[i]) * t);
            let n = unit([f64::from(c[3]), f64::from(c[4]), f64::from(c[5])]);
            (c[3], c[4], c[5]) = (n[0] as f32, n[1] as f32, n[2] as f32);
            // (What it is made of is told by number: of one piece, never between two.)
            (c[13], c[14], c[15]) = (a[13], a[14], a[15]);
            out.push(c);
        }
    }
    out
}
/// Written as triangles: but for one of no size.
fn fan(to: &mut Vec<f32>, piece: &[At]) {
    for k in 1..piece.len().saturating_sub(1) {
        let [a, b, c] = [&piece[0], &piece[k], &piece[k + 1]];
        if length(cross(sub(place(b), place(a)), sub(place(c), place(a)))) > 1e-7 {
            for c in [a, b, c] {
                to.extend_from_slice(c);
            }
        }
    }
}
fn corners(t: &[f32]) -> Vec<At> {
    t.chunks_exact(STRIDE).filter_map(|c| c.try_into().ok()).collect()
}
/// Triangles parted by a plane: those where `side` is over 0, then the rest.
pub fn parted(data: &[f32], side: impl Fn(V3) -> f64) -> [Vec<f32>; 2] {
    let [mut near, mut far] = [Vec::new(), Vec::new()];
    for t in data.chunks_exact(3 * STRIDE) {
        let c = corners(t);
        if c.iter().all(|c| side(place(c)) >= 0.0) {
            near.extend_from_slice(t);
        } else if c.iter().all(|c| side(place(c)) <= 0.0) {
            far.extend_from_slice(t);
        } else {
            fan(&mut near, &kept(&c, &side));
            fan(&mut far, &kept(&c, &|p| -side(p)));
        }
    }
    [near, far]
}
/// Triangles with a hole through them: all that is within an outline (convex, anticlockwise) as `flat` lays them down is left out.
pub fn holed(data: &[f32], outline: &[P2], flat: impl Fn(V3) -> P2) -> Vec<f32> {
    let mut rest = Vec::with_capacity(data.len());
    for t in data.chunks_exact(3 * STRIDE) {
        let mut inside = corners(t);
        let mut beyond = Vec::new();
        for (k, a) in outline.iter().enumerate() {
            let b = outline[(k + 1) % outline.len()];
            let side = |p: V3| {
                let q = flat(p);
                (b[0] - a[0]) * (q[1] - a[1]) - (b[1] - a[1]) * (q[0] - a[0])
            };
            beyond.push(kept(&inside, &|p| -side(p)));
            inside = kept(&inside, &side);
        }
        if inside.len() < 3 {
            rest.extend_from_slice(t);
        } else {
            beyond.iter().for_each(|p| fan(&mut rest, p));
        }
    }
    rest
}
