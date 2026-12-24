//! The view from outside the jumper as it flies (docs/rust-plan/16-flying-better/03-the-outside-camera.md, "The camera asked for"): how it turns after it,
//! its bank as the rest; how far off it is, by its mode and by how much its speed widens it (`felt`); how low on the window the jumper is; over its feet as
//! it sets down. Beside the web game's following (`views`), which stays as it is. Pure.
use base::sums::{atan2, length, tan};

use crate::felt::Mode;
use crate::ship::{Q, V3, times, unit};
use crate::views::turn_of_way;

/// How far off the wheel sets it, m: the nearest, the farthest; how many times farther a notch; at first.
pub const WHEEL: [f64; 2] = [12.0, 90.0];
const NOTCH: f64 = 1.15;
pub const FAR: f64 = 22.0;
/// So many times as far hovering; how soon that is there as its mode changes, s.
const HOVERS: f64 = 0.7;
const MODE_TIME: f64 = 1.5;
/// So many times as much wider with its speed as from the seat (`Feeling::half_wider`): there the land close by says it, here only the view.
pub const WIDER: f64 = 2.0;
/// It turns after the jumper so many s behind, as that turns steadily; the place it looks from so much of that, by its own axes (its nose's rise, its yaw, its
/// roll): the jumper slides to the inside of its turns, most as it yaws (the owner, 2026-12-24).
pub const BEHIND: f64 = 0.45;
const PLACE: V3 = [2.0 / 3.0, 0.2, 2.0 / 3.0];
/// Under so little of it, rigid.
const RIGID: f64 = 0.03;
/// The jumper so far under the middle of the window, as a share of half its width.
const LOW: f64 = 0.14;
/// Going down it looks down by so much of how steeply, so far at the most, radians; from the first speed on, whole at the second, m/s.
const DOWN: [f64; 2] = [0.4, 10.0 * RAD];
const DOWN_FROM: [f64; 2] = [20.0, 45.0];
/// Hovering lower than this, m, it rises over the jumper to look at its feet, so far down, radians.
const LANDS: [f64; 2] = [15.0, 3.0];
const OVER_FEET: f64 = 26.0 * RAD;
/// Not so as it goes on over the ground: less from the first speed on, none at the second, m/s.
const PASSES: [f64; 2] = [2.0, 8.0];
const DOWN_TIME: f64 = 0.7;
const RAD: f64 = core::f64::consts::PI / 180.0;
const STILL: Q = [1.0, 0.0, 0.0, 0.0];

/// So many notches of the wheel farther (away from one: nearer).
pub fn wheeled(far: f64, notches: f64) -> f64 {
    (far * base::sums::power(NOTCH, notches)).clamp(WHEEL[0], WHEEL[1])
}

/// The view turning after the jumper, on a spring damped just enough: from still with no jerk, never past it. How it is turned from the jumper, in that one's
/// frame, so that nothing has to be put right as the chart moves under them; its own turning, in its own, radians a second.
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
    /// `dt` s on, the jumper turning so (in its own frame, radians a second): how the view is turned from it, and the place it looks from.
    pub fn step(&mut self, w: V3, comfort: f64, dt: f64) -> [Q; 2] {
        let time = BEHIND * comfort.clamp(0.0, 1.0);
        if time < RIGID {
            *self = Trail::with(w);
            return [STILL; 2];
        }
        let wn = 2.0 / time;
        let steps = (dt * 120.0).ceil().clamp(1.0, 12.0);
        let h = dt / steps;
        for _ in 0..steps as u32 {
            let off = way_of_turn(self.lag);
            self.w = [0, 1, 2].map(|k| self.w[k] - (wn * wn * off[k] + 2.0 * wn * self.w[k]) * h);
            self.lag = unit(times(times(turn_of_way(w.map(|v| -v * h)), self.lag), turn_of_way(self.w.map(|v| v * h))));
        }
        let off = way_of_turn(self.lag);
        [self.lag, turn_of_way([0, 1, 2].map(|k| off[k] * PLACE[k]))]
    }
}
/// A turn's way times its angle, radians: the short way round.
fn way_of_turn(q: Q) -> V3 {
    let v = [q[1], q[2], q[3]];
    let s = length(v);
    if s < 1e-12 {
        return [0.0; 3];
    }
    let by = 2.0 * atan2(if q[0] < 0.0 { -s } else { s }, q[0].abs()) / s;
    v.map(|c| c * by)
}

/// How the jumper goes: its mode; how it goes, in any frame, m/s, and how fast it sinks; how high it is over what is under it, m, where that is known.
#[derive(Clone, Copy, Debug)]
pub struct Going {
    pub mode: Mode,
    pub v: V3,
    pub sinks: f64,
    pub high: Option<f64>,
}
/// Eased on a spring damped just enough: where it is, its speed.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
struct Eased([f64; 2]);
impl Eased {
    fn to(&mut self, to: f64, time: f64, dt: f64) -> f64 {
        let [x, v] = self.0;
        let wn = 4.0 / time;
        let steps = (dt * 120.0).ceil().clamp(1.0, 12.0);
        let h = dt / steps;
        self.0 = (0..steps as u32).fold([x, v], |[x, v], _| {
            let v = v + (wn * wn * (to - x) - 2.0 * wn * v) * h;
            [x + v * h, v]
        });
        self.0[0]
    }
}
/// What it keeps from beat to beat.
#[derive(Clone, Copy, Debug, Default)]
pub struct Outside {
    begun: bool,
    times: Eased,
    down: Eased,
    feet: Eased,
}
/// How it is now: how far off, m; how high over the jumper, along the view's own up, m; how much farther down it looks, radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seen {
    pub far: f64,
    pub over: f64,
    pub down: f64,
}
impl Outside {
    /// A beat on, `dt` s: `far`, what the wheel set; half the view's own width and how much wider it is now, radians; `comfort`, how much
    /// the view moves with it, 0 to 1.
    pub fn step(&mut self, g: &Going, far: f64, [half, wider]: [f64; 2], comfort: f64, dt: f64) -> Seen {
        let c = comfort.clamp(0.0, 1.0);
        let times = if g.mode == Mode::Hover { HOVERS } else { 1.0 };
        let speed = length(g.v);
        let level = (speed * speed - g.sinks * g.sinks).max(0.0).sqrt();
        let within = |v: f64, [from, to]: [f64; 2]| ((v - from) / (to - from)).clamp(0.0, 1.0);
        let steep = atan2(g.sinks.max(0.0), level) * within(speed, DOWN_FROM);
        // (Over its feet as it comes down on them, not as it goes on low over the ground.)
        let feet = match g.high {
            Some(h) if g.mode == Mode::Hover => within(-h, LANDS.map(|v| -v)) * (1.0 - within(level, PASSES)),
            _ => 0.0,
        };
        let down = c * (DOWN[0] * steep).min(DOWN[1]);
        if !self.begun {
            *self = Outside { begun: true, times: Eased([times, 0.0]), down: Eased([down, 0.0]), feet: Eased([feet, 0.0]) };
        }
        let far = far * self.times.to(times, MODE_TIME, dt);
        let (down, feet) = (self.down.to(down, DOWN_TIME, dt), self.feet.to(feet, DOWN_TIME, dt));
        // (Nearer as it widens, so that the jumper is as large on the window, and as low; in its middle as one looks at its feet.)
        Seen { far: far * tan(half) / tan(half + wider), over: LOW * tan(half) * far * (1.0 - feet), down: down + OVER_FEET * feet }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HALF: f64 = 0.8;
    /// As it comes to be, going so, its view so much wider.
    fn rests(g: &Going, wider: f64, comfort: f64) -> Seen {
        let mut o = Outside::default();
        o.step(&ahead(Mode::Hover, 0.0), FAR, [HALF, 0.0], comfort, 0.01);
        (0..600).map(|_| o.step(g, FAR, [HALF, wider], comfort, 1.0 / 60.0)).last().unwrap_or(Seen { far: 0.0, over: 0.0, down: 0.0 })
    }
    fn ahead(mode: Mode, speed: f64) -> Going {
        Going { mode, v: [0.0, 0.0, speed], sinks: 0.0, high: None }
    }
    /// Nearer hovering than in flight; the jumper is as large on the window, and as low, however much wider its speed makes the view.
    #[test]
    fn the_jumper_keeps_its_size() {
        let hover = rests(&ahead(Mode::Hover, 0.0), 0.0, 1.0);
        assert!((hover.far - HOVERS * FAR).abs() < 1e-6);
        let on = |wider: f64| {
            let s = rests(&ahead(Mode::Flight, 1000.0), wider, 1.0);
            [1.0, s.over].map(|v| v / (s.far * tan(HALF + wider)))
        };
        let [plain, wide] = [on(0.0), on(5.0 * RAD)];
        assert!((plain[0] * FAR * tan(HALF) - 1.0).abs() < 1e-6 && (plain[1] - LOW).abs() < 1e-6, "{plain:?}");
        assert!((0..2).all(|k| (wide[k] / plain[k] - 1.0).abs() < 1e-6), "{wide:?}");
    }
    /// Steadily behind as the jumper turns, whichever way and its bank as the rest; the jumper then to the inside, as far as in the owner's video as
    /// it pulls, over twice as far as it yaws; from still with no jerk; as it stops turning, there without going past; with no comfort asked for, rigid.
    #[test]
    fn it_turns_after_the_jumper() {
        const DT: f64 = 1.0 / 60.0;
        for k in 0..3 {
            let mut w = [0.0; 3];
            w[k] = 60.0 * RAD;
            let mut t = Trail::with([0.0; 3]);
            let first = way_of_turn(t.step(w, 1.0, DT)[0])[k] / DT;
            assert!((first + w[k]).abs() < 0.15 * w[k], "it stays where it was at first: {first}");
            let [view, place] = (0..240).map(|_| t.step(w, 1.0, DT)).last().unwrap_or([STILL; 2]).map(|q| way_of_turn(q)[k]);
            assert!((view / (-BEHIND * w[k]) - 1.0).abs() < 0.03, "{k}: {view}");
            let slides = tan(place - view) / tan(HALF) / 2.0;
            let should = if k == 1 { 0.17..0.21 } else { 0.07..0.10 };
            assert!(should.contains(&slides), "{k}, of the window's width: {slides}");
            let after: Vec<f64> = (0..240).map(|_| way_of_turn(t.step([0.0; 3], 1.0, DT)[0])[k]).collect();
            assert!(after.iter().all(|v| *v < 1e-9) && after[239].abs() < 1e-4, "past it, or not there: {}", after[239]);
            assert_eq!(t.step(w, 0.0, DT), [STILL; 2]);
        }
    }
    /// Turning all ways at once, its bank the most, it is where a view of its own on the chart would be.
    #[test]
    fn it_turns_after_it_all_ways_at_once() {
        const DT: f64 = 1.0 / 120.0;
        let (mut t, mut q) = (Trail::with([0.0; 3]), STILL);
        let (mut own, mut own_w) = (STILL, [0.0; 3]);
        let wn = 2.0 / BEHIND;
        for i in 0..360 {
            let w = [0.6, 0.4, if i < 200 { 1.5 } else { -1.5 }];
            let to = way_of_turn(times([own[0], -own[1], -own[2], -own[3]], q));
            own_w = [0, 1, 2].map(|k| own_w[k] + (wn * wn * to[k] - 2.0 * wn * own_w[k]) * DT);
            (own, q) = (unit(times(own, turn_of_way(own_w.map(|v| v * DT)))), unit(times(q, turn_of_way(w.map(|v| v * DT)))));
            let seen = times(q, t.step(w, 1.0, DT)[0]);
            let off = way_of_turn(times([own[0], -own[1], -own[2], -own[3]], seen));
            assert!(length(off) < 1e-9, "{i}: {off:?}");
        }
    }
    /// It looks down as the jumper comes down, and at its feet, that in the window's middle, as it lands: not as it goes on low.
    #[test]
    fn it_looks_down_as_it_lands() {
        let dives = rests(&Going { sinks: 100.0, ..ahead(Mode::Flight, 140.0) }, 0.0, 1.0);
        assert!(dives.down > 0.9 * DOWN[1] && dives.down <= DOWN[1] + 1e-9, "{dives:?}");
        let lands = |high: f64, speed: f64| rests(&Going { high: Some(high), ..ahead(Mode::Hover, speed) }, 0.0, 0.0);
        assert!(lands(40.0, 0.0).down.abs() < 1e-9 && lands(9.0, 0.0).down > 10.0 * RAD);
        assert!((lands(1.0, 0.0).down - OVER_FEET).abs() < 1e-6 && lands(1.0, 0.0).over.abs() < 1e-6);
        assert!(lands(2.0, 10.0).down.abs() < 1e-9, "ahead, as it goes on low");
    }
    /// The wheel keeps to its two ends, and back to where it was by as many notches.
    #[test]
    fn the_wheel_goes_from_near_to_far() {
        assert!((wheeled(wheeled(FAR, 3.0), -3.0) - FAR).abs() < 1e-9);
        assert_eq!([wheeled(FAR, 90.0), wheeled(FAR, -90.0)], [WHEEL[1], WHEEL[0]]);
    }
}
