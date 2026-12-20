//! How the gate's moving parts move (today's `web/src/lib/gateMotion.ts` and `useGateMotion` of `features/gate/useGateMoves.ts`): as a CSS transition
//! moves a value. One changed on its way starts from where it is; turned back to where it came from, it takes only as long as it went (CSS
//! Transitions' reversing shortening factor). Sums alone: to the bit.

/// A CSS `cubic-bezier(x1, y1, x2, y2)`: the polynomials of its x and y in its parameter.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Bezier {
    ax: f64,
    bx: f64,
    cx: f64,
    ay: f64,
    by: f64,
    cy: f64,
}
const fn bezier(x1: f64, y1: f64, x2: f64, y2: f64) -> Bezier {
    let cx = 3.0 * x1;
    let bx = 3.0 * (x2 - x1) - cx;
    let cy = 3.0 * y1;
    let by = 3.0 * (y2 - y1) - cy;
    Bezier { ax: 1.0 - cx - bx, bx, cx, ay: 1.0 - cy - by, by, cy }
}
impl Bezier {
    fn x(&self, u: f64) -> f64 {
        ((self.ax * u + self.bx) * u + self.cx) * u
    }
    fn y(&self, u: f64) -> f64 {
        ((self.ay * u + self.by) * u + self.cy) * u
    }
    fn slope(&self, u: f64) -> f64 {
        (3.0 * self.ax * u + 2.0 * self.bx) * u + self.cx
    }
    /// Progress in time (0 to 1) to progress in value: the parameter whose x is `t` by Newton's method, then by halving where the slope is too flat.
    fn at(&self, t: f64) -> f64 {
        if t <= 0.0 {
            return 0.0;
        }
        if t >= 1.0 {
            return 1.0;
        }
        let mut u = t;
        for _ in 0..8 {
            let err = self.x(u) - t;
            if err.abs() < 1e-7 {
                return self.y(u);
            }
            let d = self.slope(u);
            if d.abs() < 1e-6 {
                break;
            }
            u -= err / d;
        }
        let (mut lo, mut hi) = (0.0, 1.0);
        u = t;
        for _ in 0..40 {
            let v = self.x(u);
            if (v - t).abs() < 1e-7 {
                break;
            }
            if v < t {
                lo = u;
            } else {
                hi = u;
            }
            u = (lo + hi) / 2.0;
        }
        self.y(u)
    }
}
const RING_EASE: Bezier = bezier(0.12, 0.0, 0.8, 1.0);
const IRIS_EASE: Bezier = bezier(0.3, 0.4, 0.8, 0.6);

/// A transition's timing: even; the ring's turn; the iris's blades.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Ease {
    Linear,
    Ring,
    Iris,
}
impl Ease {
    pub fn at(self, t: f64) -> f64 {
        match self {
            // (`Math.min(1, Math.max(0, t))`.)
            Ease::Linear => {
                if t.is_nan() || (t > 0.0 && t <= 1.0) {
                    t
                } else if t > 1.0 {
                    1.0
                } else {
                    0.0
                }
            }
            Ease::Ring => RING_EASE.at(t),
            Ease::Iris => IRIS_EASE.at(t),
        }
    }
}

/// The iris's blades: turned in by so many degrees to close, over so long, ms.
pub const IRIS_MS: f64 = 3000.0;
pub const IRIS_CLOSED: f64 = -60.0;
/// The lock chevron pulled in: over so long, the lit one over so long (even), ms; its top part up, its bottom part down, in the art's units (0.4 %
/// and 1.5 % of its 800).
pub const LOCK_MS: f64 = 400.0;
pub const LOCK_LIT_MS: f64 = 300.0;
pub const LOCK_TOP: f64 = -0.004 * 800.0;
pub const LOCK_BOTTOM: f64 = 0.015 * 800.0;

/// One value moved as a CSS transition moves it; moments in ms.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tween {
    from: f64,
    to: f64,
    start: f64,
    duration: f64,
    ease: Ease,
    /// Where a transition turned back would end.
    back: f64,
    /// How much of a whole transition this one is.
    factor: f64,
}
impl Tween {
    pub fn new(value: f64) -> Tween {
        Tween { from: value, to: value, start: 0.0, duration: 0.0, ease: Ease::Linear, back: value, factor: 1.0 }
    }
    pub fn value(&self, now: f64) -> f64 {
        if self.duration <= 0.0 || now >= self.start + self.duration {
            return self.to;
        }
        if now <= self.start {
            return self.from;
        }
        self.from + (self.to - self.from) * self.ease.at((now - self.start) / self.duration)
    }
    /// Whether it is still on its way.
    pub fn moving(&self, now: f64) -> bool {
        self.duration > 0.0 && now < self.start + self.duration && self.from != self.to
    }
    /// Where it is going.
    pub fn target(&self) -> f64 {
        self.to
    }
    /// Sent to `to` at `now`, as a transition of `ms` (0: at once).
    pub fn set(&mut self, to: f64, now: f64, ms: f64, ease: Ease) {
        if to == self.to {
            return;
        }
        let (running, here) = (self.moving(now), self.value(now));
        if ms <= 0.0 {
            *self = Tween { from: to, to, back: to, duration: 0.0, factor: 1.0, ..*self };
            return;
        }
        if running && to == self.back {
            // Turned back: as long as it went, scaled by how far its timing had taken it.
            let progress = self.ease.at((now - self.start) / self.duration);
            let factor = Ease::Linear.at((progress * self.factor + 1.0 - self.factor).abs());
            (self.back, self.factor, self.duration) = (self.to, factor, ms * factor);
        } else {
            (self.back, self.factor, self.duration) = (here, 1.0, ms);
        }
        (self.from, self.to, self.start, self.ease) = (here, to, now, ease);
    }
}

/// What the parts are asked to show: the ring's way (to this angle, degrees, in so long, ms), the top chevron pulled in, lit, the iris shut.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Shown {
    pub angle: f64,
    pub duration_ms: f64,
    pub locking: bool,
    pub lock_lit: bool,
    pub iris_closed: bool,
}
/// Where the parts are at a moment: the ring's angle, degrees; the lock chevron's top and bottom parts, and the lit one's, the art's units; the
/// iris's blades, degrees.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Pose {
    pub ring: f64,
    pub lock_top: f64,
    pub lock_bottom: f64,
    pub nine_top: f64,
    pub nine_bottom: f64,
    pub iris: f64,
}
/// The moving parts, each on its way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Motion {
    ring: Tween,
    lock_top: Tween,
    lock_bottom: Tween,
    nine_top: Tween,
    nine_bottom: Tween,
    iris: Tween,
}
impl Motion {
    /// Each where it is first shown, at once.
    pub fn new(shown: &Shown) -> Motion {
        let down = |to: f64| Tween::new(if shown.locking { to } else { 0.0 });
        Motion {
            ring: Tween::new(shown.angle),
            lock_top: down(LOCK_TOP),
            lock_bottom: down(LOCK_BOTTOM),
            nine_top: down(LOCK_TOP),
            nine_bottom: down(LOCK_BOTTOM),
            iris: Tween::new(if shown.iris_closed { IRIS_CLOSED } else { 0.0 }),
        }
    }
    /// What is shown at `now`: each part sent where it is to go, those already going there left as they are.
    pub fn set(&mut self, shown: &Shown, now: f64) {
        self.ring.set(shown.angle, now, shown.duration_ms, Ease::Ring);
        let (top, bottom) = if shown.locking { (LOCK_TOP, LOCK_BOTTOM) } else { (0.0, 0.0) };
        self.lock_top.set(top, now, LOCK_MS, Ease::Linear);
        self.lock_bottom.set(bottom, now, LOCK_MS, Ease::Linear);
        // The lit lock chevron is only there while lit: it comes in already where it is to be.
        let ms = if shown.lock_lit { LOCK_LIT_MS } else { 0.0 };
        self.nine_top.set(top, now, ms, Ease::Linear);
        self.nine_bottom.set(bottom, now, ms, Ease::Linear);
        self.iris.set(if shown.iris_closed { IRIS_CLOSED } else { 0.0 }, now, IRIS_MS, Ease::Iris);
    }
    /// Where they are at `now` (today's `motionAt`).
    pub fn at(&self, now: f64) -> Pose {
        Pose {
            ring: self.ring.value(now),
            lock_top: self.lock_top.value(now),
            lock_bottom: self.lock_bottom.value(now),
            nine_top: self.nine_top.value(now),
            nine_bottom: self.nine_bottom.value(now),
            iris: self.iris.value(now),
        }
    }
    /// Whether any is still on its way.
    pub fn moving(&self, now: f64) -> bool {
        [self.ring, self.lock_top, self.lock_bottom, self.nine_top, self.nine_bottom, self.iris].iter().any(|t| t.moving(now))
    }
}
