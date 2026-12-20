//! What the wormhole's wall is made of (today's `web/src/lib/wormhole/clouds.ts`): a cube of clouds that goes on over each of its faces, read by the
//! card round the tube and along it. Four of them, one a channel: two heaps of puffs, their large folds alone, their fine grain. Smooth noise
//! (Perlin's), its folds never drawn out into lines. Pure. Sums as today's: kept in 32 bits where today's keeps them so.
use super::tunnel::{least, most};
use base::stream::Stream;
use base::sums::{cos, round, sin, sqrt};
use std::f64::consts::PI;

/// Its side, in cells.
pub const CLOUDS: usize = 64;
/// Each channel's lattices (cells a side), each half as strong as the last.
pub const CHANNELS: [&[usize]; 4] = [&[4, 8, 16], &[4, 8, 16], &[2, 4], &[12, 24]];

/// Along one side of the cube, for a lattice: the lattice's point before, the one after, how far between, eased.
struct Side {
    before: [usize; CLOUDS],
    after: [usize; CLOUDS],
    off: [f32; CLOUDS],
    ease: [f32; CLOUDS],
}
fn side(cells: usize) -> Side {
    let step = cells as f64 / CLOUDS as f64;
    let mut s = Side { before: [0; CLOUDS], after: [0; CLOUDS], off: [0.0; CLOUDS], ease: [0.0; CLOUDS] };
    for i in 0..CLOUDS {
        let p = (i as f64 + 0.5) * step;
        let c = p.floor();
        s.before[i] = c as usize % cells;
        s.after[i] = (c as usize + 1) % cells;
        let f = p - c;
        s.off[i] = f as f32;
        s.ease[i] = (f * f * f * (f * (f * 6.0 - 15.0) + 10.0)) as f32;
    }
    s
}

/// Perlin's noise on a lattice of `cells` a side that goes on over its edges, at every cell of the cube, added to `to` so much.
fn heap(to: &mut [f32], cells: usize, much: f64, random: &mut Stream) {
    // (A way at each of the lattice's points, anywhere on the ball.)
    let mut ways = vec![0f32; 3 * cells * cells * cells];
    for way in ways.chunks_exact_mut(3) {
        let z = 2.0 * random.share() - 1.0;
        let turn = 2.0 * PI * random.share();
        let r = sqrt(1.0 - z * z);
        way.copy_from_slice(&[(r * cos(turn)) as f32, (r * sin(turn)) as f32, z as f32]);
    }
    let s = side(cells);
    let (off, ease) = (|i: usize| f64::from(s.off[i]), |i: usize| f64::from(s.ease[i]));
    let mut o = 0;
    for z in 0..CLOUDS {
        for y in 0..CLOUDS {
            for x in 0..CLOUDS {
                let mut sum = 0.0;
                for k in 0..8 {
                    let (dx, dy, dz) = (k & 1, (k >> 1) & 1, k >> 2);
                    let pick = |d: usize, i: usize| if d == 1 { s.after[i] } else { s.before[i] };
                    let at = 3 * ((pick(dz, z) * cells + pick(dy, y)) * cells + pick(dx, x));
                    let way = f64::from(ways[at]) * (off(x) - dx as f64) + f64::from(ways[at + 1]) * (off(y) - dy as f64) + f64::from(ways[at + 2]) * (off(z) - dz as f64);
                    let share = |d: usize, i: usize| if d == 1 { ease(i) } else { 1.0 - ease(i) };
                    sum += way * share(dx, x) * share(dy, y) * share(dz, z);
                }
                to[o] = (f64::from(to[o]) + much * sum) as f32;
                o += 1;
            }
        }
    }
}

/// The cube, 4 bytes a cell: each channel about its middle, as spread out as a byte holds.
pub fn clouds_of(seed: u32) -> Vec<u8> {
    let cells = CLOUDS * CLOUDS * CLOUDS;
    let mut out = vec![0u8; 4 * cells];
    for (c, lattices) in CHANNELS.iter().enumerate() {
        let mut random = Stream::new(seed, 4110 + c as u32);
        let mut sum = vec![0f32; cells];
        let mut much = 1.0;
        for cells in *lattices {
            heap(&mut sum, *cells, much, &mut random);
            much *= 0.5;
        }
        let spread = sqrt(sum.iter().fold(0.0, |all, v| all + f64::from(*v) * f64::from(*v)) / cells as f64);
        // (Its spread a sixth of the whole range: three times it each way.)
        for (i, v) in sum.iter().enumerate() {
            out[4 * i + c] = round(255.0 * least(1.0, most(0.0, 0.5 + f64::from(*v) / spread / 6.0))) as u8;
        }
    }
    out
}
