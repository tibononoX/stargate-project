//! One ship heard alone, doing one thing, by the game's own way of hearing it (`events::Jumper`): for the Ascended Editor's Spaceship editor, and for what is measured of a ship.
//! Aboard, one is in its cabin; else one follows it as its pilot does from outside, but as it goes by, when one stands there.
use base::glam::Vec3;

use super::{Does, Ship};
use crate::events::{Jumper, JumperNow, More};
use crate::score::Hearing;

/// What it does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum State {
    Rest,
    Hovering,
    FullSpeed,
    /// Pushed hardest after a steady while, then again; let go so.
    Pushed,
    Eased,
    PowersUp,
    PowersDown,
    FliesBy,
    FasterThanSound,
}
impl State {
    pub const ALL: [State; 9] =
        [State::Rest, State::Hovering, State::FullSpeed, State::Pushed, State::Eased, State::PowersUp, State::PowersDown, State::FliesBy, State::FasterThanSound];
    pub fn name(self) -> &'static str {
        match self {
            State::Rest => "At rest",
            State::Hovering => "Hovering",
            State::FullSpeed => "Full speed",
            State::Pushed => "Pushed",
            State::Eased => "Eased",
            State::PowersUp => "Powering up",
            State::PowersDown => "Powering down",
            State::FliesBy => "Flying by",
            State::FasterThanSound => "Faster than sound",
        }
    }
    /// Whether it is heard from its cabin at all: nobody aboard hears it go by.
    pub fn from_within(self) -> bool {
        !matches!(self, State::FliesBy | State::FasterThanSound)
    }
    /// How long it lasts, s; none: till it is ended.
    fn lasts(self) -> Option<f64> {
        match self {
            State::PowersUp | State::PowersDown => Some(6.0),
            State::FliesBy => Some(2.0 * BY),
            State::FasterThanSound => Some(14.0),
            _ => None,
        }
    }
}
/// s before what it does once is begun: the ear hears what it was.
const FIRST: f64 = 0.5;
/// Its strain as it goes steadily; a steady while and one pushed or eased, s, and so quickly from one to the other.
const STEADY: f32 = 0.35;
const TURNS: (f64, f64, f64) = (2.5, 5.0, 0.4);
/// As it flies by: s before it is at its nearest and after; how fast, m/s, how far off, m.
const BY: f64 = 6.0;
const PASSES: (f32, f32) = (80.0, 30.0);
const OFF: f32 = 60.0;
/// s its engine takes down, as in the game (`desk/src/heard/ship.rs`).
const DOWN: f64 = 2.2;

/// One ship tried.
#[derive(Clone, Debug)]
pub struct Tried {
    ship: Ship,
    state: State,
    aboard: bool,
    heard: Jumper,
    /// When it began, the ways to one's right, up and ahead then, where one was.
    from: Option<(f64, [[f64; 3]; 3], [f64; 3])>,
    over: bool,
    /// Asked for from its beginning again.
    again: bool,
}
impl Tried {
    /// From its cabin, where it is heard from there at all.
    pub fn new(ship: Ship, state: State, aboard: bool) -> Tried {
        Tried { ship, state, aboard: aboard && state.from_within(), heard: Jumper::default(), from: None, over: false, again: false }
    }
    /// Its next moment, right after the hearing's own beat; false once it is over, and nothing is heard of it then.
    pub fn beat(&mut self, h: &mut Hearing, seed: u32) -> bool {
        if std::mem::take(&mut self.again) {
            self.heard.ends(h);
            (self.from, self.over) = (None, false);
        }
        if self.over {
            return false;
        }
        let now = h.now();
        let axes = [Vec3::X, Vec3::Y, Vec3::Z];
        let (began, ways, ear) = *self.from.get_or_insert_with(|| (now, axes.map(|v| h.about(v)), h.ear_at()));
        let t = now - began;
        if self.state.lasts().is_some_and(|s| t > s) {
            self.ends(h);
            return false;
        }
        let way = |v: Vec3| -> [f64; 3] { std::array::from_fn(|k| (0..3).map(|a| ways[a][k] * f64::from(v[a])).sum()) };
        let place = |v: Vec3| -> [f64; 3] { std::array::from_fn(|k| ear[k] + way(v)[k]) };
        let went = moment(self.ship, self.state, t);
        // (From one's left to one's right as it goes by; else ahead of one, its nose where one looks.)
        let by = !self.state.from_within();
        let (left, nose) = if by { (Vec3::Z, Vec3::X) } else { (-Vec3::X, Vec3::Z) };
        let at = if by { went.at } else { 15.0 * Vec3::Z };
        self.heard.more(More {
            left: way(left),
            nose: way(nose),
            pods: Some(went.pods),
            moves: went.moves,
            followed: !by && !self.aboard,
            goes: if by { way(went.goes) } else { [0.0; 3] },
            ship: self.ship,
            ..More::default()
        });
        let j = JumperNow { up: went.up, aboard: self.aboard, at: if self.aboard { ear } else { place(at) }, strain: went.strain, press: went.press };
        self.heard.set(h, &j, seed);
        self.heard.does(h, &j, Does { on: went.on, down: self.state == State::Rest, ..Does::default() });
        true
    }
    /// From its beginning again, by the figures the hearing goes by now.
    pub fn again(&mut self) {
        // (What lasts begins anew by itself where a figure is another: only what comes once, or goes by, is begun again.)
        self.again = self.state.lasts().is_some();
    }
    /// Nothing more of it is heard.
    pub fn ends(&mut self, h: &mut Hearing) {
        self.heard.ends(h);
        self.over = true;
    }
}
/// What it does at a moment.
struct Went {
    up: f32,
    on: bool,
    strain: f32,
    press: f32,
    pods: f32,
    moves: f32,
    at: Vec3,
    goes: Vec3,
}
fn moment(ship: Ship, state: State, t: f64) -> Went {
    let flies = Went { up: 1.0, on: true, strain: STEADY, press: 0.5, pods: 1.0, moves: 0.0, at: Vec3::ZERO, goes: Vec3::ZERO };
    let stands = |up: f64, on: bool| Went { up: up.clamp(0.0, 1.0) as f32, on, strain: 0.0, press: 0.0, pods: 0.0, moves: 0.0, at: Vec3::ZERO, goes: Vec3::ZERO };
    let (steady, moved, turns) = TURNS;
    // (0 while it is steady, 1 as it is pushed or eased.)
    let u = {
        let t = t % (steady + moved);
        (if t < steady + turns { (t - steady) / turns } else { (steady + moved - t) / turns }).clamp(0.0, 1.0) as f32
    };
    match state {
        State::Rest => stands(1.0, true),
        State::Hovering => Went { moves: 0.5, strain: 0.15, ..stands(1.0, true) },
        State::FullSpeed => Went { press: 1.0, ..flies },
        State::Pushed => Went { strain: STEADY + (1.0 - STEADY) * u, ..flies },
        State::Eased => Went { strain: 1.0 - u, ..flies },
        State::PowersUp => stands((t - FIRST) / ship.own().powers_up, t > FIRST),
        State::PowersDown => stands(1.0 - (t - FIRST) / DOWN, t <= FIRST),
        State::FliesBy => goes_by(ship, PASSES, t - BY, flies),
        State::FasterThanSound => goes_by(ship, (ship.own().most, OFF), t - 5.0, flies),
    }
}
/// So fast and so far off at its nearest, `t` s after that; some of the way up.
fn goes_by(ship: Ship, (fast, off): (f32, f32), t: f64, flies: Went) -> Went {
    Went { at: Vec3::new((f64::from(fast) * t) as f32, 0.6 * off, 0.8 * off), goes: Vec3::X * fast, press: (fast / ship.own().most).powi(2).min(1.0), ..flies }
}
