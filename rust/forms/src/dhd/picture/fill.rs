//! Outlines filled, as a canvas fills a path: how much of each pixel is inside (0 to 1), by the rule "nonzero" (inside: where the lines go round more
//! one way than the other). Each pixel row is cut into `ROWS` thin ones, read through their middles; along a thin row what is covered is exact.
use super::P;

/// Thin rows a pixel row is cut into.
const ROWS: usize = 16;

/// Where the lines cross each thin row of a picture `high` px tall, `thin` of them a pixel row: how far along, and which way they go (1 down, -1 up).
fn crossings(lines: &[Vec<P>], high: usize, thin: usize) -> Vec<Vec<(f64, i32)>> {
    let mut rows: Vec<Vec<(f64, i32)>> = vec![Vec::new(); high * thin];
    let fine = thin as f64;
    for line in lines {
        for (i, a) in line.iter().enumerate() {
            let b = line[(i + 1) % line.len()];
            let (top, foot, way) = if a[1] < b[1] { (a[1], b[1], 1) } else { (b[1], a[1], -1) };
            // (The thin rows whose middle is between its ends: the top one among them, not the foot's.)
            let first = (top * fine - 0.5).ceil().max(0.0);
            let last = ((foot * fine - 0.5).ceil()).min(rows.len() as f64);
            if !(first < last) {
                continue;
            }
            for (row, crossed) in rows.iter_mut().enumerate().take(last as usize).skip(first as usize) {
                let y = (row as f64 + 0.5) / fine;
                crossed.push((a[0] + ((b[0] - a[0]) * (y - a[1])) / (b[1] - a[1]), way));
            }
        }
    }
    rows
}
/// A thin row covered from `from` to `to`, added to its pixel row (`into`): each pixel by how much of it that is.
fn cover(into: &mut [f32], from: f64, to: f64) {
    let (from, to) = (from.max(0.0), to.min(into.len() as f64));
    if !(from < to) {
        return;
    }
    let (first, last, share) = (from.floor() as usize, (to.ceil() as usize).min(into.len()), 1.0 / ROWS as f64);
    for (x, v) in into.iter_mut().enumerate().take(last).skip(first) {
        let part = (to.min(x as f64 + 1.0) - from.max(x as f64)).max(0.0);
        *v += (part * share) as f32;
    }
}
/// How much of each pixel of a picture `wide` by `high` px the lines hold: its rows from the top. Places in px, a pixel's corner at whole numbers.
pub fn filled(lines: &[Vec<P>], wide: usize, high: usize) -> Vec<f32> {
    let mut all = vec![0f32; wide * high];
    for (row, crossed) in crossings(lines, high, ROWS).into_iter().enumerate() {
        let into = &mut all[(row / ROWS) * wide..(row / ROWS + 1) * wide];
        inside(crossed, |from, to| cover(into, from, to));
    }
    all.iter_mut().for_each(|v| *v = v.min(1.0));
    all
}
/// What of a thin row is inside the lines that cross it: each stretch, from where to where.
fn inside(mut crossed: Vec<(f64, i32)>, mut stretch: impl FnMut(f64, f64)) {
    crossed.sort_by(|a, b| a.0.total_cmp(&b.0));
    let (mut round, mut from) = (0, 0.0);
    for (x, way) in crossed {
        if round == 0 {
            from = x;
        }
        round += way;
        if round == 0 && x > from {
            stretch(from, x);
        }
    }
}
