//! Flat faces lit as the round thing they stand for, with no polygon more.
use super::super::V3;
use super::super::trig::cos;
use super::{Mesh, STRIDE, add, cross, dot, mul, sub, unit};
use base::sums::{atan2, length};
use std::collections::HashMap;

impl Mesh {
    /// What `make` puts in it, lit as one round thing: each corner's way out is the mean of the faces' that meet at its place and turn less than `bend` degrees from its own, each by how
    /// large it is and how wide it opens there (a large flat one beside a round edge stays flat); an edge that turns more stays one. (Not for what a room's lamps light by its corners, `inside`: they were told the flat way out.)
    pub fn rounded(&self, bend: f64, make: impl FnOnce()) {
        let from = self.len();
        make();
        let mut out = self.out.borrow_mut();
        round(&mut out[from..], cos(bend.to_radians()));
    }
}
fn place(c: &[f64]) -> V3 {
    [c[0], c[1], c[2]]
}
/// The same for corners that are at one place, to a hundredth of a millimetre.
fn key(c: &[f64]) -> [i64; 3] {
    place(c).map(|v| (v * 1e5).round() as i64)
}
fn round(data: &mut [f64], least: f64) {
    // (Each face's way out, and how much it counts for at each of its corners.)
    let face = |t: &[f64]| {
        let p = [0, 1, 2].map(|k| place(&t[k * STRIDE..]));
        let sides = |k: usize| [sub(p[(k + 1) % 3], p[k]), sub(p[(k + 2) % 3], p[k])];
        let [a, b] = sides(0);
        let out = cross(a, b);
        let counts = [0, 1, 2].map(|k| {
            let [a, b] = sides(k);
            length(out) * atan2(length(cross(a, b)), dot(a, b))
        });
        (unit(out), counts)
    };
    let faces: Vec<(V3, [f64; 3])> = data.chunks_exact(3 * STRIDE).map(face).collect();
    let mut meet: HashMap<[i64; 3], Vec<(V3, f64)>> = HashMap::new();
    for (i, c) in data.chunks_exact(STRIDE).enumerate() {
        let (n, counts) = faces[i / 3];
        meet.entry(key(c)).or_default().push((n, counts[i % 3]));
    }
    for (i, c) in data.chunks_exact_mut(STRIDE).enumerate() {
        let own = faces[i / 3].0;
        let near = meet[&key(c)].iter().filter(|(n, _)| dot(*n, own) > least);
        let sum = near.fold([0.0; 3], |s, (n, count)| add(s, mul(*n, *count)));
        if length(sum) > 0.0 {
            c[3..6].copy_from_slice(&unit(sum));
        }
    }
}
