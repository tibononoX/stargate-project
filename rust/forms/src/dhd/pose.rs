//! How the DHD is held before an eye (today's `dhd/pose.ts`): where its middle is on the screen, how big, how near, how it is turned. The panel's and
//! the one standing by the gate are two poses of the same DHD. Places in the head's frame (`layout`), px on the screen.
use serde::Serialize;

use super::{Quat, V3, facing, least, most, turn, undo};

/// A box on the screen, px.
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Rect {
    pub x: f64,
    pub y: f64,
    pub w: f64,
    pub h: f64,
}

/// `at`: its middle on the screen, px; `focal`: px a metre at one metre off; `far`: how far its middle is, m; `skew`: how far aside of where the eye
/// looks that is (right, up; a metre a metre off); `turned`: from its own frame to the eye's (right, up, towards the eye).
#[derive(Clone, Copy, Debug, PartialEq, Serialize)]
pub struct Pose {
    pub at: [f64; 2],
    pub focal: f64,
    pub far: f64,
    pub skew: [f64; 2],
    pub turned: Quat,
}

/// The pose of a DHD seen from `eye` (a place in its frame), the eye's ways `right`, `up` and `ahead` in it, looking at (cx, cy) px.
pub fn pose_from(eye: V3, right: V3, up: V3, ahead: V3, cx: f64, cy: f64, focal: f64) -> Pose {
    let along = |v: V3| -(v[0] * eye[0] + v[1] * eye[1] + v[2] * eye[2]);
    let far = along(ahead);
    let skew = [along(right) / far, along(up) / far];
    Pose { at: [cx + focal * skew[0], cy - focal * skew[1]], focal, far, skew, turned: facing([right[0], up[0], -ahead[0]], [right[1], up[1], -ahead[1]], [right[2], up[2], -ahead[2]]) }
}

/// Where a place of it is on the screen, px.
pub fn posed(p: &Pose, at: V3) -> [f64; 2] {
    let [x, y, back] = turn(p.turned, at);
    let k = p.focal / (p.far - back);
    [p.at[0] + k * (x + p.skew[0] * back), p.at[1] - k * (y + p.skew[1] * back)]
}

/// The eye's place in its frame.
pub fn eye_of_pose(p: &Pose) -> V3 {
    turn(undo(p.turned), [-p.skew[0] * p.far, -p.skew[1] * p.far, p.far])
}

/// The same as a matrix (by columns) into the clip space of a layer laid at `in_box`, px; nearest 0.3 m.
pub fn pose_matrix(p: &Pose, in_box: Rect) -> [f32; 16] {
    let (near, end) = (0.3, p.far + 4.0);
    let (kx, ky) = ((2.0 * p.focal) / in_box.w, (2.0 * p.focal) / in_box.h);
    let mx = (2.0 * (p.at[0] - in_box.x)) / in_box.w - 1.0;
    let my = 1.0 - (2.0 * (p.at[1] - in_box.y)) / in_box.h;
    let kz = (end + near) / (end - near);
    let mut all = [0f32; 16];
    for (k, axis) in [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]].into_iter().enumerate() {
        let [x, y, back] = turn(p.turned, axis);
        let column = [kx * (x + p.skew[0] * back) - mx * back, ky * (y + p.skew[1] * back) - my * back, -kz * back, -back];
        for (j, v) in column.into_iter().enumerate() {
            all[4 * k + j] = v as f32;
        }
    }
    for (j, v) in [mx * p.far, my * p.far, kz * p.far - (2.0 * end * near) / (end - near), p.far].into_iter().enumerate() {
        all[12 + j] = v as f32;
    }
    all
}

/// The smallest box round places of it, px, whole pixels, within a view so wide and high (today's leaves out a `room` of 2).
pub fn box_of(p: &Pose, places: &[V3], view: [f64; 2], room: f64) -> Rect {
    let (mut x0, mut y0, mut x1, mut y1) = (f64::INFINITY, f64::INFINITY, f64::NEG_INFINITY, f64::NEG_INFINITY);
    for at in places {
        let [x, y] = posed(p, *at);
        x0 = least(x0, x);
        x1 = most(x1, x);
        y0 = least(y0, y);
        y1 = most(y1, y);
    }
    within(Rect { x: x0 - room, y: y0 - room, w: x1 - x0 + 2.0 * room, h: y1 - y0 + 2.0 * room }, view)
}

/// A box's part in the view (its width, its height), on whole pixels (a pixel at least).
pub fn within(b: Rect, [width, height]: [f64; 2]) -> Rect {
    let x = least(width - 1.0, most(0.0, b.x)).floor();
    let y = least(height - 1.0, most(0.0, b.y)).floor();
    Rect { x, y, w: most(1.0, least(width, b.x + b.w).ceil() - x), h: most(1.0, least(height, b.y + b.h).ceil() - y) }
}

/// A box round two.
pub fn round(a: Rect, b: Rect) -> Rect {
    let x = least(a.x, b.x);
    let y = least(a.y, b.y);
    Rect { x, y, w: most(a.x + a.w, b.x + b.w) - x, h: most(a.y + a.h, b.y + b.h) - y }
}
