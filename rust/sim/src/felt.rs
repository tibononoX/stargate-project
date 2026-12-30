//! What the jumper's speed feels like (docs/rust-plan/16-flying-better/04-the-feel-of-speed.md): from how fast it goes, what pushes it and the air, three
//! numbers; whatever moves the view, streams past or sounds by its speed reads them. Its seat gives and trembles by them, its view widens. It
//! reads the flight and changes nothing in it. Pure.
use core::f64::consts::TAU;

use base::sums::{exp, log, sin, smooth, tanh};

use crate::air::{Air, air_limit};
use crate::aloft::quat_of;
use crate::drive::level_frame;
use crate::flying::Flying;
use crate::ship::{Q, V3, into, matrix_of, times};
use crate::space::{CRUISE_LEAST, CRUISE_TOP, GROW};
use crate::trail::{Trail, way_of_turn};
use crate::views::{sprung, turn_of_way};

/// How fast it feels, by the logarithm of its speed: half of it from rest to `NEAR` m/s, half from there to the most space mode goes; its speed counted
/// from `SLOW` m/s up, so that a hover is hardly felt.
const NEAR: f64 = 1000.0;
const SLOW: f64 = 10.0;
/// Its own engines' push felt as so much of the most, m/s² (at so much, three quarters of it); told late by so long, s, so that it swells and never jumps.
const HARD: f64 = 60.0;
const SWELLS: f64 = 0.18;

/// How it goes now: its speed over the land (its drive's part with it), m/s; its own engines' push ahead, the pull met, and any way
/// (`hard`), m/s²; how fast its speed grows in space mode, where its drive makes it (less than 0: falls), m/s², 0 in the others; how high over its world's sea, m; how fast the air
/// goes by it, as it is heard and felt, m/s; how hard a star's own air presses on it (`star_presses`), 0 to 1.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Going {
    pub speed: f64,
    pub push: f64,
    pub hard: f64,
    pub grows: f64,
    pub altitude: f64,
    pub air: f64,
    pub star: f64,
}
/// Low over a star its own air presses on it, however fast it goes, so high over it, a share of its radius: heard, and nothing else (the owner, 2026-12-29: "get rid of
/// the effect that shakes the ship when getting too close").
pub fn star_presses(high: f64) -> f64 {
    0.95 * exp(-high.max(0.0) / 0.007)
}
/// What is felt of it, each from 0, nothing of it, to 1: how fast it feels; how hard it is pushed ahead (down to -1: held back); how hard the air presses
/// on it, a star's own with it, 1 as hard as when it goes as fast as that air lets it; how hard its world's alone does, by which its seat trembles. (None for heat: a jumper does not glow as it comes into an air, the owner, 2026-12-24.)
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Felt {
    pub fast: f64,
    pub pushed: f64,
    pub pressed: f64,
    pub trembles: f64,
}
/// How fast a speed feels, 0 to 1: as much more from 100 m/s to 1 km/s as from there to some thousands of km/s.
pub fn fast_of(speed: f64) -> f64 {
    let tens = |v: f64| log(1.0 + v.max(0.0) / SLOW);
    let (near, top) = (tens(NEAR), tens(CRUISE_TOP));
    let at = tens(speed);
    if at < near { 0.5 * at / near } else { (0.5 + 0.5 * (at - near) / (top - near)).min(1.0) }
}
/// How hard its space drive pushes it, -1 to 1: its speed there grows by a share of itself, so that as hard as it can is as hard at any speed.
fn drive_of(g: &Going) -> f64 {
    (GROW * g.grows / g.speed.max(CRUISE_LEAST * GROW)).max(-1.0).min(1.0)
}
/// What is felt of how it goes, in an air (none without any), at once.
pub fn felt(g: &Going, air: Option<&Air>) -> Felt {
    let own = tanh(g.push / HARD);
    let drive = drive_of(g);
    let limit = air_limit(air, g.altitude);
    let pressed = (g.air / limit) * (g.air / limit);
    Felt { fast: fast_of(g.speed), pushed: (own + drive).max(-1.0).min(1.0), pressed: pressed.max(g.star).min(1.0), trembles: pressed.min(1.0) }
}

/// The mode it flies in, as what changes with it is felt and heard.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Mode {
    #[default]
    Hover,
    Flight,
    Space,
    Orbit,
}
impl Mode {
    /// Its pods in.
    pub fn folded(self) -> bool {
        matches!(self, Mode::Hover | Mode::Orbit)
    }
    /// Out in space.
    pub fn out(self) -> bool {
        matches!(self, Mode::Space | Mode::Orbit)
    }
}
/// What is kept of it from beat to beat: what is felt now, its push swelling; its space drive's part of that; how much wider the view is, of the most;
/// for how long it has been counted, s (its tremble's clock); its mode, how long since it changed, s, and how many times it has; how fast it goes, m/s;
/// how hard its engines strain, whichever way they push it, 0 to 1.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feeling {
    pub now: Felt,
    pub grown: f64,
    pub wide: f64,
    pub time: f64,
    pub mode: Mode,
    pub since: f64,
    pub changes: u32,
    pub speed: f64,
    pub strain: f64,
}
/// Long since it changed: nothing of it left. Under so long, s, from flight to space and back is no change.
const LONG_SINCE: f64 = 1e6;
const FLIPS: f64 = 4.0;
impl Default for Feeling {
    fn default() -> Feeling {
        Feeling { now: Felt::default(), grown: 0.0, wide: 0.0, time: 0.0, mode: Mode::Hover, since: LONG_SINCE, changes: 0, speed: 0.0, strain: 0.0 }
    }
}
/// How much wider the view from a seat of it is at the most, degrees from its left edge to its right.
pub const WIDEST: f64 = 5.0;
/// The view widens by how fast it feels and by how hard it is pushed, so much of each; to it in so long, s, and back in so long.
const WIDENS: [f64; 2] = [0.55, 0.45];
const WIDER: [f64; 2] = [0.9, 1.4];
impl Feeling {
    /// How much wider each half of the view is by it, radians, at so much of the player's comfort (0 to 1).
    pub fn half_wider(&self, motion: f64) -> f64 {
        (0.5 * WIDEST * self.wide * motion).to_radians()
    }
    /// A beat on, `dt` s: how it goes (`grows` worked out here, from how fast it went the beat before), its mode.
    pub fn step(&self, going: &Going, mode: Mode, air: Option<&Air>, dt: f64) -> Feeling {
        if dt <= 0.0 {
            return *self;
        }
        let grows = if mode == Mode::Space && self.mode == Mode::Space { (going.speed - self.speed) / dt } else { 0.0 };
        let going = Going { grows, ..*going };
        let to = felt(&going, air);
        let pushed = eased(self.now.pushed, to.pushed, dt, SWELLS);
        // (In space mode no push moves the view.)
        let wide = WIDENS[0] * to.fast + if mode == Mode::Space { 0.0 } else { WIDENS[1] * pushed.max(0.0) };
        // (Counted from its first beat; not where it goes back and forth over the edge of space.)
        let edge = self.since < FLIPS && !mode.folded() && !self.mode.folded();
        let changed = mode != self.mode && self.time > 0.0 && !edge;
        let strain = tanh(going.hard / HARD).max(drive_of(&going).abs());
        Feeling {
            now: Felt { pushed, ..to },
            grown: eased(self.grown, drive_of(&going), dt, SWELLS),
            wide: eased(self.wide, wide, dt, if wide > self.wide { WIDER[0] } else { WIDER[1] }),
            time: self.time + dt,
            mode,
            since: if changed { 0.0 } else { self.since + dt },
            changes: self.changes + u32::from(changed),
            speed: going.speed,
            strain: eased(self.strain, strain, dt, SWELLS),
        }
    }
}
/// Some way to a place in `dt` s, so much of what is left in `time` s.
fn eased(at: f64, to: f64, dt: f64, time: f64) -> f64 {
    to + (at - to) * exp(-dt / time)
}

/// One's view from a seat turns after the jumper by so many s, by its nose's rise, its yaw, its roll: the cabin goes first, softly, and no jolt of its turning comes through (the owner, 2026-12-24: "Internal camera motion is harsh ... not smooth enough and reacts too easily").
/// (No limit to it: one held the cabin in, and the view was more abrupt than the jumper as it began to.)
const TURNS_AFTER: V3 = [0.25, 0.25, 0.15];
/// Its seat gives as it is pushed, m for each m/s², never past these, m: aside and up next to nothing, since any turn at speed is a hard push that way, and it
/// threw one's head from side to side; there in some so long, s.
const GIVES: V3 = [0.000_12, 0.000_16, 0.0006];
const GIVES_MOST: V3 = [0.012, 0.014, 0.045];
const GIVES_IN: f64 = 0.6;
/// In space mode nothing that turns or pushes the jumper moves the view (the owner, 2026-12-24: "the interior camera shouldn't move anymore, or just subtly
/// following the INPUT not the Gs, just to give feedback"): it leans the way one steers, so far at the most (its nose's rise, its yaw, its roll, radians), and
/// one's head goes the way one pushes (port, up, nose), m. Its turning after the jumper is let go, and taken up again, in so long, s.
const LEANS: V3 = [0.014, 0.018, 0.014];
const NODS: V3 = [0.004, 0.004, 0.008];
const LETS_GO: f64 = 1.0;
/// A seat of it, one in it: how one's view is turned from the jumper, and pushed, m, in its own frame; how much of its turning after it is had, 0 (space
/// mode) to 1; how far it leans by one's hand, radians.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Seat {
    trail: Trail,
    push: V3,
    push_v: V3,
    after: f64,
    lean: V3,
    lean_v: V3,
}
/// What moves its seat, a beat: how the jumper turns, radians a second, and is pushed, m/s² (its own frame, the pull met left out), what is felt ahead with
/// that (`seat_push`); in space mode one's hand alone: how one steers (its nose's rise, its yaw, its roll) and pushes (port, up, nose), each -1 to 1.
#[derive(Clone, Copy, Debug, Default)]
pub struct Moves {
    pub turns: V3,
    pub felt: V3,
    pub ahead: f64,
    pub hand: Option<[V3; 2]>,
}
impl Seat {
    /// Turning with it already, not pushed.
    pub fn with(w: V3) -> Seat {
        Seat { trail: Trail::with(w), push: [0.0; 3], push_v: [0.0; 3], after: 1.0, lean: [0.0; 3], lean_v: [0.0; 3] }
    }
    /// `dt` s on, so moved.
    pub fn step(&mut self, m: &Moves, comfort: f64, dt: f64) {
        let c = comfort.max(0.0).min(1.0);
        self.trail.step(m.turns, TURNS_AFTER.map(|b| b * c), dt);
        let on = dt / LETS_GO;
        self.after = (self.after + if m.hand.is_some() { -on } else { on }).max(0.0).min(1.0);
        if c <= 0.0 {
            (self.push, self.push_v, self.lean, self.lean_v) = ([0.0; 3], [0.0; 3], [0.0; 3], [0.0; 3]);
            return;
        }
        let felt = [m.felt[0], m.felt[1], m.felt[2] + m.ahead];
        let (push, lean) = match m.hand {
            Some([steers, pushes]) => ([0, 1, 2].map(|k| c * NODS[k] * pushes[k]), [0, 1, 2].map(|k| c * LEANS[k] * steers[k])),
            None => ([0, 1, 2].map(|k| -c * GIVES_MOST[k] * tanh(felt[k] * GIVES[k] / GIVES_MOST[k])), [0.0; 3]),
        };
        (self.push, self.push_v) = sprung(self.push, self.push_v, push, 2.0 / GIVES_IN, dt);
        (self.lean, self.lean_v) = sprung(self.lean, self.lean_v, lean, 2.0 / GIVES_IN, dt);
    }
    pub fn turned(&self) -> Q {
        let after = smooth(0.0, 1.0, self.after);
        let lag = if after < 1.0 { turn_of_way(way_of_turn(self.trail.lag()).map(|v| v * after)) } else { self.trail.lag() };
        if self.lean == [0.0; 3] { lag } else { times(lag, turn_of_way(self.lean)) }
    }
    pub fn pushed(&self) -> V3 {
        self.push
    }
}
/// What its space drive's push and a change of mode add to what its seat feels ahead, m/s², at their most.
const DRIVE_FELT: f64 = 90.0;
const NUDGE: f64 = 45.0;
/// The soft push of a change of mode: at its most after so long, s.
const NUDGED: f64 = 0.16;
/// What its seat feels ahead, m/s², besides what its own engines do to it: its space drive growing or falling, and one soft push as its mode changes.
pub fn seat_push(f: &Feeling) -> f64 {
    let t = f.since / NUDGED;
    let nudge = if t < 12.0 { NUDGE * t * exp(1.0 - t) } else { 0.0 };
    DRIVE_FELT * f.grown + nudge
}

/// Its tremble: three slow waves of different lengths laid together (turns a second, how much of each), each of its ways on its own time; at its most so
/// far turned (nose, round, rolled; radians) and so far moved (aside, up; m).
const WAVES: [[f64; 2]; 3] = [[0.9, 0.5], [1.6, 0.3], [2.7, 0.2]];
const TURNS: V3 = [0.0014, 0.0007, 0.0012];
const MOVES: [f64; 2] = [0.001, 0.002];
/// How far its seat trembles now, turned (its nose's rise, round, rolled) and moved (aside, up), by how hard its world's air presses on it: none of it where it
/// presses little, nor in space, nor by a star; `comfort`, the player's, 0 none.
pub fn trembles(f: &Feeling, comfort: f64) -> (V3, [f64; 2]) {
    let much = smooth(0.06, 1.0, f.now.trembles) * comfort.max(0.0).min(1.0);
    if much <= 0.0 {
        return ([0.0; 3], [0.0; 2]);
    }
    let wave = |way: f64| WAVES.iter().enumerate().fold(0.0, |sum, (k, [turns, share])| sum + share * sin(TAU * (turns * f.time + way * 0.37 + k as f64 * 0.21)));
    ([0, 1, 2].map(|k| much * TURNS[k] * wave(k as f64)), [0, 1].map(|k| much * MOVES[k] * wave(3.0 + k as f64)))
}
/// What it felt and what its engines did to it in its last beat, in its own frame (port, up, nose), m/s², the pull met left out of the second (`pull`,
/// straight down there): both are told on the chart, or, high up and out in space, in the level frame it was flown in there.
pub fn own_ways(f: &Flying, pull: f64) -> [V3; 2] {
    let told = |p: V3, q| matrix_of(times(conj(quat_of(level_frame(p))), q));
    let r = match (&f.far, &f.aloft) {
        (Some(far), _) => told(far.a.p, far.a.q),
        (None, Some(a)) => told(a.p, a.q),
        (None, None) => matrix_of(f.ship.q),
    };
    let met = into(&r, [0.0, pull, 0.0]);
    let [felt, drove] = [f.ship.felt.unwrap_or([0.0, pull, 0.0]), f.ship.drove].map(|v| into(&r, v));
    [[0, 1, 2].map(|k| felt[k] - met[k]), if f.ship.drive > 0.0 { [0, 1, 2].map(|k| drove[k] - met[k]) } else { [0.0; 3] }]
}
fn conj([w, x, y, z]: [f64; 4]) -> [f64; 4] {
    [w, -x, -y, -z]
}

#[cfg(test)]
mod tests {
    use super::*;

    const EARTH: Air = Air { sea: 1.225, hpa: 1013.25, scale: 8400.0, sound: 340.0 };
    fn at(speed: f64, altitude: f64) -> Felt {
        felt(&Going { speed, altitude, air: speed, ..Going::default() }, Some(&EARTH))
    }

    /// 100 m/s, 1 km/s and a cruise each a clear step from the next; a hover hardly felt, a rest not at all; never less as it goes faster.
    #[test]
    fn three_speeds_are_told_apart_and_rest_is_nothing() {
        assert_eq!(felt(&Going::default(), Some(&EARTH)), Felt::default());
        assert_eq!(felt(&Going::default(), None), Felt::default());
        let [hover, slow, quick, light, fifty] = [12.0, 100.0, 1000.0, crate::space::LIGHT, 50.0 * crate::space::LIGHT].map(fast_of);
        println!("12 m/s {hover:.3}, 100 m/s {slow:.3}, 1 km/s {quick:.3}, 1 c {light:.3}, 50 c {fifty:.3}");
        assert!(hover < 0.1 && slow - hover > 0.12 && quick - slow > 0.2 && light - quick > 0.2 && fifty - light > 0.05 && fifty < 1.0);
        let mut last = 0.0;
        for k in 0..240 {
            let now = fast_of(10f64.powf(f64::from(k) / 20.0));
            assert!(now >= last && now <= 1.0);
            last = now;
        }
    }
    /// The air presses as hard as it can at the most it lets it go, whatever the height; not at all in space nor on a world without any.
    #[test]
    fn the_air_presses_by_its_limit_and_not_in_space() {
        for altitude in [0.0, 5000.0, 20_000.0, 40_000.0] {
            let most = air_limit(Some(&EARTH), altitude);
            assert!((at(most, altitude).pressed - 1.0).abs() < 1e-9 && (at(0.5 * most, altitude).pressed - 0.25).abs() < 1e-9);
        }
        assert!(at(100.0, 0.0).pressed < 0.05);
        assert!(at(3040.0, 98_000.0).pressed < 1e-3);
        let bare = felt(&Going { speed: 900.0, air: 900.0, ..Going::default() }, None);
        assert_eq!(bare.pressed, 0.0);
    }
    /// Straight down out of space at full throttle, as it was worked out (part 1 of the plan): the air presses
    /// not at all at first, the most low down, and hardly any more by the ground.
    #[test]
    fn coming_down_out_of_space_the_air_presses_begins_peaks_and_ends() {
        let down = [
            (98e3, 3040.0),
            (80e3, 2800.0),
            (60e3, 2400.0),
            (50e3, 2150.0),
            (40e3, 1950.0),
            (30e3, 1650.0),
            (20e3, 1370.0),
            (10e3, 980.0),
            (5e3, 690.0),
            (1e3, 310.0),
            (100.0, 97.0),
        ];
        let told: Vec<(f64, Felt)> = down.iter().map(|&(h, v)| (h, at(v, h))).collect();
        for (h, f) in &told {
            println!("{:>6.1} km: pressed {:.2}", h / 1000.0, f.pressed);
        }
        let hardest = told.iter().max_by(|a, b| a.1.pressed.total_cmp(&b.1.pressed)).map_or(0.0, |t| t.0);
        assert!((3e3..25e3).contains(&hardest), "hardest at {hardest} m");
        assert!(told[0].1.pressed < 0.01 && told[10].1.pressed < 0.05);
    }
    /// Pushed, it swells and never jumps; its space drive as hard as it can feels as hard at any speed; held back is less than nothing.
    #[test]
    fn a_push_swells_and_space_pushes_alike_at_any_speed() {
        let dt = 1.0 / 120.0;
        let (mut f, mut jump) = (Feeling::default(), 0f64);
        for _ in 0..120 {
            let next = f.step(&Going { speed: 200.0, push: 100.0, ..Going::default() }, Mode::Hover, Some(&EARTH), dt);
            jump = jump.max(next.now.pushed - f.now.pushed);
            f = next;
        }
        assert!(f.now.pushed > 0.9 && jump < 0.06, "pushed {}, at once {jump}", f.now.pushed);
        for speed in [1e6, 1e9, 1e11] {
            let hard = felt(&Going { speed, grows: speed / GROW, ..Going::default() }, None).pushed;
            let held = felt(&Going { speed, grows: -speed, ..Going::default() }, None).pushed;
            assert!((hard - 1.0).abs() < 1e-9 && held <= -0.99, "at {speed}: {hard}, {held}");
        }
    }
    /// The view widens as it is pushed and comes back as it slows, never past the most, never a step between two beats.
    #[test]
    fn the_view_widens_and_comes_back() {
        let dt = 1.0 / 120.0;
        let mut f = Feeling::default();
        let (mut most, mut step, mut speed) = (0f64, 0f64, 100.0);
        for k in 0..3600 {
            let push = if k < 1200 {
                90.0
            } else if speed > 100.0 {
                -90.0
            } else {
                0.0
            };
            speed += push * dt;
            let next = f.step(&Going { speed, push, ..Going::default() }, Mode::Hover, None, dt);
            step = step.max((next.wide - f.wide).abs());
            most = most.max(next.wide);
            f = next;
        }
        println!("at its widest {most:.3} of the most, left at 100 m/s {:.3}, {step:.5} a beat", f.wide);
        assert!((0.6..=1.0).contains(&most) && f.wide < 0.25 && step < 0.02);
    }
    /// Low over a star its air is heard on the hull, the more the lower, a tenth of its radius up not at all; however low, its seat never trembles by it.
    #[test]
    fn a_star_is_heard_and_never_shakes_it() {
        let at = |high: f64| felt(&Going { speed: 5.0, altitude: 1e11, star: star_presses(high), ..Going::default() }, None);
        for high in [0.1, 0.02, 0.005, 1e-4, 0.0] {
            let f = Feeling { now: at(high), time: 3.0, ..Feeling::default() };
            assert_eq!(trembles(&f, 1.0), ([0.0; 3], [0.0; 2]), "{high}");
        }
        let all = [0.1, 0.02, 0.005, 1e-4].map(|h| at(h).pressed);
        assert!(all[0] < 1e-4 && all.windows(2).all(|w| w[1] > w[0]) && all[3] > 0.9 && all[3] <= 1.0, "{all:?}");
    }
    /// It trembles only where the air presses, never past its most, none of it at 0 % comfort; from one beat to the next hardly moved: never a shake.
    #[test]
    fn it_trembles_by_the_air_alone_and_never_shakes() {
        let dt = 1.0 / 120.0;
        let of = |speed: f64, altitude: f64, time: f64| Feeling { now: at(speed, altitude), time, ..Feeling::default() };
        assert_eq!(trembles(&of(3000.0, 200_000.0, 3.0), 1.0), ([0.0; 3], [0.0; 2]));
        assert_eq!(trembles(&of(80.0, 0.0, 3.0), 1.0), ([0.0; 3], [0.0; 2]));
        assert_eq!(trembles(&of(500.0, 0.0, 3.0), 0.0), ([0.0; 3], [0.0; 2]));
        let (mut turned, mut step, mut last) = (0f64, 0f64, None);
        for k in 0..6000 {
            let (t, m) = trembles(&of(510.0, 0.0, f64::from(k) * dt), 1.0);
            assert!(t.iter().zip(TURNS).all(|(a, b)| a.abs() <= b) && m.iter().zip(MOVES).all(|(a, b)| a.abs() <= b));
            turned = turned.max(t[0].abs());
            step = step.max(last.map_or(0.0, |l: f64| (t[0] - l).abs()));
            last = Some(t[0]);
        }
        assert!(turned > 0.6 * TURNS[0] && step < 0.2 * TURNS[0], "{turned} at most, {step} a beat");
    }
    /// From its seat its turning comes through smooth: the view starts from still though the jumper turns hard at once, never goes past where that is, never more
    /// abrupt than its own turning, a small turn much less, the cabin never far aside; in a hard turn at speed one's head is hardly moved; none of it at no comfort asked for.
    #[test]
    fn from_the_seat_its_turns_come_through_smooth() {
        let dt = 1.0 / 120.0;
        for (turns, holds, softer, aside) in [(12.0, 30, 0.7, 3.0), (30.0, 200, 1.001, 8.0), (52.0, 200, 1.001, 13.5)] {
            let hard = f64::to_radians(turns);
            let mut s = Seat::with([0.0; 3]);
            let (mut w, mut was, mut turning, mut far, mut head) = (0.0, 0.0, 0.0, 0f64, 0f64);
            let (mut view, mut its) = (0f64, 0f64);
            for k in 0..600 {
                let next: f64 = if k < holds { (w + hard / 0.8 * dt).min(hard) } else { (w - hard / 0.8 * dt).max(0.0) };
                // (208 m/s round a turn: 180 m/s² aside in the hardest.)
                s.step(&Moves { turns: [0.0, next, 0.0], felt: [208.0 * next, 0.0, 0.0], ..Moves::default() }, 1.0, dt);
                let behind = -crate::trail::way_of_turn(s.turned())[1];
                let now = next - (behind - was) / dt;
                assert!(behind > -2e-3 && now > -1e-6 && now < hard + 1e-6, "{turns}, {k}: behind {behind}, turning {now}");
                assert!(k != 12 || now < 0.1 * next, "from still: {now} of {next}");
                (view, its) = (view.max((now - turning).abs() / dt), its.max((next - w).abs() / dt));
                (w, was, turning, far, head) = (next, behind, now, far.max(behind.to_degrees()), head.max(s.pushed()[0].abs()));
            }
            println!("{turns} deg/s: as abrupt as {:.2} of the jumper's; the cabin {far:.1} deg aside, one's head {:.1} mm", view / its, head * 1000.0);
            assert!(view < softer * its && far < aside && head < 0.0121 && was.abs() < 2e-3, "{turns}: {} of its, {far} aside, {head}, {was}", view / its);
            s.step(&Moves { turns: [0.0, hard, 0.0], felt: [200.0; 3], ahead: 50.0, hand: None }, 0.0, dt);
            assert_eq!((s.turned(), s.pushed()), ([1.0, 0.0, 0.0, 0.0], [0.0; 3]));
        }
    }
    /// Into space mode in a hard turn, hard pushed: its turning after the jumper is let go with no jerk, and then no turn nor push moves the view; one's hand
    /// leans it a little its own way, softly, and lets it back; out of space it turns after the jumper again, as softly.
    #[test]
    fn in_space_one_s_hand_alone_moves_the_view() {
        let dt = 1.0 / 120.0;
        let turned = |s: &Seat| way_of_turn(s.turned()).map(f64::to_degrees);
        let hard = Moves { turns: [0.0, 0.9, 0.0], felt: [180.0, 20.0, 90.0], ahead: 90.0, hand: None };
        let mut s = Seat::with([0.0; 3]);
        let (mut was, mut went) = ([0.0; 3], [0.0; 3]);
        // (So long of it: the view's hardest change, degrees a second, a second.)
        let mut run = |s: &mut Seat, m: Moves, beats: usize| {
            let mut jerk = 0f64;
            for _ in 0..beats {
                s.step(&m, 1.0, dt);
                let now = turned(s);
                let goes = [0, 1, 2].map(|k| (now[k] - was[k]) / dt);
                jerk = (0..3).fold(jerk, |j, k| j.max((goes[k] - went[k]).abs() / dt));
                (was, went) = (now, goes);
            }
            jerk
        };
        run(&mut s, hard, 360);
        assert!(turned(&s)[1].abs() > 10.0, "{:?}", turned(&s));
        let into = run(&mut s, Moves { hand: Some([[0.0; 3]; 2]), ..hard }, 480);
        let still = (turned(&s), s.pushed());
        assert!(still.0.iter().all(|v| v.abs() < 1e-3) && still.1.iter().all(|v| v.abs() < 1e-5), "{still:?}");
        let leant = run(&mut s, Moves { hand: Some([[-1.0, 1.0, -1.0], [1.0, -1.0, 1.0]]), ..hard }, 480);
        let (leans, nods) = (turned(&s), s.pushed());
        println!("one's hand hard over leans the view {leans:.2?} deg and moves one's head {:.1?} mm", nods.map(|v| v * 1e3));
        assert!(leans[0] < -0.7 && leans[1] > 0.9 && leans[2] < -0.7 && leans.iter().all(|v| v.abs() < 1.2));
        assert!(nods[0] > 0.0 && nods[1] < 0.0 && nods[2] > 0.0 && nods.iter().all(|v| v.abs() < 0.009));
        let out = run(&mut s, hard, 480);
        println!("into space the view's hardest change is {into:.0} deg/s², by one's hand {leant:.0}, out of space {out:.0}");
        assert!(turned(&s)[1].abs() > 10.0 && into.max(leant).max(out) < 120.0);
    }
    /// A change of mode: one soft push that comes and goes within a second, and nothing before or long after.
    #[test]
    fn a_change_of_mode_gives_one_soft_push() {
        let (dt, still) = (1.0 / 120.0, Going { speed: 60.0, ..Going::default() });
        let mut f = Feeling::default().step(&still, Mode::Hover, None, dt);
        assert!(seat_push(&f).abs() < 1e-9);
        let (mut most, mut left) = (0f64, 0.0);
        for _ in 0..240 {
            f = f.step(&still, Mode::Flight, None, dt);
            left = seat_push(&f);
            most = most.max(left);
        }
        assert!((most - NUDGE).abs() < 0.5 && left < 0.01, "{most} m/s² at most, {left} two seconds on");
    }
}
