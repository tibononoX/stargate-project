//! REFERENCE BODY: the display off the sill (rust/docs/systems/the-jumpers-hud-displays.md; docs/rust-plan/16-flying-better/06-the-displays.md, step 5; the mockup's `under`):
//! one piece of the world in every mode. In flight the land ahead as a solid strip, seen from behind the jumper, the jumper over it, the way it goes and where that meets the
//! ground; in space the world as a ball with its path over it (`globe.rs`); hovering the ground right under it (`clear.rs`, on the hologram of `hud_holo.rs`). Three reaches,
//! nearer and farther; a look ahead along the way, by hand. All of it to one scale and as the world is. Nothing here asks the computer for memory once it is begun.
use core::fmt::Write;

pub mod plated;

use sim::ship::{Body, Flight};
use sim::views::ways_in;
use world::moment::Under;
use world::worlds::Placed;

use super::ahead::{Ahead, Going};
use super::called::eased;
use super::go;
use super::hand::{Hand, Kind, Look, P2, Say, mix, soft};
use super::small::{self, AHEAD, ASIDE, Ball, LAND, LONG, Laid, Room, Ship, Small, V3, View, light, turns};
use super::lying::{headed, rolled, steady, stood};
use super::{Told, come_all, said};
use crate::hud_edge::Mode;
use crate::hud_land::cover_name;
use crate::hud_painter::{AMBER, Align, CYAN, GOLD, LIGHT, PALE, WHITE, Words, height};
use crate::hud_signs::Sign;
use crate::hud_places::distance;
use crate::hud_space::time;

/// Where its picture is laid, its top left; where its words are.
pub const AT: P2 = [552.0, 408.0];
const WORDS: P2 = [984.0, 564.0];
/// How high what is told stands in its picture at the most, in its own units (`LONG` of them ahead).
const TALL: f64 = 0.60;
/// What it reaches: in flight so far ahead, m; in space so large a ball, points; and what is said of each. Hovering: `clear.rs`.
const FAR: [f64; 3] = [5_000.0, 20_000.0, 60_000.0];
const BALL: [f64; 3] = [62.0, 150.0, 560.0];
const SAID: [[&str; 3]; 3] = [["14 m", "25 m", "60 m"], ["5 km", "20 km", "60 km"], ["all of it", "nearer", "its path"]];
/// How far a press looks ahead, of all its reach.
const PRESS: f64 = 0.08;
/// Slower than this over the ground, m/s, it goes nowhere to speak of: its nose's way is looked along, and nothing is met.
const SLOW: f64 = 5.0;
/// The way ahead is looked along for so long, s, whatever is shown; so many times.
const AHEAD_S: f64 = 60.0;
const TIMES: usize = 170;
/// It is to clear the ground by so much, m; what it must climb is looked for this far, m.
const CLEAR: f64 = 100.0;
const NEEDED: f64 = 30_000.0;

/// Its squares of lines are so many of the land's own places wide: a whole part of those a side it has (`ahead::SIDE`), so that they lie still on the ground.
const LINES: f64 = 16.0;

/// How far across the strip's picture a unit is, m, so long a strip.
pub fn across(long: f64) -> f64 {
    4_200.0 * (long / 20_000.0).sqrt()
}
fn between(r: &[f64; 3], at: f64) -> f64 {
    let k = at.clamp(0.0, 2.0);
    let i = (k as usize).min(1);
    r[i] * (r[i + 1] / r[i]).powf(k - i as f64)
}
fn dot(a: V3, b: V3) -> f64 {
    a[0] * b[0] + a[1] * b[1] + a[2] * b[2]
}

/// The world under it, and how it goes over it: its place, the land under the eye, its sea's top (m over the gate's ground); the way out from the planet's middle where it is,
/// how fast it goes over the land and its nose's way (all in the planet's frame), how high it is over the gate's ground, m; the air's warmth there, °C, where it has air.
pub struct Below<'a> {
    pub place: &'a Placed,
    pub land: &'a Under,
    pub sea: Option<f64>,
    pub up: V3,
    pub going: V3,
    /// How much of that is its drive's, m/s, and from so high over the sea, over so much, that helps it (`sim::drive::counted`): less of it the lower.
    pub drive: [f64; 3],
    /// How the ship flies.
    pub flight: &'static Flight,
    pub nose: V3,
    pub high: f64,
    pub warm: Option<f64>,
    pub path: Option<&'a crate::hud_orbit::Path>,
    /// How much faster it must go to stay up, m/s; its sun's way; the gate's.
    pub need: f64,
    pub sun: V3,
    pub gate: Option<V3>,
    /// What holds it, where it is not that world as its land turns (its path is round it then, its sun's way from it); which body of the system is told of, its name.
    pub by: Option<&'a crate::hud_in_orbit::By>,
    pub body: Option<u32>,
    pub name: &'a str,
}

/// The way ahead: how long a strip (m); how fast along it, m/s; where it meets the ground and in how long (m, s); the highest it passes in the strip (how far, how high, m); by
/// how much it clears it all; how much higher it must be, going level or as it climbs, to clear what is within `NEEDED`.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Strip {
    pub long: f64,
    v: f64,
    pub hits: Option<P2>,
    top: P2,
    clear: f64,
    need: f64,
}
/// Along a way that starts `high` and climbs so much a metre, over the ground as `ground` has it so far along.
fn strip(long: f64, v: f64, [high, climb]: P2, ground: &dyn Fn(f64) -> f64) -> Strip {
    let end = long.max(v * AHEAD_S);
    // (How near the ground is met: less where it is low already.)
    let near = (0.4 * (high - ground(0.0))).clamp(0.0, 10.0);
    let mut s = Strip { long, v, hits: None, top: [0.0, f64::NEG_INFINITY], clear: f64::INFINITY, need: 0.0 };
    // (How deep in the ground it is so far on.)
    let deep = |d: f64| ground(d) - (high + d * climb - near);
    for i in 1..=TIMES {
        let d = end * i as f64 / TIMES as f64;
        let (h, w) = (ground(d), high + d * climb);
        if d <= long {
            if h > s.top[1] {
                s.top = [d, h];
            }
            s.clear = s.clear.min(w - h);
        }
        if d < NEEDED {
            // (Going down, as if it were level: from its way down it would be told to climb thousands of metres over flat land.)
            s.need = s.need.max(h + CLEAR - (high + d * climb.max(0.0)));
        }
        if s.hits.is_none() && v > SLOW && h > w - near {
            // (Where between the last place and this: a place every hundred metres was the same four seconds all the way down, going slowly.)
            let (mut a, mut b) = (end * (i - 1) as f64 / TIMES as f64, d);
            for _ in 0..10 {
                let m = 0.5 * (a + b);
                if deep(m) > 0.0 { b = m } else { a = m }
            }
            s.hits = Some([b, b / v]);
        }
    }
    s
}

/// Hovering higher over the ground than its ship shows it from (`Spec::shows_ground`), its hologram is off; on again so much lower, m; how long it takes to go or to come, s.
const BACK: f64 = 5.0;
const GOES: f64 = 0.3;

/// So near the height it keeps over the land ahead, m, no ground is met whatever its way says: it goes over it by itself (the glass told "The ground in 10 s"
/// in red all along a low flight, 2026-12-24); met again over the second.
const KEPT: [f64; 2] = [80.0, 120.0];
/// How far aside of its way the land near it is red, the strip's units; so near the height it keeps, none is.
const RED: f64 = 0.22;

#[derive(Default)]
pub struct State {
    /// The mode it is laid for: hovering too high for the ground's hologram, flight's, the land ahead.
    mode: Option<Mode>,
    /// Flight mode itself: what it meets ahead is told as wrong in that alone.
    flies: bool,
    /// It keeps itself over the land ahead, near enough to it (`KEPT`).
    keeps: bool,
    /// How far aside the land near its way is red now.
    red: f64,
    /// Low enough for the hologram; how much of it there is, 0 to 1.
    low: bool,
    pub holo: f64,
    /// Which of its reaches, and how far it has come to it; how far ahead it looks (0 to 1) and where that goes.
    zoom: usize,
    at: f64,
    look: P2,
    pub ahead: Ahead,
    strip: Option<Strip>,
    /// The way it went last along the ground; the way its picture is seen along, after its nose.
    on: V3,
    head: V3,
    /// The scale its land is laid to, as it has come to it, and the one it goes to (`steady`); how formed that is.
    ends: Option<V3>,
    to: Option<V3>,
    formed: f64,
    /// How wide its words are, as the pane behind them has come to them, points.
    wide: f64,
    /// The place told of is to be marked.
    ask: bool,
    dt: f64,
    /// Its path in space comes down near: its end is what is shown first.
    pub falls: bool,
    pub clear: super::clear::State,
    /// The land ahead as last read, till its picture is laid.
    found: Option<Along>,
}
impl State {
    /// The land ahead, read in flight whether it is out or not (what it meets is told either way), `seen` whether it is; the place told of marked, where that was asked.
    pub fn reads(&mut self, b: &Below<'_>, seen: bool, marks: &mut go::State) {
        self.found = (self.flies || (self.mode() == Mode::Flight && seen)).then(|| self.along(b, seen)).flatten();
        if core::mem::take(&mut self.ask)
            && let Some(a) = &self.found
        {
            // (The place told of: under it, or where it is looked at ahead.)
            let d = if self.look[0] > 0.01 { looked(self, &a.strip) } else { 0.0 };
            mark(self, marks, b, &a.way, d);
        }
    }
    /// Called: at its middle reach, or on the path's end where that is near; looking nowhere ahead.
    pub fn called(&mut self) {
        let near = if self.mode == Some(Mode::Space) && self.falls { 2 } else { 1 };
        (self.zoom, self.at, self.look, self.formed) = (near, near as f64, [0.0; 2], 0.0);
        (self.ends, self.to, self.head) = (None, None, [0.0; 3]);
        self.clear.called();
    }
    /// So many steps nearer (less than 0: farther).
    pub fn nearer(&mut self, by: isize) {
        self.zoom = self.zoom.saturating_add_signed(-by).min(2);
    }
    /// Looked on ahead, or back; hovering, another clear place.
    pub fn aside(&mut self, by: f64) {
        if self.mode == Some(Mode::Hover) {
            self.clear.aside(by as isize);
        } else {
            self.look[1] = (self.look[1] + by * PRESS).clamp(0.0, 1.0);
        }
    }
    /// What is in hand done: hovering, set down there; in flight, the place told of marked.
    pub fn done(&mut self) {
        match self.mode {
            Some(Mode::Hover) => self.clear.done(),
            Some(Mode::Flight) => self.ask = true,
            _ => {}
        }
    }
    /// What Enter does, as the hints say it; none: nothing.
    pub fn does(&self) -> [Option<&'static str>; 2] {
        match self.mode {
            Some(Mode::Hover) => self.clear.does(),
            Some(Mode::Flight) => [Some("Look ahead"), Some("Mark this place")],
            _ => [Some("Look ahead"), None],
        }
    }
    /// In how long it meets the ground ahead, s: as the last frame had it.
    pub fn meets(&self) -> Option<f64> {
        self.strip.filter(|_| self.flies).and_then(|s| self.met(&s)).map(|h| h[1])
    }
    /// Where a way ahead meets the ground (m, s), if it does not go over it by itself.
    fn met(&self, strip: &Strip) -> Option<P2> {
        strip.hits.filter(|_| !self.keeps)
    }
    /// How high it is over the height it keeps over the land ahead, m; none: it keeps none.
    pub fn kept(&mut self, over: Option<f64>) {
        self.keeps = over.is_some_and(|o| o < KEPT[usize::from(self.keeps)]);
    }
    /// Which reach of its three it has.
    pub fn reach(&self) -> f64 {
        self.at
    }
    /// The mode it is laid for.
    pub fn mode(&self) -> Mode {
        self.mode.unwrap_or(Mode::Flight)
    }
    /// So much later, in its mode, so high over the ground (m; none: far from any), which a hover shows up to so high.
    pub fn step(&mut self, dt: f64, (mode, high): (Mode, Option<f64>), upto: f64) {
        self.low = high.is_some_and(|h| h <= if self.low { upto } else { upto - BACK });
        self.holo = if self.low { (self.holo + dt / GOES).min(1.0) } else { (self.holo - dt / GOES).max(0.0) };
        self.flies = mode == Mode::Flight;
        self.red = eased(self.red, if self.keeps { 0.0 } else { RED }, dt, 0.12);
        // (In orbit mode, as in space mode: the globe.)
        let mode = match mode {
            Mode::Hover if !self.low => Mode::Flight,
            Mode::Orbit => Mode::Space,
            m => m,
        };
        if self.mode != Some(mode) {
            self.mode = Some(mode);
            self.strip = None;
            self.called();
        }
        self.at = eased(self.at, self.zoom as f64, dt, 0.12);
        self.look[0] = eased(self.look[0], self.look[1], dt, 0.09);
        self.formed = (self.formed + dt / 0.45).min(1.0);
        self.dt = dt;
        self.clear.step(dt);
    }
    /// The way ahead this frame, read whether the display is out or not: what it meets is told either way.
    fn along(&mut self, b: &Below<'_>, out: bool) -> Option<Along> {
        let level = |v: V3| {
            let k = dot(v, b.up);
            let flat: V3 = core::array::from_fn(|i| v[i] - k * b.up[i]);
            (dot(flat, flat).sqrt(), flat, k)
        };
        let (v, flat, rise) = level(b.going);
        let (l, flat, rise) = if v > SLOW { (v, flat, rise) } else { level(b.nose) };
        if l > 1e-3 {
            self.on = flat.map(|c| c / l);
        }
        self.head = headed(self.head, b.up, b.nose, self.dt).unwrap_or(self.on);
        let climb = (rise / l.max(1e-3)).clamp(-4.0, 4.0);
        // (Steeper than that, as fast down as it goes: straight down no ground was told.)
        let v = if v > SLOW { v.max(-rise / 4.0) } else { v.max(-level(b.going).2 / 4.0) };
        // (Its square is as wide as what is shown and what is come to; none out, as wide as what is looked along.)
        let shown = between(&FAR, self.at);
        let to = if out { FAR[self.zoom] } else { *FAR[1..].iter().find(|f| **f >= v * AHEAD_S).unwrap_or(&FAR[2]) };
        let ask = if out && to < 0.98 * shown { FAR[(self.at.ceil() as usize).min(2)] } else { to };
        // (Shown, it is seen along its nose, and its way goes over it as it does; none out, its way alone is looked along.)
        let seen = self.ahead.going(b.place, b.up, if out { self.head } else { self.on }, ask)?;
        let g = seen.toward(b.up, self.on);
        let long = if out { shown.min(g.long()) } else { g.long() };
        let ground = |d: f64| match self.ahead.high(&g, d, 0.0) {
            Some(h) => h.0,
            None => b.land.coarse(g.way(d, 0.0)).max(b.sea.unwrap_or(f64::NEG_INFINITY)),
        };
        let mut s = strip(long, v, [b.high, climb], &ground);
        if let Some([d, after]) = &mut s.hits {
            let (high, all) = (b.high - b.sea.unwrap_or(0.0), dot(b.going, b.going).sqrt());
            *after *= sim::drive::longer([high, high + *d * climb], [all - b.drive[0], b.drive[0]], [b.drive[1], b.drive[2]], b.flight);
        }
        self.strip = Some(s);
        Some(Along { seen, way: g, strip: s, climb })
    }
    /// The scale its land is laid to: the height it stands on, how much it is told from it, how much of that its colours tell, m; the jumper so high.
    fn scale(&mut self, g: &Going, s: &Strip, high: f64) -> V3 {
        let half = ASIDE * across(s.long);
        let mut to = [f64::INFINITY, f64::NEG_INFINITY];
        for j in 0..=24 {
            for i in -4..=4 {
                if let Some((h, _)) = self.ahead.high(g, s.long * f64::from(j) / 24.0, half * f64::from(i) / 4.0) {
                    to = [to[0].min(h), to[1].max(h)];
                }
            }
        }
        if !to[0].is_finite() {
            return self.ends.unwrap_or([0.0, 1_700.0, 500.0]);
        }
        let to = steady(self.to, to, high, 1_700.0 * s.long / FAR[1]);
        self.to = Some(to);
        let was = self.ends.unwrap_or(to);
        let now = [0, 1, 2].map(|k| eased(was[k], to[k], self.dt, 0.5));
        self.ends = Some(now);
        now
    }
}
/// The way ahead as it is found: the land as it is shown, along its nose; the same along the way it goes; what is met on that, and how it climbs, m a metre.
struct Along {
    seen: Going,
    way: Going,
    strip: Strip,
    climb: f64,
}
impl Along {
    /// So far along its way, m: how far to the right on the land as it is shown, and how far ahead.
    fn on(&self, d: f64) -> P2 {
        let [ahead, right] = self.seen.of(self.way.way(d, 0.0));
        [right, ahead]
    }
}

/// Behind it: its words' pane, and the piece of the world's.
pub fn behind(h: &mut Hand<'_>, s: &State, out: f64, mode: Mode) {
    let v = said(out);
    // (As wide as its words: past short ones it was a dark patch on bright land.)
    h.pane_box([WORDS[0] - 18.0, if mode == Mode::Space { 524.0 } else { 542.0 }, WORDS[0] + s.wide.max(80.0) + 18.0, 614.0], v, 17.0);
    let to = |a: P2, b: P2, y: f64| mix(a[0], b[0], ((y - a[1]) / (b[1] - a[1])).clamp(0.0, 1.0));
    match mode {
        Mode::Flight => h.pane(
            [480.0, 640.0],
            &|y| [to([900.0, 480.0], [640.0, 520.0], y), if y < 520.0 { to([900.0, 480.0], [1000.0, 520.0], y) } else { to([1000.0, 520.0], [950.0, 640.0], y) }],
            0.7 * v,
            26.0,
        ),
        Mode::Space | Mode::Orbit => h.pane([470.0, 640.0], &|y| [to([792.0, 470.0], [590.0, 560.0], y), to([792.0, 470.0], [994.0, 560.0], y)], 0.7 * v, 26.0),
        Mode::Hover => {}
    }
}

/// Where a line crosses the ground: a cross, a ring that beats round it.
pub fn crossed(h: &mut Hand<'_>, [x, y]: P2, colour: [f32; 3], now: f64) {
    let beat = (now * 0.9).fract();
    for k in [-1.0, 1.0] {
        h.line(&[[x - 6.0, y - 6.0 * k], [x + 6.0, y + 6.0 * k]], &Look::of(colour, 2.4));
    }
    h.ring([x, y], 8.0 + 14.0 * beat, &Look::of(colour, 1.4).op(1.0 - beat), 0.0);
}
/// A height, m: whole metres, then km.
pub fn tall(m: f64, w: &mut Words) {
    if m.abs() < 9_999.5 {
        w.grouped(m);
        let _ = write!(w, " m");
    } else {
        // (Far out, as the edge says it: by thousands, or how long light takes.)
        let mut v = Words::default();
        let unit = height(m, &mut v);
        let _ = write!(w, "{} {unit}", v.as_str());
    }
}
/// What is told beside it: a name, two lines under it.
pub struct Facts {
    pub name: Words,
    pub colour: [f32; 3],
    pub lines: [(Words, [f32; 3]); 2],
    /// The sign before its name, and before each line.
    pub signs: [Option<Sign>; 3],
}
impl Facts {
    pub fn new(colour: [f32; 3]) -> Facts {
        Facts { name: Words::default(), colour, lines: [(Words::default(), CYAN), (Words::default(), PALE)], signs: [None; 3] }
    }
    /// Laid; how wide the widest of them is, points.
    fn lay(&self, h: &mut Hand<'_>) -> f64 {
        let [x, y] = WORDS;
        let mut said = |sign: Option<Sign>, y: f64, w: &Words, say: &Say| {
            let k = say.size / 13.0;
            let past = if sign.is_some() { 18.0 * k } else { 0.0 };
            if let Some(sign) = sign {
                h.sign([x + 6.0 * k, y - 0.36 * say.size], sign, &Look::of(say.colour, 1.1 + 0.4 * k), k);
            }
            past + h.word([x + past, y], w.as_str(), say)
        };
        let mut wide = said(self.signs[0], y, &self.name, &Say::of(16.0, self.colour));
        for (i, (w, c)) in self.lines.iter().enumerate() {
            wide = wide.max(said(self.signs[i + 1], y + 18.0 + 16.0 * i as f64, w, &Say::of(12.5, *c)));
        }
        wide
    }
}

/// It, so far out and so formed, in hand or not; its land read in flight whether it is out or not. A place marked, if that was asked.
pub fn under(h: &mut Hand<'_>, small: &mut Small, s: &mut State, (out, form, hand): (f64, f64, bool), t: &Told<'_>, (n, marks): (&go::Near<'_>, &mut go::State), b: &Below<'_>) {
    let (v, all) = (soft(out), said(out));
    let mode = s.mode();
    s.reads(b, out > 0.01, marks);
    let along = s.found.take();
    if v <= 0.01 {
        return;
    }
    let mut told = None;
    let ball = b.by.and(b.body).and_then(|id| marks.ball(id)).unwrap_or(Ball::This);
    if mode != Mode::Hover {
        h.alpha(all, |h| {
            let (y, half) = if mode == Mode::Flight { (606.0, 118.0) } else { (610.0, 90.0) };
            shaft(h, [y, half], form);
            told = match (&along, mode) {
                (Some(a), _) => Some(flight(h, small, s, a, form, (n, marks), (t, b))),
                (None, Mode::Space) => Some(super::globe::globe(h, small, [between(&BALL, s.at), s.look[0]], form, t, (b, ball))),
                _ => {
                    // (Its land not read yet: formed once it is.)
                    s.formed = 0.0;
                    None
                }
            };
        });
    } else {
        told = Some(s.clear.facts(b, t));
    }
    h.moved([0.0, (1.0 - v) * 10.0], |h| {
        h.alpha(all * if hand { 1.0 } else { 0.85 }, |h| {
            if let Some(f) = &told {
                let to = f.lay(h);
                s.wide = if s.wide > 0.0 { eased(s.wide, to, s.dt, 0.25) } else { to };
            }
            // (In space, whose name: over what is told, under the steps.)
            let named = mode == Mode::Space && !b.name.is_empty();
            if named {
                h.word([WORDS[0], WORDS[1] - 20.0], b.name, &Say::of(12.5, PALE));
                s.wide = s.wide.max(h.wide(b.name, &Say::of(12.5, PALE)));
            }
            if hand {
                h.moved([0.0, if named { -20.0 } else { 0.0 }], |h| steps(h, s, mode));
            }
        });
    });
}
/// The light it stands in: from the rail, between its two tabs, up to its foot.
fn shaft(h: &mut Hand<'_>, [y, half]: P2, v: f64) {
    let from = 668.0 + h.s.sill;
    h.fade([[782.0, from], [792.0 - half, y], [802.0, from], [792.0 + half, y]], CYAN, [0.30 * v, 0.0]);
}
/// How far it is told: three steps, the one in hand said.
fn steps(h: &mut Hand<'_>, s: &State, mode: Mode) {
    let says = SAID[mode as usize];
    for (i, said) in says.iter().enumerate() {
        let by = (1.0 - (s.at - i as f64).abs()).clamp(0.0, 1.0);
        let c = if by > 0.5 { GOLD } else { LIGHT };
        h.ring([WORDS[0] + 4.0 + 13.0 * i as f64, 538.0], mix(2.2, 3.6, by), &Look::of(c, 0.0).op(mix(0.55, 1.0, by)), 1.0);
        if by > 0.5 {
            h.word([WORDS[0] + 46.0, 542.0], said, &Say::of(11.0, PALE));
        }
    }
}
/// How far ahead it is looked at, m: no farther than where it meets the ground.
fn looked(s: &State, strip: &Strip) -> f64 {
    let end = s.met(strip).map_or(strip.long, |h| h[0].min(strip.long));
    (s.look[0] * strip.long).min(end)
}
/// What covers it there, said.
fn covered(s: &State, g: &Going, d: f64) -> &'static str {
    match s.ahead.cover(g, d, 0.0) {
        Some((_, true, _)) => "Sea",
        Some((_, false, true)) => "Water",
        Some((c, ..)) => cover_name(c),
        None => "",
    }
}
fn mark(s: &State, marks: &mut go::State, b: &Below<'_>, g: &Going, d: f64) {
    let way = g.way(d, 0.0);
    let high = s.ahead.high(g, d, 0.0).map_or_else(|| b.land.coarse(way), |h| h.0);
    marks.mark(way.map(|c| c * (b.place.globe.radius + high)), super::point::small(covered(s, g, d)));
}

/// The jumper's own two angles against the level: its roll (right down, +), its nose up.
pub fn lies(b: &Body) -> P2 {
    let [port, up, nose] = ways_in(b.q);
    [port[1].atan2(up[1].abs().max(1e-6)), nose[1].clamp(-1.0, 1.0).asin()]
}

/// How far to the right of the way the land is seen along its nose is, radians.
fn yaw(seen: &Going, b: &Below<'_>) -> f64 {
    let [ahead, right] = seen.of(sum(b.up, b.nose, 1e-4));
    right.atan2(ahead)
}
/// A way out from the planet's middle, moved so far along another.
fn sum(up: V3, by: V3, k: f64) -> V3 {
    let v: V3 = core::array::from_fn(|i| up[i] + k * by[i]);
    let l = dot(v, v).sqrt();
    v.map(|c| c / l)
}

/// The land ahead: the strip, the jumper over it, the way it goes; what it says.
fn flight(
    h: &mut Hand<'_>,
    small: &mut Small,
    s: &mut State,
    a: &Along,
    form: f64,
    (n, marks): (&go::Near<'_>, &go::State),
    (t, b): (&Told<'_>, &Below<'_>),
) -> Facts {
    let Along { seen, way: g, strip, climb } = a;
    let (long, climb) = (strip.long, *climb);
    let form = form.min(s.formed);
    let [low, deep, tall_of] = s.scale(seen, strip, b.high);
    let (up, k, wide) = (TALL / deep, long / LONG, across(long));
    let ([roll, pitch], [hx, hy]) = (lies(t.body), t.head);
    let view = View::of(Room::Under, [-0.62 + 0.5 * hx, 1.04 - 0.35 * hy, 2.35], [-0.03, 0.09, -0.95], 0.47, 0.5 * roll);
    let lift = soft(1.3 * form);
    let [from, right, ahead] = seen.laid(wide, k);
    // (Its way a unit ahead: how far aside; how much longer it is. All but across, none of the land is told near it.)
    let [aside, on] = a.on(1_000.0).map(|v| v / 1_000.0);
    let (slant, longer, red) = if on > 0.3 { (aside * k / (on * wide), 1.0 / on, s.red) } else { (0.0, 1.0, 0.0) };
    let laid = Laid { first: 0, side: super::ahead::SIDE, from, right, ahead, up, base: low, foot: 0.05, tall: tall_of, line: [b.high, climb * k * longer, red], falls: 0.0 };
    small.land(
        &view,
        &small::Land { mesh: AHEAD, laid, cells: [1.0 / LINES, slant], ends: [-2.55, -LONG], low: LAND[0], high: LAND[1], thick: 0.90, strong: 1.0, formed: form, span: LONG, lift },
    );
    let way = |d: f64| b.high + d * climb;
    let put = |x: f64, y: f64, d: f64| [x / wide, (y - low) * up * lift, -d / k];
    let lying = stood([yaw(seen, b), rolled(t.body), pitch]);
    let ship = |small: &mut Small, d: f64, c: V3, big: f64| {
        let [x, z] = a.on(d);
        let m = turns::all([turns::moved(put(x, way(d), z)), lying, turns::scaled(big)]);
        small.ship(&view, &m, &Ship { ramp: 0.0, pods: 1.0, gear: 0.0, colours: [c, light(WHITE), c, c], lines: 0.0, formed: form });
    };
    ship(small, 0.0, light(GOLD), 0.028);
    // (No farther along its way than the land shown goes.)
    let most = long.min(if on > 0.0 { long / on } else { 0.0 }).min(ASIDE * wide / aside.abs().max(1e-6));
    let met = s.met(strip).filter(|q| q[0] <= most);
    let (end, look) = (met.map_or(most, |q| q[0]), looked(s, strip).min(most));
    let looks = look > 0.01 * long;
    if looks {
        ship(small, look, [0.8, 0.95, 1.05], 0.024);
    }
    small.lay(h, Room::Under, AT);
    let ground = |d: f64| s.ahead.high(g, d, 0.0).map_or(low, |q| q.0);
    let side = h.s.side;
    let at = |x: f64, y: f64, d: f64| Small::from(side, Room::Under, AT, view.point(put(x, y, d)));
    h.alpha(come_all(form), |h| {
        const N: usize = 61;
        let d = |i: usize| mix(0.1 * k, end, i as f64 / (N - 1) as f64);
        let along = |d: f64, y: f64| {
            let [x, z] = a.on(d);
            at(x, y, z)
        };
        let over: [P2; N] = core::array::from_fn(|i| along(d(i), way(d(i))));
        let foot: [P2; N] = core::array::from_fn(|i| along(d(i), ground(d(i)) + 20.0));
        let part = |i: usize| i as f64 / (N - 1) as f64;
        h.line_by(&foot, &Look::of(GOLD, 1.2).glow(1.0), &|i| mix(0.75, 0.25, part(i)));
        for i in (0..N).step_by(10) {
            h.line(&[over[i], foot[i]], &Look::of(GOLD, 0.8).op(0.3 * (1.0 - i as f64 / 80.0)).glow(0.0));
        }
        let last = if met.is_some() { 1.0 } else { 0.15 };
        h.line_by(&over, &Look::of(GOLD, 1.7), &|i| if part(i) < 0.6 { mix(1.0, 0.9, part(i) / 0.6) } else { mix(0.9, last, (part(i) - 0.6) / 0.4) });
        if met.is_some() {
            crossed(h, over[N - 1], AMBER, t.now);
        } else if !looks && strip.top[1].is_finite() && strip.top[0] > 0.15 * long && strip.top[0] < most {
            // (Nearer, it would be laid on the jumper.)
            let [x, y] = along(strip.top[0], strip.top[1]);
            h.line(&[[x, y - 3.0], [x, y - 11.0]], &Look::of(PALE, 1.0).glow(1.0));
            let mut w = Words::default();
            tall(strip.top[1] - b.sea.unwrap_or(0.0), &mut w);
            h.word([x, y - 14.0], w.as_str(), &Say::of(11.0, PALE).to(Align::Middle));
        }
        if looks {
            let (p, q) = (along(look, way(look)), along(look, ground(look)));
            h.line(&[p, q], &Look::of(WHITE, 1.2).dashed([3.0, 3.0], 0.0).glow(2.0));
            h.ring(q, 2.4, &Look::of(WHITE, 0.0), 1.0);
        }
        // (What lies near its way, by its mark.)
        marks.near(n, &mut |of: V3, kind: Kind, chosen: bool| {
            let l = dot(of, of).sqrt().max(1.0);
            let [d, a] = seen.of(of.map(|c| c / l));
            if d > 0.015 * long && d < 0.9 * long && a.abs() < 0.6 * wide {
                let [x, y] = at(a, s.ahead.high(seen, d, a).map_or(low, |q| q.0) + 30.0, d);
                h.line(&[[x, y], [x, y - 9.0]], &Look::of(if chosen { GOLD } else { CYAN }, 1.0).glow(1.0));
                h.mark([x, y - 15.0], kind, if chosen { GOLD } else { WHITE }, 0.7, (1.0, 4.0));
            }
        });
        // (On the right of the strip from either seat.)
        let [x, y] = Small::from(side, Room::Under, AT, view.point([ASIDE, -0.05, -0.5 * LONG]));
        let mut w = Words::default();
        let _ = if long < 10_000.0 { write!(w, "{:.1} km", 0.0005 * long) } else { write!(w, "{:.0} km", 0.0005 * long) };
        h.word([x + 12.0 * side, y + 6.0], w.as_str(), &Say::of(10.5, PALE).op(0.9).to(if side > 0.0 { Align::Start } else { Align::End }));
    });
    told(s, (g, strip, climb), look.min(end), looks, t, b)
}
/// What is said of it: where it is looked at ahead; the ground it meets; or what is under it, and that it clears it all.
fn told(s: &State, (g, strip, climb): (&Going, &Strip, f64), look: f64, looks: bool, t: &Told<'_>, b: &Below<'_>) -> Facts {
    let mut f = Facts::new(WHITE);
    if looks {
        f.signs = [Some(Sign::Right), Some(Sign::Over), None];
        if strip.v > SLOW {
            time(look / strip.v, &mut f.name);
            let _ = write!(f.name, " · ");
        }
        distance_on(look, &mut f.name);
        let over = b.high + look * climb - s.ahead.high(g, look, 0.0).map_or(b.high, |h| h.0);
        tall(over.max(0.0), &mut f.lines[0].0);
        f.lines[1].0 = super::point::small(covered(s, g, look));
    } else if let Some([d, after]) = s.met(strip).filter(|h| h[0] <= strip.long) {
        // (The ground met: how soon, how far; how much to climb to clear it.)
        f.colour = AMBER;
        f.signs = [Some(Sign::Falls), None, None];
        time(after, &mut f.name);
        let _ = write!(f.name, " · ");
        distance_on(d, &mut f.name);
        f.signs[1] = Some(if strip.need < 1.0 { Sign::Right } else { Sign::Up });
        tall((strip.need / 10.0).ceil().max(0.0) * 10.0, &mut f.lines[0].0);
    } else {
        let _ = write!(f.name, "{}", covered(s, g, 0.0));
        // (It goes over it all by itself, or clears it by so much.)
        if s.keeps && strip.clear < 10.0 {
            f.signs[1] = Some(Sign::Clear);
        } else {
            f.signs[1] = Some(Sign::Over);
            tall((strip.clear / 10.0).floor() * 10.0, &mut f.lines[0].0);
        }
        f.signs[2] = Some(if t.air.is_some() { Sign::Air } else { Sign::NoAir });
        air(&mut f.lines[1].0, t, b);
    }
    f
}
/// The air there, its pressure and its warmth.
pub fn air(w: &mut Words, t: &Told<'_>, b: &Below<'_>) {
    let _ = match (t.air, b.warm) {
        (Some(p), Some(c)) if p >= 1.0 => write!(w, "{p:.0} hPa · {c:.0} °C"),
        (Some(p), Some(c)) => write!(w, "{p:.1} hPa · {c:.0} °C"),
        _ => Ok(()),
    };
}
/// A length after what is written.
pub fn distance_on(m: f64, w: &mut Words) {
    let mut d = Words::default();
    distance(m, &mut d);
    let _ = write!(w, "{}", d.as_str());
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::craft::Craft;

    /// Over flat land it clears it all and meets nothing, level; sinking, it meets it where its way does, told in time; still, nothing is met.
    #[test]
    fn the_ground_ahead_is_met_where_the_way_goes() {
        let flat = |_: f64| 100.0;
        let s = strip(20_000.0, 200.0, [600.0, 0.0], &flat);
        assert_eq!((s.hits, s.clear, s.top[1], s.need), (None, 500.0, 100.0, 0.0));
        let s = strip(20_000.0, 200.0, [600.0, -0.05], &flat);
        let [d, after] = s.hits.expect("met");
        assert!((d - 9_800.0).abs() < 0.5 && (after - d / 200.0).abs() < 1e-9 && s.need == 0.0, "{d}, {}", s.need);
        // (Slowly and low: told truly all the way down, not by the hundred metres.)
        for high in [140.0, 120.0, 110.0, 104.0] {
            let [d, _] = strip(20_000.0, 32.0, [high, -0.5], &flat).hits.expect("met");
            let near = (0.4 * (high - 100.0_f64)).min(10.0);
            assert!((d - (high - 100.0 - near) / 0.5).abs() < 0.5, "from {high}: {d}");
        }
        assert!(strip(20_000.0, 1.0, [600.0, -0.05], &flat).hits.is_none(), "still");
        // (From 7 m up, level: not met at its first step.)
        assert!(strip(20_000.0, 200.0, [107.0, 0.0], &flat).hits.is_none());
    }
    /// A hill ahead is met, and what it asks to climb clears it by a hundred metres; one past the strip but within a minute is told too.
    #[test]
    fn a_hill_ahead_is_told() {
        let hill = |d: f64| if (8_000.0..9_000.0).contains(&d) { 900.0 } else { 0.0 };
        let s = strip(20_000.0, 300.0, [500.0, 0.0], &hill);
        assert!((s.hits.expect("met")[0] - 8_000.0).abs() < 130.0);
        assert_eq!((s.need, s.top[1], s.clear), (500.0, 900.0, -400.0));
        let s = strip(5_000.0, 300.0, [500.0, 0.0], &hill);
        assert!(s.hits.expect("met")[0] > s.long && s.top[1] == 0.0);
    }
    /// Its reaches one after the other, evenly by their share; up goes farther, down nearer; a look goes no farther than its end.
    #[test]
    fn its_reaches_follow() {
        assert_eq!([0.0, 1.0, 2.0].map(|k| between(&FAR, k).round()), FAR);
        assert!((between(&FAR, 0.5) - 10_000.0).abs() < 1e-6);
        let mut s = State::default();
        s.step(0.1, (Mode::Flight, Some(500.0)), 80.0);
        assert_eq!(s.zoom, 1);
        s.nearer(-1);
        s.nearer(-1);
        assert_eq!(s.zoom, 2);
        for _ in 0..4 {
            s.nearer(1);
        }
        assert_eq!(s.zoom, 0);
        for _ in 0..20 {
            s.aside(1.0);
        }
        s.step(9.0, (Mode::Flight, Some(500.0)), 80.0);
        assert!((s.look[0] - 1.0).abs() < 1e-6);
        s.step(0.1, (Mode::Space, None), 80.0);
        assert_eq!((s.look, s.zoom), ([0.0; 2], 1), "another mode, from its start");
    }
    /// Hovering, the hologram of the ground is there up to its ship's height, gone soon after, back 5 m under it; over it, what is shown is the land ahead, and what it
    /// would meet is told of as nothing wrong.
    #[test]
    fn hovering_high_its_hologram_goes() {
        let mut s = State::default();
        for (craft, upto) in [(Craft::Jumper, 80.0), (Craft::Teltak, 120.0)] {
            let mut at = |over: f64| {
                for _ in 0..30 {
                    s.step(1.0 / 60.0, (Mode::Hover, Some(upto + over)), craft.spec().shows_ground);
                }
                (s.holo, s.mode() == Mode::Hover)
            };
            assert_eq!([-upto, -1.0, 1.0, -2.0, -6.0, 0.0].map(&mut at), [(1.0, true), (1.0, true), (0.0, false), (0.0, false), (1.0, true), (1.0, true)]);
        }
        s.strip = Some(Strip { long: 1.0, v: 9.0, hits: Some([5.0, 0.5]), top: [0.0; 2], clear: 0.0, need: 0.0 });
        s.step(0.01, (Mode::Hover, Some(300.0)), 80.0);
        s.strip = Some(Strip { long: 1.0, v: 9.0, hits: Some([5.0, 0.5]), top: [0.0; 2], clear: 0.0, need: 0.0 });
        assert_eq!(s.meets(), None);
    }
    /// Low in flight mode it goes over the land by itself: no ground is met ahead, till it is well over the height it keeps; keeping none (its engine off), it is.
    #[test]
    fn what_it_goes_over_by_itself_is_not_met() {
        let mut s = State::default();
        let mut met = |over: Option<f64>| {
            s.kept(over);
            s.step(0.01, (Mode::Flight, Some(50.0)), 80.0);
            s.strip = Some(Strip { long: 1.0, v: 9.0, hits: Some([5.0, 0.5]), top: [0.0; 2], clear: 0.0, need: 0.0 });
            s.meets().is_some()
        };
        let over = [None, Some(300.0), Some(90.0), Some(70.0), Some(-2.0), Some(110.0), Some(130.0), Some(90.0), Some(0.0), None];
        assert_eq!(over.map(&mut met), [true, true, true, false, false, false, true, true, false, true]);
        // (Nor is the land near its way red then; it is again once that is over.)
        let mut red = |over: Option<f64>| {
            s.kept(over);
            (0..120).for_each(|_| s.step(1.0 / 60.0, (Mode::Flight, Some(50.0)), 80.0));
            s.red
        };
        assert_eq!([Some(0.0), Some(130.0), None].map(&mut red), [0.0, RED, RED]);
    }
}
