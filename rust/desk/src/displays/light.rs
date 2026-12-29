//! The sheet of light a ship's HUD stands on in its cockpit (docs/teltak-plan/hud.md; the owner, 2026-12-27: "Can you make it physsically IN the ship, like in the show?
//! Not just an overlay fixed on the screen no matter where you look?"): the mockup's picture, 1,584 by 861 points, at an arm's length before the seat it is seen from, as the
//! eye at rest there has it; its two ends come in to one where its screens part. It is a thing of the ship: turning one's head, leaning or standing up, one sees it from there.
use super::hand::{P2, mix};
use crate::hud_lens::{Lens, Pane};

type V3 = [f64; 3];
/// How many of the picture's points a radian is; the point straight ahead of the seat, and how far that way rises over the ship's own level, radians.
pub const POINTS: f64 = 863.0;
pub const MIDDLE: P2 = [792.0, 430.0];
const RISES: f64 = 0.01;
/// How far before the eye it stands, m, on this side of all its cockpit is made of (0.541 until 2026-12-28: a frame of its windshield, 0.48 m off by its outer end, cut into it); how much nearer
/// its ends are, of that, flat and parted; from so far off its middle, over so much, points.
const AWAY: f64 = 0.45;
const NEARER: P2 = [0.05, 0.28];
const ENDS: P2 = [300.0, 492.0];
/// Its own plane's middle, where what stands before it hides it: on its screens, down the picture.
const LOW: f64 = 660.0;

fn away(x: f64, bent: f64) -> f64 {
    let d = (((x - MIDDLE[0]).abs() - ENDS[0]) / ENDS[1]).clamp(0.0, 1.0);
    AWAY * (1.0 - mix(NEARER[0], NEARER[1], bent) * d * d * (3.0 - 2.0 * d))
}

/// It as a frame's eye has it (right, up, ahead; m): where the eye at rest is, that one's ways there; how far its ends are bent in, 0 to 1.
#[derive(Clone, Copy, Debug)]
pub struct Light {
    at: V3,
    to: [V3; 3],
    bent: f64,
}
impl Light {
    /// Of the seat's eye at rest and the ship's ways as the frame's eye has them: to its right, up, to its nose.
    pub fn of(at: V3, [right, up, nose]: [V3; 3], bent: f64) -> Light {
        let (s, c) = RISES.sin_cos();
        let to = [right, core::array::from_fn(|k| c * up[k] - s * nose[k]), core::array::from_fn(|k| c * nose[k] + s * up[k])];
        Light { at, to, bent }
    }
    fn there(&self, p: P2) -> V3 {
        self.so_far(p, away(p[0], self.bent))
    }
    /// The place seen at a point of it from the seat, so far ahead.
    fn so_far(&self, [x, y]: P2, far: f64) -> V3 {
        let [a, b] = [(x - MIDDLE[0]) / POINTS * far, (MIDDLE[1] - y) / POINTS * far];
        core::array::from_fn(|k| self.at[k] + a * self.to[0][k] + b * self.to[1][k] + far * self.to[2][k])
    }
    /// Where a point of the picture is on the window, px; none, behind the eye.
    pub fn on(&self, lens: &Lens, p: P2) -> Option<P2> {
        lens.on_window(self.there(p))
    }
    /// And back: which point of it is at a place of the window (px); none, not on it.
    pub fn point(&self, lens: &Lens, w: P2) -> Option<P2> {
        let way = [(w[0] - 0.5 * lens.size[0]) / lens.focal, (0.5 * lens.size[1] - w[1]) / lens.focal, 1.0];
        // (Both in the eye at rest's own ways.)
        let own = |v: V3| self.to.map(|t| t[0] * v[0] + t[1] * v[1] + t[2] * v[2]);
        let (d, e) = (own(way), own(self.at.map(|c| -c)));
        if d[2] < 1e-3 {
            return None;
        }
        // (So far on where it is as far off as the sheet is there: nearer each time.)
        let mut x = MIDDLE[0];
        let mut p = [0.0; 2];
        for _ in 0..12 {
            let far = away(x, self.bent);
            let t = (far - e[2]) / d[2];
            if t <= 0.0 {
                return None;
            }
            p = [MIDDLE[0] + POINTS * (e[0] + t * d[0]) / far, MIDDLE[1] - POINTS * (e[1] + t * d[1]) / far];
            x = p[0];
        }
        Some(p)
    }
    /// How large its middle is seen against how large it is from the seat.
    pub fn nearer(&self) -> f64 {
        let (q, long) = (self.there([MIDDLE[0], LOW]), |v: V3| v[0].hypot(v[1]).hypot(v[2]));
        (long([0, 1, 2].map(|k| q[k] - self.at[k])) / long(q).max(1e-3)).min(1.0)
    }
    /// The plane that what stands before it hides it by, as near as its ends are: they come in to one.
    pub fn plane(&self) -> Pane {
        Pane { origin: self.so_far([MIDDLE[0], LOW], away(MIDDLE[0] + ENDS[0] + ENDS[1], self.bent)), across: self.to[0], up: self.to[1] }
    }
}

#[cfg(test)]
mod tests {
    use super::super::sheet::PICTURE;
    use super::*;
    use world::moment::At;

    /// How far along the way from one place to another the first face of a hull is, of that way; more than 1, beyond it.
    fn met(faces: &[[V3; 3]], from: V3, to: V3) -> f64 {
        let sub = |a: V3, b: V3| [a[0] - b[0], a[1] - b[1], a[2] - b[2]];
        let dot = |a: V3, b: V3| a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
        let cross = |a: V3, b: V3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
        let d = sub(to, from);
        faces.iter().fold(9.0, |least: f64, [a, b, c]| {
            let (e, f) = (sub(*b, *a), sub(*c, *a));
            let p = cross(d, f);
            let det = dot(e, p);
            if det.abs() < 1e-12 {
                return least;
            }
            let s = sub(from, *a);
            let (u, q) = (dot(s, p) / det, cross(s, e));
            let (v, t) = (dot(d, q) / det, dot(f, q) / det);
            if u >= 0.0 && v >= 0.0 && u + v <= 1.0 && t > 1e-6 { least.min(t) } else { least }
        })
    }
    /// From either seat nothing of its cockpit stands before it nor within 2 cm behind it, its screens together or at the sides (the owner, 2026-12-28: "the tel'tak hud clips into the
    /// hull"): neither before the sheet, nor before the plane it is hidden by.
    #[test]
    fn nothing_of_the_ship_stands_before_it() {
        let ship = forms::teltak::make_teltak(0);
        // (The model's foot is at its own nothing; the ship's own frame has it where its skids stand.)
        let [x, y, z] = sim::craft::Craft::Teltak.numbers().eyes;
        for side in [1.0, -1.0] {
            let eye = [side * x, y - sim::ship::STANDS, z];
            let near = |f: &[V3; 3]| (0..3).all(|k| f.iter().any(|c| c[k] < eye[k] + 1.0) && f.iter().any(|c| c[k] > eye[k] - 1.0));
            let at = |c: &[f32]| [0, 1, 2].map(|k| f64::from(c[k]));
            let corners = [&ship.outside, &ship.fore].into_iter().flat_map(|m| m.chunks_exact(forms::jumper::mesh::STRIDE * 3));
            let faces: Vec<[V3; 3]> = corners.map(|f| [0, 1, 2].map(|k| at(&f[k * forms::jumper::mesh::STRIDE..]))).filter(near).collect();
            assert!(faces.len() > 500, "its cockpit round the eye: {} faces", faces.len());
            for (bent, [x0, x1]) in [(0.0, [233.0, 1351.0]), (1.0, [0.0, PICTURE[0]])] {
                let light = Light::of(eye, [[-1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]], bent);
                let plane = away(MIDDLE[0] + ENDS[0] + ENDS[1], bent);
                for (i, j) in (0..=20).flat_map(|i| (0..=8).map(move |j| (i, j))) {
                    let p = [mix(x0, x1, f64::from(i) / 20.0), mix(400.0, 800.0, f64::from(j) / 8.0)];
                    let sheet = away(p[0], bent);
                    let hull = sheet * met(&faces, eye, light.there(p));
                    assert!(hull > sheet.max(plane) + 0.02, "seat {side}, {bent} parted, at {p:?}: the hull {hull:.3} m off, the sheet {sheet:.3}, its plane {plane:.3}");
                }
            }
        }
    }

    fn lens(yaw: f64, pitch: f64) -> Lens {
        Lens::of([0.0; 3], &At { up: [0.0, 1.0, 0.0], y: 0.0, yaw, pitch, roll: 0.0 }, POINTS, [1584.0, 861.0])
    }
    fn seen(l: &Lens, moved: V3, bent: f64) -> Light {
        Light::of(l.turned(moved.map(|c| -c)), [l.turned([1.0, 0.0, 0.0]), l.turned([0.0, 1.0, 0.0]), l.turned([0.0, 0.0, -1.0])], bent)
    }
    /// From the seat at rest it is the picture itself, but for the little its way ahead rises; its head turned, it goes the other way on the window; what a place of the
    /// window is on it is what is seen there.
    #[test]
    fn it_stands_in_the_ship() {
        let rest = lens(0.0, 0.0);
        for p in [[792.0, 430.0], [60.0, 800.0], [1500.0, 540.0]] {
            let [x, y] = seen(&rest, [0.0; 3], 1.0).on(&rest, p).expect("ahead");
            assert!((x - p[0]).abs() < 8.0 && (y - p[1]).abs() < 12.0, "{p:?}: {x} {y}");
        }
        // (A screen in its middle: in the window straight ahead and a little aside, not with one's head turned from it.)
        let sees = |yaw: f64| {
            let l = lens(yaw, 0.0);
            super::super::sheet::Sheet::standing(&l, seen(&l, [0.0; 3], 0.0)).sees([590.0, 520.0, 994.0, 700.0])
        };
        assert!(sees(0.0) && sees(0.8) && sees(-0.8) && !sees(1.2) && !sees(-1.2) && !sees(2.6));
        let turned = lens(0.4, 0.0);
        let [x, _] = seen(&turned, [0.0; 3], 0.0).on(&turned, [792.0, 700.0]).expect("ahead");
        assert!((x - 792.0).abs() > 300.0, "{x}");
        for (l, moved, bent) in [(rest, [0.0; 3], 0.0), (turned, [0.05, -0.03, 0.02], 0.5), (lens(-0.3, -0.2), [0.1, 0.1, 0.3], 1.0)] {
            let s = seen(&l, moved, bent);
            for p in [[300.0, 600.0], [792.0, 790.0], [1200.0, 540.0]] {
                if let Some(w) = s.on(&l, p) {
                    let back = s.point(&l, w).expect("on it");
                    assert!((back[0] - p[0]).hypot(back[1] - p[1]) < 0.05, "{p:?}: {back:?}");
                }
            }
        }
    }
}
