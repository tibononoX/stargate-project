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
    /// The docks laid this frame, and how many: one is never laid on another.
    pub taken: core::cell::RefCell<([[f64; 2]; TAKEN], usize)>,
}
/// So many docks a frame are kept apart; so far apart (points).
pub const TAKEN: usize = 16;
const APART: f64 = 130.0;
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
        // (Out from the middle by long steps till it leaves what is seen, then the last step halved five times: to a point.)
        let out = |dir: [f64; 2]| {
            let seen = |k: f64| {
                let w = [c[0] + dir[0] * k, c[1] + dir[1] * k];
                on(w) && self.through(w)
            };
            let long = 8.0 * step;
            let mut k = 0.0;
            while seen(k + long) {
                k += long;
            }
            let mut half = long;
            for _ in 0..5 {
                half *= 0.5;
                if seen(k + half) {
                    k += half;
                }
            }
            [c[0] + dir[0] * k, c[1] + dir[1] * k]
        };
        // (Where another dock already is, turned a little either way about the middle till it is clear.)
        let mut taken = self.taken.borrow_mut();
        let (laid, count) = &mut *taken;
        let free = |at: [f64; 2]| laid[..*count].iter().all(|t| (t[0] - at[0]).hypot(t[1] - at[1]) > APART * unit);
        let mut at = out(dir);
        for k in 1..48 {
            if free(at) {
                break;
            }
            let a = 0.06 * f64::from((k + 1) / 2) * if k % 2 == 0 { -1.0 } else { 1.0 };
            let (s, co) = a.sin_cos();
            at = out([dir[0] * co - dir[1] * s, dir[0] * s + dir[1] * co]);
        }
        if *count < TAKEN {
            laid[*count] = at;
            *count += 1;
        }
        Some((at, dir))
    }
    /// A place on the window no dock is to come near (a bracketed destination's words).
    pub fn take(&self, at: [f64; 2]) {
        let mut taken = self.taken.borrow_mut();
        let (laid, count) = &mut *taken;
        if *count < TAKEN {
            laid[*count] = at;
            *count += 1;
        }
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
        at[1] - 30.0 * u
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

#[cfg(test)]
mod tests {
    use super::*;

    /// From the pilot's seat looking ahead, a way ahead through the glass is not docked; one behind, or under the sill, is: on the window, seen
    /// through the glass, toward where it lies.
    #[test]
    fn what_is_out_of_sight_is_docked_on_the_glass_s_edge() {
        let (lens, rim, outline) = crate::hud::seated();
        let glass = Glass { lens: &lens, rim: &rim, outline: &outline, taken: Default::default() };
        // (Ahead: along the view's own way ahead.)
        let ahead = [0.0, 0.0, 1.0];
        assert!(glass.docked(ahead, 1.0).is_none(), "what is ahead is seen where it is");
        for (e, toward) in [([0.0, 0.0, -1.0], None), ([0.0, -1.0, 0.3], Some([0.0, 1.0])), ([-1.0, 0.0, 0.1], Some([-1.0, 0.0]))] {
            let (w, dir) = glass.docked(e, 1.0).expect("docked");
            assert!(glass.through(w) && w[0] > 0.0 && w[1] > 0.0 && w[0] < 1584.0 && w[1] < 861.0, "{e:?} docked at {w:?}, off the glass");
            if let Some(t) = toward {
                assert!(dir[0] * t[0] + dir[1] * t[1] > 0.7, "{e:?} docked pointing {dir:?}");
            }
        }
    }
}
