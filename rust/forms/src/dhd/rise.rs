//! How the dialling panel slides up from the window's foot and back down, with its drawer and its buttons (today's `dhd/rise.ts`: 500 ms, CSS's own
//! ease).
use super::least;

const MS: f64 = 500.0;
/// CSS's `ease`: `cubic-bezier(0.25, 0.1, 0.25, 1)`.
const EASE: [f64; 4] = [0.25, 0.1, 0.25, 1.0];

/// What of the drawer shows put away, px.
pub const SHOWN: f64 = 22.0;

/// A CSS `cubic-bezier(x1, y1, x2, y2)` timing function at `t` (today's `gateMotion.ts` `cubicBezier`): progress in time to progress in value.
fn cubic_bezier([x1, y1, x2, y2]: [f64; 4], t: f64) -> f64 {
    let cx = 3.0 * x1;
    let bx = 3.0 * (x2 - x1) - cx;
    let ax = 1.0 - cx - bx;
    let cy = 3.0 * y1;
    let by = 3.0 * (y2 - y1) - cy;
    let ay = 1.0 - cy - by;
    let x = |u: f64| ((ax * u + bx) * u + cx) * u;
    let y = |u: f64| ((ay * u + by) * u + cy) * u;
    let dx = |u: f64| (3.0 * ax * u + 2.0 * bx) * u + cx;
    if t <= 0.0 {
        return 0.0;
    }
    if t >= 1.0 {
        return 1.0;
    }
    // The parameter whose x is t: Newton's method, then halving where the slope is too flat.
    let mut u = t;
    for _ in 0..8 {
        let err = x(u) - t;
        if err.abs() < 1e-7 {
            return y(u);
        }
        let d = dx(u);
        if d.abs() < 1e-6 {
            break;
        }
        u -= err / d;
    }
    let (mut lo, mut hi) = (0.0, 1.0);
    u = t;
    for _ in 0..40 {
        let v = x(u);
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
    y(u)
}

#[derive(Clone, Debug)]
pub struct Rise {
    open: bool,
    from: f64,
    since: f64,
    /// How far up it is: 0 put away, 1 up.
    pub at: f64,
}

impl Rise {
    pub fn new(open: bool) -> Rise {
        let at = if open { 1.0 } else { 0.0 };
        Rise { open, from: at, since: f64::NEG_INFINITY, at }
    }

    /// Brought on to `now`; `still`: at once (the player wants less motion).
    pub fn step(&mut self, open: bool, now: f64, still: bool) -> f64 {
        if open != self.open {
            self.open = open;
            self.from = self.at;
            self.since = if still { f64::NEG_INFINITY } else { now };
        }
        let to = if open { 1.0 } else { 0.0 };
        self.at = self.from + (to - self.from) * cubic_bezier(EASE, least(1.0, (now - self.since) / MS));
        self.at
    }
}
