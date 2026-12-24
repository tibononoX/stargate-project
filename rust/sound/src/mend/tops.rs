//! The tops of a recording that were cut flat, worked out again from the sound just before and after each (Janssen, Veldhuis and Vries, 1986): what follows from
//! its own pitches there, by the 32 samples round it, and never under where it was cut.

/// Where one side of it was cut, if it was: the height most of its top lies at, over what lies just under it.
fn pile(x: &[f32], side: f32) -> Option<f32> {
    const BINS: usize = 400;
    let most = x.iter().map(|v| v * side).fold(0.0f32, f32::max);
    if most < 0.05 {
        return None;
    }
    let mut under = [0u32; BINS + 1];
    for v in x.iter().map(|v| v * side).filter(|v| *v > 0.3 * most) {
        under[((v / most * BINS as f32) as usize).min(BINS - 1) + 1] += 1;
    }
    for k in 0..BINS {
        under[k + 1] += under[k];
    }
    let over = |share: f32| f64::from(under[BINS] - under[((share * BINS as f32) as usize).min(BINS)]);
    // (Its top, but for one in a thousand.)
    let top = (0..BINS).rev().find(|k| over(*k as f32 / BINS as f32) > 0.001 * x.len() as f64)? as f32 / BINS as f32;
    let at = |c: f32| (over(0.93 * c) - over(1.07 * c)) / (over(0.79 * c) - over(0.93 * c)).max(12.0);
    (0..=30).map(|k| top * (1.0 - 0.01 * k as f32)).max_by(|a, b| at(*a).total_cmp(&at(*b))).map(|c| c * most)
}
/// The tops of one side over 0.9 of where it was cut, each from a sample to another, with the curve its own way up and down points to between, bent over softly as
/// it nears three times the cut.
fn over_the_cut(x: &[f32], side: f32, cut: f32, mut each: impl FnMut(usize, usize, &dyn Fn(usize) -> f32)) {
    let (n, from) = (x.len(), 0.9 * cut);
    let mut i = 4;
    while i + 5 < n {
        if x[i] * side < from {
            i += 1;
            continue;
        }
        let mut e = i;
        while e + 5 < n && (x[e] * side >= from || x[e + 1] * side >= from) {
            e += 1;
        }
        if e - i >= 4 && e + 3 < n {
            // (How steep just before it, and just after: by three samples.)
            let (a, b) = (x[i - 1] * side, x[e] * side);
            let [up, down] = [(a - x[i - 4] * side) / 3.0, (b - x[e + 3] * side) / 3.0].map(|s| s.max(0.0));
            let l = (e - i + 1) as f32;
            each(i, e, &|k| {
                let t = (k - i + 1) as f32 / l;
                let (t2, t3) = (t * t, t * t * t);
                let curve = (2.0 * t3 - 3.0 * t2 + 1.0) * a + (t3 - 2.0 * t2 + t) * l * up + (3.0 * t2 - 2.0 * t3) * b + (t2 - t3) * l * down;
                let over = (curve - cut).max(0.0) / cut;
                if curve > cut { cut * (1.0 + over / (1.0 + 0.5 * over)) } else { curve }
            });
        }
        i = e + 1;
    }
}
/// How flat the tops of a recording are, its flatter side: 0 as round as its ways up and down to them make them, 1 cut straight across.
pub fn flat(x: &[f32]) -> f32 {
    [1.0, -1.0].into_iter().filter_map(|side| Some(side_flat(x, side, pile(x, side)?))).fold(0.0, f32::max)
}
fn side_flat(x: &[f32], side: f32, cut: f32) -> f32 {
    let (mut own, mut due, mut many) = (0.0f32, 0.0f32, 0u32);
    over_the_cut(x, side, cut, &mut |i: usize, e: usize, curve: &dyn Fn(usize) -> f32| {
        own += (i..e).map(|k| x[k] * side - 0.9 * cut).sum::<f32>();
        due += (i..e).map(|k| curve(k) - 0.9 * cut).sum::<f32>();
        many += 1;
    });
    if many < 12 || due <= 0.0 { 0.0 } else { (1.0 - own / due).max(0.0) }
}
/// A side as flat as this was cut.
const CUT: f32 = 0.12;
/// How many samples a sample follows from; how long a stretch its pitches are taken over, and how much of its middle is worked out at a time.
const ORDER: usize = 32;
const LONG: usize = 1024;
const STEP: usize = 512;
/// What is worked out goes no higher than so many times the cut.
const MOST: f32 = 2.0;

/// Its tops worked out again where they were cut. How flat they were, how much of it was worked out.
pub fn tops(x: &mut [f32]) -> [f32; 2] {
    let mut cuts = [f32::INFINITY; 2];
    let mut was = 0.0f32;
    for (s, side) in [1.0f32, -1.0].into_iter().enumerate() {
        let Some(cut) = pile(x, side) else { continue };
        let of = side_flat(x, side, cut);
        was = was.max(of);
        if of >= CUT {
            cuts[s] = cut;
        }
    }
    let lost: Vec<bool> = x.iter().map(|v| *v >= 0.92 * cuts[0] || -*v >= 0.92 * cuts[1]).collect();
    let many = lost.iter().filter(|l| **l).count();
    if many == 0 || x.len() < 2 * LONG {
        return [was, 0.0];
    }
    let was_there = x.to_vec();
    // (First by the curve its ways up and down point to; then twice over, its pitches known better the second time.)
    for (s, side) in [1.0f32, -1.0].into_iter().enumerate().filter(|(s, _)| cuts[*s].is_finite()) {
        let mut first: Vec<(usize, f32)> = Vec::new();
        over_the_cut(x, side, cuts[s], &mut |i: usize, e: usize, curve: &dyn Fn(usize) -> f32| first.extend((i..e).map(|k| (k, curve(k)))));
        first.into_iter().for_each(|(k, to)| x[k] = side * to.max(x[k] * side));
    }
    for _ in 0..2 {
        for from in (0..x.len() - LONG).step_by(STEP) {
            let mid = from + (LONG - STEP) / 2..from + (LONG + STEP) / 2;
            let at: Vec<usize> = mid.filter(|k| lost[*k]).collect();
            if at.len() < 3 {
                continue;
            }
            let Some(follows) = pitches(&x[from..from + LONG]) else { continue };
            for (k, to) in at.iter().zip(worked_out(x, &at, &lost, &follows)) {
                // (Never under what is there, but for what an mp3 adds.)
                let (side, cut) = if was_there[*k] >= 0.0 { (1.0, cuts[0]) } else { (-1.0, cuts[1]) };
                let least = 0.98 * was_there[*k] * side;
                x[*k] = side * (to as f32 * side).clamp(least, (MOST * cut).max(least));
            }
        }
    }
    [was, many as f32 / x.len() as f32]
}
/// How each sample of a stretch follows from those before it (Levinson and Durbin), as what is left of it is alike with itself so many samples on.
fn pitches(x: &[f32]) -> Option<[f64; ORDER + 1]> {
    let n = x.len();
    let w: Vec<f64> = x.iter().enumerate().map(|(k, v)| f64::from(*v) * (0.5 - 0.5 * (std::f64::consts::TAU * (k as f64 + 0.5) / n as f64).cos())).collect();
    let mut r: [f64; ORDER + 1] = std::array::from_fn(|l| w[l..].iter().zip(&w).map(|(a, b)| a * b).sum());
    r[0] = r[0] * (1.0 + 1e-6) + 1e-9;
    let (mut a, mut e) = ([0.0f64; ORDER + 1], r[0]);
    a[0] = 1.0;
    for i in 1..=ORDER {
        let k = -(0..i).map(|j| a[j] * r[i - j]).sum::<f64>() / e;
        let was = a;
        for j in 1..=i {
            a[j] = was[j] + k * was[i - j];
        }
        e *= 1.0 - k * k;
        if !(e > 0.0 && e.is_finite()) {
            return None;
        }
    }
    Some(std::array::from_fn(|l| (0..=ORDER - l).map(|k| a[k] * a[k + l]).sum()))
}
/// The samples at `at` that leave the least unforeseen, those round them being what they are: a square of sums, each with the 32 next to it alone (Cholesky).
fn worked_out(x: &[f32], at: &[usize], lost: &[bool], alike: &[f64; ORDER + 1]) -> Vec<f64> {
    let inside = |k: usize| lost[k] && k >= at[0] && k <= at[at.len() - 1];
    let mut y: Vec<f64> = at
        .iter()
        .map(|&t| {
            let round = t.saturating_sub(ORDER)..(t + ORDER + 1).min(x.len());
            -round.filter(|k| !inside(*k)).map(|k| alike[k.abs_diff(t)] * f64::from(x[k])).sum::<f64>()
        })
        .collect();
    // (Row by row; l[i][d] is what stands d to the left of its middle.)
    let mut l = vec![[0.0f64; ORDER + 1]; at.len()];
    for i in 0..at.len() {
        for j in i.saturating_sub(ORDER)..=i {
            let far = at[i] - at[j];
            let mut s = if far <= ORDER { alike[far] } else { 0.0 };
            for k in i.saturating_sub(ORDER)..j {
                if j - k <= ORDER {
                    s -= l[i][i - k] * l[j][j - k];
                }
            }
            l[i][i - j] = if i == j { s.max(1e-9).sqrt() } else { s / l[j][0] };
        }
    }
    for i in 0..y.len() {
        let s: f64 = (i.saturating_sub(ORDER)..i).map(|k| l[i][i - k] * y[k]).sum();
        y[i] = (y[i] - s) / l[i][0];
    }
    for i in (0..y.len()).rev() {
        let s: f64 = (i + 1..(i + ORDER + 1).min(y.len())).map(|k| l[k][k - i] * y[k]).sum();
        y[i] = (y[i] - s) / l[i][0];
    }
    y
}
