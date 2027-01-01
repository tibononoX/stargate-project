//! THE JUMPER: the display on its glass's right, its first page, that shows it as it is; the others, `pages.rs` (rust/docs/systems/the-jumpers-hud-displays.md; docs/rust-plan/16-flying-better/06-the-displays.md,
//! step 3; the mockup's `shipOut`): itself in light from right behind, its nose always ahead, leaning as one steers, its ramp, its pods and its lights as they are; under it what can be turned on or off,
//! each with its key and why it stands as it does; the one in hand pointed at on it. Nothing here asks the computer for memory.
use core::fmt::Write;

pub mod options;
pub mod pages;
pub mod plated;
pub mod settings;

use sim::craft::Craft;

use super::called::{eased, gone};
use super::hand::{Hand, Icon, Look, P2, Say, mix, soft};
use super::sheet::ship_spine;
use super::small::{Room, Ship, Small, V3, View, light, times, turns};
use super::{Told, come, said};
use crate::hud_edge::Mode;
use crate::hud_painter::{AMBER, Align, BLUE, CYAN, GOLD, LIGHT, PALE, WHITE, Words};
use crate::hud_signs::Sign;
use pages::{PAGES, SETTINGS, STATUS};

/// One of its pages goes, and another comes, in so long, s.
const TURNS: f64 = 0.16;
const WIDE: f64 = 196.0;
/// Where its picture is laid; where its rows are, each so far under the last.
const AT: P2 = [1150.0, 322.0];
const TITLE: f64 = 336.0;
const ROWS: [f64; 2] = [510.0, 34.0];
/// How far it leans with all of what is asked, radians: its nose up, to the right, its roll; how soon, s.
const LEANS: V3 = [0.3, 0.42, 0.5];
const SOON: f64 = 0.13;
/// Its hull's colour.
const HULL: V3 = [0.07, 0.62, 0.82];
pub const ENGINE: usize = 0;
pub const LIGHTS: usize = 1;
pub const RAMP: usize = 2;
pub const NAMES: [&str; 3] = ["Engine", "Lights", "Ramp"];
const SIGNS: [Sign; 3] = [Sign::Power, Sign::Light, Sign::Ramp];

fn row(i: usize) -> f64 {
    ROWS[0] + ROWS[1] * i as f64
}

/// What of it is on, open or wrong.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Parts {
    pub engine: bool,
    pub lights: bool,
    /// How far down its ramp is, and where it goes (0 shut, 1 open).
    pub ramp: [f64; 2],
    /// Its ramp, off the ground, waits to be asked for again before it goes down.
    pub waits: bool,
    /// How far out its landing gear is, where it goes in.
    pub gear: f64,
}
impl Parts {
    fn is(&self, k: usize) -> bool {
        match k {
            ENGINE => self.engine,
            LIGHTS => self.lights,
            _ => self.ramp[1] > 0.0,
        }
    }
}

/// What of it a place of the sheet is on: a page's sign; of the first page, a part; of the settings, one.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Page(usize),
    Part(usize),
    Set(usize),
}
/// What the display keeps: the page it is on, how much of each is there, its settings, the sign the cursor is on; of the first page the row in hand, how far the hand's band has come to it, how far it leans with what is asked
/// of it (its nose up, to the right, its roll; each -1 to 1); its engine and its lights as they come up.
#[derive(Clone, Copy, Debug, Default)]
pub struct State {
    pub page: usize,
    there: [f64; PAGES.len()],
    pub set: settings::State,
    pub tip: Option<usize>,
    pub hand: usize,
    lit: f64,
    lean: V3,
    parts: P2,
    /// Where its ramp goes, 0 or 1; whether its engine runs.
    ramp: f64,
    waits: bool,
    engine: bool,
    /// Its way in is a hatch, not a ramp.
    pub hatch: bool,
}
impl State {
    /// Called: on its first page.
    pub fn called(&mut self) {
        (self.page, self.there) = (STATUS, [1.0, 0.0, 0.0]);
    }
    /// Another page: the next, or the one before.
    pub fn aside(&mut self, by: isize) {
        self.turned_to(self.page.saturating_add_signed(by));
    }
    pub fn turned_to(&mut self, k: usize) {
        self.page = k.min(PAGES.len() - 1);
    }
    /// How much of a page is there: the one left is gone before the next comes.
    pub fn shows(&self, page: usize) -> f64 {
        soft(2.0 * self.there[page] - 1.0)
    }
    /// What Enter does to what is in hand, as the hints say it.
    pub fn does(&self) -> &'static str {
        if self.page == SETTINGS {
            return "Change it";
        }
        match (self.hand, self.ramp > 0.0) {
            (ENGINE, _) => engine_does(self.engine),
            (LIGHTS, _) => "Lights",
            (_, false) if self.waits => {
                if self.hatch {
                    "Confirm: open the hatch"
                } else {
                    "Confirm: open the ramp"
                }
            }
            (_, false) => {
                if self.hatch {
                    "Open the hatch"
                } else {
                    "Open the ramp"
                }
            }
            (_, true) => {
                if self.hatch {
                    "Shut the hatch"
                } else {
                    "Shut the ramp"
                }
            }
        }
    }
    /// How far its engine has come up.
    pub fn engine(&self) -> f64 {
        self.parts[0]
    }
    pub fn on(&mut self, by: isize) {
        if self.page == SETTINGS {
            return self.set.on(by);
        }
        self.hand = self.hand.saturating_add_signed(by).min(NAMES.len() - 1);
    }
    /// What the cursor points at taken in hand.
    pub fn pointed(&mut self, s: Spot) {
        match s {
            Spot::Part(i) => self.hand = i,
            Spot::Set(i) => self.set.hand = i,
            Spot::Page(_) => {}
        }
    }
    /// `asks`: what its pilot asks of its turning now (its nose up, to the right, its roll; each -1 to 1).
    pub fn step(&mut self, dt: f64, parts: &Parts, asks: V3) {
        self.lit = eased(self.lit, self.hand as f64, dt, 0.045);
        for (k, v) in self.there.iter_mut().enumerate() {
            *v = gone(*v, if k == self.page { 1.0 } else { 0.0 }, dt, TURNS);
        }
        self.set.step(dt);
        (self.ramp, self.waits, self.engine) = (parts.ramp[1], parts.waits, parts.engine);
        self.lean = [0, 1, 2].map(|k| eased(self.lean[k], asks[k].clamp(-1.0, 1.0), dt, SOON));
        let on = |v: bool| f64::from(u8::from(v));
        self.parts = [eased(self.parts[0], on(parts.engine), dt, 0.15), eased(self.parts[1], on(parts.lights), dt, 0.06)];
    }
}
/// What its key does to the engine, as the hints say it.
pub fn engine_does(on: bool) -> &'static str {
    if on { "Engine off" } else { "Engine on" }
}
/// What of it a place of the glass is on. (The systems' own: `deck/glass.rs`.)
pub fn at(s: &State, p: P2) -> Option<Spot> {
    let of = || match s.page {
        STATUS => row_at(p).map(Spot::Part),
        SETTINGS => settings::at(&s.set, p).map(Spot::Set),
        _ => None,
    };
    pages::at(p).map(Spot::Page).or_else(of)
}
/// Where it lies on the glass, a box round it, on its first page or on its settings.
pub fn round(s: &State) -> [f64; 4] {
    let right = ship_spine(330.0) + 20.0;
    if s.page == SETTINGS {
        let foot = settings::foot(&s.set);
        return [ship_spine(foot) - settings::WIDE - 14.0, 316.0, right, foot];
    }
    [1150.0, 316.0, right, 610.0]
}
fn row_at([x, y]: P2) -> Option<usize> {
    (0..NAMES.len()).find(|i| {
        let v = row(*i);
        (y - v).abs() < 15.0 && x > ship_spine(v) - WIDE - 10.0 && x < ship_spine(v) + 14.0
    })
}

/// Behind it.
pub fn behind(h: &mut Hand<'_>, s: &State, v: f64) {
    let set = s.shows(SETTINGS);
    if set > 0.01 {
        let foot = settings::foot(&s.set);
        h.pane([356.0, foot], &|y| [ship_spine(y) - settings::WIDE - 12.0, ship_spine(y) - 6.0], 0.9 * said(v) * set, 20.0);
    }
    let v = v * s.shows(STATUS);
    if v <= 0.01 {
        return;
    }
    let left = |y: f64| {
        if y < 420.0 {
            mix(1210.0, 1180.0, ((y - 356.0) / 64.0).clamp(0.0, 1.0))
        } else if y < 480.0 {
            mix(1180.0, ship_spine(480.0) - WIDE, (y - 420.0) / 60.0)
        } else {
            ship_spine(y.min(590.0)) - WIDE
        }
    };
    h.pane([356.0, 590.0], &|y| [left(y), ship_spine(y.clamp(356.0, 590.0)) - 12.0], said(v), 17.0);
}

/// What goes with each: how hard its throttle pushes; the air its ramp opens on.
fn why(k: usize, t: &Told<'_>) -> (Option<Sign>, Words) {
    let mut w = Words::default();
    let sign = match (k, t.mode, t.air) {
        (ENGINE, Mode::Flight | Mode::Space, _) if t.parts.engine => {
            let _ = write!(w, "{:.0} %", t.throttle * 100.0);
            Some(Sign::Faster)
        }
        (RAMP, _, Some(a)) => {
            let _ = write!(w, "{a:.0} hPa");
            Some(Sign::Air)
        }
        (RAMP, _, None) => Some(Sign::NoAir),
        _ => None,
    };
    (sign, w)
}

/// It, so far out and so formed, in hand or not.
pub fn ship(h: &mut Hand<'_>, small: &mut Small, s: &State, (out, form, hand): (f64, f64, bool), t: &Told<'_>) {
    let (v, all) = (soft(out), said(out));
    if v <= 0.01 {
        return;
    }
    let wrong = t.wrong.said[Icon::Ship as usize].is_some();
    h.moved([0.0, (1.0 - v) * 14.0], |h| {
        h.alpha(v, |h| {
            h.title([ship_spine(TITLE) + 8.0, TITLE], Icon::Ship, -1.0);
            const N: usize = 54;
            let foot = mix(660.0, 342.0, v);
            let y = |k: usize| mix(660.0, foot, k as f64 / (N - 1) as f64);
            let points: [P2; N] = core::array::from_fn(|k| [ship_spine(y(k)), y(k)]);
            h.line_by(&points, &Look::of(BLUE, 1.8).op(if hand { 1.0 } else { 0.6 }), &|k| mix(0.45, 1.0, ((614.0 - y(k)) / 50.0).clamp(0.0, 1.0)));
        });
        h.alpha(all, |h| pages::glass(h, s));
        h.there(all * s.shows(SETTINGS), |h| settings::glass(h, &s.set, hand));
        let all = all * s.shows(STATUS);
        if all <= 0.01 {
            return;
        }
        let fly = !t.mode.folded();
        let model = model(s.lean, t.now, fly);
        let a = t.head[0] * 0.25;
        let view = seen([21.4 * a.sin(), 7.6 - t.head[1] * 2.0, -21.4 * a.cos()], &model, (t.body.craft, t.parts.ramp[0]));
        picture(small, &view, &model, s, (form, hand, wrong, fly), t);
        h.alpha(all, |h| {
            small.lay(h, Room::Ship, AT);
            lights(h, &view, &model, s, (form, fly), t);
            for i in 0..NAMES.len() {
                h.alpha(come(out, i as f64, 3), |h| one(h, i, s, (hand, wrong), t));
            }
            if hand && form > 0.7 {
                h.alpha(soft((form - 0.7) / 0.3), |h| pointed(h, &view, &model, s, wrong, t));
            }
        });
    });
}

/// How wide an angle it is seen in, at what height of it; the room its picture has over its rows, points down its corner.
const SEEN: P2 = [0.385, 1.1];
const FITS: P2 = [16.0, 170.0];
/// From its eye: over its rows however steep it lies, its ramp down or not: seen from farther where it is taller than its room, and that much higher.
fn seen(eye: V3, model: &super::small::M4, (craft, ramp): (Craft, f64)) -> View {
    let of = |wide: f64, at: f64| View::of(Room::Ship, eye, [0.0, at, 0.1], wide, 0.0);
    let corners = (craft.spec().little.corners)(ramp);
    let reaches = |v: &View| {
        corners.iter().flat_map(|c| [*c, [-c[0], c[1], c[2]]]).fold([f64::INFINITY, f64::NEG_INFINITY], |r, c| {
            let y = v.point(turns::put(model, c))[1];
            [r[0].min(y), r[1].max(y)]
        })
    };
    let [top, foot] = reaches(&of(SEEN[0], SEEN[1]));
    let wide = SEEN[0] * ((foot - top) / (FITS[1] - FITS[0])).max(1.0);
    // (How far a metre of it is there, points.)
    let away = (eye[0] * eye[0] + eye[2] * eye[2]).sqrt().hypot(eye[1] - SEEN[1]);
    let metre = 0.5 * Room::Ship.at()[3] / (away * (0.5 * wide).tan());
    let past = (reaches(&of(wide, SEEN[1]))[1] - FITS[1]).max(0.0);
    of(wide, SEEN[1] - past / metre)
}
/// How it lies: level, its nose ahead, whatever the land does under it (the owner, 2026-12-26: "always keep it facing forward, but make it react to roll yaw pitch input"),
/// leaning with what is asked, a slow sway of its own with it.
fn model([up, right, roll]: V3, now: f64, fly: bool) -> super::small::M4 {
    let idle = if fly { 0.012 } else { 0.02 };
    turns::all([turns::y(-LEANS[1] * right), turns::x(-LEANS[0] * up - idle * (now * 0.53 + 1.0).sin()), turns::z(LEANS[2] * roll + idle * (now * 0.7).sin())])
}
fn on_sheet(h: &Hand<'_>, view: &View, model: &super::small::M4, p: V3) -> P2 {
    Small::over(h, Room::Ship, AT, view.point(turns::put(model, p)))
}

fn picture(small: &mut Small, view: &View, model: &super::small::M4, s: &State, (form, hand, wrong, fly): (f64, bool, bool, bool), t: &Told<'_>) {
    let [power, _] = s.parts;
    let more = 1.0 + 0.35 * (t.now * 5.0).sin();
    let held = |k: usize| hand && s.hand == k;
    let hull = times(HULL, mix(0.22, 1.0, power));
    let ramp = if wrong {
        times(light(AMBER), 0.8 + 0.3 * more)
    } else if t.parts.ramp[0] > 0.04 {
        light(GOLD)
    } else {
        times(hull, if held(RAMP) { 1.7 } else { 1.0 })
    };
    let (out, push) = (t.body.pods.at * power, if fly { 0.6 + 0.8 * t.throttle } else { 0.5 });
    let gold = times(light(GOLD), out * push);
    let pods = times([0, 1, 2].map(|k| gold[k] + hull[k] * (1.0 - out)), if held(ENGINE) { 0.9 + 0.3 * more } else { 1.0 });
    let glass = times([0.35, 0.95, 1.1], mix(0.3, 1.0, power));
    small.ship(view, model, &Ship { ramp: t.parts.ramp[0], pods: t.body.pods.at, gear: t.parts.gear, colours: [hull, glass, ramp, pods], lines: 1.0, formed: form });
}

/// The light of its lamps, and what its pods throw behind them.
fn lights(h: &mut Hand<'_>, view: &View, model: &super::small::M4, s: &State, (form, fly): (f64, bool), t: &Told<'_>) {
    if form <= 0.6 {
        return;
    }
    let [power, lamps] = s.parts;
    let beam = |h: &mut Hand<'_>, a: V3, [x, y, z]: V3, half: f64, colour: [f32; 3], strong: f64| {
        let [from, l, r] = [a, [x - half, y, z], [x + half, y, z]].map(|p| on_sheet(h, view, model, p));
        h.beam(from, [l, r], colour, strong);
    };
    if lamps > 0.02 {
        h.alpha(lamps, |h| {
            for x in [-1.05, 1.05] {
                beam(h, [x, 0.45, 4.2], [x, -0.1, 9.4], 1.1, GOLD, 0.75);
                let at = on_sheet(h, view, model, [x, 0.45, 4.2]);
                h.ring(at, 1.6, &Look::of(WHITE, 0.0).glow(8.0), 1.0);
            }
        });
    }
    if fly && t.body.pods.at * power > 0.5 && t.throttle > 0.02 {
        for x in [-2.75, 2.75] {
            // (Past half its throttle it grows little: it would cross the spine and what is beyond.)
            let push = t.throttle.min(0.5) + 0.12 * (t.throttle - 0.5).max(0.0);
            let far = -2.9 - 6.5 * push * (1.0 + 0.05 * (t.now * 31.0 + x).sin());
            beam(h, [x, 1.0, -2.7], [x, 1.0, far], 0.24, CYAN, 0.85);
        }
    }
}

/// A row of it.
fn one(h: &mut Hand<'_>, i: usize, s: &State, (hand, wrong): (bool, bool), t: &Told<'_>) {
    let (y, is) = (row(i), t.parts.is(i));
    let x = ship_spine(y);
    let by = if hand { (1.0 - (i as f64 - s.lit).abs()).clamp(0.0, 1.0) } else { 0.0 };
    let bad = i == RAMP && wrong;
    let colour = |off: [f32; 3]| {
        if bad {
            AMBER
        } else if is {
            GOLD
        } else {
            off
        }
    };
    if by > 0.01 {
        let far = x - WIDE - 8.0;
        h.band([[ship_spine(y - 17.0) - 2.0, y - 17.0], [ship_spine(y + 17.0) - 2.0, y + 17.0]], [[far, y - 17.0], [far, y + 17.0]], by);
    }
    h.ring([x, y], mix(4.6, 5.8, by), &Look::of(colour(LIGHT), 1.6).glow(if is { 9.0 } else { 3.0 }), if is { 1.0 } else { 0.12 });
    // (Its sign; its name, its key and what goes with it, of the one in hand alone. On or off is the ring's to say.)
    h.sign([x - 24.0, y], SIGNS[i], &Look::of(colour(PALE), 1.6).glow(3.0), mix(1.2, 1.45, by));
    if i == RAMP && t.parts.waits {
        h.word([x - 42.0, y + 5.0], "?", &Say::of(14.0, AMBER).to(Align::End));
    }
    if by > 0.01 {
        h.alpha(by, |h| {
            let (name, key) = (Say::of(14.0, WHITE), Say::of(11.0, LIGHT));
            let wide = h.word([x - WIDE, y - 0.5], NAMES[i], &name);
            h.word([x - WIDE + wide + 10.0, y - 0.5], t.keys[i].as_str(), &key);
            let (sign, w) = why(i, t);
            if let Some(sign) = sign {
                let look = Look::of(if sign == Sign::NoAir { AMBER } else { PALE }, 1.2);
                h.sign([x - WIDE + 5.0, y + 9.5], sign, &look, 0.8);
                h.word([x - WIDE + 15.0, y + 13.5], w.as_str(), &Say::of(11.0, PALE));
            }
        });
    }
}

/// The part in hand pointed at on it: a ring on it, a line from there to its row.
fn pointed(h: &mut Hand<'_>, view: &View, model: &super::small::M4, s: &State, wrong: bool, t: &Told<'_>) {
    let i = s.hand;
    let part = match i {
        RAMP => [0.0, mix(1.35, -0.15, t.parts.ramp[0]), mix(-3.35, -4.3, t.parts.ramp[0])],
        LIGHTS => [1.05, 0.45, 4.2],
        _ => [1.9, 1.3, -1.4],
    };
    let p = on_sheet(h, view, model, part);
    let y = row(i);
    let x = ship_spine(y) - WIDE - 16.0;
    let colour = if i == RAMP && wrong { AMBER } else { WHITE };
    h.ring(p, 4.0, &Look::of(colour, 1.4), 0.0);
    let bend = if i > 0 { (p[1] + 14.0).min(484.0) } else { (y - 20.0).min(p[1] - 0.14 * (x - p[0])) };
    h.line(&[[p[0] - 4.0, p[1] + 1.0], [x, bend], [x, y], [x + 10.0, y]], &Look::of(colour, 1.0).op(0.75).glow(2.0));
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Its nose goes the way asked, and it rolls that way; let go of, it is level and ahead again.
    #[test]
    fn it_leans_as_one_steers() {
        let nose = |l: V3| turns::put(&model(l, 0.0, true), [0.0, 0.0, 1.0]);
        let port = |l: V3| turns::put(&model(l, 0.0, true), [1.0, 0.0, 0.0]);
        assert!(nose([1.0, 0.0, 0.0])[1] > 0.2 && nose([-1.0, 0.0, 0.0])[1] < -0.2, "its nose up, down");
        assert!(nose([0.0, 1.0, 0.0])[0] < -0.3, "to the right: away from its port");
        assert!(port([0.0, 0.0, 1.0])[1] > 0.4, "rolled right: its port side up");
        let mut s = State::default();
        s.step(1.0, &Parts::default(), [1.0, -1.0, 1.0]);
        assert!(s.lean.iter().all(|l| l.abs() > 0.9));
        s.step(1.0, &Parts::default(), [0.0; 3]);
        assert!(s.lean.iter().all(|l| l.abs() < 0.01) && nose(s.lean)[2] > 0.99);
    }
    /// However it leans, its picture stays over its rows and under its title.
    #[test]
    fn it_never_lies_on_its_rows() {
        for k in 0..27 {
            for a in [0.0, 0.0625, -0.0625_f64] {
                for ramp in [0.0, 1.0] {
                    let model = model([k % 3, k / 3 % 3, k / 9].map(|v| f64::from(v) - 1.0), 0.0, false);
                    let v = seen([21.4 * a.sin(), 7.6, -21.4 * a.cos()], &model, (Craft::Jumper, ramp));
                    for c in [[1.9, 2.75, -4.1], [1.6, 0.0, 4.5], [3.1, 0.1, -2.9], [1.1, mix(2.4, -0.4, ramp), mix(-4.1, -5.9, ramp)]] {
                        for x in [c[0], -c[0]] {
                            let y = v.point(turns::put(&model, [x, c[1], c[2]]))[1];
                            assert!(y < FITS[1] + 4.0 && y > FITS[0] - 14.0, "{k} {a} {ramp}: {y}");
                        }
                    }
                }
            }
        }
    }
}
