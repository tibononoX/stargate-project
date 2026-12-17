use packet::Eye;

type V = [f32; 3];
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The eye of a view, by how its pieces were seen (a matrix's columns one after another).
pub fn of(see: &[f32; 16]) -> Eye {
    let row = |r: usize| [see[r], see[4 + r], see[8 + r]];
    let back = row(3).map(|v| -v);
    Eye { yaw: back[0].atan2(back[2]), pitch: back[1].clamp(-1.0, 1.0).asin(), at: [0.0; 3], wide: 1.0 / dot(row(0), row(0)).sqrt() }
}

/// Its right, its up and its back.
pub fn axes(e: &Eye) -> [V; 3] {
    let ((s, c), (sa, ca)) = (e.pitch.sin_cos(), e.yaw.sin_cos());
    [[ca, 0.0, -sa], [-sa * s, c, -ca * s], [sa * c, s, ca * c]]
}

/// The pieces seen from it on a window `tall` times as high as it is wide, in the part of the depth that `was` was seen in.
pub fn see(e: &Eye, was: &[f32; 16], tall: f32) -> [f32; 16] {
    let old = [-was[3], -was[7], -was[11]];
    let (a, b) = (dot([was[2], was[6], was[10]], old), was[14]);
    let [right, up, back] = axes(e);
    let (x, y) = (1.0 / e.wide, 1.0 / (e.wide * tall));
    let mut out = [0.0; 16];
    for k in 0..3 {
        out[4 * k] = x * right[k];
        out[4 * k + 1] = y * up[k];
        out[4 * k + 2] = a * back[k];
        out[4 * k + 3] = -back[k];
    }
    out[14] = b;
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

    const FIRST: [f32; 16] = {
        // (An eye turned not at all, level, its window twice as wide as high, its depth from 1 to 3.)
        let (a, b) = (-(3.0 + 1.0) / (3.0 - 1.0), (-2.0 * 3.0 * 1.0) / (3.0 - 1.0));
        [1.0, 0.0, 0.0, 0.0, 0.0, 2.0, 0.0, 0.0, 0.0, 0.0, a, -1.0, 0.0, 0.0, b, 0.0]
    };
    fn near(a: &[f32], b: &[f32]) -> bool {
        a.iter().zip(b).all(|(a, b)| (a - b).abs() < 1e-5)
    }

    #[test]
    fn the_eye_it_was_taken_by_sees_the_same() {
        let eye = of(&FIRST);
        assert!(near(&[eye.yaw, eye.pitch, eye.wide], &[0.0, 0.0, 1.0]));
        assert!(near(&see(&eye, &FIRST, 0.5), &FIRST));
        let turned = Eye { yaw: 0.7, pitch: 0.3, ..eye };
        let see = see(&turned, &FIRST, 0.5);
        let again = of(&see);
        assert!(near(&[again.yaw, again.pitch, again.wide], &[0.7, 0.3, 1.0]));
        assert!(near(&super::see(&again, &see, 0.5), &see));
    }

    #[test]
    fn what_is_ahead_is_in_the_middle() {
        let mut eye = Eye { yaw: 0.7, pitch: 0.3, ..of(&FIRST) };
        let see = see(&eye, &FIRST, 0.5);
        go(&mut eye, 0.0, 0.0, 2.0);
        let p = eye.at;
        let out: Vec<f32> = (0..4).map(|r| see[r] * p[0] + see[4 + r] * p[1] + see[8 + r] * p[2] + see[12 + r]).collect();
        assert!(near(&[out[0], out[1], out[3]], &[0.0, 0.0, 2.0]));
        // (The sky's way through the window's middle is the same one, its z turned.)
        let ways = way(&eye, 0.5);
        assert!(near(&[ways[8] * 2.0, ways[9] * 2.0, -ways[10] * 2.0], &p));
    }
}
