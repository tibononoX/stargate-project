//! A view turning after the jumper on a spring damped just enough, by each of its own axes as stiff as asked: from still with no jerk, never past it. The
//! view from outside (`outside`) and the one from its seats (`felt`) both turn by it.
use base::sums::{atan2, exp, length, power};

use crate::ship::{Q, V3, times, unit};
use crate::views::turn_of_way;

pub const STILL: Q = [1.0, 0.0, 0.0, 0.0];
/// Less behind than this, s, is rigid.
pub const RIGID: f64 = 0.03;

/// How hard the jumper turns is told late by so long, s: a view's stiffness, which goes by it, never jumps.
const SWELLS: f64 = 0.28;
pub fn swelled(turns: V3, w: V3, dt: f64) -> V3 {
    let k = 1.0 - exp(-dt / SWELLS);
    [0, 1, 2].map(|i| turns[i] + (w[i] - turns[i]) * k)
}
/// So many s behind, or so many fewer that at such a turning, radians a second, it is never farther than some `most` radians.
pub fn held_to(behind: f64, w: f64, most: f64) -> f64 {
    let over = behind * w.abs() / most;
    behind / power(1.0 + over * over * over, 1.0 / 3.0)
}

/// How it is turned from the jumper, in that one's frame, so that nothing has to be put right as the chart moves under them; its own turning, in its own,
/// radians a second.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Trail {
    lag: Q,
    w: V3,
}
impl Trail {
    /// Turning with it already.
    pub fn with(w: V3) -> Trail {
        Trail { lag: STILL, w }
    }
    /// `dt` s on, the jumper turning so (in its own frame, radians a second), the view `behind` it by so many s as that turns steadily, by its nose's rise,
    /// its yaw, its roll: how it is turned from it.
    pub fn step(&mut self, w: V3, behind: V3, dt: f64) -> Q {
        if behind.iter().all(|b| *b < RIGID) {
            *self = Trail::with(w);
            return STILL;
        }
        let wn = behind.map(|b| 2.0 / b.max(RIGID));
        let steps = (dt * 120.0).ceil().clamp(1.0, 12.0);
        let h = dt / steps;
        for _ in 0..steps as u32 {
            let off = way_of_turn(self.lag);
            self.w = [0, 1, 2].map(|k| self.w[k] - (wn[k] * wn[k] * off[k] + 2.0 * wn[k] * self.w[k]) * h);
            self.lag = unit(times(times(turn_of_way(w.map(|v| -v * h)), self.lag), turn_of_way(self.w.map(|v| v * h))));
        }
        self.lag
    }
    /// How it is turned from it now.
    pub fn lag(&self) -> Q {
        self.lag
    }
}
/// A turn's way times its angle, radians: the short way round.
pub fn way_of_turn(q: Q) -> V3 {
    let v = [q[1], q[2], q[3]];
    let s = length(v);
    if s < 1e-12 {
        return [0.0; 3];
    }
    let by = 2.0 * atan2(if q[0] < 0.0 { -s } else { s }, q[0].abs()) / s;
    v.map(|c| c * by)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Turning all ways at once, its bank the most, it is where a view of its own on the chart would be.
    #[test]
    fn it_turns_after_it_all_ways_at_once() {
        const DT: f64 = 1.0 / 120.0;
        const BEHIND: f64 = 0.45;
        let (mut t, mut q) = (Trail::with([0.0; 3]), STILL);
        let (mut own, mut own_w) = (STILL, [0.0; 3]);
        let wn = 2.0 / BEHIND;
        for i in 0..360 {
            let w = [0.6, 0.4, if i < 200 { 1.5 } else { -1.5 }];
            let to = way_of_turn(times([own[0], -own[1], -own[2], -own[3]], q));
            own_w = [0, 1, 2].map(|k| own_w[k] + (wn * wn * to[k] - 2.0 * wn * own_w[k]) * DT);
            (own, q) = (unit(times(own, turn_of_way(own_w.map(|v| v * DT)))), unit(times(q, turn_of_way(w.map(|v| v * DT)))));
            let seen = times(q, t.step(w, [BEHIND; 3], DT));
            let off = way_of_turn(times([own[0], -own[1], -own[2], -own[3]], seen));
            assert!(length(off) < 1e-9, "{i}: {off:?}");
        }
    }
}
