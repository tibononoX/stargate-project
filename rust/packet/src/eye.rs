//! An eye: its ways, how the window sees by them.
use crate::Eye;

type V = [f32; 3];
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The eye of a view, by how its pieces were seen (a matrix's columns one after another).
pub fn of(see: &[f32; 16]) -> Eye {
    let row = |r: usize| [see[r], see[4 + r], see[8 + r]];
    let back = row(3).map(|v| -v);
    Eye { yaw: back[0].atan2(back[2]), pitch: back[1].clamp(-1.0, 1.0).asin(), roll: 0.0, at: [0.0; 3], wide: 1.0 / dot(row(0), row(0)).sqrt() }
}

/// Its right, its up and its back: turned round, tipped down, then rolled about its own way ahead (today's `eyeTurn`).
pub fn axes(e: &Eye) -> [V; 3] {
    let ((s, c), (sa, ca)) = (e.pitch.sin_cos(), e.yaw.sin_cos());
    let [right, up, back] = [[ca, 0.0, -sa], [-sa * s, c, -ca * s], [sa * c, s, ca * c]];
    if e.roll == 0.0 {
        return [right, up, back];
    }
    let (sr, cr) = e.roll.sin_cos();
    [[0, 1, 2].map(|k| right[k] * cr - up[k] * sr), [0, 1, 2].map(|k| up[k] * cr + right[k] * sr), back]
}

/// How what is round it is seen on a window `tall` times as high as it is wide (a matrix's columns): across, up, nothing, and how far ahead: the depth is told
/// by that alone (piece.wgsl `placed`).
pub fn see(e: &Eye, tall: f32) -> [f32; 16] {
    let [right, up, back] = axes(e);
    let (x, y) = (1.0 / e.wide, 1.0 / (e.wide * tall));
    let mut out = [0.0; 16];
    for k in 0..3 {
        (out[4 * k], out[4 * k + 1], out[4 * k + 3]) = (x * right[k], y * up[k], -back[k]);
    }
    out
}

/// The sky's way through each place of the window (glTrial.ts `way`: columns, its z the other way round), each padded to four.
pub fn way(e: &Eye, tall: f32) -> [f32; 12] {
    let [right, up, back] = axes(e);
    let mut out = [0.0; 12];
    for (c, (a, k)) in [(right, e.wide), (up, e.wide * tall), (back, -1.0)].into_iter().enumerate() {
        out[4 * c] = a[0] * k;
        out[4 * c + 1] = a[1] * k;
        out[4 * c + 2] = -a[2] * k;
    }
    out
}

/// Both with what is seen moved by so much of the window's half width and half height: a share of a pixel, for edges smoothed over several frames.
pub fn shifted(see: &mut [f32; 16], way: &mut [f32; 12], by: [f32; 2]) {
    for k in 0..4 {
        see[4 * k] += by[0] * see[4 * k + 3];
        see[4 * k + 1] += by[1] * see[4 * k + 3];
    }
    for k in 0..3 {
        way[8 + k] -= by[0] * way[k] + by[1] * way[4 + k];
    }
}

/// Carried on: so far to its right, up as the land has it, and ahead, m.
pub fn go(e: &mut Eye, right: f32, up: f32, ahead: f32) {
    let [r, _, b] = axes(e);
    for k in 0..3 {
        e.at[k] += r[k] * right - b[k] * ahead;
    }
    e.at[1] += up;
}

/// The nearest and the farthest land the air's picture holds for an eye `y` m over the chart's 0 (airTable.ts airReach), by their logarithms.
pub fn air_reach(y: f32, radius: f32) -> [f32; 2] {
    let high = -3000.0 + 800.0 * 19.0;
    let near = (y - high).max(300.0);
    let past = |h: f32| (h.max(0.0) * (2.0 * radius + h.max(0.0))).sqrt();
    [near.log2(), (past(y) + past(high)).max(2.0 * near).log2()]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// An eye turned not at all, level, its window twice as wide as high.
    const FIRST: [f32; 16] = [1.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, 0.0, -1.0, 0.0, 0.0, 0.0, 0.0];
    fn near(a: &[f32], b: &[f32]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5)
    }

    /// Rolled to its right, its right dips and its way ahead stays; its axes still square to each other.
    #[test]
    fn rolled_its_right_dips_and_it_looks_the_same_way() {
        let level = Eye { yaw: 0.7, pitch: 0.3, ..of(&FIRST) };
        let ([r, u, b], [_, _, back]) = (axes(&Eye { roll: 0.4, ..level }), axes(&level));
        assert!(near(&b, &back) && r[1] < -0.3, "{r:?}");
        assert!(dot(r, u).abs() < 1e-6 && dot(r, b).abs() < 1e-6 && (dot(r, r) - 1.0).abs() < 1e-6 && (dot(u, u) - 1.0).abs() < 1e-6);
        let cross = [r[1] * u[2] - r[2] * u[1], r[2] * u[0] - r[0] * u[2], r[0] * u[1] - r[1] * u[0]];
        assert!(near(&cross, &b), "its right, its up and its back in that order");
    }
    #[test]
    fn the_eye_it_was_taken_by_sees_the_same() {
        let eye = of(&FIRST);
        assert!(near(&[eye.yaw, eye.pitch, eye.wide], &[0.0, 0.0, 1.0]));
        assert!(near(&see(&eye, 0.5), &FIRST));
        let turned = Eye { yaw: 0.7, pitch: 0.3, ..eye };
        let see = see(&turned, 0.5);
        let again = of(&see);
        assert!(near(&[again.yaw, again.pitch, again.wide], &[0.7, 0.3, 1.0]));
        assert!(near(&super::see(&again, 0.5), &see));
    }

    #[test]
    fn a_shift_moves_the_land_and_the_sky_alike() {
        let eye = Eye { yaw: 0.7, pitch: 0.3, ..of(&FIRST) };
        let (mut see, mut ways) = (see(&eye, 0.5), way(&eye, 0.5));
        shifted(&mut see, &mut ways, [0.02, -0.01]);
        // The sky's way through a place of the window, taken as a point far off, is seen at that place.
        let at = [0.3f32, -0.4];
        let p: Vec<f32> = (0..3).map(|k| (ways[k] * at[0] + ways[4 + k] * at[1] + ways[8 + k]) * if k == 2 { -1.0 } else { 1.0 }).collect();
        let out: Vec<f32> = (0..4).map(|r| see[r] * p[0] + see[4 + r] * p[1] + see[8 + r] * p[2]).collect();
        assert!(near(&[out[0] / out[3], out[1] / out[3]], &at), "{out:?}");
    }

    #[test]
    fn what_is_ahead_is_in_the_middle() {
        let mut eye = Eye { yaw: 0.7, pitch: 0.3, ..of(&FIRST) };
        let see = see(&eye, 0.5);
        go(&mut eye, 0.0, 0.0, 2.0);
        let p = eye.at;
        let out: Vec<f32> = (0..4).map(|r| see[r] * p[0] + see[4 + r] * p[1] + see[8 + r] * p[2] + see[12 + r]).collect();
        assert!(near(&[out[0], out[1], out[3]], &[0.0, 0.0, 2.0]));
        // (The sky's way through the window's middle is the same one, its z turned.)
        let ways = way(&eye, 0.5);
        assert!(near(&[ways[8] * 2.0, ways[9] * 2.0, -ways[10] * 2.0], &p));
    }
}
