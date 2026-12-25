//! How the eye sees a frame, for all that is laid on the jumper's glass (rust/docs/systems/the-jumpers-hud.md): where a way or a place falls on the window, where the pane is before it.
use world::moment::At;

/// How the eye sees a frame: where it is on the chart, its axes there (right, up, back), its pixels a radian, the window (px).
#[derive(Clone, Copy, Debug)]
pub struct Lens {
    pub eye: [f64; 3],
    pub axes: [[f64; 3]; 3],
    pub focal: f64,
    pub size: [f64; 2],
}
impl Lens {
    /// The eye there, turned as it is told.
    pub fn of(eye: [f64; 3], at: &At, focal: f64, size: [f64; 2]) -> Lens {
        Lens { eye, axes: crate::dhd_hand::view_axes(at), focal, size }
    }
    /// A way (on the chart) in the eye's frame: right, up, ahead.
    pub fn turned(&self, d: [f64; 3]) -> [f64; 3] {
        let [r, u, b] = self.axes;
        [dot(r, d), dot(u, d), -dot(b, d)]
    }
    /// Where a place of the eye's frame falls on the window, px from its top left; none, behind it.
    pub fn on_window(&self, e: [f64; 3]) -> Option<[f64; 2]> {
        (e[2] > 1e-6).then(|| [0.5 * self.size[0] + self.focal * e[0] / e[2], 0.5 * self.size[1] - self.focal * e[1] / e[2]])
    }
    /// Where a way at infinity (on the chart) falls: as the view's turn alone puts it, whatever the eye's place.
    pub fn way(&self, d: [f64; 3]) -> Option<[f64; 2]> {
        self.on_window(self.turned(d))
    }
}
impl crate::flown::Flown {
    /// The frame's own eye, on a window of that size (px).
    pub(crate) fn lens(&self, size: [u32; 2]) -> Lens {
        let [x, z] = self.over.under.chart.flat(self.at.up, self.over.radius());
        Lens::of([x, self.at.y, z], &self.at, f64::from(size[0]) / (2.0 * f64::from(self.wide())), size.map(f64::from))
    }
}
/// The pane's plane in the eye's frame (m): where the glass's reckoning begins, its ways across and up it.
#[derive(Clone, Copy, Debug)]
pub struct Pane {
    pub origin: [f64; 3],
    pub across: [f64; 3],
    pub up: [f64; 3],
}
impl Pane {
    /// A place of the glass's reckoning (across, up; m) in the eye's frame.
    pub fn at(&self, [x, v]: [f64; 2]) -> [f64; 3] {
        [0, 1, 2].map(|k| self.origin[k] + x * self.across[k] + v * self.up[k])
    }
}

fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A way at infinity falls where the frame's own matrix (`packet::eye::see`) puts it, however the eye is turned: what marks the world stays on it.
    #[test]
    fn a_way_at_infinity_falls_where_the_frame_puts_it() {
        let (w, h, wide) = (1584.0f64, 861.0f64, 1.02f32);
        for (yaw, pitch, roll) in [(0.0, 0.0, 0.0), (2.5, -0.3, 0.2), (-1.0, 0.6, -0.4)] {
            let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw, pitch, roll };
            let lens = Lens::of([120.0, 30.0, -4000.0], &at, w / (2.0 * f64::from(wide)), [w, h]);
            let see = packet::eye::see(&packet::Eye { yaw: yaw as f32, pitch: pitch as f32, roll: roll as f32, at: [0.0; 3], wide }, (h / w) as f32);
            for d in [[0.2, -0.1, -1.0], [-0.5, 0.3, -0.8], [0.9, 0.05, -0.4], [0.0, 0.0, 1.0]] {
                let c = [0, 1, 3].map(|r| (0..3).map(|k| f64::from(see[4 * k + r]) * d[k]).sum::<f64>());
                match lens.way(d) {
                    Some(p) => {
                        let q = [0.5 * w * (1.0 + c[0] / c[2]), 0.5 * h * (1.0 - c[1] / c[2])];
                        assert!((p[0] - q[0]).abs() < 0.05 && (p[1] - q[1]).abs() < 0.05, "{d:?} turned {yaw} {pitch} {roll}: {p:?}, the frame's {q:?}");
                    }
                    None => assert!(c[2] <= 1e-6, "{d:?} is ahead"),
                }
            }
        }
    }
}
