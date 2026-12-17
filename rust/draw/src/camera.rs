//! The eye moved over the land of a view that was written out: turned any way, and carried off from where the view was taken. The pieces lie from the eye
//! (terrainGlsl.ts `a_from`), so that it is they that are moved; what their places on the planet are read from (`v_q`) stays, and so does every number of the
//! world. What stays as it was too, as nothing here makes it: which pieces there are and how fine each is, the land's shadow, the sky's own picture.

/// Where the eye is: how it is turned (glTrial.ts axesOf: radians, `pitch` down), how far it was carried from where the view was taken (its right, up, back as
/// its chart has them, m), how wide it sees (the tangent of half its width).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub yaw: f32,
    pub pitch: f32,
    pub at: [f32; 3],
    pub wide: f32,
}

type V = [f32; 3];
fn dot(a: V, b: V) -> f32 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

impl Camera {
    /// The eye of a view, by how its pieces were seen (a matrix's columns one after another).
    pub fn of(see: &[f32; 16]) -> Camera {
        let row = |r: usize| [see[r], see[4 + r], see[8 + r]];
        let back = row(3).map(|v| -v);
        Camera { yaw: back[0].atan2(back[2]), pitch: back[1].clamp(-1.0, 1.0).asin(), at: [0.0; 3], wide: 1.0 / dot(row(0), row(0)).sqrt() }
    }

    /// Its right, its up and its back.
    pub fn axes(&self) -> [V; 3] {
        let ((s, c), (sa, ca)) = (self.pitch.sin_cos(), self.yaw.sin_cos());
        [[ca, 0.0, -sa], [-sa * s, c, -ca * s], [sa * c, s, ca * c]]
    }

    /// The pieces seen from it on a window `tall` times as high as it is wide, in the part of the depth that `was` was seen in.
    pub fn see(&self, was: &[f32; 16], tall: f32) -> [f32; 16] {
        let old = [-was[3], -was[7], -was[11]];
        let (a, b) = (dot([was[2], was[6], was[10]], old), was[14]);
        let [right, up, back] = self.axes();
        let (x, y) = (1.0 / self.wide, 1.0 / (self.wide * tall));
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
    pub fn way(&self, tall: f32) -> [f32; 12] {
        let [right, up, back] = self.axes();
        let mut out = [0.0; 12];
        for (c, (a, k)) in [(right, self.wide), (up, self.wide * tall), (back, -1.0)].into_iter().enumerate() {
            out[4 * c] = a[0] * k;
            out[4 * c + 1] = a[1] * k;
            out[4 * c + 2] = -a[2] * k;
        }
        out
    }

    /// Carried on: so far to its right, up as the land has it, and ahead, m.
    pub fn go(&mut self, right: f32, up: f32, ahead: f32) {
        let [r, _, b] = self.axes();
        for k in 0..3 {
            self.at[k] += r[k] * right - b[k] * ahead;
        }
        self.at[1] += up;
    }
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
        let eye = Camera::of(&FIRST);
        assert!(near(&[eye.yaw, eye.pitch, eye.wide], &[0.0, 0.0, 1.0]));
        assert!(near(&eye.see(&FIRST, 0.5), &FIRST));
        let turned = Camera { yaw: 0.7, pitch: 0.3, ..eye };
        let see = turned.see(&FIRST, 0.5);
        let again = Camera::of(&see);
        assert!(near(&[again.yaw, again.pitch, again.wide], &[0.7, 0.3, 1.0]));
        assert!(near(&again.see(&see, 0.5), &see));
    }

    #[test]
    fn what_is_ahead_is_in_the_middle() {
        let mut eye = Camera { yaw: 0.7, pitch: 0.3, ..Camera::of(&FIRST) };
        let see = eye.see(&FIRST, 0.5);
        eye.go(0.0, 0.0, 2.0);
        let p = eye.at;
        let out: Vec<f32> = (0..4).map(|r| see[r] * p[0] + see[4 + r] * p[1] + see[8 + r] * p[2] + see[12 + r]).collect();
        assert!(near(&[out[0], out[1], out[3]], &[0.0, 0.0, 2.0]));
        // (The sky's way through the window's middle is the same one, its z turned.)
        let way = eye.way(0.5);
        assert!(near(&[way[8] * 2.0, way[9] * 2.0, -way[10] * 2.0], &p));
    }
}
