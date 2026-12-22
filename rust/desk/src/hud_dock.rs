//! What the HUD marks that is not seen through the glass, docked on its edge (rust/docs/systems/the-jumpers-hud.md, phases 4 and 5; the second
//! round's `dock` in docs/jumper-plan/14-hud/edge.html): where it goes, a destination, where its path meets the ground, out of sight, an arrow at the
//! edge of what is seen through the glass, on the window, pointing its way, its name and how far beside it, inside.
use crate::hud::{Lens, Pane};
use crate::hud_painter::{Align, Ink, PALE, Painter, Pen};

/// How far in from the window's edge a dock stands, px a point; the step it is sought by, points.
const INSET: f64 = 34.0;
const STEP: f64 = 4.0;

/// What is seen through the glass, this frame: the eye's lens, the plane of the frame's face round the glass as it sees it, the glass's outline on
/// that plane's reckoning (across, up; m).
pub struct Glass<'a> {
    pub lens: &'a Lens,
    pub rim: &'a Pane,
    pub outline: &'a [[f32; 2]],
}
impl Glass<'_> {
    /// Whether a place of the window (px) is seen through the glass: its way from the eye meets the face's plane inside the glass's outline.
    pub fn through(&self, w: [f64; 2]) -> bool {
        let l = self.lens;
        let way = [(w[0] - 0.5 * l.size[0]) / l.focal, (0.5 * l.size[1] - w[1]) / l.focal, 1.0];
        let (o, a, u) = (self.rim.origin, self.rim.across, self.rim.up);
        let n = cross(a, u);
        let d = dot(n, way);
        if d.abs() < 1e-9 {
            return false;
        }
        let t = dot(n, o) / d;
        if t <= 0.0 {
            return false;
        }
        let off = [way[0] * t - o[0], way[1] * t - o[1], way[2] * t - o[2]];
        // (Its reckoning's ways may not be square to each other: across and up solved for.)
        let (aa, au, uu) = (dot(a, a), dot(a, u), dot(u, u));
        let (oa, ou) = (dot(off, a), dot(off, u));
        let det = aa * uu - au * au;
        if det.abs() < 1e-12 {
            return false;
        }
        let p = [(oa * uu - ou * au) / det, (ou * aa - oa * au) / det];
        inside(self.outline, p)
    }
    /// Where a way (as `Lens::turned` gives it: right, up, ahead) is docked on the window, and the way it points there (a unit, px): none where it is
    /// seen through the glass where it is, or where the view's middle is not.
    pub fn docked(&self, e: [f64; 3], unit: f64) -> Option<([f64; 2], [f64; 2])> {
        let l = self.lens;
        let c = [0.5 * l.size[0], 0.5 * l.size[1]];
        let inset = INSET * unit;
        let on = |w: [f64; 2]| w[0] > inset && w[1] > inset && w[0] < l.size[0] - inset && w[1] < l.size[1] - inset;
        if let Some(w) = l.on_window(e).filter(|w| on(*w) && self.through(*w)) {
            let _ = w;
            return None;
        }
        if !self.through(c) {
            return None;
        }
        let (x, y) = (e[0], -e[1]);
        let n = x.hypot(y);
        let dir = if n < 1e-9 { [0.0, 1.0] } else { [x / n, y / n] };
        let step = STEP * unit;
        let mut at = c;
        loop {
            let next = [at[0] + dir[0] * step, at[1] + dir[1] * step];
            if !on(next) || !self.through(next) {
                break;
            }
            at = next;
        }
        Some((at, dir))
    }
}

/// A dock: an arrow at `at` pointing `dir`, of a colour; its name and how far (none: not said) beside it, inside.
pub fn dock(p: &mut Painter, (at, dir): ([f64; 2], [f64; 2]), colour: [f32; 3], (name, far): (&str, Option<&str>)) {
    let u = p.unit;
    let (dx, dy) = (dir[0], dir[1]);
    let tip = [at[0] + dx * 9.0 * u, at[1] + dy * 9.0 * u];
    let back = [at[0] - dx * 5.0 * u, at[1] - dy * 5.0 * u];
    let side = [-dy * 8.0 * u, dx * 8.0 * u];
    let notch = [at[0] - dx * 2.0 * u, at[1] - dy * 2.0 * u];
    p.triangle([tip, [back[0] + side[0], back[1] + side[1]], notch], colour, 1.0);
    p.triangle([tip, notch, [back[0] - side[0], back[1] - side[1]]], colour, 1.0);
    p.path(&[tip, [back[0] + side[0], back[1] + side[1]], notch, [back[0] - side[0], back[1] - side[1]]], &Pen::of(colour, 1.0, 0.8), true);
    // (Its words inside, away from where it points: beside it toward the middle.)
    let (align, x) = if dx > 0.3 { (Align::End, at[0] - 16.0 * u) } else { (Align::Start, at[0] + 16.0 * u) };
    let y = if dy > 0.5 {
        at[1] - 14.0 * u
    } else if dy < -0.5 {
        at[1] + 26.0 * u
    } else {
        at[1] + 5.0 * u
    };
    p.word([x, y], name, &Ink { size: 2, colour, alpha: 1.0, spacing: 0.0 }, align);
    if let Some(far) = far {
        p.word([x, y + 17.0 * u], far, &Ink { size: 3, colour: PALE, alpha: 1.0, spacing: 0.0 }, align);
    }
}

/// Whether a place lies inside an outline.
fn inside(outline: &[[f32; 2]], p: [f64; 2]) -> bool {
    let mut inside = false;
    let n = outline.len();
    for i in 0..n {
        let (a, b) = (outline[i], outline[(i + n - 1) % n]);
        let (a, b) = ([f64::from(a[0]), f64::from(a[1])], [f64::from(b[0]), f64::from(b[1])]);
        if (a[1] > p[1]) != (b[1] > p[1]) && p[0] < (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) + a[0] {
            inside = !inside;
        }
    }
    inside
}
fn dot(a: [f64; 3], b: [f64; 3]) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
fn cross(a: [f64; 3], b: [f64; 3]) -> [f64; 3] {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
