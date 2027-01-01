//! The soft noise what lies on metal goes by (`draw/shaders/noised.wgsl`, `roundNoise_`: each corner of its cells a slope of its own), worked out once for every world and kept in a block the card
//! reads, for its finer sizes: one read in place of some hundred and fifty sums, and made smaller as it is farther, so that nothing of it glitters. It goes on seamlessly past its sides.
use std::sync::OnceLock;

use crate::rocks::grain::smaller;

/// How many of its cells a side of the block has; how many numbers each way a cell.
pub const CELLS: usize = 16;
pub const EACH: usize = 6;
pub const SIDE: usize = CELLS * EACH;
/// A slope of so much, a cell, either way fills a byte (the steepest is some 1.7).
pub const STEEPEST: f32 = 2.0;
/// The block and so many smaller ones, each half as wide.
const SIZES: usize = 5;

/// A corner's own slope, each way -1 to 1: the shader's `roundWay_`.
fn way([x, y, z]: [usize; 3]) -> [f32; 3] {
    let mut h = (x as u32).wrapping_mul(1_597_334_677) ^ (y as u32).wrapping_mul(3_812_015_801) ^ (z as u32).wrapping_mul(2_798_796_415);
    h = (h ^ (h >> 15)).wrapping_mul(2_654_435_769);
    h = (h ^ (h >> 13)).wrapping_mul(3_266_489_917);
    h ^= h >> 16;
    [h, h >> 10, h >> 20].map(|v| (v & 1023) as f32 / 511.5 - 1.0)
}
/// The noise at a place of a cell whose eight corners have these slopes (x first, then y, then z): how it slopes, then how high it is, 0 to 1 about a half.
fn at(ways: &[[f32; 3]; 8], f: [f32; 3]) -> [f32; 4] {
    let u = f.map(|t| t * t * t * (t * (t * 6.0 - 15.0) + 10.0));
    let d = f.map(|t| 30.0 * t * t * (t * (t - 2.0) + 1.0));
    let (mut high, mut slope) = (0.0, [0.0; 3]);
    for (c, w) in ways.iter().enumerate() {
        let on = [c & 1, (c >> 1) & 1, c >> 2];
        let v: f32 = (0..3).map(|k| w[k] * (f[k] - on[k] as f32)).sum();
        let part: [f32; 3] = core::array::from_fn(|k| if on[k] == 1 { u[k] } else { 1.0 - u[k] });
        let fast: [f32; 3] = core::array::from_fn(|k| if on[k] == 1 { d[k] } else { -d[k] });
        let all = part[0] * part[1] * part[2];
        high += all * v;
        for k in 0..3 {
            slope[k] += all * w[k] + v * fast[k] * part[(k + 1) % 3] * part[(k + 2) % 3];
        }
    }
    [0.75 * slope[0], 0.75 * slope[1], 0.75 * slope[2], (0.5 + 0.75 * high).clamp(0.0, 1.0)]
}
fn block() -> Vec<u8> {
    let mut out = vec![0u8; 4 * SIDE * SIDE * SIDE];
    let byte = |v: f32| (v * 255.0 + 0.5) as u8;
    for cell in 0..CELLS * CELLS * CELLS {
        let c = [cell % CELLS, cell / CELLS % CELLS, cell / (CELLS * CELLS)];
        let ways = core::array::from_fn(|k| way([(c[0] + (k & 1)) % CELLS, (c[1] + ((k >> 1) & 1)) % CELLS, (c[2] + (k >> 2)) % CELLS]));
        for i in 0..EACH * EACH * EACH {
            let p = [i % EACH, i / EACH % EACH, i / (EACH * EACH)];
            let [x, y, z, high] = at(&ways, p.map(|v| (v as f32 + 0.5) / EACH as f32));
            let to = 4 * (((c[2] * EACH + p[2]) * SIDE + c[1] * EACH + p[1]) * SIDE + c[0] * EACH + p[0]);
            out[to..to + 4].copy_from_slice(&[byte(0.5 + 0.5 * x / STEEPEST), byte(0.5 + 0.5 * y / STEEPEST), byte(0.5 + 0.5 * z / STEEPEST), byte(high)]);
        }
    }
    out
}
/// The block with its smaller ones, four bytes a place: how it slopes along x, y and z, how high it is. Worked out by the first that asks.
pub fn blocks() -> &'static [Vec<u8>] {
    static MADE: OnceLock<Vec<Vec<u8>>> = OnceLock::new();
    MADE.get_or_init(|| {
        let mut sizes = vec![block()];
        while sizes.len() < SIZES {
            sizes.push(smaller(&sizes[sizes.len() - 1], SIDE >> (sizes.len() - 1)));
        }
        sizes
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    /// It goes on past its sides with no seam; no slope of it is more than a byte holds; about as much of it over a half as under.
    #[test]
    fn it_has_no_seam_and_holds_its_slopes() {
        let all = blocks();
        assert_eq!(all.iter().map(Vec::len).collect::<Vec<_>>(), [96usize, 48, 24, 12, 6].map(|s| 4 * s * s * s));
        let b = &all[0];
        let at = |p: [usize; 3], k: usize| i32::from(b[4 * ((p[2] * SIDE + p[1]) * SIDE + p[0]) + k]);
        for axis in 0..3 {
            let step = |from: usize| {
                let on = |n: usize, v: usize| core::array::from_fn(|c| if c == axis { v } else if c == (axis + 1) % 3 { n / SIDE } else { n % SIDE });
                (0..SIDE * SIDE).map(|n| (at(on(n, from), 3) - at(on(n, (from + 1) % SIDE), 3)).abs()).max().unwrap()
            };
            let (inside, over) = ((0..SIDE - 1).map(step).max().unwrap(), step(SIDE - 1));
            assert!(over <= inside && inside > 10, "axis {axis}: {over} over its side, {inside} at the most inside");
        }
        let (mut least, mut most, mut sum) = (255, 0, 0u64);
        for p in b.chunks_exact(4) {
            least = least.min(p[0].min(p[1]).min(p[2]));
            most = most.max(p[0].max(p[1]).max(p[2]));
            sum += u64::from(p[3]);
        }
        assert!(least > 5 && most < 250, "slopes from {least} to {most}");
        let mean = sum as f64 / (SIDE * SIDE * SIDE) as f64 / 255.0;
        assert!((mean - 0.5).abs() < 0.01, "{mean}");
    }
    /// Each of its slopes is how it climbs from one place to the next.
    #[test]
    fn its_slopes_are_how_it_climbs() {
        let ways = core::array::from_fn(|k| way([k & 1, (k >> 1) & 1, k >> 2]));
        for p in [[0.2, 0.7, 0.4], [0.5, 0.5, 0.5], [0.9, 0.1, 0.35]] {
            let here = at(&ways, p);
            for k in 0..3 {
                let by = |s: f32| at(&ways, core::array::from_fn(|i| if i == k { p[i] + s } else { p[i] }))[3];
                let climbs = (by(0.01) - by(-0.01)) / 0.02;
                assert!((climbs - here[k]).abs() < 0.01, "{p:?}, {k}: {climbs} for {}", here[k]);
            }
        }
    }
}
