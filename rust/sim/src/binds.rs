//! The controls as the player binds them (today's `camera/binds.ts`, and `footControls.ts` for who walks): on foot a key each, by its place on
//! the keyboard; in flight each way of going or turning bound to axes (a device's, or the mouse as a stick), each tuned, and to pairs of keys or
//! buttons, ramped; the jumper's buttons to keys or buttons. A device is known by its name, or none for any controller laid out as the standard one
//! (an Xbox controller), so that two never mix. Read each beat from what is held (`Now`): the rules never see a key. Pure.
use std::sync::Arc;

use base::sums::{exp, length, power};

use crate::foot::{Input, Pace, STILL};

/// A key by its place on the keyboard: its name as browsers have it (`KeyW`, `ShiftLeft`, `Space`), twenty letters at the most.
#[derive(Clone, Copy, PartialEq, Eq, Hash)]
pub struct Key([u8; 20]);
impl Key {
    pub const fn of(code: &str) -> Key {
        let (bytes, mut key, mut i) = (code.as_bytes(), [0u8; 20], 0);
        while i < bytes.len() && i < 20 {
            key[i] = bytes[i];
            i += 1;
        }
        Key(key)
    }
    pub fn code(&self) -> &str {
        let n = self.0.iter().position(|b| *b == 0).unwrap_or(20);
        core::str::from_utf8(&self.0[..n]).unwrap_or("")
    }
}
impl core::fmt::Debug for Key {
    fn fmt(&self, f: &mut core::fmt::Formatter<'_>) -> core::fmt::Result {
        f.write_str(self.code())
    }
}
/// A device by its name; none: any controller laid out as the standard one.
pub type Device = Option<Arc<str>>;
/// Which way an axis goes to count as pressed: from its middle, to its + or its - end; or, one that rests at an end (a pedal, a lever), off its low or its high end.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Way {
    Up,
    Down,
    FromLow,
    FromHigh,
}
pub const WAYS: [Way; 4] = [Way::Up, Way::Down, Way::FromLow, Way::FromHigh];
impl Way {
    /// The way of an axis that rested there and is now there.
    pub fn of(rest: f64, now: f64) -> Way {
        match (rest, now > rest) {
            (r, _) if r < -0.5 => Way::FromLow,
            (r, _) if r > 0.5 => Way::FromHigh,
            (_, true) => Way::Up,
            _ => Way::Down,
        }
    }
    /// How far along that way an axis is, 0 to 1.
    fn far(self, v: f64) -> f64 {
        match self {
            Way::Up => v,
            Way::Down => -v,
            Way::FromLow => 0.5 * (v + 1.0),
            Way::FromHigh => 0.5 * (1.0 - v),
        }
    }
}
/// An axis is pressed from so far along its way on, and let go from so far back: no hand holds it so still that it would flicker (the owner, 2026-12-26:
/// "read them as a 0/1 button too (when the axis reaches like 25 or 50%").
const ON: f64 = 0.5;
const OFF: f64 = 0.4;
/// Which of its ways each axis of a device is pressed, kept from beat to beat: a bit a way.
#[derive(Clone, Copy, Debug, Default)]
pub struct Pushed(pub [u8; 32]);
impl Pushed {
    /// Those that are these too; those that are not these.
    pub fn of(self, these: &Pushed) -> Pushed {
        Pushed(std::array::from_fn(|i| self.0[i] & these.0[i]))
    }
    pub fn but(self, these: &Pushed) -> Pushed {
        Pushed(std::array::from_fn(|i| self.0[i] & !these.0[i]))
    }
    /// A beat of them, those heard from (`Pad::seen`); `fresh` told of each that is pressed by it.
    pub fn step(&mut self, axes: &[f64], seen: &[bool], mut fresh: impl FnMut(usize, Way)) {
        for (i, bits) in self.0.iter_mut().enumerate() {
            let was = *bits;
            let v = axes.get(i).filter(|_| seen.get(i).copied().unwrap_or(true));
            *bits = v.map_or(0, |v| WAYS.iter().enumerate().fold(0, |b, (k, w)| b | u8::from(w.far(*v) >= if *bits >> k & 1 == 1 { OFF } else { ON }) << k));
            WAYS.iter().enumerate().filter(|(k, _)| (*bits & !was) >> k & 1 == 1).for_each(|(_, w)| fresh(i, *w));
        }
    }
}
/// What is pressed: a key, a device's button (a trigger's as far as it is pulled), or its axis one way (all or nothing).
#[derive(Clone, Debug, PartialEq)]
pub enum Press {
    Key(Key),
    Button(Device, usize),
    Axis(Device, usize, Way),
}
/// Where an axis comes from: a device's, or the mouse as a stick (across, or up and down).
#[derive(Clone, Debug, PartialEq)]
pub enum Source {
    Axis(Device, usize),
    MouseX,
    MouseY,
}
/// An axis as it is tuned, as DCS World's are: turned the other way; a dead zone round its middle (a share of its way to its end); its saturation,
/// how far along it (`sat_x`) it reaches the most it gives (`sat_y`); its curve, 0 straight, over 0 soft round the middle, under 0 the other way;
/// `full`, a throttle's: its whole way one way.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Tuning {
    pub invert: bool,
    pub dead: f64,
    pub sat_x: f64,
    pub sat_y: f64,
    pub curve: f64,
    pub full: bool,
}
/// The dead zone an axis is bound with: a stick or a throttle of its own next to none; a standard controller's sticks more, and the mouse's.
pub const DEAD: [f64; 3] = [0.01, 0.08, 0.03];
pub const TUNING: Tuning = Tuning { invert: false, dead: DEAD[1], sat_x: 1.0, sat_y: 1.0, curve: 0.0, full: false };
/// An axis action's binding: an axis, tuned; or a pair of keys or buttons, one each way, ramped.
#[derive(Clone, Debug, PartialEq)]
pub enum AxisBind {
    Axis(Source, Tuning),
    Keys(Option<Press>, Option<Press>),
}
/// On foot: what each key does.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct FootKeys {
    pub forward: Key,
    pub back: Key,
    pub left: Key,
    pub right: Key,
    pub sprint: Key,
    pub walk: Key,
    pub jump: Key,
    pub crouch: Key,
}
/// In flight: the ways it goes (forward, to its right, up) and turns (its nose to the right, up, its right wing down), in this order everywhere; then, from
/// `VIEW` on, the view's own turns (to the right, up), anywhere (the owner, 2026-12-28: "add axis bindings to pan/turn the view").
pub const AXES: [&str; 8] = ["throttle", "strafe", "lift", "yaw", "pitch", "roll", "view-across", "view-up"];
pub const VIEW: usize = 6;
/// The jumper's buttons, in this order; then, from `DISPLAYS` on, its displays' at the controls (the owner, 2026-12-23: "Dont forget to add proper
/// bindings for the new functions"): their key (tapped, or held for their ring), the ways in the one in hand, what is done there; each one by itself.
pub const BUTTONS: [&str; 29] =
    ["power", "mode", "reverse", "lights", "ramp", "leave", "look", "displays", "display-up", "display-down", "display-left", "display-right", "display-do", "where-to-go", "the-jumper", "under-it", "hud-outside", "orbit", "on-land", "display-back", "tab-left", "tab-right", "avoids", "zoom-in", "zoom-out", "precision", "night-vision", "landing-gear", "select-ahead"];
pub const ENGINE: usize = 0;
pub const MODE: usize = 1;
pub const REVERSE: usize = 2;
pub const LIGHTS: usize = 3;
pub const RAMP: usize = 4;
pub const LEAVE: usize = 5;
pub const LOOK: usize = 6;
pub const DISPLAYS: usize = 7;
pub const DISPLAY_UP: usize = 8;
pub const DISPLAY_DOWN: usize = 9;
pub const DISPLAY_LEFT: usize = 10;
pub const DISPLAY_RIGHT: usize = 11;
pub const DISPLAY_DO: usize = 12;
/// Where to go, the jumper, what is under it: each called or put away by itself.
pub const DISPLAY_ONE: usize = 13;
pub const DISPLAY_LAST: usize = 15;
/// Its HUD on or off as one sees it from outside.
pub const HUD_OUTSIDE: usize = 16;
/// The view from outside turned round the jumper, held or tapped as free view is (the owner, 2026-12-24: "add bindings to orbit it around the jumper").
pub const ORBIT: usize = 17;
/// What its HUD lays on the land itself: all of it, where it may set down alone, none.
pub const ON_LAND: usize = 18;
/// The display in hand put away.
pub const DISPLAY_BACK: usize = 19;
/// The tabs of what is open, to the left and to the right: a display's, the options' pages, the map's levels (the owner, 2026-12-25: "a left/right binding
/// dedicated when the menu is open"). What they share with the jumper's own ways is theirs while such a display is out.
pub const TAB_LEFT: usize = 20;
pub const TAB_RIGHT: usize = 21;
/// Whether it keeps itself off the ground in flight mode, or not (the owner, 2026-12-25: "make the auto ground avoidance an option on by default").
pub const AVOIDS: usize = 22;
/// What is under the jumper seen from nearer, from farther (the owner, 2026-12-26: "Add a binding to ZOOM in and Out of those "radar" things instead of using up
/// and down menu"). A controller has its cross's up and down for it too, which are otherwise its rows', while that display has none.
pub const ZOOM_IN: usize = 23;
pub const ZOOM_OUT: usize = 24;
/// Its throttle gentler in space, on or off (the owner, 2026-12-27: "make it a toggle binding for a new "precision mode"").
pub const PRECISION: usize = 25;
/// What the land's shape is drawn by in the dark, on or off (the owner, 2026-12-28: "should be a toggle option "night vision" for both ships, with its own bindable key").
pub const NIGHT_VISION: usize = 26;
/// Its landing gear in or out, in a ship whose gear goes in (the owner, 2026-12-28: "I would add a new binding: landing gear / Separate from wings fold").
pub const GEAR: usize = 27;
/// What the ship points at gone to (the owner, 2027-01-01: "add a "select what's ahead" binding … (destinations for now, will be targets later too)"). A controller's A does it while no
/// display takes it.
pub const AHEAD: usize = 28;
/// The binds: `ramp`, how long a key held takes to give all of its axis, s; `mouse`, how far the mouse as a stick goes, px, from the middle to all
/// of its way; `recenter`, how soon it comes back to the middle by itself as it rests, s (0: never).
#[derive(Clone, Debug, PartialEq)]
pub struct Binds {
    pub foot: FootKeys,
    pub axes: [Vec<AxisBind>; AXES.len()],
    pub buttons: [Vec<Press>; BUTTONS.len()],
    pub ramp: f64,
    pub mouse: f64,
    pub recenter: f64,
}
impl Default for Binds {
    /// As they are until the player changes them: the owner's (W/S, A/D, Space/C, Q/E to roll, the mouse to yaw and pitch, U the power, X the
    /// mode, T the lights, K the ramp, Y to leave a seat, Left Alt to look round, from the seat or round the jumper from outside; H the displays, the arrows and Enter in them, Page Up and Page Down what is under it nearer and farther, O the HUD from outside, L its marks on the land, B its throttle gentler in space, N night vision, J its landing gear); an Xbox controller's
    /// left stick for its nose (pulled back, it goes up, as a plane's: the owner, 2026-12-26) and to roll, its right stick to yaw and to go up and down, its triggers back and forward, its bumpers aside (the owner, 2026-12-25), Y to leave a seat (and, on foot, to use things), X the displays, its cross, A and B in them, its right stick clicked for free view; with no display out its cross up the lights, down the ramp, right the engine.
    fn default() -> Binds {
        let key = |code: &str| Press::Key(Key::of(code));
        let keys = |minus: Press, plus: Press| AxisBind::Keys(Some(minus), Some(plus));
        let axis = |index: usize, invert: bool| AxisBind::Axis(Source::Axis(None, index), Tuning { invert, ..TUNING });
        let mouse = |from: Source, invert: bool| AxisBind::Axis(from, Tuning { dead: DEAD[2], invert, ..TUNING });
        let button = |index: usize| Press::Button(None, index);
        Binds {
            foot: FootKeys { forward: Key::of("KeyW"), back: Key::of("KeyS"), left: Key::of("KeyA"), right: Key::of("KeyD"), sprint: Key::of("ShiftLeft"), walk: Key::of("AltLeft"), jump: Key::of("Space"), crouch: Key::of("KeyC") },
            axes: [
                vec![keys(key("KeyS"), key("KeyW")), keys(button(6), button(7))],
                vec![keys(key("KeyA"), key("KeyD")), keys(button(4), button(5))],
                vec![keys(key("KeyC"), key("Space")), axis(3, true)],
                vec![mouse(Source::MouseX, false), axis(2, false)],
                vec![mouse(Source::MouseY, true), axis(1, false)],
                vec![keys(key("KeyQ"), key("KeyE")), axis(0, false)],
                vec![],
                vec![],
            ],
            buttons: [
                vec![key("KeyU"), button(15)],
                vec![key("KeyX"), button(10)],
                vec![],
                vec![key("KeyT"), button(12)],
                vec![key("KeyK"), button(13)],
                vec![key("KeyY"), button(3)],
                vec![key("AltLeft"), button(11)],
                vec![key("KeyH"), button(2)],
                vec![key("ArrowUp"), button(12)],
                vec![key("ArrowDown"), button(13)],
                vec![key("ArrowLeft"), button(14)],
                vec![key("ArrowRight"), button(15)],
                vec![key("Enter"), button(0)],
                vec![],
                vec![],
                vec![],
                vec![key("KeyO")],
                vec![key("AltLeft"), button(11)],
                vec![key("KeyL")],
                vec![key("Backspace"), button(1)],
                vec![key("Comma"), button(4)],
                vec![key("Period"), button(5)],
                vec![key("KeyG")],
                vec![key("PageUp"), key("NumpadAdd"), button(12)],
                vec![key("PageDown"), key("NumpadSubtract"), button(13)],
                vec![key("KeyB")],
                vec![key("KeyN")],
                vec![key("KeyJ")],
                vec![key("KeyR"), button(0)],
            ],
            ramp: 0.3,
            mouse: 250.0,
            recenter: 1.0,
        }
    }
}

/// What a tuned axis gives where it is (-1 to 1; with its full range, 0 to 1).
pub fn tuned(v: f64, t: &Tuning) -> f64 {
    let turned = (if t.invert { -v } else { v }).min(1.0).max(-1.0);
    let x = if t.full { (turned + 1.0) / 2.0 } else { turned };
    let (a, dead) = (x.abs(), t.dead.max(0.0).min(0.95));
    if a <= dead {
        return 0.0;
    }
    let along = ((a - dead) / (1.0 - dead) / t.sat_x.max(0.05)).min(1.0);
    let c = t.curve.min(1.0).max(-1.0);
    let by = if c >= 0.0 { 1.0 + 2.0 * c } else { 1.0 / (1.0 - 2.0 * c) };
    sign(x) * t.sat_y.min(1.0).max(0.0) * power(along, by)
}
fn sign(v: f64) -> f64 {
    if v > 0.0 {
        1.0
    } else if v < 0.0 {
        -1.0
    } else {
        v
    }
}

/// A device as read: its name, whether it is laid out as the standard controller, its axes, its buttons (pressed, and how far).
#[derive(Clone, Copy, Debug)]
pub struct Pad<'a> {
    pub id: &'a str,
    pub standard: bool,
    pub axes: &'a [f64],
    /// Whether each axis has told where it is yet (a lever may only once it moves): one that has not asks nothing. None told of: all have.
    pub seen: &'a [bool],
    /// Which ways each is pressed (`Pushed`). None told of: by where it is now.
    pub pushed: &'a [u8],
    pub buttons: &'a [(bool, f64)],
}
/// What is held this beat: the keys down, the mouse as a stick (each way -1 to 1), the devices.
#[derive(Clone, Copy, Debug)]
pub struct Now<'a> {
    pub keys: &'a [Key],
    pub mouse: [f64; 2],
    pub pads: &'a [Pad<'a>],
}
fn pads_of<'a>(now: &'a Now<'a>, device: &'a Device) -> impl Iterator<Item = &'a Pad<'a>> {
    now.pads.iter().filter(move |p| device.as_deref().map_or(p.standard, |d| p.id == d))
}
/// How far something pressed is (0 to 1): a key down, a button as far as it is pulled (on any device it may be).
pub fn press_of(p: Option<&Press>, now: &Now) -> f64 {
    match p {
        None => 0.0,
        Some(Press::Key(k)) => f64::from(u8::from(now.keys.contains(k))),
        Some(Press::Button(device, index)) => pads_of(now, device).fold(0.0, |most: f64, pad| most.max(pad.buttons.get(*index).map_or(0.0, |b| b.1))),
        Some(Press::Axis(device, index, way)) => {
            let on = |p: &Pad| match p.pushed.get(*index) {
                Some(bits) => bits >> (*way as u8) & 1 == 1,
                None => p.seen.get(*index).copied().unwrap_or(true) && p.axes.get(*index).is_some_and(|v| way.far(*v) >= ON),
            };
            f64::from(u8::from(pads_of(now, device).any(on)))
        }
    }
}
/// Where an axis is (-1 to 1), as it comes: the furthest from its middle of those it may be.
pub fn raw_of(s: &Source, now: &Now) -> f64 {
    match s {
        Source::MouseX => now.mouse[0],
        Source::MouseY => now.mouse[1],
        Source::Axis(device, index) => pads_of(now, device).fold(0.0, |far: f64, pad| {
            let v = pad.axes.get(*index).copied().unwrap_or(0.0);
            if v.abs() > far.abs() { v } else { far }
        }),
    }
}
/// Whether an axis has told where it is: not one of a device unplugged, nor a lever's that has not been heard from, which would stand half way along (the
/// owner, 2026-12-24: "it'll have its throttle set at 50% until I move it a little (then it jumps to real value), we need to prevent that").
pub fn heard(s: &Source, now: &Now) -> bool {
    match s {
        Source::MouseX | Source::MouseY => true,
        Source::Axis(device, index) => pads_of(now, device).any(|p| *index < p.axes.len() && p.seen.get(*index).copied().unwrap_or(true)),
    }
}
/// Whether a button action is held: any of its keys or buttons, more than half pressed.
pub fn held_of(presses: &[Press], now: &Now) -> bool {
    presses.iter().any(|p| press_of(Some(p), now) > 0.5)
}
/// Whether a button action is held by a key or a button that is not also one of those actions' (what a display out takes from the jumper's).
pub fn held_past(presses: &[Press], taken: &[&[Vec<Press>]], now: &Now) -> bool {
    presses.iter().any(|p| press_of(Some(p), now) > 0.5 && !taken.iter().copied().flatten().any(|t| t.contains(p)))
}
/// Whether a key or a button is one of a pair on any of these axes; whether an axis is bound to any of them.
fn pressed_in(axes: &[Vec<AxisBind>], p: &Press) -> bool {
    axes.iter().flatten().any(|a| matches!(a, AxisBind::Keys(minus, plus) if minus.as_ref() == Some(p) || plus.as_ref() == Some(p)))
}
fn moved_in(axes: &[Vec<AxisBind>], s: &Source) -> bool {
    axes.iter().flatten().any(|a| matches!(a, AxisBind::Axis(from, _) if from == s))
}
/// Whether a key or a button flies it: one of a pair on any of its ways.
pub fn flies(b: &Binds, p: &Press) -> bool {
    pressed_in(&b.axes[..VIEW], p)
}
/// `now` on its way to `to`, `dt` s on, all of the way in `time` s.
pub fn ramped(now: f64, to: f64, dt: f64, time: f64) -> f64 {
    if time <= 0.0 { to } else { now + (to - now).min(dt / time).max(-dt / time) }
}
/// What each axis of flight asks this beat (-1 to 1): the strongest of its axes, tuned, and of its keys and buttons together, ramped (`ramps`:
/// the keys' share of each axis, on its way; moved on). `reversed`: a throttle's whole way turned to back.
pub fn flight_of(b: &Binds, now: &Now, ramps: &mut [f64; 6], dt: f64, reversed: bool) -> [f64; 6] {
    flight_past(b, (&[], false), now, ramps, dt, reversed)
}
/// The same, but for the keys and the buttons that are something else's now (a display's tabs) and, `looking` round, for what is bound to turn the view too.
pub fn flight_past(b: &Binds, (taken, looking): (&[Vec<Press>], bool), now: &Now, ramps: &mut [f64; 6], dt: f64, reversed: bool) -> [f64; 6] {
    let views = if looking { &b.axes[VIEW..] } else { &[] };
    let of = |p: &Option<Press>| p.as_ref().filter(|p| !taken.iter().any(|t| t.contains(p)) && !pressed_in(views, p)).map_or(0.0, |p| press_of(Some(p), now));
    let mut asks = [0.0; 6];
    for a in 0..6 {
        let (mut pressed, mut strongest) = (0.0, 0.0f64);
        for bind in &b.axes[a] {
            match bind {
                AxisBind::Keys(minus, plus) => pressed += of(plus) - of(minus),
                AxisBind::Axis(from, tune) if heard(from, now) && !moved_in(views, from) => {
                    let v = tuned(raw_of(from, now), tune) * if tune.full && reversed { -1.0 } else { 1.0 };
                    if v.abs() > strongest.abs() {
                        strongest = v;
                    }
                }
                AxisBind::Axis(..) => {}
            }
        }
        ramps[a] = ramped(ramps[a], pressed.min(1.0).max(-1.0), dt, b.ramp);
        asks[a] = if ramps[a].abs() > strongest.abs() { ramps[a] } else { strongest };
    }
    asks
}
/// The mouse as a stick, moved so far (px): its point inside its circle, staying where it is left.
pub fn stick_moved(at: [f64; 2], [dx, dy]: [f64; 2], radius: f64) -> [f64; 2] {
    let (x, y) = (at[0] + dx / radius.max(1.0), at[1] + dy / radius.max(1.0));
    let far = length([x, y]);
    if far > 1.0 { [x / far, y / far] } else { [x, y] }
}
/// The mouse as a stick come back towards the middle by itself, `dt` s on (`time`: as soon as it comes most of the way, s; 0: it stays).
pub fn recentred(at: [f64; 2], dt: f64, time: f64) -> [f64; 2] {
    if time <= 0.0 {
        return at;
    }
    let k = exp((-dt * 3.0) / time);
    [at[0] * k, at[1] * k]
}

/// In flight mode, the throttle a setting (0 to 1: its least speed to its most) kept where it is left: its keys and buttons, and sticks that
/// spring back, move it while held, all of its way in `THROTTLE_SLIDES` s; a device's own lever sets it where the lever stands, as soon as it
/// moves (`levers`: where each stood as it last set it).
pub const THROTTLE_SLIDES: f64 = 3.0;
/// Its keys stop at the notch, three quarters of its way, until pressed again: as calm there on the way in to a planet as the web game's at full
/// throttle. A device's lever passes it.
pub const NOTCH: f64 = 0.75;
/// A lever sets the throttle once so far from where it last did: its rest trembles.
pub const LEVER_MOVES: f64 = 0.004;
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Throttle {
    pub set: f64,
    /// Where its keys stop on their way, if anywhere; which way they push while stopped there.
    notch: Option<f64>,
    rests: Option<bool>,
    levers: Vec<(Device, usize, f64)>,
}
impl Throttle {
    /// At nothing, with its notch (none by default, as today's).
    pub fn notched() -> Throttle {
        Throttle { notch: Some(NOTCH), ..Throttle::default() }
    }
    /// A beat on.
    pub fn on(&mut self, b: &Binds, now: &Now, dt: f64) {
        let (mut pushed, mut set) = (0.0f64, self.set);
        for bind in &b.axes[0] {
            let (from, tune) = match bind {
                AxisBind::Keys(minus, plus) => {
                    pushed += press_of(plus.as_ref(), now) - press_of(minus.as_ref(), now);
                    continue;
                }
                AxisBind::Axis(from, tune) if heard(from, now) => (from, tune),
                AxisBind::Axis(..) => continue,
            };
            let v = tuned(raw_of(from, now), tune);
            // (Its whole way one way, or a device's own lever: where it stands sets it.)
            if let Source::Axis(device, index) = from
                && (tune.full || (device.is_some() && pads_of(now, device).any(|p| !p.standard)))
            {
                let was = self.levers.iter_mut().find(|l| l.0 == *device && l.1 == *index);
                let moves = was.as_ref().is_none_or(|l| (v - l.2).abs() > LEVER_MOVES);
                match was {
                    Some(l) if moves => l.2 = v,
                    None => self.levers.push((device.clone(), *index, v)),
                    Some(_) => {}
                }
                if moves {
                    set = if tune.full { v } else { (v + 1.0) / 2.0 };
                }
            } else if v.abs() > pushed.abs() {
                pushed = v;
            }
        }
        let to = set + (pushed.min(1.0).max(-1.0) * dt) / THROTTLE_SLIDES;
        self.rests = self.rests.filter(|more| pushed != 0.0 && *more == (pushed > 0.0));
        if let Some(n) = self.notch.filter(|n| self.rests.is_none() && set != *n && (set - n) * (to - n) <= 0.0) {
            (set, self.rests) = (n, Some(pushed > 0.0));
        } else if self.rests.is_none() {
            set = to;
        }
        self.set = set.max(0.0).min(1.0);
    }
}
/// How long the key or button to leave a seat is held before one stands up, s.
pub const LEAVE_HOLD: f64 = 0.5;

/// A standard controller on foot: where its left stick gives all (its dead zone: `Looks::dead_walk`); A and B, the left bumper, the left stick pressed, the cross.
const STICK_FULL: f64 = 0.95;
const CROSS: [(usize, f64, f64); 4] = [(12, 0.0, -1.0), (13, 0.0, 1.0), (14, -1.0, 0.0), (15, 1.0, 0.0)];
/// The keys held down, as a way to go: 1 long whichever way; sprinting by either Shift while it is a Shift.
pub fn from_keys(down: &[Key], k: &FootKeys) -> Input {
    let (mut x, mut z) = (0.0, 0.0);
    for code in down {
        for (key, dx, dz) in [(k.forward, 0.0, -1.0), (k.back, 0.0, 1.0), (k.left, -1.0, 0.0), (k.right, 1.0, 0.0)] {
            if *code == key {
                x += dx;
                z += dz;
            }
        }
    }
    let n = match length([x, z]) {
        0.0 => 1.0,
        n => n,
    };
    let shifts = [Key::of("ShiftLeft"), Key::of("ShiftRight")];
    let sprints = if shifts.contains(&k.sprint) { down.iter().any(|d| shifts.contains(d)) } else { down.contains(&k.sprint) };
    Input { x: x / n, z: z / n, pace: if sprints { Pace::Sprint } else { Pace::Run }, jump: down.contains(&k.jump), crouch: down.contains(&k.crouch), ..STILL }
}
/// A controller's left stick (or its cross, unless `cross` is false: something else has it), A and B; it sprints while the stick is pressed.
pub fn from_pad(pad: &Pad, cross: bool, dead: f64) -> Input {
    let pressed = |i: usize| pad.buttons.get(i).is_some_and(|b| b.0);
    let (sx, sz) = (pad.axes.first().copied().unwrap_or(0.0), pad.axes.get(1).copied().unwrap_or(0.0));
    let tilt = length([sx, sz]);
    let held = Input { pace: if pressed(10) { Pace::Sprint } else { Pace::Run }, jump: pressed(0), crouch: pressed(1), ..STILL };
    if tilt > dead {
        let k = ((tilt - dead) / (STICK_FULL - dead)).min(1.0) / tilt;
        return Input { x: sx * k, z: sz * k, ..held };
    }
    if !cross {
        return held;
    }
    let (x, z) = CROSS.iter().filter(|c| pressed(c.0)).fold((0.0, 0.0), |(x, z), c| (x + c.1, z + c.2));
    let n = match length([x, z]) {
        0.0 => 1.0,
        n => n,
    };
    Input { x: x / n, z: z / n, ..held }
}
/// Who walks, as he is asked from beat to beat: told to walk, not run (his walk key tapped, or a left bumper pressed), until he is asked to
/// sprint somewhere; sprinting by a stick pressed until it is let go.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Feet {
    pub walking: bool,
    /// His walk key held: true while nothing else was pressed with it, a tap so far.
    alt: Option<bool>,
    bumper: bool,
    dash: bool,
}
impl Default for Feet {
    fn default() -> Feet {
        Feet { walking: false, alt: None, bumper: true, dash: false }
    }
}
impl Feet {
    /// What he is asked this beat (`dead`, a controller's left stick's dead zone): the strongest way of the keys' and each standard controller's, sprinting if any does, jumping or crouching if any does.
    pub fn read(&mut self, now: &Now, k: &FootKeys, cross: bool, dead: f64) -> Input {
        let his = [k.forward, k.back, k.left, k.right, k.sprint, k.jump, k.crouch, k.walk, Key::of("ShiftLeft"), Key::of("ShiftRight")];
        match (now.keys.contains(&k.walk), self.alt) {
            (true, None) => self.alt = Some(true),
            (true, Some(true)) if now.keys.iter().any(|key| !his.contains(key)) => self.alt = Some(false),
            (false, Some(tap)) => {
                self.walking ^= tap;
                self.alt = None;
            }
            _ => {}
        }
        let pads = || now.pads.iter().filter(|p| p.standard);
        let bumper = pads().any(|p| p.buttons.get(4).is_some_and(|b| b.0));
        self.walking ^= bumper && !self.bumper;
        self.bumper = bumper;
        let led = |i: &Input| i.x != 0.0 || i.z != 0.0;
        let sticks = || pads().map(|p| from_pad(p, cross, dead));
        self.dash = sticks().any(|i| led(&i)) && (self.dash || sticks().any(|i| led(&i) && i.pace == Pace::Sprint));
        let keys = from_keys(now.keys, k);
        let mut asked = Input { pace: Pace::Run, ..keys };
        let mut far = length([keys.x, keys.z]);
        let (mut sprints, mut jump, mut crouch) = (keys.pace == Pace::Sprint, keys.jump, keys.crouch);
        for i in sticks() {
            if length([i.x, i.z]) > far {
                (asked.x, asked.z, far) = (i.x, i.z, length([i.x, i.z]));
            }
            (sprints, jump, crouch) = (sprints || self.dash || i.pace == Pace::Sprint, jump || i.jump, crouch || i.crouch);
        }
        asked = Input { pace: if sprints { Pace::Sprint } else { Pace::Run }, jump, crouch, ..asked };
        self.walking = self.walking && !(asked.pace == Pace::Sprint && !asked.crouch && led(&asked));
        if self.walking { Input { pace: Pace::Walk, ..asked } } else { asked }
    }
}

/// Looking round (today's `rig.ts` settings and `hand.ts`): the mouse's up and down turned the other way; how fast the arrows and a standard
/// controller's right stick turn the view all of their way, across and up and down, degrees a second; how softly the view follows, s (none
/// through one's eyes); the right stick's curves across and up and down, and its dead zone (a share of its way); the left stick's, from its tilt
/// to one's speed, and its dead zone.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Looks {
    pub invert: bool,
    pub turn: f64,
    pub turn_up: f64,
    pub soft: f64,
    pub curve_x: f64,
    pub curve_y: f64,
    pub curve_walk: f64,
    pub dead: f64,
    pub dead_walk: f64,
}
impl Default for Looks {
    fn default() -> Looks {
        Looks { invert: false, turn: 95.0, turn_up: 57.0, soft: 0.1, curve_x: 2.0, curve_y: 1.8, curve_walk: 1.4, dead: 0.2, dead_walk: 0.18 }
    }
}
/// A standard controller's right stick: across, and up and down.
const RIGHT: [usize; 2] = [2, 3];
/// A stick's axis as looking round asks it (today's `padAsks`): turned (left, up +), nothing within `dead`, all of it from `STICK_FULL`, along its curve.
pub fn stick_ask(v: f64, curve: f64, dead: f64) -> f64 {
    let v = -v;
    if v.abs() <= dead { 0.0 } else { sign(v) * power(((v.abs() - dead) / (STICK_FULL - dead)).min(1.0), curve) }
}
/// How far looking round is asked this beat, across (1 left) and up (1 up): the arrows, else the right stick of the standard controller pushed furthest.
pub fn look_of(now: &Now, l: &Looks) -> [f64; 2] {
    let key = |code: &str| f64::from(u8::from(now.keys.contains(&Key::of(code))));
    let stick = |axis: usize, curve: f64| {
        now.pads.iter().filter(|p| p.standard).map(|p| stick_ask(p.axes.get(RIGHT[axis]).copied().unwrap_or(0.0), curve, l.dead)).fold(0.0, |a: f64, b| if b.abs() > a.abs() { b } else { a })
    };
    let or = |keys: f64, stick: f64| if keys != 0.0 { keys } else { stick };
    [or(key("ArrowLeft") - key("ArrowRight"), stick(0, l.curve_x)), or(key("ArrowUp") - key("ArrowDown"), stick(1, l.curve_y))]
}
/// How far the axes bound to it (`VIEW`) ask the view round, to the right and up, -1 to 1 each: the strongest of them, tuned, or its keys and buttons together.
/// Not what is a display's now (`taken`); `flying`, not looking round, not what flies the ship too: that turns the view in free view alone; looking round, not
/// what does by itself (`look_of`: the arrows, a controller's right stick), or it would twice; nor the mouse, which always does.
pub fn view_of(b: &Binds, taken: &[&[Vec<Press>]], now: &Now, flying: bool) -> [f64; 2] {
    let theirs = || taken.iter().copied().flatten().flatten();
    let of = |p: &Option<Press>| {
        let does = |p: &&Press| if flying { !flies(b, p) } else { !matches!(p, Press::Key(k) if k.code().starts_with("Arrow")) };
        p.as_ref().filter(does).filter(|p| !theirs().any(|t| t == *p)).map_or(0.0, |p| press_of(Some(p), now))
    };
    let asks = |s: &Source| match s {
        Source::Axis(d, i) => {
            let other = if flying { moved_in(&b.axes[..VIEW], s) } else { d.is_none() && RIGHT.contains(i) };
            !other && heard(s, now) && !theirs().any(|t| matches!(t, Press::Axis(e, j, _) if e == d && j == i))
        }
        Source::MouseX | Source::MouseY => false,
    };
    [VIEW, VIEW + 1].map(|a| {
        let (mut pressed, mut strongest) = (0.0, 0.0f64);
        for bind in &b.axes[a] {
            match bind {
                AxisBind::Keys(minus, plus) => pressed += of(plus) - of(minus),
                AxisBind::Axis(from, tune) if asks(from) => {
                    let v = tuned(raw_of(from, now), tune);
                    strongest = if v.abs() > strongest.abs() { v } else { strongest };
                }
                AxisBind::Axis(..) => {}
            }
        }
        let pressed = pressed.min(1.0).max(-1.0);
        if pressed.abs() > strongest.abs() { pressed } else { strongest }
    })
}
/// The way asked on foot with a stick's tilt (under 1 long) taken along `curve` to one's speed (today's `speedFor`); the keys' (1 long) as they are.
pub fn walk_curved([x, z]: [f64; 2], curve: f64) -> [f64; 2] {
    let tilt = length([x, z]);
    if tilt <= 0.0 || tilt >= 1.0 {
        return [x, z];
    }
    let k = power(tilt, curve) / tilt;
    [x * k, z * k]
}
