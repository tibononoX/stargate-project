//! Where an eye is over a world and which way it looks; the chart its near land is laid on.
use base::sums::{asin, atan2, cos, length, sin, smooth};
use rules::light::V3;
use rules::vec3::{cross3, dot3};

/// Never quite the other side of the world from the gate, whence every way leads back to it.
const OTHER_SIDE: f64 = -1.0 + 1e-9;
/// From here up, going on, it keeps looking the same way among the stars, not at the same height over the land: m, from and wholly.
const SPACE: [f64; 2] = [200_000.0, 2_000_000.0];
/// As far up and down as it looks.
pub const LOOKS: f64 = 1.55;
/// The chart is the gate's own till so far from it, m, and again nearer than that; elsewhere laid anew once one is so far from its middle.
const HOME: [f64; 2] = [2500.0, 3000.0];
const ANEW: f64 = 1500.0;

/// An eye over a world: the way to it from its middle (the gate's land's frame), how high over the gate's ground, m; which way it looks, as the land lies
/// there: round and down; and rolled to its right about its own way ahead (in a ship that banks).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct At {
    pub up: V3,
    pub y: f64,
    pub yaw: f64,
    pub pitch: f64,
    pub roll: f64,
}

/// Where the near land's x and z begin: its right, its up and its back there, in the gate's land's frame.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Chart {
    pub turn: [V3; 3],
    pub at_gate: bool,
}
const GATE: [V3; 3] = [[1.0, 0.0, 0.0], [0.0, 1.0, 0.0], [0.0, 0.0, 1.0]];
impl Default for Chart {
    fn default() -> Chart {
        Chart { turn: GATE, at_gate: true }
    }
}

fn unit(v: V3) -> V3 {
    let n = length(v);
    v.map(|c| c / n)
}
/// Carried straight from the way `a` to the way `b`, as it lies on the ground.
fn carried(v: V3, a: V3, b: V3) -> V3 {
    let k = (dot3(a, v) + dot3(b, v)) / (1.0 + dot3(a, b)).max(1e-9);
    let back = 2.0 * dot3(a, v);
    core::array::from_fn(|i| v[i] - (a[i] + b[i]) * k + b[i] * back)
}
/// Ways told along three axes, and back.
fn along(f: &[V3; 3], v: V3) -> V3 {
    core::array::from_fn(|i| f[0][i] * v[0] + f[1][i] * v[1] + f[2][i] * v[2])
}
fn told(f: &[V3; 3], v: V3) -> V3 {
    f.map(|a| dot3(a, v))
}

/// Where a place (x, z) laid on one chart lies on another, by the move `m` from the one to the other (`Chart::moved`).
pub fn moved_by(m: &[f64; 4], [x, z]: [f64; 2]) -> [f64; 2] {
    [m[0] * x - m[1] * z + m[2], m[1] * x + m[0] * z + m[3]]
}

impl Chart {
    /// The land's right, up and back over there: the chart's, carried straight to it.
    pub fn frame(&self, way: V3) -> [V3; 3] {
        self.turn.map(|v| carried(v, self.turn[1], way))
    }
    /// A place's x and z on it, m: as far from its middle as it is on the planet, the same way round.
    pub fn flat(&self, way: V3, radius: f64) -> [f64; 2] {
        let d = told(&self.turn, way);
        let flat = length([d[0], d[2]]);
        if flat < 1e-12 {
            return [0.0; 2];
        }
        let off = radius * atan2(flat, d[1]);
        [d[0] / flat * off, d[2] / flat * off]
    }
    /// And back.
    pub fn way(&self, [x, z]: [f64; 2], radius: f64) -> V3 {
        let off = length([x, z]);
        if off < 1e-6 {
            return self.turn[1];
        }
        let a = off / radius;
        along(&self.turn, [x / off * sin(a), cos(a), z / off * sin(a)])
    }
    /// How what was laid on the chart `from` round `middle` (x, z on it, m) lies on this one: turned by (cos, sin) and moved by (x, z), as `moved`
    /// does. Laid anew 1,500 m from its middle, a chart is this one but for a step and a turn of some millionths of a radian (the corner its two
    /// middles and a place make, over the planet's round), and a tile's few hundred metres are on it as they were within a millimetre.
    pub fn moved(&self, from: &Chart, middle: [f64; 2], radius: f64) -> [f64; 4] {
        if from == self {
            return [1.0, 0.0, 0.0, 0.0];
        }
        let [a, b] = [middle, [middle[0] + 100.0, middle[1]]].map(|m| self.flat(from.way(m, radius), radius));
        let turn = atan2(b[1] - a[1], b[0] - a[0]);
        let [c, s] = [cos(turn), sin(turn)];
        [c, s, a[0] - (c * middle[0] - s * middle[1]), a[1] - (s * middle[0] + c * middle[1])]
    }
    /// The chart for one who is there now: laid anew once far enough from its middle. An eye's yaw is told by the land's axes, so it is told anew with it.
    /// Whether it was.
    pub fn follow(&mut self, at: &mut At, radius: f64) -> bool {
        let gate = Chart::default();
        let from_gate = length(gate.flat(at.up, radius));
        let next = if !self.at_gate && from_gate < HOME[0] {
            gate
        } else if if self.at_gate { from_gate > HOME[1] } else { length(self.flat(at.up, radius)) > ANEW } {
            // (Its axes made a unit long and square to each other again: laid anew some hundreds of times, in a ship, what the sums lose would
            // double each time.)
            at.up = unit(at.up);
            let [right, _, _] = self.frame(at.up);
            let back = unit(cross3(right, at.up));
            Chart { turn: [cross3(at.up, back), at.up, back], at_gate: false }
        } else {
            return false;
        };
        let [right, now] = [self.frame(at.up)[0], next.frame(at.up)[0]];
        at.yaw += atan2(dot3(cross3(now, right), at.up), dot3(now, right));
        *self = next;
        true
    }
}

impl At {
    /// Over the gate's world, on the gate's chart.
    pub fn on_chart(chart: &Chart, flat: [f64; 2], y: f64, yaw: f64, pitch: f64, radius: f64) -> At {
        At { up: chart.way(flat, radius), y, yaw, pitch, roll: 0.0 }
    }
    fn look(&self) -> V3 {
        [-sin(self.yaw) * cos(self.pitch), -sin(self.pitch), -cos(self.yaw) * cos(self.pitch)]
    }
    /// What is over one's head as one looks: right, up and back, as the land lies under it. A ship that banks has it turned with it.
    pub fn overhead(&self) -> V3 {
        let ([sa, ca], [s, c], [sr, cr]) = ([sin(self.yaw), cos(self.yaw)], [sin(self.pitch), cos(self.pitch)], [sin(self.roll), cos(self.roll)]);
        [sr * ca - cr * sa * s, cr * c, -sr * sa - cr * ca * s]
    }
    /// Where it looks, as the sky has its ways: right, up, ahead.
    pub fn in_sky(&self) -> V3 {
        let [right, up, back] = self.look();
        [right, up, -back]
    }
    /// Gone so far, m: right, up and back as the land lies under it, straight.
    pub fn gone(&self, chart: &Chart, by: V3, radius: f64) -> At {
        let frame = chart.frame(self.up);
        let go = along(&frame, by);
        let at: V3 = core::array::from_fn(|i| self.up[i] * (radius + self.y) + go[i]);
        let mut up = unit(at);
        if dot3(up, chart.turn[1]) < OTHER_SIDE {
            up = unit(core::array::from_fn(|i| up[i] + 1e-3 * chart.turn[0][i]));
        }
        // (As its own way ahead goes round the world with it; among the stars it does not.)
        let look = along(&frame, self.look());
        let round = carried(look, self.up, up);
        let k = smooth(SPACE[0], SPACE[1], self.y);
        let ahead = told(&chart.frame(up), unit(core::array::from_fn(|i| round[i] + (look[i] - round[i]) * k)));
        let yaw = if length([ahead[0], ahead[2]]) < 1e-3 { self.yaw } else { atan2(-ahead[0], -ahead[2]) };
        At { up, y: length(at) - radius, yaw, pitch: (-asin(ahead[1].min(1.0).max(-1.0))).min(LOOKS).max(-LOOKS), roll: self.roll }
    }
    /// Gone along the way it looks: right, up as the land has it, and ahead, m.
    pub fn flown(&self, chart: &Chart, [right, up, ahead]: V3, radius: f64) -> At {
        let (look, [s, c]) = (self.look(), [sin(self.yaw), cos(self.yaw)]);
        self.gone(chart, [look[0] * ahead + c * right, look[1] * ahead + up, look[2] * ahead - s * right], radius)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    const R: f64 = 7_000_000.0;

    /// As the view is drawn, however it is rolled.
    #[test]
    fn what_is_overhead_is_the_views_own_top() {
        for (yaw, pitch, roll) in [(0.4, 0.0, 0.0), (0.4, 0.3, 1.2), (-2.0, -0.7, 3.1), (1.1, 0.2, -1.6)] {
            let at = At { up: [0.0, 1.0, 0.0], y: 0.0, yaw, pitch, roll };
            let seen = packet::eye::axes(&packet::Eye { yaw: yaw as f32, pitch: pitch as f32, roll: roll as f32, at: [0.0; 3], wide: 1.0 })[1];
            assert!(at.overhead().iter().zip(seen).all(|(a, b)| (a - f64::from(b)).abs() < 1e-6), "{:?} {seen:?}", at.overhead());
        }
    }

    #[test]
    fn a_chart_laid_anew_moves_nothing() {
        let mut chart = Chart::default();
        let mut at = At::on_chart(&chart, [2900.0, -400.0], 300.0, 0.7, 0.2, R);
        at = at.gone(&chart, [900.0, 0.0, 0.0], R);
        let looks = |c: &Chart, a: &At| along(&c.frame(a.up), a.look());
        let (was, up) = (looks(&chart, &at), at.up);
        chart.follow(&mut at, R);
        assert!(!chart.at_gate && at.up == up);
        assert!(length(chart.flat(at.up, R)) < 1e-3);
        let now = looks(&chart, &at);
        assert!((0..3).all(|i| (was[i] - now[i]).abs() < 1e-9), "{was:?} {now:?}");
    }
    #[test]
    fn round_the_world_and_back() {
        let mut chart = Chart::default();
        let from = At::on_chart(&chart, [0.0, 0.0], 1000.0, 0.0, 0.0, R);
        let (mut at, step) = (from, std::f64::consts::TAU * (R + 1000.0) / 20_000.0);
        for _ in 0..20_000 {
            at = at.flown(&chart, [0.0, 0.0, step], R);
            at.y = 1000.0;
            chart.follow(&mut at, R);
        }
        assert!(length(chart.flat(from.up, R)) < 4000.0 && at.pitch.abs() < 0.2, "{at:?}");
    }
    /// What was laid on a chart, moved as `Chart::moved` has it, lies where it would be laid on the next: within a millimetre over a tile, its
    /// middle 9 km from the old chart's on a planet of 1,000 km.
    #[test]
    fn a_tile_moved_onto_the_next_chart() {
        let r = 1_000_000.0;
        let from = Chart { turn: Chart::default().frame(unit([0.3, 0.8, -0.2])), at_gate: false };
        let mut at = At::on_chart(&from, [1400.0, 600.0], 300.0, 0.0, 0.0, r);
        let mut next = from;
        assert!(next.follow(&mut at, r));
        let middle = [-7000.0, 5500.0];
        let m = next.moved(&from, middle, r);
        for d in [[0.0, 0.0], [180.0, 180.0], [-180.0, 180.0], [180.0, -180.0], [-180.0, -180.0]] {
            let [x, z] = [middle[0] + d[0], middle[1] + d[1]];
            let laid = next.flat(from.way([x, z], r), r);
            let moved = moved_by(&m, [x, z]);
            assert!((laid[0] - moved[0]).hypot(laid[1] - moved[1]) < 1e-3, "{laid:?} {moved:?}");
        }
        assert_eq!(from.moved(&from, middle, r), [1.0, 0.0, 0.0, 0.0]);
    }
    #[test]
    fn a_place_and_its_way() {
        let chart = Chart { turn: Chart::default().frame(unit([0.3, 0.8, -0.2])), at_gate: false };
        let p = chart.flat(chart.way([1200.0, -3400.0], R), R);
        assert!((p[0] - 1200.0).abs() < 1e-6 && (p[1] + 3400.0).abs() < 1e-6);
    }
}
