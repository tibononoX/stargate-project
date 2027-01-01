//! A cave's walls cut finer, so that they may wander between two corners of their rock (draw/shaders/cave_skin.wgsl `skinWander_`); and the way out of all that meets
//! at a corner, by which its edges are worn.
use std::collections::HashMap;

/// Every side longer than told halved, and again: a side is the same to both the faces it is of, so nothing opens. `long`: how long the side between two corners is
/// (nought: it is left whole); `half`: the corner half way between two, a new one.
pub fn finer(mut faces: Vec<[u32; 3]>, (longest, times): (f32, usize), mut long: impl FnMut(&[u32; 2]) -> f32, mut half: impl FnMut(&[u32; 2]) -> u32) -> Vec<[u32; 3]> {
    for _ in 0..times {
        let mut halves: HashMap<[u32; 2], Option<u32>> = HashMap::with_capacity(faces.len() * 2);
        let mut of = |a: u32, b: u32| {
            let side = [a.min(b), a.max(b)];
            *halves.entry(side).or_insert_with(|| (long(&side) > longest).then(|| half(&side)))
        };
        let mut all = Vec::with_capacity(faces.len() * 3);
        for f in &faces {
            let cut = [of(f[0], f[1]), of(f[1], f[2]), of(f[2], f[0])];
            // (Turned so that what is cut comes first.)
            let many = cut.iter().flatten().count();
            let first = (0..3).find(|k| match many { 1 => cut[*k].is_some(), 2 => cut[(*k + 2) % 3].is_none(), _ => true }).unwrap_or(0);
            let [a, b, c] = [0, 1, 2].map(|k| f[(first + k) % 3]);
            match [0, 1, 2].map(|k| cut[(first + k) % 3]) {
                [Some(x), Some(y), Some(z)] => all.extend([[a, x, z], [x, b, y], [z, y, c], [x, y, z]]),
                [Some(x), Some(y), None] => all.extend([[a, x, y], [x, b, y], [a, y, c]]),
                [Some(x), ..] => all.extend([[a, x, c], [x, b, c]]),
                _ => all.push([a, b, c]),
            }
        }
        if all.len() == faces.len() {
            break;
        }
        faces = all;
    }
    faces
}
/// How often the light of a place is taken from what lies round it.
const ROUND: usize = 2;
/// What meets where a corner is, the wider the more: the way out of it all; how light it is; the corner's own share of it, 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Meets {
    pub out: [f32; 3],
    pub light: f32,
    /// The light of what lies round it, some faces wide.
    pub round: f32,
    pub share: f32,
}
/// At each corner, what meets there (`out`: its own way out, which it keeps where none turns; `light`: how light each is).
pub fn worn(at: &[[f32; 3]], (out, light): (&[[f32; 3]], &[f32]), faces: &[[u32; 3]]) -> Vec<Meets> {
    // (The ways out summed; how wide what meets is, and that by its light.)
    let mut by: HashMap<[u32; 3], [f32; 5]> = HashMap::with_capacity(at.len());
    let mut own = vec![0.0f32; at.len()];
    let place = |k: u32| at[k as usize].map(f32::to_bits);
    for f in faces {
        let [a, b, c] = f.map(|k| at[k as usize]);
        let (u, v): ([f32; 3], [f32; 3]) = (core::array::from_fn(|k| b[k] - a[k]), core::array::from_fn(|k| c[k] - a[k]));
        let way = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
        let wide = (way[0] * way[0] + way[1] * way[1] + way[2] * way[2]).sqrt();
        for k in f {
            let sum = by.entry(place(*k)).or_default();
            (0..3).for_each(|n| sum[n] += way[n]);
            sum[3] += wide;
            sum[4] += wide * light[*k as usize];
            own[*k as usize] += wide;
        }
    }
    // (From each place to those its faces reach, `ROUND` times: the wider a face the more.)
    let mut light_: HashMap<[u32; 3], f32> = by.iter().map(|(p, s)| (*p, if s[3] > 1e-12 { s[4] / s[3] } else { 0.0 })).collect();
    for _ in 0..ROUND {
        let mut sums: HashMap<[u32; 3], [f32; 2]> = HashMap::with_capacity(light_.len());
        for f in faces {
            let [a, b, c] = f.map(|k| at[k as usize]);
            let (u, v): ([f32; 3], [f32; 3]) = (core::array::from_fn(|k| b[k] - a[k]), core::array::from_fn(|k| c[k] - a[k]));
            let way = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            let wide = (way[0] * way[0] + way[1] * way[1] + way[2] * way[2]).sqrt();
            let mean = f.iter().filter_map(|k| light_.get(&place(*k))).sum::<f32>() / 3.0;
            for k in f {
                let sum = sums.entry(place(*k)).or_default();
                (sum[0], sum[1]) = (sum[0] + wide * mean, sum[1] + wide);
            }
        }
        sums.iter().filter(|s| s.1[1] > 1e-12).for_each(|(p, s)| { light_.insert(*p, s[0] / s[1]); });
    }
    (0..at.len()).map(|k| {
        let sum = by.get(&place(k as u32)).copied().unwrap_or_default();
        let long = (sum[0] * sum[0] + sum[1] * sum[1] + sum[2] * sum[2]).sqrt();
        let way = if long > 1e-9 { [0, 1, 2].map(|n| sum[n] / long) } else { out[k] };
        let all = sum[3].max(1e-12);
        Meets { out: way, light: if sum[3] > 1e-12 { sum[4] / all } else { light[k] }, round: light_.get(&place(k as u32)).copied().unwrap_or(light[k]), share: (own[k] / all).min(1.0) }
    }).collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A square room's walls, cut finer: no side longer than told, none open, none turned, as wide as they were; a corner of it is worn half way.
    #[test]
    fn cut_finer_it_stays_whole() {
        let mut at: Vec<[f32; 3]> = (0..8).map(|k| [k & 1, k >> 1 & 1, k >> 2].map(|c| c as f32)).collect();
        let faces = vec![[0, 2, 1], [1, 2, 3], [4, 5, 6], [5, 7, 6], [0, 1, 4], [1, 5, 4], [2, 6, 3], [3, 6, 7], [0, 4, 2], [2, 4, 6], [1, 3, 5], [3, 7, 5]];
        let soft = worn(&at, (&at, &[0.5; 8]), &faces);
        assert!(soft.iter().zip(&at).all(|(s, a)| (0..3).all(|k| (s.out[k] > 0.3) == (a[k] > 0.5) && s.out[k].abs() > 0.3)), "{soft:?}");
        assert!(soft.iter().all(|s| (s.light - 0.5).abs() < 1e-6 && (s.round - 0.5).abs() < 1e-6 && s.share > 0.999), "{soft:?}");
        let cell = std::cell::RefCell::new(&mut at);
        let far = |s: &[u32; 2]| { let at = cell.borrow(); let [a, b] = s.map(|k| at[k as usize]); (0..3).map(|k| (a[k] - b[k]) * (a[k] - b[k])).sum::<f32>().sqrt() };
        let fine = finer(faces, (0.3, 4), far, |s| { let mut at = cell.borrow_mut(); let [a, b] = s.map(|k| at[k as usize]); at.push(core::array::from_fn(|k| (a[k] + b[k]) / 2.0)); at.len() as u32 - 1 });
        let mut sides: HashMap<[u32; 2], i32> = HashMap::new();
        let mut wide = 0.0;
        for f in &fine {
            for (a, b) in [(f[0], f[1]), (f[1], f[2]), (f[2], f[0])] {
                *sides.entry([a.min(b), a.max(b)]).or_default() += if a < b { 1 } else { -1 };
                assert!(far(&[a, b]) <= 0.3);
            }
            let [a, b, c] = f.map(|k| at_of(&cell, k));
            let (u, v): ([f32; 3], [f32; 3]) = (core::array::from_fn(|k| b[k] - a[k]), core::array::from_fn(|k| c[k] - a[k]));
            let way = [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]];
            assert!((0..3).map(|k| way[k] * (a[k] + b[k] + c[k] - 1.5)).sum::<f32>() > 0.0, "turned");
            wide += (way[0] * way[0] + way[1] * way[1] + way[2] * way[2]).sqrt() / 2.0;
        }
        assert!(sides.values().all(|n| *n == 0) && (wide - 6.0).abs() < 1e-3, "{wide}");
    }
    /// A chip at a wide face's corner has a small share of it, and its light there is nearly the face's.
    #[test]
    fn a_chip_goes_with_what_it_is_on() {
        let at = [[0.0, 0.0, 0.0], [4.0, 0.0, 0.0], [0.0, 4.0, 0.0], [0.0, 0.0, 0.0], [0.0, 0.2, 0.0], [0.0, 0.0, 0.2]];
        let out = [[0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [0.0, 0.0, 1.0], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 0.0, 0.0]];
        let met = worn(&at, (&out, &[0.1, 0.1, 0.1, 0.9, 0.9, 0.9]), &[[0, 1, 2], [3, 4, 5]]);
        assert!(met[3].share < 0.01 && met[3].light < 0.11 && met[3].out[2] > 0.99, "{met:?}");
        assert!(met[0].share > 0.99 && met[4].share > 0.99, "{met:?}");
    }
    fn at_of(cell: &std::cell::RefCell<&mut Vec<[f32; 3]>>, k: u32) -> [f32; 3] {
        cell.borrow()[k as usize]
    }
}
