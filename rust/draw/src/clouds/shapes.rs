//! The shapes clouds are cut to: a block of four noises that goes on past its sides, each as often at any value as at any other, so that a cover cut out of one
//! covers just as much as it says. Made on a thread, once.

/// How many points a side; four bytes a point.
pub const SIDE: usize = 128;
/// The whole block's smaller sizes alone, from its quarter down, each the mean of the one before (`COARSE` points a side, then half of that, to one): for who reads it by
/// points so far apart that the block as it is would come out in grains and lines.
pub const COARSE: usize = SIDE / 4;
pub fn coarser(all: &[u8]) -> Vec<u8> {
    all[4 * (SIDE * SIDE * SIDE + (SIDE / 2).pow(3))..].to_vec()
}
/// The block of all its parts and its smaller sizes after it, as the card takes them (`Scene::clouds_put`) and `coarser` cuts them: worked out on the thread that makes it, for the
/// window's stood still meanwhile as a world's clouds first came.
pub fn whole_of(parts: &[Vec<[f32; 4]>]) -> Vec<u8> {
    crate::trip::with_smaller(&made(parts), SIDE)
}

/// A place's own numbers in a lattice so many cells round, three of them, 0 to 1.
fn dice(c: [i32; 3], round: i32, of: u32) -> [f32; 3] {
    let [x, y, z] = c.map(|v| v.rem_euclid(round) as u32);
    let mut h = x.wrapping_mul(0x9e37_79b1) ^ y.wrapping_mul(0x85eb_ca77) ^ z.wrapping_mul(0xc2b2_ae3d) ^ of.wrapping_mul(0x27d4_eb2f);
    core::array::from_fn(|_| {
        h ^= h >> 15;
        h = h.wrapping_mul(0x2c1b_3c6d);
        h ^= h >> 12;
        h = h.wrapping_mul(0x297a_2d39);
        h ^= h >> 15;
        (h >> 8) as f32 / 16_777_216.0
    })
}
fn whole(p: [f32; 3]) -> ([i32; 3], [f32; 3]) {
    let c = p.map(|v| v.floor() as i32);
    (c, core::array::from_fn(|k| p[k] - c[k] as f32))
}
/// Smooth slopes between a lattice's points, some -1 to 1.
fn slopes(p: [f32; 3], round: i32, of: u32) -> f32 {
    let (c, f) = whole(p);
    let e = f.map(|t| t * t * t * (t * (t * 6.0 - 15.0) + 10.0));
    let mut sum = 0.0;
    for k in 0..8 {
        let by = [k & 1, k >> 1 & 1, k >> 2];
        let way = dice(core::array::from_fn(|i| c[i] + by[i]), round, of).map(|v| 2.0 * v - 1.0);
        let at: f32 = (0..3).map(|i| way[i] * (f[i] - by[i] as f32)).sum();
        let share: f32 = (0..3).map(|i| if by[i] == 1 { e[i] } else { 1.0 - e[i] }).product();
        sum += at * share;
    }
    sum
}
/// How near the nearest of a lattice's scattered points: 1 on it, 0 a cell off.
fn heaps(p: [f32; 3], round: i32, of: u32) -> f32 {
    let (c, f) = whole(p);
    let mut nearest = 1f32;
    for k in 0..27 {
        let by = [k % 3 - 1, k / 3 % 3 - 1, k / 9 - 1];
        let d = dice(core::array::from_fn(|i| c[i] + by[i]), round, of);
        nearest = nearest.min((0..3).map(|i| (by[i] as f32 + d[i] - f[i]).powi(2)).sum());
    }
    1.0 - nearest.sqrt()
}
/// Finer and finer, each half as strong as the one before.
fn finer(one: fn([f32; 3], i32, u32) -> f32, at: [f32; 3], (cells, times): (i32, u32), of: u32) -> f32 {
    (0..times).map(|o| one(at.map(|v| v * (cells << o) as f32), cells << o, of + o) / (1 << o) as f32).sum()
}
/// The four at a place of the block, 0 to 1 each way: masses heaped at their edges; cells; soft sheets; fine heaps.
fn of(at: [f32; 3]) -> [f32; 4] {
    let soft = finer(slopes, at, (4, 4), 11);
    [
        1.1 * finer(slopes, at, (4, 3), 1) + 0.55 * finer(heaps, at, (8, 3), 21),
        finer(heaps, at, (6, 2), 41),
        soft,
        finer(heaps, at, (16, 2), 61),
    ]
}
/// So many of one's values made even: each the share of them all that lie under it.
fn evened(v: &[f32]) -> Vec<u8> {
    const BINS: usize = 1 << 14;
    let (low, high) = v.iter().fold((f32::MAX, f32::MIN), |(a, b), x| (a.min(*x), b.max(*x)));
    let bin = |x: f32| (((x - low) / (high - low).max(1e-9) * BINS as f32) as usize).min(BINS - 1);
    let mut under = vec![0u32; BINS + 1];
    v.iter().for_each(|x| under[bin(*x) + 1] += 1);
    (0..BINS).for_each(|k| under[k + 1] += under[k]);
    v.iter().map(|x| ((under[bin(*x)] + under[bin(*x) + 1]) as f32 / (2 * v.len()) as f32 * 255.0 + 0.5) as u8).collect()
}
/// In so many parts it is made, each on a thread of its own.
pub const PARTS: usize = 16;
/// One part of the block, as its noises give it: its rows along x, then y, then z.
pub fn part(side: usize, k: usize) -> Vec<[f32; 4]> {
    let point = |k: usize| of([k % side, k / side % side, k / (side * side)].map(|v| (v as f32 + 0.5) / side as f32));
    let each = side.pow(3) / PARTS;
    (k * each..(k + 1) * each).map(point).collect()
}
/// The block, of all its parts in their order.
fn made(parts: &[Vec<[f32; 4]>]) -> Vec<u8> {
    let mut out = vec![0; 4 * parts.iter().map(Vec::len).sum::<usize>()];
    for c in 0..4 {
        let one: Vec<f32> = parts.iter().flatten().map(|p| p[c]).collect();
        evened(&one).into_iter().enumerate().for_each(|(k, v)| out[4 * k + c] = v);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// As much of it lies over any height as that height leaves: a cover cut there covers what it says.
    #[test]
    fn a_cover_cut_out_of_it_covers_what_it_says() {
        let block = made(&(0..PARTS).map(|k| part(32, k)).collect::<Vec<_>>());
        for c in 0..4 {
            for much in [0.1, 0.3, 0.5, 0.8] {
                let over = block.iter().skip(c).step_by(4).filter(|v| f32::from(**v) / 255.0 > 1.0 - much).count();
                assert!((over as f32 / 32f32.powi(3) - much).abs() < 0.02, "noise {c}, {much}");
            }
        }
    }
    /// Past its sides it goes on: no seam where the block is laid again.
    #[test]
    fn it_goes_on_past_its_sides() {
        for k in 0..200 {
            let [x, y, z] = dice([k, 3, 5], 1 << 20, 9);
            for (a, b) in [([0.0, y, z], [1.0, y, z]), ([x, 0.0, z], [x, 1.0, z]), ([x, y, 0.0], [x, y, 1.0])] {
                let (a, b) = (of(a), of(b));
                assert!((0..4).all(|c| (a[c] - b[c]).abs() < 1e-3), "{a:?} {b:?}");
            }
        }
    }
}
