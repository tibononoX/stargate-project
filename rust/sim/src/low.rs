//! Flying low (docs/systems/flying-low.md): the floor the jumper keeps over, laid smooth over the tops of the land on its way (ticket 137). As it goes, the
//! land four seconds ahead is looked at once and remembered, stretch by stretch, where its way bends to; the floor comes level over each top in
//! time, gently over small bumps, as hard as it must over a hill. A wood's crowns are kept over as the land is (the owner, 2026-12-24: "Go over the
//! treetops"). Pure, and no memory asked: it is kept in the ship's `Body`.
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
/// How soon the bend of its way is believed, and how its speed grows, s; the most it is drawn round, radians, and the most its speed is taken to grow, m/s².
const BENDS: f64 = 0.1;
/// Turning by more than so much, radians a second, the woods straight ahead are looked at too: it may stop turning any time.
const TURNS: f64 = 0.05;
/// A stretch longer than this, m, has its land looked at in two places.
const LONG: f64 = 60.0;
const ROUND: f64 = 1.6;
const GROWS: f64 = 120.0;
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
/// Over crowns: so much of the height kept that a surprise may take (they are leaves), m, and so much before it is pushed as hard as its speed asks, their trunks
/// being near, a push that is all there in `SWELLS`; it goes for a crown no faster than slowing by so much, m/s², brings it level with it; the most it is pushed up for one, m/s², and near their
/// trunks so much more for each m/s. From under them it lifts out so fast at the most, m/s, pushed by so much, m/s²: as slow as the first of these, m/s;
/// from the second on, as over any crown.
const LEAVES: [f64; 2] = [5.0, 7.0];
const CALM: f64 = 8.0;
const PUSH: f64 = 12.0;
const HARDER: f64 = 0.6;
const SLOW: [f64; 2] = [25.0, 45.0];
const LIFTS: [f64; 2] = [12.0, 7.0];
/// The slowest it is reckoned to go, m/s (its nose straight up).
const SLOWEST: f64 = 10.0;

/// The top of the highest thing standing along the line from one place to another, as the land's height is told (a wood's crowns); nothing: minus infinity.
pub type Standing<'a> = &'a dyn Fn([f64; 2], [f64; 2]) -> f64;
/// What it keeps over, a beat: the land's height at a place (the sea's top over it), and under it now; what stands on it, if told; how high its belly is, and
/// how much it keeps over all that, m.
pub struct Over<'a> {
    pub land: &'a dyn Fn(f64, f64) -> f64,
    pub under: f64,
    pub stands: Option<Standing<'a>>,
    pub belly: f64,
    pub keeps: f64,
}

/// A stretch of its way: where it begins and how long it is, m on along it; its top: how far on, how high, and where that is from the ship, m ahead
/// and aside; the top of what stands along it (none: minus infinity).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Stretch {
    from: f64,
    long: f64,
    top: f64,
    high: f64,
    at: [f64; 2],
    crown: f64,
}
/// The land ahead, m on and aside: its height there; the top of what stands from one place to another.
type Seen<'a> = (&'a dyn Fn([f64; 2]) -> f64, &'a dyn Fn([f64; 2], [f64; 2]) -> f64);

/// The floor: how high it is under the ship, how fast it climbs, m/s, and its push, m/s²; the stretches ahead; how fast its way bends, radians a
/// second, and how fast its speed grows, m/s²; the stretch looked at last.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Floor {
    pub high: f64,
    pub climbs: f64,
    pub push: f64,
    ahead: [Stretch; MOST],
    held: usize,
    bends: f64,
    grows: f64,
    turn: usize,
}

/// How fast it goes over the land, m/s, and which way.
fn way_of(v: V3) -> (f64, [f64; 2]) {
    let fast = v[0].hypot(v[2]);
    (fast.max(SLOWEST), if fast > 0.0 { [v[0] / fast, v[2] / fast] } else { [0.0, 1.0] })
}

impl Floor {
    /// The floor `dt` s on, the ship at `at`, going at `v`. `None`: too high for the land to matter.
    pub fn beat(was: Option<Floor>, at: V3, v: V3, o: &Over, dt: f64) -> Option<Floor> {
        let (under, here) = (o.under, [at[0], at[2]]);
        if at[1] - under > HIGH {
            return None;
        }
        // (Begun over the crowns, it is laid on them; begun among their trunks, under where it is.)
        let crown = o.stands.map_or(f64::NEG_INFINITY, |s| s(here, here));
        let high = if crown > o.belly { under.max(o.belly - o.keeps) } else { under.max(crown) };
        let new = Floor { high, climbs: 0.0, push: 0.0, ahead: [Stretch::default(); MOST], held: 0, bends: 0.0, grows: 0.0, turn: 0 };
        let mut f = was.unwrap_or(new);
        let (fast, way) = way_of(v);
        let place = |[on, aside]: [f64; 2]| [at[0] + way[0] * on - way[1] * aside, at[2] + way[1] * on + way[0] * aside];
        let land = |to: [f64; 2]| {
            let [x, z] = place(to);
            (o.land)(x, z)
        };
        f.look(fast, (&land, &|a, b| o.stands.map_or(f64::NEG_INFINITY, |s| s(place(a), place(b)))));
        let among = if crown > o.belly { ((SLOW[1] - fast) / (SLOW[1] - SLOW[0])).clamp(0.0, 1.0) } else { 0.0 };
        f.lay(fast, (under, crown, among), dt);
        Some(f)
    }
    /// How fast it climbs once the ship has answered, `s` s on.
    pub fn climbs_in(&self, s: f64) -> f64 {
        self.climbs + self.push * s
    }
    /// The ship gone on for `dt` s, from one speed to another: the stretches as they lie from it now.
    pub fn gone(&mut self, v: V3, now: V3, dt: f64) {
        let ((fast, a), (then, b)) = (way_of(v), way_of(now));
        let turned = (a[0] * b[1] - a[1] * b[0]).atan2(a[0] * b[0] + a[1] * b[1]);
        self.bends += ((turned / dt.max(1e-6)).clamp(-ROUND, ROUND) - self.bends) * (dt / BENDS).min(1.0);
        self.grows += (((then - fast) / dt.max(1e-6)).clamp(0.0, GROWS) - self.grows) * (dt / BENDS).min(1.0);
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
    fn look(&mut self, fast: f64, (land, stands): Seen) {
        // (As far as it comes in that time, its speed growing as it does.)
        let reach = fast * AHEAD + 0.5 * self.grows * AHEAD * AHEAD;
        let (long, mut left) = (reach / STRETCHES, LOOKS);
        for _ in 0..self.held {
            if left <= 1 {
                break;
            }
            self.turn = (self.turn + 1) % self.held;
            let e = self.ahead[self.turn];
            let to = self.place(fast, e.top);
            if e.top >= 0.0 && (to[0] - e.at[0]).hypot(to[1] - e.at[1]) > BESIDE[0] + BESIDE[1] * e.top {
                self.ahead[self.turn] = Stretch { high: land(to), at: to, crown: self.crown(fast, [e.from, e.long], stands), ..e };
                left -= 1;
            }
        }
        for s in NEARS {
            let on = fast * s;
            if let Some(k) = self.ahead[..self.held].iter().position(|e| on >= e.from && on < e.from + e.long) {
                self.raise(k, on, self.place(fast, on), land);
                // (A wood may have come since it was first looked at.)
                self.ahead[k].crown = self.crown(fast, [self.ahead[k].from, self.ahead[k].long], stands);
            }
        }
        if self.held == MOST && self.ahead[MOST - 1].from + self.ahead[MOST - 1].long <= reach {
            self.join(long);
        }
        while left > 0 && self.held < MOST {
            let from = self.ahead[..self.held].last().map_or(0.0, |l| l.from + l.long);
            if from > reach {
                break;
            }
            let at = self.place(fast, from);
            self.ahead[self.held] = Stretch { from, long, top: from, high: land(at), at, crown: self.crown(fast, [from, long], stands) };
            (self.held, left) = (self.held + 1, left - 1);
            if long > LONG {
                let on = from + 0.5 * long;
                self.raise(self.held - 1, on, self.place(fast, on), land);
            }
        }
        if left > 0
            && let Some(k) = self.held.checked_sub(1)
            && (self.ahead[k].from..self.ahead[k].from + self.ahead[k].long).contains(&reach)
        {
            self.raise(k, reach, self.place(fast, reach), land);
        }
    }
    /// Two stretches one after another made one, wherever that is no longer than one is now: those it looked at while it went slowly are short, and would
    /// leave no room for what comes into reach as its speed grows.
    fn join(&mut self, long: f64) {
        let mut n = 1;
        for k in 1..self.held {
            let (a, b) = (self.ahead[n - 1], self.ahead[k]);
            if a.long + b.long <= long {
                let h = if b.high > a.high || a.top <= 0.0 { b } else { a };
                self.ahead[n - 1] = Stretch { from: a.from, long: a.long + b.long, crown: a.crown.max(b.crown), ..h };
            } else {
                (self.ahead[n], n) = (b, n + 1);
            }
        }
        self.held = n;
    }
    /// The top of what stands along its way, from so far on for so long; turning, straight ahead too.
    fn crown(&self, fast: f64, [from, long]: [f64; 2], stands: &dyn Fn([f64; 2], [f64; 2]) -> f64) -> f64 {
        let top = stands(self.place(fast, from), self.place(fast, from + long));
        if self.bends.abs() > TURNS { top.max(stands([from, 0.0], [from + long, 0.0])) } else { top }
    }
    /// The `k`th stretch as high as the land is so far on, if that is higher, or its top is passed.
    fn raise(&mut self, k: usize, on: f64, at: [f64; 2], land: &dyn Fn([f64; 2]) -> f64) {
        let high = land(at);
        if high > self.ahead[k].high || self.ahead[k].top <= 0.0 {
            (self.ahead[k].top, self.ahead[k].high, self.ahead[k].at) = (on, high, at);
        }
    }
    /// The floor laid on: over each top in time, level there, or climbing on to a higher one behind it. `under`: the ground there; the top of what stands
    /// there, and how far it is among their trunks, slowly, 0 to 1.
    fn lay(&mut self, fast: f64, (under, crown, among): (f64, f64, f64), dt: f64) {
        let ahead = &self.ahead[..self.held];
        let mut tops = [[0.0, under]; 2 * MOST + 1];
        let mut n = 1;
        for e in ahead.iter().filter(|e| e.top > 0.0) {
            tops[n] = [e.top / fast, e.high];
            n += 1;
        }
        let Asks { mut climb, tall, mut must, at_once } = self.asks(&tops[..n], None);
        let mut most = GENTLE + tall + (climb - self.climbs).abs();
        if crown > under || ahead.iter().any(|e| e.crown > f64::NEG_INFINITY) {
            // (The same with the crowns, each kept over from where its stretch begins, the land's top beside it: a tree at the foot of a slope is lower than
            // the slope's own top. For them it climbs more calmly than the land has it climb.)
            let grows = self.grows;
            let soon = |on: f64| 2.0 * on / (fast + (fast * fast + 2.0 * grows * on).sqrt());
            let (mut leaves, hard) = ([crown > under; 2 * MOST + 1], PUSH + HARDER * fast);
            (tops[0], n) = ([0.0, under.max(crown)], 1);
            for e in ahead {
                for (leaf, top) in [(true, [soon(e.from.max(0.0)), e.crown]), (false, [soon(e.top.max(0.0)), e.high])] {
                    if if leaf { e.crown > f64::NEG_INFINITY } else { e.top > 0.0 } {
                        (tops[n], leaves[n]) = (top, leaf);
                        n += 1;
                    }
                }
            }
            let c = self.asks(&tops[..n], Some((&leaves[..n], climb.max(0.0), among, hard)));
            if c.climb > climb {
                let all = GENTLE + c.tall + (c.climb - self.climbs).abs();
                let calm = PUSH + (LIFTS[1] - PUSH) * among;
                most = if c.climb > self.climbs { all.min(if climb > self.climbs { calm.max(most) } else { calm }) } else { all };
                climb = c.climb;
            }
            must = must.max(c.must.min(self.push.max(0.0) + hard / SWELLS * dt));
        }
        let more = most / SWELLS * dt;
        let push = ((climb - self.climbs) / TAKES).clamp(-most, most);
        // (What it must do lasts no longer than it must.)
        let was = self.push.clamp(-most, most);
        self.push = (was + (push - was).clamp(-more, more)).max(if must < 0.0 { must * DOWN } else { must });
        if at_once > self.climbs {
            (self.climbs, self.push) = (at_once, self.push.max(0.0));
        }
        self.high += (self.climbs + 0.5 * self.push * dt) * dt;
        self.climbs += self.push * dt;
    }
    /// What these tops ask of it (each how soon, s, and how high): of the land's, all; of the crowns among them, by `leaves` (which they are; how fast the
    /// land has it climb; how far it is among their trunks; the most it is pushed near them), theirs alone.
    fn asks(&self, tops: &[[f64; 2]], leaves: Option<(&[bool], f64, f64, f64)>) -> Asks {
        let steep = |a: [f64; 2], b: [f64; 2]| (b[1] - a[1]) / (b[0] - a[0]).max(0.004);
        let (n, none) = (tops.len(), f64::NEG_INFINITY);
        let mut asks = Asks { climb: none, tall: 0.0, must: none, at_once: none };
        for (i, &top) in tops.iter().enumerate().filter(|(i, _)| leaves.is_none_or(|l| l.0[*i])) {
            let (soon, over) = (top[0].max(NEAR), top[1] - self.high);
            let mean = over / soon;
            // (The last one: the land goes on as it came.)
            let on = if i + 1 == n { if n > 1 { steep(tops[n.saturating_sub(4)], top) } else { 0.0 } } else { tops[i + 1..n].iter().map(|&t| steep(top, t)).fold(none, f64::max) };
            let climb = 2.0 * mean - on.max(mean.min(0.0)).min(mean.max(0.0));
            if let Some((_, land, among, hard)) = leaves {
                let calm = land + (2.0 * CALM * over.max(0.0)).sqrt().min(if among > 0.0 { LIFTS[0] / among } else { f64::INFINITY });
                asks.climb = asks.climb.max(if over > 0.0 { climb.min(calm) } else { climb });
                let must = |gives: f64| (1.0 - among) * 2.0 * (over - gives - self.climbs * top[0]) / top[0].max(LATE).powi(2) - among * PUSH;
                asks.must = asks.must.max(must(LEAVES[0]).min(PUSH)).max(must(LEAVES[1]).min(hard));
            } else {
                asks.climb = asks.climb.max(climb);
                if top[0] < LATE {
                    asks.at_once = asks.at_once.max((over - GIVES) / top[0].max(SUDDEN));
                } else {
                    asks.must = asks.must.max(2.0 * (over - GIVES - self.climbs * top[0]) / (top[0] * top[0]));
                }
            }
            asks.tall = asks.tall.max(over.abs());
        }
        asks
    }
}
/// What the tops ahead ask of the floor: how fast it should climb, how far the tallest is from it, the push it must have, and how fast it must climb at once.
struct Asks {
    climb: f64,
    tall: f64,
    must: f64,
    at_once: f64,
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
            let mut f = Floor::beat(floor, at, v, &Over { land: &peak, under: 0.0, stands: None, belly: at[1], keeps: 7.0 }, 0.01).expect("near the land");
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
