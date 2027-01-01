//! Every sheet laid beside the others on one picture, all to one measure, the cloth's way up kept.
use crate::v::Q;

/// How many dots a side the picture has, and how many are left round a sheet.
pub const SIDE: usize = 2048;
pub const ROOM: usize = 4;

/// Where each sheet's lower left corner is, in dots, for sheets of such sizes (m), and how many dots a metre: as many as go in.
pub fn laid(sizes: &[Q]) -> (Vec<Q>, f32) {
    let mut order: Vec<usize> = (0..sizes.len()).collect();
    order.sort_by(|a, b| sizes[*b][1].total_cmp(&sizes[*a][1]));
    let mut each = 1400.0;
    loop {
        if let Some(at) = tried(sizes, &order, each) {
            return (at, each);
        }
        each *= 0.99;
    }
}
/// Put one by one, the highest first, each where the ground is lowest (a skyline).
fn tried(sizes: &[Q], order: &[usize], each: f32) -> Option<Vec<Q>> {
    let mut sky = vec![0usize; SIDE];
    let mut at = vec![[0.0; 2]; sizes.len()];
    for i in order {
        let dots = |v: f32| (v * each).ceil() as usize + 2 * ROOM;
        let (w, h) = (dots(sizes[*i][0]), dots(sizes[*i][1]));
        if w > SIDE {
            return None;
        }
        let (mut best, mut x) = ((usize::MAX, 0), 0);
        while x + w <= SIDE {
            let y = sky[x..x + w].iter().copied().max().unwrap_or(0);
            if y < best.0 {
                best = (y, x);
            }
            x += 4;
        }
        let (y, x) = best;
        if y == usize::MAX || y + h > SIDE {
            return None;
        }
        sky[x..x + w].iter_mut().for_each(|s| *s = y + h);
        at[*i] = [(x + ROOM) as f32, (y + ROOM) as f32];
    }
    Some(at)
}

#[cfg(test)]
mod tests {
    use super::*;
    /// No sheet lies on another, and all are on the picture.
    #[test]
    fn sheets_lie_apart() {
        let sizes: Vec<Q> = (0..60).map(|i| [0.03 + 0.007 * (i * 37 % 61) as f32, 0.02 + 0.012 * (i * 53 % 67) as f32]).collect();
        let (at, each) = laid(&sizes);
        let boxed = |i: usize| (at[i], [at[i][0] + sizes[i][0] * each, at[i][1] + sizes[i][1] * each]);
        for i in 0..sizes.len() {
            let (a, b) = boxed(i);
            assert!(a[0] >= 0.0 && b[0] <= SIDE as f32 && b[1] <= SIDE as f32);
            for j in 0..i {
                let (c, d) = boxed(j);
                assert!(b[0] < c[0] || d[0] < a[0] || b[1] < c[1] || d[1] < a[1], "{i} on {j}");
            }
        }
    }
}
