//! The view from outside the jumper as it flies (docs/rust-plan/16-flying-better/03-the-outside-camera.md, "The camera asked for"): how it turns after it,
//! its bank as the rest; how far off it is, by its mode and by how much its speed widens it (`felt`); how low on the window the jumper is; over its feet as
//! it sets down. Beside the web game's following (`views`), which stays as it is. Pure.
use base::sums::{atan2, cos, length, sin, tan};

use crate::felt::Mode;
use crate::ship::{Q, V3, dot};
use crate::trail::{RIGID, STILL, Trail, held_to, swelled, way_of_turn};
use crate::views::{sprung, turn_of_way};

/// How far off the wheel sets it, m: the nearest, the farthest; how many times farther a notch; at first.
pub const WHEEL: [f64; 2] = [12.0, 90.0];
const NOTCH: f64 = 1.15;
pub const FAR: f64 = 22.0;
/// So many times as far hovering; how soon that is there as its mode changes, s.
const HOVERS: f64 = 0.7;
const MODE_TIME: f64 = 1.5;
/// So many times as much wider with its speed as from the seat (`Feeling::half_wider`): there the land close by says it, here only the view.
pub const WIDER: f64 = 2.0;
/// It turns after the jumper so many s behind it, by its nose's rise and its yaw: as that hardly turns, and in a real turn, half of the way there at so many
/// radians a second; its roll by so many always. So the jumper goes over to the side it turns to, up or down, before the view comes round after it (the owner,
/// 2026-12-24: "the jumper doesn't move enough to the sides ... same for pitch and up/down").
const BEHIND: [f64; 2] = [0.65, 1.7];
const TURNS: f64 = 6.0 * RAD;
const BANKS: f64 = 0.45;
/// Never farther behind than some of these, radians, its nose going down and up, its yaw: or the jumper would leave the window.
const MOST: [[f64; 2]; 2] = [[16.0 * RAD, 23.0 * RAD], [38.0 * RAD; 2]];
/// The place it looks from: so much of how far the view is behind, and that so much later, s ("we can see it's yaw too early"); of its roll, so much, at once.
const SEEN: f64 = 0.13;
const LATE: f64 = 1.1;
const PLACE_ROLLS: f64 = 2.0 / 3.0;
/// The jumper so far under the middle of the window, as a share of half its width.
const LOW: f64 = 0.14;
/// Hovering lower than this, m, and sinking faster than this, whole at the second, m/s, it rises over the jumper to look at its feet, so far down, radians: as it
/// really comes down to land, no other time (the owner, 2026-12-24: "default camera looks too much down").
const LANDS: [f64; 2] = [12.0, 3.0];
const SINKS: [f64; 2] = [0.15, 0.7];
const OVER_FEET: f64 = 16.0 * RAD;
/// Not so as it goes on over the ground: less from the first speed on, none at the second, m/s.
const PASSES: [f64; 2] = [2.0, 8.0];
const DOWN_TIME: f64 = 1.4;
const RAD: f64 = core::f64::consts::PI / 180.0;

/// So many notches of the wheel farther (away from one: nearer).
pub fn wheeled(far: f64, notches: f64) -> f64 {
    (far * base::sums::power(NOTCH, notches)).clamp(WHEEL[0], WHEEL[1])
}

/// Turned round the jumper by hand from where it is (round it, down; radians), so much more: round it with no end; up to straight over it and down to straight
/// under it, where it stops, never upside down (the owner, 2026-12-24: "Orbit view shouldn't be fully free on pitch ... stop it when it reaches the top").
pub fn orbited([yaw, pitch]: [f64; 2], [right, down]: [f64; 2]) -> [f64; 2] {
    // (Its yaw is to port: the hand to the right turns the view to its right, as on foot and as in the web game.)
    let yaw = yaw - right;
    [atan2(sin(yaw), cos(yaw)), (pitch + down).clamp(-STEEPEST, STEEPEST)]
}
/// Straight over it or under it, all but a degree, radians.
pub const STEEPEST: f64 = 89.0 * RAD;
/// Turned by hand from one way round the jumper to another, the ground in the way: `over`, how high the eye of a way is over the least it may be, m. Where it would go
/// under that it stays as high as it was, going round it alone; left under it as the jumper comes down, it is pushed out, up the side it is on.
pub fn held_over(from: [f64; 2], to: [f64; 2], over: impl Fn([f64; 2]) -> f64, dt: f64) -> [f64; 2] {
    let there = over(to);
    let at = if there < 0.0 && to[1] != from[1] && there < over(from) { [to[0], from[1]] } else { to };
    if sin(at[1]) > -UNDER || over(at) > -UNDER {
        return at;
    }
    let up = if over([at[0], at[1] + 0.02]) >= over([at[0], at[1] - 0.02]) { PUSHES } else { -PUSHES };
    orbited(at, [0.0, up * dt])
}
/// Looking up at it from under it by more than this (the sine), and the eye so far under the least, m, it is pushed out, so many radians a second.
pub const UNDER: f64 = 0.15;
const PUSHES: f64 = 2.0;
/// Where a view looks and its port, its eye moved from where it was round the jumper's middle to where it is (both from that middle: over a hill between, off the
/// ground): turned as far as the way to the middle is, so that the jumper stays where it was on the window, whether the eye is behind it, over it or under it.
pub fn kept_on(ways: [V3; 2], was: V3, is: V3) -> [V3; 2] {
    let long = length(was) * length(is);
    let cross = |a: V3, b: V3| [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]];
    let (w, round) = (1.0 + dot(was, is) / long.max(1e-9), cross(was, is).map(|c| c / long.max(1e-9)));
    // (Right across it: no way round is shorter than another.)
    if long < 1e-9 || w < 1e-6 {
        return ways;
    }
    ways.map(|v| {
        let once = cross(round, v);
        let twice = cross(round, once);
        [0, 1, 2].map(|k| v[k] + once[k] + twice[k] / w)
    })
}
/// Free view let go: back behind it and level (the owner, 2026-12-28: "the views should recenter when letting go of it, in external and internal views"), standing
/// or going, `dt` s on: how far round and down it is turned and how fast that goes, on a spring damped just enough, from still, the short way, in under a second.
pub fn back_behind(at: [f64; 2], v: [f64; 2], dt: f64) -> ([f64; 2], [f64; 2]) {
    let steps = (dt * 120.0).ceil().clamp(1.0, 12.0);
    let (mut x, mut w) = ([at[0], at[1], 0.0], [v[0], v[1], 0.0]);
    for _ in 0..steps as u32 {
        (x, w) = sprung(x, w, [0.0; 3], HOMES, dt / steps);
    }
    if x.iter().chain(&w).all(|a| a.abs() < 1e-3) { ([0.0; 2], [0.0; 2]) } else { ([x[0], x[1]], [w[0], w[1]]) }
}
/// Its spring's pace, a second.
const HOMES: f64 = 6.0;

/// How the view turns after the jumper and the place it looks from does: the jumper goes over to the side it turns to, and its own turn is seen later.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Slides {
    trail: Trail,
    /// How it turns, told late; how much of its turn is seen, and how fast that grows.
    turns: V3,
    seen: V3,
    seen_v: V3,
}
impl Slides {
    /// Turning with it already.
    pub fn with(w: V3) -> Slides {
        Slides { trail: Trail::with(w), turns: w, seen: [0.0; 3], seen_v: [0.0; 3] }
    }
    /// `dt` s on, the jumper turning so (in its own frame, radians a second): how the view is turned from it, and the place it looks from.
    pub fn step(&mut self, w: V3, comfort: f64, dt: f64) -> [Q; 2] {
        let c = comfort.clamp(0.0, 1.0);
        if c * BANKS < RIGID {
            *self = Slides::with(w);
            return [STILL; 2];
        }
        self.turns = swelled(self.turns, w, dt);
        let lag = self.trail.step(w, [behind(0, self.turns[0]) * c, behind(1, self.turns[1]) * c, BANKS * c], dt);
        let off = way_of_turn(lag);
        (self.seen, self.seen_v) = sprung(self.seen, self.seen_v, [SEEN * off[0], SEEN * off[1], 0.0], 2.0 / LATE, dt);
        [lag, turn_of_way([self.seen[0], self.seen[1], PLACE_ROLLS * off[2]])]
    }
}
/// How many s behind the view is by one of its axes (0: its nose's rise, 1: its yaw), the jumper turning so by it, radians a second.
fn behind(axis: usize, w: f64) -> f64 {
    let [least, real] = BEHIND;
    let much = w * w / (w * w + TURNS * TURNS);
    held_to(least + (real - least) * much, w, MOST[axis][usize::from(w < 0.0)])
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
    /// A beat on, `dt` s: `far`, what the wheel set; half the view's own width and how much wider it is now, radians.
    pub fn step(&mut self, g: &Going, far: f64, [half, wider]: [f64; 2], dt: f64) -> Seen {
        let times = if g.mode == Mode::Hover { HOVERS } else { 1.0 };
        let speed = length(g.v);
        let level = (speed * speed - g.sinks * g.sinks).max(0.0).sqrt();
        let within = |v: f64, [from, to]: [f64; 2]| ((v - from) / (to - from)).clamp(0.0, 1.0);
        // (Over its feet as it comes down on them, not as it stands there, nor goes on low over the ground.)
        let feet = match g.high {
            Some(h) if g.mode == Mode::Hover => within(-h, LANDS.map(|v| -v)) * within(g.sinks, SINKS) * (1.0 - within(level, PASSES)),
            _ => 0.0,
        };
        if !self.begun {
            *self = Outside { begun: true, times: Eased([times, 0.0]), feet: Eased([feet, 0.0]) };
        }
        let far = far * self.times.to(times, MODE_TIME, dt);
        let feet = self.feet.to(feet, DOWN_TIME, dt);
        // (Nearer as it widens, so that the jumper is as large on the window, and as low; in its middle as one looks at its feet.)
        Seen { far: far * tan(half) / tan(half + wider), over: LOW * tan(half) * far * (1.0 - feet), down: OVER_FEET * feet }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const HALF: f64 = 0.8;
    /// As it comes to be, going so, its view so much wider.
    fn rests(g: &Going, wider: f64) -> Seen {
        let mut o = Outside::default();
        o.step(&ahead(Mode::Hover, 0.0), FAR, [HALF, 0.0], 0.01);
        (0..600).map(|_| o.step(g, FAR, [HALF, wider], 1.0 / 60.0)).last().unwrap_or(Seen { far: 0.0, over: 0.0, down: 0.0 })
    }
    fn ahead(mode: Mode, speed: f64) -> Going {
        Going { mode, v: [0.0, 0.0, speed], sinks: 0.0, high: None }
    }
    /// Nearer hovering than in flight; the jumper is as large on the window, and as low, however much wider its speed makes the view.
    #[test]
    fn the_jumper_keeps_its_size() {
        let hover = rests(&ahead(Mode::Hover, 0.0), 0.0);
        assert!((hover.far - HOVERS * FAR).abs() < 1e-6);
        let on = |wider: f64| {
            let s = rests(&ahead(Mode::Flight, 1000.0), wider);
            [1.0, s.over].map(|v| v / (s.far * tan(HALF + wider)))
        };
        let [plain, wide] = [on(0.0), on(5.0 * RAD)];
        assert!((plain[0] * FAR * tan(HALF) - 1.0).abs() < 1e-6 && (plain[1] - LOW).abs() < 1e-6, "{plain:?}");
        assert!((0..2).all(|k| (wide[k] / plain[k] - 1.0).abs() < 1e-6), "{wide:?}");
    }
    /// The jumper goes over to the side it turns to, well aside in any real turn, up or down as it pulls, never out of the window; its own turn is hardly seen till it
    /// is there; the view starts from still, never turns the other way, never goes past; with no comfort asked for, rigid.
    #[test]
    fn it_slides_to_the_side_it_turns_to_and_its_turn_is_seen_late() {
        const DT: f64 = 1.0 / 120.0;
        const TALL: f64 = 861.0 / 1584.0;
        // (Which axis, how hard it turns, degrees a second; how far across or up from where it rests, in halves of the window, at the least and at the most.)
        for (k, turns, [least, most]) in [
            (1, 22.0, [0.36, 0.5]),
            (1, 30.0, [0.46, 0.6]),
            (1, 52.0, [0.55, 0.7]),
            (0, -20.0, [0.45, 0.66]),
            (0, -39.0, [0.5, 0.8]),
            (0, 20.0, [0.35, 0.56]),
            (0, 39.0, [0.35, 0.56]),
            (2, 90.0, [0.0, 2.0]),
        ] {
            let full = f64::to_radians(turns);
            let (mut s, mut w, mut was) = (Slides::with([0.0; 3]), 0.0f64, 0.0);
            let mut told = Vec::new();
            for i in 0..840 {
                // (As the jumper comes to turn, all of it in 0.8 s, and stops.)
                let to = if i < 360 { full } else { 0.0 };
                w += (to - w).clamp(-full.abs() / 0.8 * DT, full.abs() / 0.8 * DT);
                let [view, place] = s.step([0, 1, 2].map(|a| if a == k { w } else { 0.0 }), 1.0, DT).map(|q| -way_of_turn(q)[k] * full.signum());
                let turning = w.abs() - (view - was) / DT;
                assert!(turning > -1e-6 && turning < 1.12 * full.abs(), "{k}, {turns}: the view turns {turning} at {i}");
                assert!(view > -0.004, "past it: {view}");
                was = view;
                told.push([view, place, tan(view - place) / tan(HALF) / if k == 0 { TALL } else { 1.0 }]);
            }
            let there = told[359];
            println!(
                "axis {k}, {turns} deg/s: at 0.6, 1, 3 s {:.2} {:.2} {:.2} of half the window; its turn seen {:.1} {:.1} {:.1} deg; a second and 2.5 after {:.2} {:.2}",
                told[72][2],
                told[120][2],
                there[2],
                told[72][1] / RAD,
                told[120][1] / RAD,
                there[1] / RAD,
                told[480][2],
                told[659][2]
            );
            assert!((least..most).contains(&there[2]), "{k}, {turns}: {}", there[2]);
            assert!(k == 2 || told[72][1] < 0.06 * told[72][0] && told[120][1] < 1.0 * RAD, "seen too early: {:?} {:?}", told[72], told[120]);
            assert!(told[839][0].abs() < 0.01, "not there again: {}", told[839][0]);
            let mut still = Slides::with([0.0; 3]);
            assert_eq!(still.step([0.0, full, 0.0], 0.0, DT), [STILL; 2]);
        }
    }
    /// Turned by hand all round it with no end; up over it and down under it to straight over and under, no farther; let go, back behind it and level from still, never past.
    #[test]
    fn it_is_turned_all_round_it_and_stops_over_and_under_it() {
        let mut at = [0.0; 2];
        for k in 1..=1000 {
            at = orbited(at, [0.02, 0.0]);
            assert!((sin(at[0]) + sin(0.02 * f64::from(k))).abs() < 1e-9 && at[1] == 0.0);
        }
        for by in [0.02, -0.02] {
            let there = (0..200).fold([0.4, 0.0], |at, _| orbited(at, [0.0, by]));
            assert_eq!(there, [0.4, STEEPEST * f64::signum(by)], "it stops there");
            assert!(orbited(there, [0.0, -by])[1].abs() < STEEPEST, "and comes back at once");
        }
        let (mut at, mut v) = ([3.0, -STEEPEST], [0.0; 2]);
        for k in 1..=300 {
            let was = at;
            (at, v) = back_behind(at, v, 1.0 / 120.0);
            assert!(at[0] <= was[0] && at[0] >= 0.0 && at[1] >= was[1] && at[1] <= 0.0, "{k}: {at:?}");
            assert!(k > 1 || was[0] - at[0] < 0.01, "from still");
            assert!(k < 120 || at[0] < 0.06, "there within a second: {at:?}");
        }
        assert_eq!((at, v), ([0.0; 2], [0.0; 2]));
    }
    /// The hand to the right turns the view to its right, from behind it and from over it. Its eye right under the jumper 10 m over the ground and up on
    /// its other side, its eye kept off that ground: the jumper stays in the window's middle, and the view never snaps round.
    #[test]
    fn under_it_by_the_ground_the_jumper_stays_seen() {
        use crate::views::{round_and_down, ways_in};
        for pitch in [0.0, 1.2] {
            let [port, _, _] = ways_in(round_and_down(0.4, pitch));
            let [yaw, pitch] = orbited([0.4, pitch], [0.05, 0.0]);
            assert!(dot(ways_in(round_and_down(yaw, pitch))[2], port) < -0.01, "to its right at {pitch}");
        }
        let mut was: Option<[V3; 2]> = None;
        for k in 0..=240 {
            let [port, _, nose] = ways_in(round_and_down(0.3, (-30.0 - 0.5 * f64::from(k)) * RAD));
            // (Looking up at it from under it: 20 m off were it not for the ground, 10 m under it.)
            let out = nose.map(|c| -20.0 * c);
            let at = [out[0], out[1].max(-9.0), out[2]];
            let ways = kept_on([nose, port], out, at);
            assert!((dot(ways[0], at) + length(at)).abs() < 1e-9 && dot(ways[0], ways[1]).abs() < 1e-9, "{k}: off the jumper");
            if let Some(was) = was {
                let apart = [0, 1].map(|i| dot(ways[i], was[i]).min(1.0).acos() / RAD);
                assert!(apart.iter().all(|a| *a < 1.6), "{k}: turned {apart:?} degrees at once");
            }
            was = Some(ways);
        }
    }
    /// Turned under it by hand: to straight under it high in the air; by the ground its eye stops at that, goes round it still and back up, by no jump; come down with
    /// the view under it, that is pushed out.
    #[test]
    fn by_the_ground_it_goes_round_it_not_under() {
        const DT: f64 = 1.0 / 120.0;
        // (Its middle so high, 20 m off.)
        let over = |high: f64| move |o: [f64; 2]| high + 20.0 * sin(o[1]) - 1.0;
        let turned = |high: f64| (0..400).fold([0.0; 2], |at, _| held_over(at, orbited(at, [0.01, -0.01]), over(high), DT));
        assert_eq!(turned(100.0)[1], -STEEPEST, "straight under it in the air");
        let at = turned(4.0);
        assert!((-0.01..0.25).contains(&over(4.0)(at)) && (sin(at[0]) - sin(-4.0)).abs() < 1e-6, "{at:?}, {} m over", over(4.0)(at));
        assert!(over(4.0)(orbited(at, [0.0, 0.3])) > 1.0, "and back up");
        let mut at = [0.4, -1.5];
        for _ in 0..240 {
            let next = held_over(at, at, over(4.0), DT);
            assert!((next[1] - at[1]).abs() < 0.02 && over(4.0)(next) >= over(4.0)(at));
            at = next;
        }
        // (All but level again: what is left, the way over a hill between raises it.)
        assert!(sin(at[1]) > -UNDER - 1e-9 || over(4.0)(at) > -UNDER, "out from under it: {at:?}");
    }
    /// Level by itself, whatever it does, parked too; at its feet, those in the window's middle, as it really comes down to land, not as it goes on low.
    #[test]
    fn it_is_level_but_as_it_lands() {
        assert!(rests(&Going { sinks: 100.0, ..ahead(Mode::Flight, 140.0) }, 0.0).down.abs() < 1e-9);
        let low = |high: f64, sinks: f64, speed: f64| rests(&Going { high: Some(high), sinks, ..ahead(Mode::Hover, speed) }, 0.0);
        assert!(low(0.0, 0.0, 0.0).down.abs() < 1e-9 && low(4.0, 0.0, 0.0).down.abs() < 1e-9 && low(4.0, -2.0, 0.0).down.abs() < 1e-9, "parked, held low, taking off");
        assert!(low(40.0, 2.0, 2.0).down.abs() < 1e-9 && low(7.0, 1.0, 1.0).down > 6.0 * RAD);
        assert!((low(1.0, 1.0, 1.0).down - OVER_FEET).abs() < 1e-6 && low(1.0, 1.0, 1.0).over.abs() < 1e-6);
        assert!(low(2.0, 1.0, 10.0).down.abs() < 1e-9, "ahead, as it goes on low");
    }
    /// The wheel keeps to its two ends, and back to where it was by as many notches.
    #[test]
    fn the_wheel_goes_from_near_to_far() {
        assert!((wheeled(wheeled(FAR, 3.0), -3.0) - FAR).abs() < 1e-9);
        assert_eq!([wheeled(FAR, 90.0), wheeled(FAR, -90.0)], [WHEEL[1], WHEEL[0]]);
    }
}
