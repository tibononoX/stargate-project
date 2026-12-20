//! The rocks' grain (today's `rocks/grain.ts`), worked out once for every rock of every world and kept in two small blocks the card reads: its noises,
//! each a read in place of some forty sums a pixel, and made smaller as it is farther, so that nothing of them glitters. Each goes on seamlessly past
//! its sides.
use base::sums::{length, power, round};

/// How many numbers a side of a block has, how many of its noise's cells.
pub const SIDE: usize = 64;
const CELLS: usize = 16;
/// How much of a byte a climb of 1 a cell takes (the steepest is some 1.5).
const CLIMBS: f64 = 1.0 / 3.2;

/// A whole number's own chance, 0 to 1.
fn chance(x: u32, y: u32, z: u32, n: u32) -> f64 {
    let mut h = x.wrapping_mul(374_761_393) ^ y.wrapping_mul(668_265_263) ^ z.wrapping_mul(2_246_822_519) ^ n.wrapping_mul(1_274_126_177);
    h = (h ^ (h >> 13)).wrapping_mul(1_103_515_245);
    h = (h ^ (h >> 15)).wrapping_mul(2_246_822_507);
    f64::from(h ^ (h >> 16)) / 4_294_967_296.0
}
fn byte(v: f64) -> u8 {
    round(v * 255.0).max(0.0).min(255.0) as u8
}

/// A soft noise over a block, 0 to 1, into every fourth of `out` from `first` on; `climbs`: then how it climbs along x, y and z, a cell, into the
/// three after it.
fn noise_over(n: u32, out: &mut [u8], first: usize, climbs: bool) {
    let each = SIDE / CELLS;
    // (Kept in 32 bits, as today's: what is read back is what today's reads.)
    let mut c = vec![0f32; CELLS * CELLS * CELLS];
    for z in 0..CELLS {
        for y in 0..CELLS {
            for x in 0..CELLS {
                c[(z * CELLS + y) * CELLS + x] = chance(x as u32, y as u32, z as u32, n) as f32;
            }
        }
    }
    let c = |k: usize| f64::from(c[k]);
    // (Where each of a side's places is: its cell, the next; how far into it, eased; how fast that goes.)
    let cell: Vec<usize> = (0..SIDE).map(|i| i / each).collect();
    let next: Vec<usize> = cell.iter().map(|i| (i + 1) % CELLS).collect();
    let part = |i: usize| ((i % each) as f64 + 0.5) / each as f64;
    let into: Vec<f64> = (0..SIDE).map(|i| f64::from((part(i) * part(i) * (3.0 - 2.0 * part(i))) as f32)).collect();
    let fast: Vec<f64> = (0..SIDE).map(|i| f64::from((6.0 * part(i) * (1.0 - part(i))) as f32)).collect();
    let mut at = first;
    for z in 0..SIDE {
        for y in 0..SIDE {
            let (p, q, r, s) = ((cell[z] * CELLS + cell[y]) * CELLS, (cell[z] * CELLS + next[y]) * CELLS, (next[z] * CELLS + cell[y]) * CELLS, (next[z] * CELLS + next[y]) * CELLS);
            let (v, w, dv, dw) = (into[y], into[z], fast[y], fast[z]);
            for x in 0..SIDE {
                let (i, j, u) = (cell[x], next[x], into[x]);
                let a = c(p + i) + (c(p + j) - c(p + i)) * u;
                let b = c(q + i) + (c(q + j) - c(q + i)) * u;
                let d = c(r + i) + (c(r + j) - c(r + i)) * u;
                let e = c(s + i) + (c(s + j) - c(s + i)) * u;
                let low = a + (b - a) * v;
                let high = d + (e - d) * v;
                out[at] = byte(low + (high - low) * w);
                if climbs {
                    let l = c(p + j) - c(p + i) + (c(q + j) - c(q + i) - c(p + j) + c(p + i)) * v;
                    let h = c(r + j) - c(r + i) + (c(s + j) - c(s + i) - c(r + j) + c(r + i)) * v;
                    out[at + 1] = byte(0.5 + CLIMBS * fast[x] * (l + (h - l) * w));
                    out[at + 2] = byte(0.5 + CLIMBS * dv * (b - a + (e - d - b + a) * w));
                    out[at + 3] = byte(0.5 + CLIMBS * dw * (high - low));
                }
                at += 4;
            }
        }
    }
}

/// The two blocks, four bytes a place: `relief`, a soft noise and how it climbs along each axis (its way out bent by it, without asking the pixels
/// beside); `marks`, round spots strewn in space, the more of them over a number the lower it is; a fleck's own number, each place's alone; two more
/// soft noises.
pub fn grain_blocks() -> [Vec<u8>; 2] {
    let all = SIDE * SIDE * SIDE;
    let (mut relief, mut marks) = (vec![0u8; 4 * all], vec![0u8; 4 * all]);
    noise_over(1, &mut relief, 0, true);
    noise_over(2, &mut marks, 2, false);
    noise_over(3, &mut marks, 3, false);
    for i in 0..all {
        marks[4 * i + 1] = byte(chance(i as u32, 5, 7, 4));
    }
    let each = (SIDE / CELLS) as f64;
    let on = |v: i64| v.rem_euclid(SIDE as i64) as usize;
    let mut n = 0u32;
    while f64::from(n) < (CELLS * CELLS * CELLS) as f64 * 0.8 {
        let [x, y, z]: [f64; 3] = core::array::from_fn(|k| chance(n, k as u32, 3, 5) * SIDE as f64);
        let wide = each * (0.3 + 0.75 * power(chance(n, 4, 3, 5), 2.0));
        let most = 0.25 + 0.75 * chance(n, 5, 3, 5);
        let far = (1.4 * wide).ceil() as i64;
        for k in -far..=far {
            for j in -far..=far {
                for i in -far..=far {
                    let (a, b, c) = (x.floor() as i64 + i, y.floor() as i64 + j, z.floor() as i64 + k);
                    let off = length([a as f64 + 0.5 - x, b as f64 + 0.5 - y, c as f64 + 0.5 - z]) / wide;
                    let at = 4 * ((on(c) * SIDE + on(b)) * SIDE + on(a));
                    marks[at] = marks[at].max(byte(most * ((1.35 - off) / 0.7).min(1.0).max(0.0)));
                }
            }
        }
        n += 1;
    }
    [relief, marks]
}

/// A block's smaller ones: each place the mean of the eight over it, down to one.
pub fn smaller(block: &[u8], side: usize) -> Vec<u8> {
    let half = side / 2;
    let mut out = vec![0u8; 4 * half * half * half];
    for z in 0..half {
        for y in 0..half {
            for x in 0..half {
                for k in 0..4 {
                    let sum: u32 = (0..8).map(|c| u32::from(block[4 * (((2 * z + (c >> 2)) * side + 2 * y + ((c >> 1) & 1)) * side + 2 * x + (c & 1)) + k])).sum();
                    out[4 * ((z * half + y) * half + x) + k] = ((sum + 4) / 8) as u8;
                }
            }
        }
    }
    out
}
