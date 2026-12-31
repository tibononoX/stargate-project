//! An order, as it is written: a line, its first word what it does (`help.rs`). Read whole before any is done: a line that is not understood, and none is.
use std::path::PathBuf;

use winit::keyboard::KeyCode;
use world::worlds::Which;

use super::flies::{Fly, Whither};
use super::goals::Goal;
use super::look::{Eye, Look};

/// A place of the window: px, or what is so named (which of several, from 1).
#[derive(Clone, Debug, PartialEq)]
pub enum Place {
    At([f64; 2]),
    Named(String, Option<usize>),
}
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Button {
    Left,
    Right,
    Middle,
}
/// What a bar is moved to: till its figure is that one, or so far along it (0 to 1).
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum To {
    Figure(f64),
    Share(f64),
}
/// What is waited for.
#[derive(Clone, Debug, PartialEq)]
pub enum For {
    Seconds(f64),
    /// All in round the eye; `true`: wrong if it is not by then.
    Settled(bool),
    Words(String),
    NoWords(String),
    /// A state by its name: how it is.
    Is(String, String),
    /// A figure by its name, as `here all` and the screen tell it.
    Figure(String, Than, f64),
}
/// How a figure is to be: over so much, under it, or within a hundredth of it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Than {
    Over,
    Under,
    About,
}
#[derive(Clone, Debug, PartialEq)]
pub enum Order {
    /// Pressed and let go of, or held for so many seconds.
    Key(Vec<KeyCode>, Option<f64>),
    /// What is to be so, however it takes.
    Goal(Goal),
    Fly(Fly),
    Hold(Vec<KeyCode>),
    /// (None named: all of them.)
    Release(Vec<KeyCode>),
    Type(String),
    /// Right and up, degrees; over so many seconds.
    Turn([f64; 2], f64),
    /// What stands in the world, by its name.
    Face(String, f64),
    Mouse([f64; 2], f64),
    /// A controller held so, for so many seconds; none: till the next.
    Pad(super::Pad, Option<f64>),
    Point(Place),
    Click(Button, u32, Option<Place>),
    Drag(Button, Place, Place, f64),
    Wheel(f32),
    /// The dropdown, which of its words.
    Pick(Place, Place),
    Set(Place, To),
    /// What for, how long at the most, s.
    Wait(For, f64),
    /// What is to be so now: right or wrong.
    Expect(For),
    /// All of it, or what is of use; its lines with these words alone.
    Screen(bool, Option<String>),
    /// All of it, or what is of use.
    Here(bool),
    /// What the card's memory holds, by its names.
    Held,
    /// Written where, the view alone or the whole window.
    Shot(PathBuf, bool),
    /// An eye put somewhere, waited for and taken; its several ones on a sheet.
    Look(Box<Look>),
    /// A place found by what it is, the eye put before it.
    Find(Box<Look>),
    /// What is in the middle of the view, or at a place of the window.
    What(Option<[f64; 2]>),
    /// What a look is made of (`hand.rs`), no line of its own: its eye put there; its height over the ground put right, once that is all read; over; its pictures laid in one.
    Eye(Box<Eye>),
    Level,
    Looked,
    SheetOf(PathBuf, usize),
    /// The pictures since the last, in one.
    Sheet(PathBuf),
    /// Counted over so many seconds.
    Frames(f64),
    /// The view as it stands, each pass's time over so many frames with nothing to wait for (`bench::timed`).
    Passes(usize),
    World(Which),
    /// The game begun again, as by the pause menu's Respawn.
    Respawn,
    /// Latitude, longitude, degrees; how high, m.
    Go([f64; 2], f64),
    /// So many of its sun's radii from it, the worlds' clock held; so many seconds of play later than it was, first.
    Near(f64, f64),
    /// The same of another body of the sky, by its name, the clock going on.
    NearBody(String, f64),
    /// The eye put at a spot read off a picture of the developer's panel.
    Spot(crate::spot::Spot),
    /// Put at once in a seat, or before the gate.
    Be(String),
    Hour(f64),
    Worn(f64),
    /// What the ships, the gate and its DHD bear drawn or not, to time it by.
    Bears(bool),
    /// How much a flare made on the sun adds at its height, its light = 1; how many minutes of life till then.
    Flare(f64, f64),
    /// Another build of the person one plays, or other clothes, in words (`person.rs`).
    Person(Vec<String>),
    /// The weather's switch.
    Weather(bool),
    State(PathBuf),
    /// The Ascended Editor's Texture Viewer shown, as its dropdowns' words say; its pictures of a kind, in one.
    Ground(Vec<String>),
    Grounds(Vec<String>, PathBuf),
    /// Its Audio Tuner's place heard, as its dropdowns' words say.
    Sound(Vec<String>),
    /// So much of it written: its sound, its picture, its figures.
    Sounds(Vec<String>, PathBuf),
    /// Its Wormhole Viewer's trip shown, as its tab's words say.
    Wormhole(Vec<String>),
    /// Several moments of it, those at the water by three lights, on one sheet; each by itself in a folder of its name.
    Wormholes(Vec<String>, PathBuf),
    /// The moment kept by a name, in this run; that one put back.
    Keep(String),
    Back(String),
    /// How long it is kept open with no order, s.
    Stay(f64),
    /// From here on, the list stops at the first that goes wrong.
    Stops,
    Help,
    Close,
}
impl Order {
    /// Whether it needs nothing of what was done before it, so that a list goes on there after one gone wrong. `lost`: on another world than was meant, it says which world.
    pub fn begins_anew(&self, lost: bool) -> bool {
        match self {
            Order::World(_) | Order::Spot(_) | Order::Respawn | Order::Back(_) => true,
            Order::Go(..) | Order::Be(_) | Order::Near(..) | Order::NearBody(..) => !lost,
            Order::Look(l) | Order::Find(l) => !lost || l.eyes[0].1.which().is_some(),
            Order::Sound(words) | Order::Sounds(words, _) | Order::Wormhole(words) => !words.is_empty(),
            Order::Ground(_) | Order::Grounds(..) | Order::Wormholes(..) | Order::State(_) => true,
            _ => false,
        }
    }
    /// Whether one is on another world after it.
    pub fn moves_world(&self) -> bool {
        matches!(self, Order::Look(l) | Order::Find(l) if l.eyes[0].1.which().is_some()) || matches!(self, Order::World(_) | Order::Spot(_) | Order::Respawn | Order::Back(_) | Order::Goal(Goal::Through))
    }
}

/// Seconds waited for by their number, at the most: one of 300, meant as frames, left the game standing still on its owner's screen (2026-12-25).
const RESTS: f64 = 60.0;
/// Minutes kept open with no order, at the most.
const STAYS: f64 = 30.0;
/// How long what is waited for may take where nothing is said, s.
pub(super) const SETTLES: f64 = 120.0;
const COMES: f64 = 10.0;

/// A line's words, what is in quotes one (told apart: `true`).
fn cut(line: &str) -> Result<Vec<(String, bool)>, String> {
    let (mut out, mut rest) = (Vec::new(), line.trim());
    while !rest.is_empty() && !rest.starts_with('#') {
        let (word, quoted, after) = match rest.strip_prefix('"') {
            Some(r) => {
                let end = r.find('"').ok_or("a quote is not closed")?;
                (&r[..end], true, &r[end + 1..])
            }
            None => {
                let end = rest.find(char::is_whitespace).unwrap_or(rest.len());
                (&rest[..end], false, &rest[end..])
            }
        };
        out.push((word.to_string(), quoted));
        rest = after.trim_start();
    }
    Ok(out)
}

/// The words after the first, taken one by one.
pub(super) struct Words {
    all: std::iter::Peekable<std::vec::IntoIter<(String, bool)>>,
}
impl Words {
    pub fn next(&mut self) -> Option<(String, bool)> {
        self.all.next()
    }
    fn rest(&mut self) -> Vec<String> {
        self.all.by_ref().map(|w| w.0).collect()
    }
    pub fn number(&mut self) -> Option<f64> {
        let v = self.all.peek().filter(|w| !w.1).and_then(|w| w.0.parse::<f64>().ok()).filter(|v| v.is_finite())?;
        self.all.next();
        Some(v)
    }
    /// "2.5", or "40%".
    fn to(&mut self) -> Option<To> {
        let share = self.all.peek().filter(|w| !w.1).and_then(|w| w.0.strip_suffix('%')?.parse::<f64>().ok());
        match share {
            Some(v) => {
                self.all.next();
                (0.0..=100.0).contains(&v).then_some(To::Share(v / 100.0))
            }
            None => self.number().map(To::Figure),
        }
    }
    pub fn needed(&mut self, what: &str) -> Result<f64, String> {
        self.number().ok_or(format!("{what}?"))
    }
    pub fn word(&mut self, is: &str) -> bool {
        self.all.next_if(|w| !w.1 && w.0 == is).is_some()
    }
    fn on(&mut self) -> Result<bool, String> {
        if self.word("on") { Ok(true) } else if self.word("off") { Ok(false) } else { Err("on, or off?".into()) }
    }
    fn button(&mut self) -> Button {
        if self.word("right") {
            Button::Right
        } else if self.word("middle") {
            Button::Middle
        } else {
            Button::Left
        }
    }
    pub fn text(&mut self, what: &str) -> Result<String, String> {
        self.all.next().map(|w| w.0).ok_or(format!("{what}?"))
    }
    fn quoted(&mut self) -> Option<String> {
        self.all.next_if(|w| w.1).map(|w| w.0)
    }
    /// "812,300", or a name and its number.
    fn place(&mut self) -> Option<Place> {
        if let Some(name) = self.quoted() {
            let nth = self.all.peek().filter(|w| !w.1).and_then(|w| w.0.parse::<usize>().ok());
            if nth.is_some() {
                self.all.next();
            }
            return Some(Place::Named(name, nth));
        }
        self.pair().map(Place::At)
    }
    /// "812,300", or "812 300".
    fn pair(&mut self) -> Option<[f64; 2]> {
        if let Some(at) = self.all.peek().filter(|w| !w.1).and_then(|w| pair(&w.0)) {
            self.all.next();
            return Some(at);
        }
        Some([self.number()?, self.number()?])
    }
    fn keys(&mut self) -> Result<Vec<KeyCode>, String> {
        let named = self.text("which key")?;
        // (`+` alone is a key too.)
        named.split('+').map(|k| key(k).ok_or(format!("no key named \"{k}\""))).collect()
    }
}
pub(super) fn pair(text: &str) -> Option<[f64; 2]> {
    let (a, b) = text.split_once(',')?;
    Some([a.parse().ok()?, b.parse().ok()?])
}

/// "X+left:-1,0": a controller's buttons down, its sticks pushed.
fn pad(named: &str) -> Result<super::Pad, String> {
    let mut p = super::Pad::default();
    for part in named.split('+') {
        let stick = part.split_once(':').and_then(|(which, at)| Some((["left", "right"].iter().position(|s| *s == which)?, pair(at)?)));
        if let Some((k, at)) = stick {
            p.sticks[2 * k..2 * k + 2].copy_from_slice(&at.map(|v| v.clamp(-1.0, 1.0)));
        } else {
            let is = |b: &&str| b.replace(' ', "-").eq_ignore_ascii_case(part);
            p.down.push(ui::controls::PAD_BUTTONS.iter().position(|b| is(&b)).ok_or(format!("no button of a controller named \"{part}\""))?);
        }
    }
    Ok(p)
}

/// Seconds that may be waited for by their number.
fn few(s: f64) -> Result<f64, String> {
    if s > RESTS { Err(format!("{s} seconds of nothing, {RESTS} at the most: wait for what you need (settled, \"words\", \"the ramp\" down)")) } else { Ok(s) }
}

/// How a figure is to be, by its word.
fn than(word: &str) -> Option<Than> {
    match word {
        "over" => Some(Than::Over),
        "under" => Some(Than::Under),
        "about" | "at" => Some(Than::About),
        _ => None,
    }
}
/// What `wait` waits for, and how long at the most.
fn waited(w: &mut Words) -> Result<Order, String> {
    Ok(match w.number() {
        Some(s) => Order::Wait(For::Seconds(few(s)?), s),
        None if w.word("settled") => {
            let most = w.number().unwrap_or(SETTLES);
            let stops = w.word("or");
            if stops && !w.word("stop") {
                return Err("or what? (wait settled or stop)".into());
            }
            Order::Wait(For::Settled(stops), most)
        }
        None => {
            let no = w.word("no");
            let words = w.quoted().ok_or("for what? (seconds, settled, \"words\", no \"words\", \"the ramp\" down)")?;
            let how = w.all.next_if(|x| !no && x.0.parse::<f64>().is_err()).map(|x| x.0);
            let what = match how {
                Some(how) if than(&how).is_some() => For::Figure(words, than(&how).unwrap_or(Than::Over), w.needed("than what")?),
                Some(how) => For::Is(words, how),
                None if no => For::NoWords(words),
                None => For::Words(words),
            };
            Order::Wait(what, w.number().unwrap_or(COMES))
        }
    })
}

/// A ship flown: up, to a place, down.
fn flown(w: &mut Words, first: &str) -> Result<Order, String> {
    let high = |w: &mut Words| w.needed("how high over the ground, m").and_then(|h| if h > 0.0 { Ok(h) } else { Err(format!("{h} m high? (land, to set it down)")) });
    Ok(Order::Fly(match first {
        "land" => Fly::Land,
        "hover" => Fly::High(high(w)?),
        _ if w.word("up") => Fly::High(high(w)?),
        _ if w.word("to") => {
            let to = w.pair().map_or_else(|| w.text("where to").map(Whither::Named), |on| Ok(Whither::On(on)))?;
            Fly::To(to, if w.all.peek().is_some() { Some(high(w)?) } else { None })
        }
        _ => return Err("fly up 200, or fly to \"the gate\" (or 25.9,41.3, and how high there: 500)".into()),
    }))
}

/// A pad's button pressed, or held; none: all let go of.
fn padded(w: &mut Words) -> Result<Order, String> {
    let holds = w.word("hold");
    if w.all.peek().is_none() {
        return Ok(Order::Pad(super::Pad::default(), None));
    }
    let pad = pad(&w.text("which button")?)?;
    Ok(Order::Pad(pad, if holds { None } else { Some(w.number().unwrap_or(0.0)) }))
}

/// Out in space: by its sun, or by a body of the sky by its name.
fn near(w: &mut Words) -> Result<Order, String> {
    if w.all.peek().is_some_and(|w| w.0.parse::<f64>().is_err()) {
        let named = w.text("which body")?;
        return Ok(Order::NearBody(named, w.number().unwrap_or(3.0)));
    }
    Ok(Order::Near(w.needed("how many of the sun's radii")?.max(1e-6), w.number().unwrap_or(0.0)))
}
/// What is to be so now: waited for in the same words, but for a time, or till all is in.
fn expected(w: &mut Words) -> Result<Order, String> {
    match waited(w)? {
        Order::Wait(For::Seconds(_) | For::Settled(_), _) => Err("expect what? (\"the ramp\" down, \"speed\" over 50, \"Saved\", no \"Saved\")".into()),
        Order::Wait(what, _) => Ok(Order::Expect(what)),
        other => Ok(other),
    }
}

/// Frames told: how many a second, or what each pass of so many takes.
fn counted(w: &mut Words, passes: bool) -> Order {
    if passes { Order::Passes(w.number().map_or(200, |n| n.clamp(1.0, 2000.0) as usize)) } else { Order::Frames(w.number().unwrap_or(5.0)) }
}
/// The wear drawn or not (`worn off`), else so many minutes more of it.
fn worn(w: &mut Words) -> Order {
    w.on().map_or_else(|_| Order::Worn(w.number().unwrap_or(0.0)), Order::Bears)
}
/// A line read; none: nothing on it.
pub fn read(line: &str) -> Result<Option<Order>, String> {
    let mut words = cut(line)?.into_iter();
    let Some((first, _)) = words.next() else { return Ok(None) };
    let mut w = Words { all: words.collect::<Vec<_>>().into_iter().peekable() };
    let place = |w: &mut Words| w.place().ok_or("where? (812,300, or \"a name\")".to_string());
    let order = match &*first {
        "key" => Order::Key(w.keys()?, w.number()),
        "walk" => Order::Goal(Goal::Walk(w.text("to what")?)),
        "use" => Order::Goal(Goal::Use(w.text("what")?)),
        "sit" => Order::Goal(Goal::Sit(w.text("in which seat")?)),
        "engine" | "power" => Order::Goal(Goal::Engine(w.on()?)),
        "leave" => Order::Goal(Goal::Leave),
        "dial" => Order::Goal(Goal::Dial(w.text("which world")?)),
        "through" => Order::Goal(Goal::Through),
        "fly" | "hover" | "land" => flown(&mut w, &first)?,
        "be" => Order::Be(w.text("where")?),
        "hold" => {
            let keys = w.keys()?;
            w.number().map_or(Order::Hold(keys.clone()), |s| Order::Key(keys, Some(s)))
        }
        "release" => Order::Release(if w.all.peek().is_some() { w.keys()? } else { Vec::new() }),
        "type" => Order::Type(w.text("what")?),
        "turn" => Order::Turn([w.needed("how far right")?, w.number().unwrap_or(0.0)], w.number().unwrap_or(0.5)),
        "face" => Order::Face(w.text("what")?, w.number().unwrap_or(0.5)),
        "mouse" => Order::Mouse([w.needed("how far right")?, w.needed("how far down")?], w.number().unwrap_or(0.2)),
        "pad" => padded(&mut w)?,
        "point" => Order::Point(place(&mut w)?),
        "click" => {
            let button = w.button();
            let times = if w.word("double") { 2 } else { 1 };
            Order::Click(button, times, w.place())
        }
        "drag" => Order::Drag(w.button(), place(&mut w)?, place(&mut w)?, w.number().unwrap_or(0.4)),
        "wheel" => Order::Wheel(w.needed("how many lines")? as f32),
        "pick" => Order::Pick(place(&mut w)?, place(&mut w)?),
        "set" => match (place(&mut w)?, w.all.peek().is_none()) {
            // (A whole number last is its figure, not which of several.)
            (Place::Named(name, Some(n)), true) => Order::Set(Place::Named(name, None), To::Figure(n as f64)),
            (bar, _) => Order::Set(bar, w.to().ok_or("to what? (2.5, or 40%)")?),
        },
        "frames" | "passes" => counted(&mut w, first == "passes"),
        "wait" => waited(&mut w)?,
        "expect" => expected(&mut w)?,
        "screen" => Order::Screen(w.word("all"), w.quoted()),
        "here" => Order::Here(w.word("all")),
        "held" => Order::Held,
        "sheet" => Order::Sheet(w.text("into which file")?.into()),
        "look" | "film" => Order::Look(Box::new(super::look::read(&mut w, first == "film")?)),
        "find" => Order::Find(Box::new(super::look::find(w.rest())?)),
        "what" => match (w.pair(), w.next()) {
            (at, None) => Order::What(at),
            (_, Some((word, _))) => return Err(format!("what {word}? (what, or what 812,300; a place by its name: find)")),
        },
        "shot" => Order::Shot(w.text("into which file")?.into(), w.word("view")),
        "world" => {
            let named = w.text("which world")?;
            Order::World(crate::told::which(&named).ok_or(format!("no world named {named}"))?)
        }
        "respawn" => Order::Respawn,
        "keep" => Order::Keep(w.text("by which name")?),
        "back" => Order::Back(w.text("to which moment kept")?),
        "do" => return Err("do is for a list given to tools/drive.mjs, which puts that list's orders in its place".into()),
        "spot" => Order::Spot(crate::spot::Spot::read(&w.rest().join(" "))?),
        "go" => {
            let named = w.all.peek().map_or(String::new(), |w| w.0.clone());
            Order::Go(w.pair().ok_or(format!("{named}: a latitude and a longitude, degrees: 25.871,41.296"))?, w.number().unwrap_or(60.0))
        }
        "near" => near(&mut w)?,
        "hour" => Order::Hour(w.needed("which hour")?),
        "worn" => worn(&mut w),
        "flare" => Order::Flare(w.needed("how many times the sun's light")?, w.number().unwrap_or(1.0)),
        "person" => Order::Person(w.rest()),
        "weather" => Order::Weather(w.on()?),
        "state" => Order::State(w.text("which file")?.into()),
        "ground" => Order::Ground(w.rest()),
        "grounds" => {
            let (kind, to) = (w.text("which kind")?, w.text("into which file")?);
            Order::Grounds([vec![kind], w.rest()].concat(), to.into())
        }
        "sound" => Order::Sound(w.rest()),
        "wormhole" => Order::Wormhole(w.rest()),
        "wormholes" => {
            let to = w.text("into which file")?;
            Order::Wormholes(w.rest(), to.into())
        }
        "sounds" => {
            let to = w.text("into which file")?;
            Order::Sounds(w.rest(), to.into())
        }
        "stay" => Order::Stay(60.0 * w.needed("how many minutes").and_then(|m| if m > STAYS { Err(format!("{m} minutes: {STAYS} at the most")) } else { Ok(m) })?),
        "stop" if w.rest().join(" ") == "at the first" => Order::Stops,
        "stop" => return Err("stop at the first?".into()),
        "help" => Order::Help,
        "close" => Order::Close,
        _ => return Err(format!("no order \"{first}\"")),
    };
    match w.all.next() {
        None => Ok(Some(order)),
        Some((more, _)) => Err(format!("\"{more}\" is one word too many")),
    }
}

/// A key by the name one gives it: a letter or a figure by its place on an English keyboard, as the game's binds have them; or as the window library
/// names it ("KeyW", "ArrowUp").
pub fn key(name: &str) -> Option<KeyCode> {
    use KeyCode as K;
    const KEYS: &[(&str, KeyCode)] = &[
        ("a", K::KeyA),
        ("b", K::KeyB),
        ("c", K::KeyC),
        ("d", K::KeyD),
        ("e", K::KeyE),
        ("f", K::KeyF),
        ("g", K::KeyG),
        ("h", K::KeyH),
        ("i", K::KeyI),
        ("j", K::KeyJ),
        ("k", K::KeyK),
        ("l", K::KeyL),
        ("m", K::KeyM),
        ("n", K::KeyN),
        ("o", K::KeyO),
        ("p", K::KeyP),
        ("q", K::KeyQ),
        ("r", K::KeyR),
        ("s", K::KeyS),
        ("t", K::KeyT),
        ("u", K::KeyU),
        ("v", K::KeyV),
        ("w", K::KeyW),
        ("x", K::KeyX),
        ("y", K::KeyY),
        ("z", K::KeyZ),
        ("0", K::Digit0),
        ("1", K::Digit1),
        ("2", K::Digit2),
        ("3", K::Digit3),
        ("4", K::Digit4),
        ("5", K::Digit5),
        ("6", K::Digit6),
        ("7", K::Digit7),
        ("8", K::Digit8),
        ("9", K::Digit9),
        ("f1", K::F1),
        ("f2", K::F2),
        ("f3", K::F3),
        ("f4", K::F4),
        ("f5", K::F5),
        ("f6", K::F6),
        ("f7", K::F7),
        ("f8", K::F8),
        ("f9", K::F9),
        ("f10", K::F10),
        ("f11", K::F11),
        ("f12", K::F12),
        ("shift", K::ShiftLeft),
        ("shiftleft", K::ShiftLeft),
        ("shiftright", K::ShiftRight),
        ("ctrl", K::ControlLeft),
        ("controlleft", K::ControlLeft),
        ("controlright", K::ControlRight),
        ("alt", K::AltLeft),
        ("altleft", K::AltLeft),
        ("altright", K::AltRight),
        ("space", K::Space),
        ("enter", K::Enter),
        ("tab", K::Tab),
        ("esc", K::Escape),
        ("escape", K::Escape),
        ("backspace", K::Backspace),
        ("delete", K::Delete),
        ("insert", K::Insert),
        ("home", K::Home),
        ("end", K::End),
        ("pageup", K::PageUp),
        ("pagedown", K::PageDown),
        ("up", K::ArrowUp),
        ("down", K::ArrowDown),
        ("left", K::ArrowLeft),
        ("right", K::ArrowRight),
        ("arrowup", K::ArrowUp),
        ("arrowdown", K::ArrowDown),
        ("arrowleft", K::ArrowLeft),
        ("arrowright", K::ArrowRight),
        ("minus", K::Minus),
        ("equal", K::Equal),
        ("comma", K::Comma),
        ("period", K::Period),
        ("slash", K::Slash),
        ("backquote", K::Backquote),
        ("bracketleft", K::BracketLeft),
        ("bracketright", K::BracketRight),
    ];
    let low = name.to_ascii_lowercase();
    let short = low.strip_prefix("key").filter(|s| s.len() == 1).or(low.strip_prefix("digit").filter(|s| s.len() == 1)).unwrap_or(&low);
    KEYS.iter().find(|k| k.0 == short).map(|k| k.1)
}

/// What a key types, held with Shift or not: a letter, a figure, a space.
pub fn typed(code: KeyCode, shift: bool) -> Option<String> {
    if code == KeyCode::Space {
        return Some(" ".into());
    }
    let name = format!("{code:?}");
    let c = name.strip_prefix("Key").or(name.strip_prefix("Digit").filter(|_| !shift)).filter(|c| c.len() == 1)?;
    Some(if shift { c.to_string() } else { c.to_lowercase() })
}

#[cfg(test)]
mod tests {
    use super::super::help::HELP;
    use super::*;

    fn one(line: &str) -> Order {
        read(line).unwrap_or_else(|e| panic!("{line}: {e}")).unwrap_or_else(|| panic!("{line}: nothing"))
    }

    #[test]
    fn what_the_wear_costs_is_asked_in_a_view() {
        assert_eq!([one("passes"), one("passes 50")], [Order::Passes(200), Order::Passes(50)]);
        assert_eq!([one("worn off"), one("worn on"), one("worn")], [Order::Bears(false), Order::Bears(true), Order::Worn(0.0)]);
    }
    #[test]
    fn a_body_of_the_sky_is_gone_near_by_its_name() {
        let of = |line: &str| read(line).expect("read").expect("an order");
        assert_eq!((of("near \"4b\" 2.5"), of("held")), (Order::NearBody("4b".into(), 2.5), Order::Held));
        assert_eq!((of("near 4b"), of("near 3")), (Order::NearBody("4b".into(), 3.0), Order::Near(3.0, 0.0)));
    }
    #[test]
    fn every_order_is_read_as_it_is_written() {
        let named = |n: &str, k| Place::Named(n.into(), k);
        for (line, order) in [
            ("key W", Order::Key(vec![KeyCode::KeyW], None)),
            ("key W+Shift 3", Order::Key(vec![KeyCode::KeyW, KeyCode::ShiftLeft], Some(3.0))),
            ("hold KeyD+Space", Order::Hold(vec![KeyCode::KeyD, KeyCode::Space])),
            ("hold W 6", Order::Key(vec![KeyCode::KeyW], Some(6.0))),
            ("release", Order::Release(vec![])),
            ("release f6", Order::Release(vec![KeyCode::F6])),
            ("type \"Abydos 3\"", Order::Type("Abydos 3".into())),
            ("turn 40 -5", Order::Turn([40.0, -5.0], 0.5)),
            ("turn 90", Order::Turn([90.0, 0.0], 0.5)),
            ("face \"DHD\"", Order::Face("DHD".into(), 0.5)),
            ("what", Order::What(None)),
            ("what 812,300", Order::What(Some([812.0, 300.0]))),
            ("mouse 300 -20 1", Order::Mouse([300.0, -20.0], 1.0)),
            ("pad X+left:-1,0 1", Order::Pad(super::super::Pad { sticks: [-1.0, 0.0, 0.0, 0.0], down: vec![2] }, Some(1.0))),
            ("pad hold d-pad-up", Order::Pad(super::super::Pad { sticks: [0.0; 4], down: vec![12] }, None)),
            ("pad", Order::Pad(super::super::Pad::default(), None)),
            ("point 812,300", Order::Point(Place::At([812.0, 300.0]))),
            ("point 800 450", Order::Point(Place::At([800.0, 450.0]))),
            ("drag 1 2 3 4 0.5", Order::Drag(Button::Left, Place::At([1.0, 2.0]), Place::At([3.0, 4.0]), 0.5)),
            ("click", Order::Click(Button::Left, 1, None)),
            ("click right \"Its grass\"", Order::Click(Button::Right, 1, Some(named("Its grass", None)))),
            ("click double \"Go\" 2", Order::Click(Button::Left, 2, Some(named("Go", Some(2))))),
            ("drag \"Height\" 300,400 0.5", Order::Drag(Button::Left, named("Height", None), Place::At([300.0, 400.0]), 0.5)),
            ("drag right 1,2 3,4", Order::Drag(Button::Right, Place::At([1.0, 2.0]), Place::At([3.0, 4.0]), 0.4)),
            ("wheel -3", Order::Wheel(-3.0)),
            ("pick \"Page\" \"Small plants\"", Order::Pick(named("Page", None), named("Small plants", None))),
            ("set \"Height\" 2.5", Order::Set(named("Height", None), To::Figure(2.5))),
            ("set \"Height\" 6", Order::Set(named("Height", None), To::Figure(6.0))),
            ("set \"Height\" 2 6", Order::Set(named("Height", Some(2)), To::Figure(6.0))),
            ("set \"Height\" 2 40%", Order::Set(named("Height", Some(2)), To::Share(0.4))),
            ("frames 3", Order::Frames(3.0)),
            ("wait 2", Order::Wait(For::Seconds(2.0), 2.0)),
            ("wait settled", Order::Wait(For::Settled(false), SETTLES)),
            ("wait settled 30 or stop", Order::Wait(For::Settled(true), 30.0)),
            ("stop at the first", Order::Stops),
            ("help", Order::Help),
            ("wait \"Saved\" 4   # till it is", Order::Wait(For::Words("Saved".into()), 4.0)),
            ("wait no \"Saved\"", Order::Wait(For::NoWords("Saved".into()), COMES)),
            ("wait \"the ramp\" down", Order::Wait(For::Is("the ramp".into(), "down".into()), COMES)),
            ("wait \"the ramp\" \"going down\" 3", Order::Wait(For::Is("the ramp".into(), "going down".into()), 3.0)),
            ("walk \"the DHD\"", Order::Goal(Goal::Walk("the DHD".into()))),
            ("use \"the ramp\"", Order::Goal(Goal::Use("the ramp".into()))),
            ("sit \"the pilot's seat\"", Order::Goal(Goal::Sit("the pilot's seat".into()))),
            ("engine on", Order::Goal(Goal::Engine(true))),
            ("power off", Order::Goal(Goal::Engine(false))),
            ("leave", Order::Goal(Goal::Leave)),
            ("fly up 200", Order::Fly(Fly::High(200.0))),
            ("hover 8", Order::Fly(Fly::High(8.0))),
            ("fly to 25.9,41.3 500", Order::Fly(Fly::To(Whither::On([25.9, 41.3]), Some(500.0)))),
            ("fly to \"the gate\"", Order::Fly(Fly::To(Whither::Named("the gate".into()), None))),
            ("land", Order::Fly(Fly::Land)),
            ("dial \"Chulak\"", Order::Goal(Goal::Dial("Chulak".into()))),
            ("dial 3001", Order::Goal(Goal::Dial("3001".into()))),
            ("through", Order::Goal(Goal::Through)),
            ("be \"the pilot's seat\"", Order::Be("the pilot's seat".into())),
            ("screen", Order::Screen(false, None)),
            ("screen all", Order::Screen(true, None)),
            ("screen \"Page\"", Order::Screen(false, Some("Page".into()))),
            ("here", Order::Here(false)),
            ("here all", Order::Here(true)),
            ("sheet all.png", Order::Sheet("all.png".into())),
            ("shot out/a.png view", Order::Shot("out/a.png".into(), true)),
            ("shot \"out/a b.png\"", Order::Shot("out/a b.png".into(), false)),
            ("world 3000", Order::World(Which::gate(3000))),
            ("respawn", Order::Respawn),
            ("keep \"aboard\"", Order::Keep("aboard".into())),
            ("back \"aboard\"", Order::Back("aboard".into())),
            ("expect \"the ramp\" down", Order::Expect(For::Is("the ramp".into(), "down".into()))),
            ("expect \"speed\" over 50", Order::Expect(For::Figure("speed".into(), Than::Over, 50.0))),
            ("expect no \"Saved\"", Order::Expect(For::NoWords("Saved".into()))),
            ("wait \"radar\" under 12.5 40", Order::Wait(For::Figure("radar".into(), Than::Under, 12.5), 40.0)),
            ("go 25.871,41.296", Order::Go([25.871, 41.296], 60.0)),
            ("go 10.4 84.9 20", Order::Go([10.4, 84.9], 20.0)),
            ("near 3", Order::Near(3.0, 0.0)),
            ("near 3 0.5", Order::Near(3.0, 0.5)),
            (
                "spot \"3000 5.5N 29.25W 1.7m h94.5 d12.5 t29561280 foot\"",
                Order::Spot(crate::spot::Spot { which: Which::gate(3000), on: [5.5, -29.25], high: 1.7, facing: 94.5, up: -12.5, time: 29_561_280.0, walks: true }),
            ),
            ("hour 14.5", Order::Hour(14.5)),
            ("worn 20", Order::Worn(20.0)),
            ("flare 2 0.5", Order::Flare(2.0, 0.5)),
            ("person woman weight 1 fatigues", Order::Person(["woman", "weight", "1", "fatigues"].map(String::from).into())),
            ("weather on", Order::Weather(true)),
            ("state page.json", Order::State("page.json".into())),
            ("ground Sand \"Low sun\" b", Order::Ground(["Sand", "Low sun", "b"].map(String::from).into())),
            ("grounds Sand sand.png b", Order::Grounds(["Sand", "b"].map(String::from).into(), "sand.png".into())),
            ("sound Woods \"A wind\"", Order::Sound(["Woods", "A wind"].map(String::from).into())),
            ("wormholes in.png \"6.2 s\"", Order::Wormholes(vec!["6.2 s".into()], "in.png".into())),
            ("wormhole Earth Chulak \"6.2 s\"", Order::Wormhole(["Earth", "Chulak", "6.2 s"].map(String::from).into())),
            ("sounds w.png Woods Dusk \"30 s\"", Order::Sounds(["Woods", "Dusk", "30 s"].map(String::from).into(), "w.png".into())),
            ("stay 10", Order::Stay(600.0)),
            ("close", Order::Close),
        ] {
            assert_eq!(one(line), order, "{line}");
        }
        assert!(read("").is_ok_and(|o| o.is_none()) && read("  # a remark").is_ok_and(|o| o.is_none()));
    }

    #[test]
    fn what_is_not_understood_is_refused_with_why() {
        for (line, why) in [
            ("jump", "no order"),
            ("key", "which key"),
            ("key Hyper", "no key named"),
            ("click \"Go", "not closed"),
            ("pad Q", "no button"),
            ("point", "where?"),
            ("point 3", "where?"),
            ("wait", "for what"),
            ("wait 300", "60 at the most"),
            ("stay 60", "30 at the most"),
            ("engine", "on, or off"),
            ("sit", "in which seat"),
            ("dial", "which world"),
            ("be", "where"),
            ("turn", "how far right"),
            ("stop", "at the first"),
            ("wait settled or go", "or stop"),
            ("go north", "a latitude"),
            ("world Abydos", "no world"),
            ("close now", "too many"),
            ("wheel NaN", "how many"),
            ("set \"Height\" 140%", "to what"),
            ("pick \"Page\"", "where?"),
        ] {
            let e = read(line).expect_err(line);
            assert!(e.contains(why), "{line}: {e}");
        }
    }

    #[test]
    fn a_key_types_its_letter() {
        assert_eq!(typed(KeyCode::KeyA, false).as_deref(), Some("a"));
        assert_eq!(typed(KeyCode::KeyA, true).as_deref(), Some("A"));
        assert_eq!(typed(KeyCode::Digit3, false).as_deref(), Some("3"));
        assert_eq!((typed(KeyCode::Digit3, true), typed(KeyCode::F6, false), typed(KeyCode::Enter, false)), (None, None, None));
    }

    #[test]
    fn each_order_has_its_line_of_help() {
        for word in [
            "find", "what", "sit", "use", "walk", "engine", "leave", "fly", "hover", "land", "dial", "through", "be", "key", "hold", "release", "type", "turn", "mouse", "pad", "point", "click", "drag", "wheel", "pick", "set", "frames", "passes", "wait", "screen", "here", "held", "shot", "sheet", "world", "go", "spot", "hour", "worn",
            "state", "stay", "close", "wormhole",
        ] {
            assert!(HELP.lines().any(|l| l.split([' ', ':', ',']).any(|w| w == word)), "{word}");
        }
    }
}
