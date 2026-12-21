//! The maps' camera: what it looks at, from how far, turned how, eased towards where it is sent; a point of the map onto the screen. Up is the
//! map's third axis (the planets' plane is the first two, as `rules::bodies` has it).
use egui::{Pos2, Rect, Vec2, pos2};

pub type V = [f64; 3];

pub fn add(a: V, b: V) -> V {
    [a[0] + b[0], a[1] + b[1], a[2] + b[2]]
}
pub fn sub(a: V, b: V) -> V {
    [a[0] - b[0], a[1] - b[1], a[2] - b[2]]
}
pub fn scale(a: V, k: f64) -> V {
    a.map(|v| v * k)
}
pub fn dot(a: V, b: V) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn length(a: V) -> f64 {
    dot(a, a).sqrt()
}
pub fn cross(a: V, b: V) -> V {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn unit(a: V) -> V {
    scale(a, 1.0 / length(a).max(1e-300))
}
pub fn lerp(a: V, b: V, k: f64) -> V {
    add(a, scale(sub(b, a), k))
}

/// Half the height of the view, as a tangent: 0.6 radians from top to bottom, as today's (lib/starMap.ts `FOV`).
const HALF: f64 = 0.309_336_249_609_623_3;

/// What it looks at, how far from it it is, its turn round the up axis and how far it looks down (radians).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Camera {
    pub at: V,
    pub far: f64,
    pub yaw: f64,
    pub pitch: f64,
}
impl Default for Camera {
    fn default() -> Camera {
        Camera { at: [0.0; 3], far: 10.0, yaw: -1.2, pitch: 0.55 }
    }
}
impl Camera {
    /// From what it looks at to the eye.
    pub fn back(&self) -> V {
        [self.pitch.cos() * self.yaw.cos(), self.pitch.cos() * self.yaw.sin(), self.pitch.sin()]
    }
    /// Its right and up, on the screen.
    pub fn axes(&self) -> (V, V) {
        let right = unit(cross([0.0, 0.0, 1.0], self.back()));
        (right, cross(self.back(), right))
    }
    /// Turned by the mouse, so many px across and up.
    pub fn turned(&mut self, by: Vec2) {
        self.yaw -= f64::from(by.x) * 0.006;
        self.pitch = (self.pitch + f64::from(by.y) * 0.006).clamp(-1.5, 1.5);
    }
    /// Slid so many px, what was under the pointer staying under it, in a view so many px high.
    pub fn slid(&mut self, by: Vec2, high: f32) {
        let per = 2.0 * HALF * self.far / f64::from(high.max(1.0));
        let (r, u) = self.axes();
        self.at = add(self.at, add(scale(r, -f64::from(by.x) * per), scale(u, f64::from(by.y) * per)));
    }
    /// Looking at `to` from where `dir` points (from it), so far.
    pub fn facing(&mut self, dir: V) {
        let d = unit(dir);
        self.yaw = d[1].atan2(d[0]);
        self.pitch = d[2].clamp(-1.0, 1.0).asin().clamp(-1.5, 1.5);
    }
}

/// The camera as it is drawn, eased towards where it is sent.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Eased {
    pub now: Camera,
    pub to: Camera,
}
impl Eased {
    /// A step of so many s: most of the way in some half a second; at once when still (the player's motion off).
    pub fn step(&mut self, dt: f64, still: bool) {
        let k = if still { 1.0 } else { 1.0 - (-dt * 7.0).exp() };
        let n = &mut self.now;
        n.at = lerp(n.at, self.to.at, k);
        n.far = (n.far.ln() + (self.to.far.ln() - n.far.ln()) * k).exp();
        let turn = (self.to.yaw - n.yaw + std::f64::consts::PI).rem_euclid(std::f64::consts::TAU) - std::f64::consts::PI;
        n.yaw += turn * k;
        n.pitch += (self.to.pitch - n.pitch) * k;
    }
}

/// The camera on a part of the screen: a point of the map onto it.
pub struct Seen {
    pub r: Rect,
    eye: V,
    right: V,
    up: V,
    back: V,
    /// px for 1 across at 1 away.
    px: f64,
}
impl Seen {
    pub fn of(c: &Camera, r: Rect) -> Seen {
        let (right, up) = c.axes();
        Seen { r, eye: add(c.at, scale(c.back(), c.far)), right, up, back: c.back(), px: f64::from(r.height()) / 2.0 / HALF }
    }
    /// Where on the screen, and how far ahead; none behind the eye.
    pub fn point(&self, p: V) -> Option<(Pos2, f64)> {
        let d = sub(p, self.eye);
        let ahead = -dot(d, self.back);
        if ahead <= 1e-12 {
            return None;
        }
        let k = self.px / ahead;
        Some((pos2(self.r.center().x + (dot(d, self.right) * k) as f32, self.r.center().y - (dot(d, self.up) * k) as f32), ahead))
    }
    /// So big, so far ahead: px.
    pub fn size(&self, radius: f64, ahead: f64) -> f32 {
        (radius * self.px / ahead.max(1e-12)) as f32
    }
    /// A direction of the map, as the screen has it: across, up, towards the eye.
    pub fn turned(&self, v: V) -> V {
        [dot(v, self.right), dot(v, self.up), dot(v, self.back)]
    }
    pub fn eye(&self) -> V {
        self.eye
    }
    /// Its right, up and back.
    pub fn axes(&self) -> [V; 3] {
        [self.right, self.up, self.back]
    }
    /// px for 1 across at 1 away (today's `view.f`).
    pub fn f(&self) -> f64 {
        self.px
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn what_it_looks_at_is_in_the_middle_and_what_is_slid_stays_under_the_pointer() {
        let r = Rect::from_min_size(Pos2::ZERO, egui::vec2(800.0, 600.0));
        let mut c = Camera { at: [1.0, 2.0, 0.5], far: 4.0, yaw: 0.3, pitch: 0.4 };
        let (p, ahead) = Seen::of(&c, r).point(c.at).expect("ahead");
        assert!((p - r.center()).length() < 1e-3 && (ahead - 4.0).abs() < 1e-9);
        // (A point on the plane through what it looks at, square to the view, moves with the pointer.)
        let (right, _) = c.axes();
        let q = add(c.at, scale(right, 0.5));
        let before = Seen::of(&c, r).point(q).expect("ahead").0;
        c.slid(egui::vec2(30.0, -10.0), r.height());
        let after = Seen::of(&c, r).point(q).expect("ahead").0;
        assert!((after - before - egui::vec2(30.0, -10.0)).length() < 1e-2, "{before:?} {after:?}");
    }
}
