//! How the eye sees a frame, for all that is laid on the jumper's glass (rust/docs/systems/the-jumpers-hud.md): where a way or a place falls on the window, where the pane is before it.
use world::moment::At;

/// How the eye sees a frame: where it is on the chart, its axes there (right, up, back), its pixels a radian, the window (px).
#[derive(Clone, Copy, Debug)]
pub struct Lens {
    pub eye: [f64; 3],
    pub axes: [[f64; 3]; 3],
    pub focal: f64,
    pub size: [f64; 2],
    /// The glass what it lays stands still on; none: it lays on the window itself.
    pub still: Option<Still>,
}
/// A HUD that is a thing of the ship (the owner, 2026-12-28: "make the jumper HUD fixed to the jumper as well, right now when panning view, elements tends to move/morph depending
/// on how you look"): all of it is laid as the eye at rest in the seat has it, on that eye's own window, once and for all; the card then draws that picture where the glass is seen from
/// where the eye truly is (`hud_corners.wgsl`). What is out there is laid where its way from the true eye goes through the glass, as the eye at rest sees that place of it. So a
/// place on "the window", px, is the eye at rest's wherever a HUD is laid; only the cursor and what is in view are of the true one.
#[derive(Clone, Copy, Debug)]
pub struct Still {
    /// From the true eye's ways to those of the eye at rest, what is on the glass; and back: columns.
    to: M,
    pub back: M,
    /// The same turned alone.
    turn: M,
    /// Square to the glass, before the true eye.
    before: [f64; 3],
    /// The true eye's own focal length, px.
    pub focal: f64,
    /// The glass's box on the window of the eye at rest, px.
    sees: [f64; 4],
}
type M = [[f64; 3]; 3];
fn by(m: &M, v: [f64; 3]) -> [f64; 3] {
    [0, 1, 2].map(|r| (0..3).map(|c| m[c][r] * v[c]).sum())
}
/// The inverse of three columns, by columns.
pub(crate) fn inverse([a, b, c]: M) -> M {
    let [bc, ca, ab] = [cross(b, c), cross(c, a), cross(a, b)];
    let det = dot(a, bc);
    let det = if det.abs() < 1e-12 { 1e-12 } else { det };
    [0, 1, 2].map(|k| [bc[k] / det, ca[k] / det, ab[k] / det])
}
fn cross(u: [f64; 3], v: [f64; 3]) -> [f64; 3] {
    [u[1] * v[2] - u[2] * v[1], u[2] * v[0] - u[0] * v[2], u[0] * v[1] - u[1] * v[0]]
}
impl Lens {
    /// The eye there, turned as it is told.
    pub fn of(eye: [f64; 3], at: &At, focal: f64, size: [f64; 2]) -> Lens {
        Lens { eye, axes: crate::dhd_hand::view_axes(at), focal, size, still: None }
    }
    /// A way (on the chart) in the eye's frame: right, up, ahead.
    pub fn turned(&self, d: [f64; 3]) -> [f64; 3] {
        let [r, u, b] = self.axes;
        [dot(r, d), dot(u, d), -dot(b, d)]
    }
    /// Where a place in the eye's ways is on the window, px; none, behind the eye, or not before the glass it lays on.
    pub fn on_window(&self, e: [f64; 3]) -> Option<[f64; 2]> {
        if self.still.is_some_and(|s| dot(s.before, e) <= 0.0) {
            return None;
        }
        let e = self.laid(e);
        (e[2] > 1e-6).then(|| [0.5 * self.size[0] + self.focal * e[0] / e[2], 0.5 * self.size[1] - self.focal * e[1] / e[2]])
    }
    /// It as what is on the glass at rest: `glass` as the true eye has it and as the eye at rest does, that one's ways to a turn's (`turn`: the true eye's three as it has them), its focal
    /// length, px, and the glass's outline. None, the eye by the glass or past it.
    pub fn stilled(self, [now, was]: [Pane; 2], turn: M, focal: f64, outline: &[[f32; 2]]) -> Option<Lens> {
        let columns = |p: &Pane| [p.origin, p.across, p.up];
        let n = cross(now.across, now.up);
        let far = dot(n, now.origin) / dot(n, n).sqrt();
        if far.abs() < 0.05 {
            return None;
        }
        let (now, was) = (inverse(columns(&now)), columns(&was));
        let to: M = now.map(|c| by(&was, c));
        let mut still = Still { to, back: inverse(to), turn, before: n.map(|v| v * far.signum()), focal: self.focal, sees: [f64::MAX, f64::MAX, f64::MIN, f64::MIN] };
        let l = Lens { focal, ..self };
        for q in outline {
            let e: [f64; 3] = [0, 1, 2].map(|k| was[0][k] + f64::from(q[0]) * was[1][k] + f64::from(q[1]) * was[2][k]);
            // (Beside the eye at rest or behind it: as far as anything is laid.)
            let w = l.on_window(e).filter(|_| e[2] > 0.05).unwrap_or([if e[0] < 0.0 { f64::MIN } else { f64::MAX }, 0.5 * self.size[1]]);
            for k in 0..2 {
                let v = w[k].clamp(-self.size[k], 2.0 * self.size[k]);
                (still.sees[k], still.sees[k + 2]) = (still.sees[k].min(v), still.sees[k + 2].max(v));
            }
        }
        Some(Lens { still: Some(still), ..l })
    }
    /// A place in the eye's ways as it is laid from: the eye at rest's.
    pub fn laid(&self, e: [f64; 3]) -> [f64; 3] {
        self.still.map_or(e, |s| by(&s.to, e))
    }
    /// A way as the ship is turned: against the eye at rest's own.
    pub fn at_rest(&self, e: [f64; 3]) -> [f64; 3] {
        self.still.map_or(e, |s| by(&s.turn, e))
    }
    /// What is square to a plane through the eye, as it is laid from.
    pub fn laid_plane(&self, n: [f64; 3]) -> [f64; 3] {
        self.still.map_or(n, |s| s.back.map(|c| dot(c, n)))
    }
    /// The way from the eye through a place of the window, px.
    pub fn at(&self, w: [f64; 2]) -> [f64; 3] {
        let e = [(w[0] - 0.5 * self.size[0]) / self.focal, (0.5 * self.size[1] - w[1]) / self.focal, 1.0];
        self.still.map_or(e, |s| by(&s.back, e))
    }
    /// Where a place of it is on the window as it is truly seen, px; and back.
    pub fn to_window(&self, w: [f64; 2]) -> Option<[f64; 2]> {
        let Some(s) = self.still else { return Some(w) };
        let e = self.at(w);
        (e[2] > 1e-6).then(|| [0.5 * self.size[0] + s.focal * e[0] / e[2], 0.5 * self.size[1] - s.focal * e[1] / e[2]])
    }
    pub fn from_window(&self, w: [f64; 2]) -> Option<[f64; 2]> {
        let Some(s) = self.still else { return Some(w) };
        self.on_window([(w[0] - 0.5 * self.size[0]) / s.focal, (0.5 * self.size[1] - w[1]) / s.focal, 1.0])
    }
    /// What one looks at: the middle of the view; none, away from the glass.
    pub fn looked(&self) -> [f64; 2] {
        self.from_window([0.5 * self.size[0], 0.5 * self.size[1]]).unwrap_or([f64::MAX; 2])
    }
    /// Whether a place of it is in view, so far in from its edge, px: of the eye at rest or, looking aside, of the true one.
    pub fn in_view(&self, w: [f64; 2], i: f64) -> bool {
        let on = |w: [f64; 2]| w[0] > i && w[1] > i && w[0] < self.size[0] - i && w[1] < self.size[1] - i;
        on(w) || self.still.is_some() && self.to_window(w).is_some_and(on)
    }
    /// The way straight ahead on the chart: the ship's, where what is laid stands still on its glass; else the eye's.
    pub fn ahead(&self) -> [f64; 3] {
        let [x, y, z] = self.still.map_or([0.0, 0.0, 1.0], |s| s.turn.map(|c| c[2]));
        [0, 1, 2].map(|k| self.axes[0][k] * x + self.axes[1][k] * y - self.axes[2][k] * z)
    }
    /// What the card is told to put what is laid where the glass is truly seen (`hud_corners.wgsl`): the true eye's ways to a place so many px to the right of the window's middle and
    /// over it: columns.
    pub fn told(&self) -> [[f32; 4]; 3] {
        let m = self.still.map_or([[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], |s| s.back);
        let k = [1.0 / self.focal, 1.0 / self.focal, 1.0];
        [0, 1, 2].map(|c| [(m[c][0] * k[c]) as f32, (m[c][1] * k[c]) as f32, (m[c][2] * k[c]) as f32, 0.0])
    }
    /// The box all of it is laid in, px: the window, or the glass that stands still.
    pub fn bounds(&self) -> [f64; 4] {
        self.still.map_or([0.0, 0.0, self.size[0], self.size[1]], |s| s.sees)
    }
    /// How many px a radian is about a way the eye has.
    pub fn px_a_radian(&self, e: [f64; 3]) -> f64 {
        const BY: f64 = 1e-3;
        if self.still.is_none() {
            return self.focal;
        }
        let long = dot(e, e).sqrt();
        let aside = cross(e, if e[1].abs() < 0.7 * long { [0.0, 1.0, 0.0] } else { [1.0, 0.0, 0.0] });
        let k = BY * long / dot(aside, aside).sqrt().max(1e-9);
        let seen = self.on_window(e).zip(self.on_window([0, 1, 2].map(|c| e[c] + k * aside[c])));
        seen.map_or(self.focal, |(a, b)| (a[0] - b[0]).hypot(a[1] - b[1]) / BY)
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
