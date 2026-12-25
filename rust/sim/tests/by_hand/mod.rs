//! A hand that flies the jumper by steering its nose, over a chart laid as the game's: for the tests that fly it far.
#![allow(dead_code)]
use base::sums::{acos, atan2, cos, length, sin};
use sim::drive::turned_about;
use sim::flying::Flying;
use sim::ship::{Ask, V3, matrix_of};

pub const UP: V3 = [0.0, 1.0, 0.0];
pub fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}
pub fn cross(a: V3, b: V3) -> V3 {
    [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]]
}
pub fn unit(a: V3) -> V3 {
    a.map(|c| c / length(a))
}
/// A chart laid where a way from the planet's middle comes out (`at`), as today's: as far from its middle as on the planet, the same way round.
pub struct Chart {
    pub at: V3,
    pub radius: f64,
}
impl Chart {
    /// A way of the chart at the pole carried to this one's middle, or back.
    pub fn turned(&self, v: V3, back: bool) -> V3 {
        let axis = cross(UP, self.at);
        if length(axis) < 1e-12 {
            return v;
        }
        turned_about(v, unit(axis), if back { -1.0 } else { 1.0 } * acos(dot(UP, self.at).clamp(-1.0, 1.0)))
    }
    pub fn way_to(&self, [x, z]: [f64; 2]) -> V3 {
        let off = length([x, z]);
        if off < 1e-6 {
            return self.at;
        }
        let a = off / self.radius;
        self.turned([(x / off) * sin(a), cos(a), (z / off) * sin(a)], false)
    }
    pub fn flat_at(&self, way: V3) -> [f64; 2] {
        let d = self.turned(way, true);
        let flat = length([d[0], d[2]]);
        if flat < 1e-12 {
            return [0.0; 2];
        }
        let off = self.radius * atan2(flat, d[1]);
        [(d[0] / flat) * off, (d[2] / flat) * off]
    }
    pub fn frame_at(&self, way: V3) -> [V3; 3] {
        let d = self.turned(way, true);
        let axis = cross(UP, d);
        let carried = |v: V3| if length(axis) < 1e-12 { v } else { turned_about(v, unit(axis), acos(dot(UP, d).clamp(-1.0, 1.0))) };
        [[1.0, 0.0, 0.0], UP, [0.0, 0.0, 1.0]].map(|v| self.turned(carried(v), false))
    }
}
/// How it goes on the chart, m/s, its drive's part with it.
#[allow(dead_code)]
pub fn going(f: &Flying) -> V3 {
    let path = sim::drive::path_of(f.ship.q, f.ship.lags);
    [0, 1, 2].map(|i| f.ship.v[i] + path[i] * f.drive)
}
/// A hand that steers its nose at a way (the land's frame) and levels its wings when asked.
pub fn steered(f: &Flying, chart: &Chart, to: V3, level: bool) -> Ask {
    // (Its turn and the way up, both in the frame its turn is told in: the land's high up, the chart's near the ground.)
    let (q, d, up) = match f.aloft {
        Some(a) => (a.q, to, unit(a.p)),
        None => {
            let frame = chart.frame_at(chart.way_to([f.ship.at[0], f.ship.at[2]]));
            (f.ship.q, [dot(frame[0], to), dot(frame[1], to), dot(frame[2], to)], UP)
        }
    };
    let r = matrix_of(q);
    let own = |v: V3| [r[0] * v[0] + r[1] * v[1] + r[2] * v[2], r[3] * v[0] + r[4] * v[1] + r[5] * v[2], r[6] * v[0] + r[7] * v[1] + r[8] * v[2]];
    let (d, up) = (own(d), own(up));
    let clamp = |v: f64| v.clamp(-1.0, 1.0);
    Ask { yaw: clamp(-2.0 * atan2(d[0], d[2])), pitch: clamp(2.0 * atan2(d[1], length([d[0], d[2]]))), roll: if level { clamp(-2.0 * up[0]) } else { 0.0 }, ..Ask::default() }
}
