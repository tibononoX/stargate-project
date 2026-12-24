//! Flying low (docs/systems/flying-low.md): the floor the jumper keeps over, laid smooth over the tops of the land on its way (ticket 137). As it goes, the
//! land four seconds ahead is looked at once and remembered, stretch by stretch, where its way bends to; the floor comes level over each top in
//! time, gently over small bumps, as hard as it must over a hill. Pure, and no memory asked: it is kept in the ship's `Body`.
use base::sums::{cos, sin};

use crate::ship::V3;

/// How far ahead it looks, s, and in how many stretches; the most it holds (it slows: those ahead come nearer); how many looks a beat, but for what
/// is under it and near it (`NEARS`).
const AHEAD: f64 = 4.0;
const STRETCHES: f64 = 14.0;
const MOST: usize = 20;
const LOOKS: usize = 3;
/// All of the ground is looked at again as it comes so near, s ahead: far off the land at hand is coarse, and its way may have bent.
const NEARS: [f64; 2] = [0.5, 1.2];
/// A stretch is looked at again once its way passes so far beside it: m, and a share of how far it is.
const BESIDE: [f64; 2] = [3.0, 0.06];
/// How soon the bend of its way is believed, s; the most it is drawn round, radians.
const BENDS: f64 = 0.1;
const ROUND: f64 = 1.6;
/// How soon it takes the speed it needs, s; the nearest a top is reckoned with, s; its push over small bumps, m/s², and so much more for each metre of
/// the tallest; how soon that push is all there, s; so much of the height kept that a surprise may take before it is pushed as hard as it must, m,
/// however near that is, s.
const TAKES: f64 = 0.5;
const NEAR: f64 = 0.6;
const GENTLE: f64 = 3.0;
const SWELLS: f64 = 0.2;
const GIVES: f64 = 2.0;
const SUDDEN: f64 = 0.3;
/// A top seen as late as this, s, is climbed to at once, not by a push; and it comes down again no more than so many times quicker than the gentlest arc that
/// clears what is ahead.
const LATE: f64 = 0.7;
const DOWN: f64 = 2.0;
/// Over the land by more, m, nothing is looked at: no land climbs so far in four seconds.
pub const HIGH: f64 = 3000.0;
/// The slowest it is reckoned to go, m/s (its nose straight up).
const SLOWEST: f64 = 10.0;

/// A stretch of its way: where it begins and how long it is, m on along it; its top: how far on, how high, and where that is from the ship, m ahead
/// and aside.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Stretch {
    from: f64,
    long: f64,
    top: f64,
    high: f64,
    at: [f64; 2],
}

/// The floor: how high it is under the ship, how fast it climbs, m/s, and its push, m/s²; the stretches ahead; how fast its way bends, radians a
/// second; the stretch looked at last.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Floor {
    pub high: f64,
    pub climbs: f64,
    pub push: f64,
    ahead: [Stretch; MOST],
    held: usize,
    bends: f64,
    turn: usize,
}

/// How fast it goes over the land, m/s, and which way.
fn way_of(v: V3) -> (f64, [f64; 2]) {
    let fast = v[0].hypot(v[2]);
    (fast.max(SLOWEST), if fast > 0.0 { [v[0] / fast, v[2] / fast] } else { [0.0, 1.0] })
}

impl Floor {
    /// The floor `dt` s on, the ship at `at`, going at `v`, over ground `under` m high. `None`: too high for the land to matter.
    pub fn beat(was: Option<Floor>, at: V3, v: V3, (land, under): (&dyn Fn(f64, f64) -> f64, f64), dt: f64) -> Option<Floor> {
        if at[1] - under > HIGH {
            return None;
        }
        let new = Floor { high: under, climbs: 0.0, push: 0.0, ahead: [Stretch::default(); MOST], held: 0, bends: 0.0, turn: 0 };
        let mut f = was.unwrap_or(new);
        let (fast, way) = way_of(v);
        f.look(fast, &|[on, aside]| land(at[0] + way[0] * on - way[1] * aside, at[2] + way[1] * on + way[0] * aside));
        f.lay(fast, under, dt);
        Some(f)
    }
    /// How fast it climbs once the ship has answered, `s` s on.
    pub fn climbs_in(&self, s: f64) -> f64 {
        self.climbs + self.push * s
    }
    /// The ship gone on for `dt` s, from one speed to another: the stretches as they lie from it now.
    pub fn gone(&mut self, v: V3, now: V3, dt: f64) {
        let ((fast, a), (_, b)) = (way_of(v), way_of(now));
        let turned = (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]);
        self.bends += ((turned / dt.max(1e-6)).clamp(-ROUND, ROUND) - self.bends) * (dt / BENDS).min(1.0);
        let (on, c, s) = (fast * dt, cos(turned), sin(turned));
        for e in &mut self.ahead[..self.held] {
            let [x, z] = [e.at[0] - on, e.at[1]];
            (e.from, e.top, e.at) = (e.from - on, e.top - on, [x * c + z * s, z * c - x * s]);
        }
        let past = self.ahead[..self.held].iter().take_while(|e| e.from + e.long < 0.0).count();
        self.ahead.copy_within(past..self.held, 0);
        self.held -= past;
    }
    /// Where its way is `on` m along it, bending as it does: ahead, and aside.
    fn place(&self, fast: f64, on: f64) -> [f64; 2] {
        let round = (self.bends / fast * on).clamp(-ROUND, ROUND);
        if round.abs() < 1e-4 { [on, 0.5 * round * on] } else { [sin(round) / round * on, (1.0 - cos(round)) / round * on] }
    }
    /// The land ahead looked at: what its way no longer goes over again, a few a beat in their turn; what is near once more; and what comes into reach.
    fn look(&mut self, fast: f64, land: &dyn Fn([f64; 2]) -> f64) {
        let (reach, long, mut left) = (fast * AHEAD, fast * AHEAD / STRETCHES, LOOKS);
        for _ in 0..self.held {
            if left <= 1 {
                break;
            }
            self.turn = (self.turn + 1) % self.held;
            let e = self.ahead[self.turn];
            let to = self.place(fast, e.top);
            if e.top >= 0.0 && (to[0] - e.at[0]).hypot(to[1] - e.at[1]) > BESIDE[0] + BESIDE[1] * e.top {
                self.ahead[self.turn] = Stretch { high: land(to), at: to, ..e };
                left -= 1;
            }
        }
        for s in NEARS {
            let on = fast * s;
            if let Some(k) = self.ahead[..self.held].iter().position(|e| on >= e.from && on < e.from + e.long) {
                self.raise(k, on, self.place(fast, on), land);
            }
        }
        while left > 0 && self.held < MOST {
            let from = self.ahead[..self.held].last().map_or(0.0, |l| l.from + l.long);
            if from > reach {
                break;
            }
            let at = self.place(fast, from);
            self.ahead[self.held] = Stretch { from, long, top: from, high: land(at), at };
            (self.held, left) = (self.held + 1, left - 1);
        }
        if left > 0
            && let Some(k) = self.held.checked_sub(1)
            && (self.ahead[k].from..self.ahead[k].from + self.ahead[k].long).contains(&reach)
        {
            self.raise(k, reach, self.place(fast, reach), land);
        }
    }
    /// The `k`th stretch as high as the land is so far on, if that is higher, or its top is passed.
    fn raise(&mut self, k: usize, on: f64, at: [f64; 2], land: &dyn Fn([f64; 2]) -> f64) {
        let high = land(at);
        if high > self.ahead[k].high || self.ahead[k].top <= 0.0 {
            (self.ahead[k].top, self.ahead[k].high, self.ahead[k].at) = (on, high, at);
        }
    }
    /// The floor laid on: over each top in time, level there, or climbing on to a higher one behind it.
    fn lay(&mut self, fast: f64, under: f64, dt: f64) {
        let mut tops = [[0.0, under]; MOST + 1];
        let mut n = 1;
        for e in self.ahead[..self.held].iter().filter(|e| e.top > 0.0) {
            tops[n] = [e.top / fast, e.high];
            n += 1;
        }
        let steep = |a: [f64; 2], b: [f64; 2]| (b[1] - a[1]) / (b[0] - a[0]).max(0.004);
        let (mut asks, mut must, mut tall, mut at_once) = (f64::NEG_INFINITY, f64::NEG_INFINITY, 0.0_f64, f64::NEG_INFINITY);
        for (i, &top) in tops[..n].iter().enumerate() {
            let (soon, over) = (top[0].max(NEAR), top[1] - self.high);
            let mean = over / soon;
            // (The last one: the land goes on as it came.)
            let on = if i + 1 == n {
                if n > 1 { steep(tops[n.saturating_sub(4)], top) } else { 0.0 }
            } else {
                tops[i + 1..n].iter().map(|&t| steep(top, t)).fold(f64::NEG_INFINITY, f64::max)
            };
            asks = asks.max(2.0 * mean - on.max(mean.min(0.0)).min(mean.max(0.0)));
            if top[0] < LATE {
                at_once = at_once.max((over - GIVES) / top[0].max(SUDDEN));
            } else {
                must = must.max(2.0 * (over - GIVES - self.climbs * top[0]) / (top[0] * top[0]));
            }
            tall = tall.max(over.abs());
        }
        let most = GENTLE + tall + (asks - self.climbs).abs();
        let more = most / SWELLS * dt;
        let push = ((asks - self.climbs) / TAKES).clamp(-most, most);
        // (What it must do lasts no longer than it must.)
        let was = self.push.clamp(-most, most);
        self.push = (was + (push - was).clamp(-more, more)).max(if must < 0.0 { must * DOWN } else { must });
        if at_once > self.climbs {
            (self.climbs, self.push) = (at_once, self.push.max(0.0));
        }
        self.high += (self.climbs + 0.5 * self.push * dt) * dt;
        self.climbs += self.push * dt;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A top stays where it stands in the world as the ship goes on, turns, and is turned at once by what it strikes.
    #[test]
    fn a_top_stays_where_it_is() {
        let peak = |x: f64, z: f64| 30.0 * (1.0 - (x - 4.0).hypot(z - 150.0) / 40.0).max(0.0);
        let (mut at, mut v) = ([0.0, 9.0, 0.0], [0.0, 0.0, 60.0]);
        let mut floor = None;
        let there = |f: &Floor, at: V3, v: V3| {
            let (_, way) = way_of(v);
            f.ahead[..f.held].iter().map(|e| (peak(at[0] + way[0] * e.at[0] - way[1] * e.at[1], at[2] + way[1] * e.at[0] + way[0] * e.at[1]) - e.high).abs()).fold(0.0, f64::max)
        };
        for k in 0..180 {
            let mut f = Floor::beat(floor, at, v, (&peak, 0.0), 0.01).expect("near the land");
            assert!(there(&f, at, v) < 0.5, "beat {k}: {}", there(&f, at, v));
            let turn = if k == 90 { 0.8 } else { 0.004 };
            let now = [v[0] * cos(turn) + v[2] * sin(turn), 0.0, v[2] * cos(turn) - v[0] * sin(turn)];
            if k == 90 {
                f.gone(v, now, 0.0);
            } else {
                f.gone(v, now, 0.01);
                at = [at[0] + v[0] * 0.01, 9.0, at[2] + v[2] * 0.01];
            }
            assert!(there(&f, at, now) < 0.5, "gone on, beat {k}: {}", there(&f, at, now));
            (v, floor) = (now, Some(f));
        }
    }
}
