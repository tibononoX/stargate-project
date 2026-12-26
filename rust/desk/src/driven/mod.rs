//! The game and the Ascended Editor driven while open (docs/ascended-editor-plan/07-driven-while-open.md; how: rust/docs/recipes/driving-an-open-copy.md):
//! `--drive=<folder>`, orders written there as files, done one after the other as a hand would do them and answered beside. What a hand does reaches the
//! program by the door Windows' own events go through (`Drives::hears`), so what a hand could not reach an order does not either. The program so driven
//! stays out of its owner's way: behind the other windows, taking neither the focus nor the mouse, deaf to all but its orders, a few frames a second
//! while it has none. For who works on the game: built with `driven`, in no player's build; in a page too, its orders by the
//! browser's storage (`in_a_page.rs`).
mod be;
pub mod by_gate;
mod dial;
#[cfg(not(target_arch = "wasm32"))]
mod files;
#[cfg(target_arch = "wasm32")]
#[path = "in_a_page.rs"]
mod files;
mod goals;
mod hand;
mod meets;
pub mod orders;
pub mod over;
mod pictured;
pub mod round;
mod sheet;
#[cfg(test)]
mod tests;
mod things;
mod walk;
mod way;

use std::collections::VecDeque;
use std::path::Path;
use std::task::Poll;
use std::time::Duration;

use ui::told::{Ask, Screen};
use winit::event::WindowEvent;
use winit::keyboard::KeyCode;
use winit::window::{WindowAttributes, WindowLevel};

use crate::flown::Flown;
use files::Files;
use hand::{Hand, Held};
pub use goals::{Goal, to_walk};
pub use orders::{Button, HELP, Order};
pub use over::Over;
pub use pictured::{Picture, Shooting, of_card, written};
pub use round::State;
pub use sheet::lettered;

/// With no order in hand, a frame each so long.
const IDLE: Duration = Duration::from_millis(100);

/// With no order for so long, s, it closes by itself (`stay`: later): it stands still on its owner's screen and holds a turn that others wait for (the owner,
/// 2026-12-25: "some session recently seems to just hang and nothing moves even tho the game is open fine").
const LEFT: f64 = 180.0;
/// Told in an answer where it closes though not all was done.
const CLOSED: &str = "closed all the same, as its last order says\n";

/// The picture taken by itself as an order goes wrong, in the orders' folder.
const WRONG: &str = "wrong.png";

/// What a hand does to the window, as Windows' events tell it.
#[derive(Clone, Debug, PartialEq)]
pub enum Input {
    /// What it types with it, if it does.
    Key {
        code: KeyCode,
        down: bool,
        text: Option<String>,
    },
    Text(String),
    /// The pointer over the window, px from its top left.
    Pointer([f64; 2]),
    Button(Button, bool),
    /// Lines.
    Wheel(f32),
    /// The mouse moved, right and down, as the device counts.
    Mouse([f64; 2]),
    /// A standard controller as it is held from now on.
    Pad(Pad),
    Ask(Ask),
}
/// A standard controller held so: its two sticks (each right and down +), which of its buttons are down.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Pad {
    pub sticks: [f64; 4],
    pub down: Vec<usize>,
}
impl Pad {
    /// As a device plugged in is read.
    pub fn held(&self) -> crate::pads::Held {
        let buttons = (0..crate::pads::BUTTONS).map(|k| if self.down.contains(&k) { (true, 1.0) } else { (false, 0.0) }).collect();
        let mut held = crate::pads::Held { id: "A driven controller".into(), standard: true, axes: self.sticks.to_vec(), seen: vec![true; 4], buttons, ..Default::default() };
        held.pushed.step(&held.axes, &held.seen, |_, _| {});
        held
    }
}

/// Where the view looks, degrees to the right (round from its own north) and up; how much a pixel of the mouse, right and down, turns each; the button
/// to be held for it to, and where (none: the mouse is caught).
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Facing {
    pub way: [f64; 2],
    pub each: [f64; 2],
    pub by: Option<(Button, [f64; 2])>,
}

/// A program that is driven.
pub trait Drives {
    /// As its window's own event would be.
    fn hears(&mut self, i: Input);
    /// What its last frame showed.
    fn screen(&self) -> &Screen;
    /// Its window, px.
    fn size(&self) -> [u32; 2];
    /// Where the view looks; or why the mouse turns none now.
    fn facing(&self) -> Result<Facing, String>;
    /// How far right and up, degrees, the view turns to look at what stands in the world by that name.
    fn toward(&self, _name: &str) -> Result<[f64; 2], String> {
        Err("nothing is faced here".into())
    }
    /// The world one plays in, for the orders by goal: what stands there is asked of it, never changed.
    fn world(&mut self) -> Result<&mut Flown, String> {
        Err("in the game alone".into())
    }
    /// Where a click in the view has the mouse turn it, px; none: it does already; or why it cannot now (a menu has it).
    fn catches(&self) -> Result<Option<[f64; 2]>, String>;
    /// How what an order may change is now, each by its name: what changed is told after it.
    fn states(&self) -> Vec<State>;
    /// What is still waited for round the eye; none: all of it is in.
    fn waits(&self) -> Option<String>;
    /// Where one is, what one does there, what stands round one: a line each; `all`: the frames' figures, the clock and the like too.
    fn here(&mut self, all: bool) -> String;
    /// An order that no hand does (a world opened, a picture): asked each frame till it is done, `first` the first time.
    fn does(&mut self, order: &Order, first: bool) -> Poll<Result<String, String>>;
}

/// The orders of one file, in hand.
struct Batch {
    name: String,
    left: VecDeque<(String, Order)>,
    many: usize,
    hand: Option<(String, Hand, f64)>,
    told: String,
    /// How all was before the order in hand.
    was: Vec<State>,
    /// One went wrong: how the answer begins, those left undone; its picture is what is in hand.
    wrong: Option<(String, String)>,
}

/// Its orders looked for, done and answered.
pub struct Driver {
    files: Files,
    batch: Option<Batch>,
    held: Held,
    /// `close`: to be shut once its answer is written.
    pub closes: bool,
    /// The program's clock, s: now; since when no order has been in hand; how long that may last.
    now: f64,
    since: f64,
    stays: f64,
}
impl Driver {
    /// Its folder made and said to be this program's (`who`: whose copy it is).
    pub fn new(folder: &Path, who: Option<&str>) -> Result<Driver, String> {
        Ok(Driver { files: Files::open(folder, who)?, batch: None, held: Held::default(), closes: false, now: 0.0, since: 0.0, stays: LEFT })
    }
    /// The orders' own folder, whole: where a file an order names is, unless that is named whole too.
    pub fn folder(&self) -> &Path {
        &self.files.folder
    }
    /// How long till its next frame: none, as soon as the program's own limit has it.
    pub fn rests(&self) -> Option<Duration> {
        self.batch.is_none().then_some(IDLE)
    }

    /// What it is at, for its window's title: the order in hand, or since when there is none.
    pub fn doing(&self) -> String {
        let clock = |s: f64| format!("{}:{:02}", s as u64 / 60, s as u64 % 60);
        match self.batch.as_ref().map(|b| (b, &b.hand)) {
            Some((b, Some((line, _, began)))) => format!("{line} ({} of {}, {})", b.many - b.left.len(), b.many, clock(self.now - began)),
            Some(_) => "its orders begin".into(),
            None => format!("no order for {}, closes by itself at {}", clock(self.now - self.since), clock(self.stays)),
        }
    }
    /// No order in hand: closed by itself once that has lasted. (Not in a page: whoever opened it shuts it.)
    fn left_alone(&mut self) {
        if !cfg!(target_arch = "wasm32") && !self.closes && self.now - self.since >= self.stays {
            println!("closed by itself: no order for {:.0} s", self.now - self.since);
            self.closes = true;
        }
    }
    /// `close` sent alone while a list is in hand: what is held let go of, both answered.
    fn closed_at_once(&mut self, p: &mut impl Drives) -> bool {
        let (Some(b), Some(close)) = (&self.batch, self.batch.as_ref().and_then(|_| self.files.closing(self.now))) else { return false };
        self.held.let_go(p);
        let left: String = b.hand.iter().map(|h| &h.0).chain(b.left.iter().map(|l| &l.0)).map(|l| format!("not done  {l}\n")).collect();
        self.files.answer(&b.name, &format!("closed at {} of {}\n{}{left}", b.many - b.left.len(), b.many, b.told));
        self.files.answer(&close, &format!("done 1 of 1\n{}", answered("ok", 0.0, "close", "")));
        (self.closes, self.batch) = (true, None);
        true
    }

    /// A frame's worth of orders, before the frame is made; `now`, the program's clock, s.
    pub fn beat(&mut self, p: &mut impl Drives, now: f64) {
        self.now = now;
        if self.closed_at_once(p) {
            return;
        }
        if self.batch.is_none() {
            let Some((name, text)) = self.files.next(now) else { return self.left_alone() };
            self.since = now;
            match orders_of(&text) {
                Ok(orders) => self.batch = Some(Batch { name, many: orders.len(), left: orders.into(), hand: None, told: String::new(), was: p.states(), wrong: None }),
                Err(wrong) => {
                    self.closes |= text.lines().filter_map(|l| orders::read(l).transpose()).last() == Some(Ok(Order::Close));
                    return self.files.answer(&name, &format!("nothing done: not all of it is understood\n{wrong}{}", if self.closes { CLOSED } else { "" }));
                }
            }
        }
        let Some(b) = &mut self.batch else { return };
        loop {
            let (line, hand, began) = match &mut b.hand {
                Some(h) => h,
                None => {
                    let Some((line, order)) = b.left.pop_front() else {
                        let held = if self.held.keys.is_empty() { String::new() } else { format!(", still held: {:?}", self.held.keys) };
                        self.files.answer(&b.name, &format!("done {0} of {0}{held}\n{1}", b.many, b.told));
                        (self.batch, self.since) = (None, now);
                        return;
                    };
                    self.closes |= order == Order::Close;
                    if let Order::Stay(s) = order {
                        self.stays = s;
                    }
                    b.hand.insert((line, Hand::new(order, &self.held), now))
                }
            };
            let went = hand.beat(p, &mut self.held, now);
            if let (Some((begins, left)), Poll::Ready(said)) = (&b.wrong, &went) {
                // (Its picture taken, or none could be.)
                let seen = said.as_ref().map_or(String::new(), |s| format!("    as it was: {s}\n"));
                self.closes |= b.left.back().is_some_and(|l| l.1 == Order::Close);
                self.files.answer(&b.name, &format!("{begins}{}{seen}{left}{}", b.told, if self.closes { CLOSED } else { "" }));
                (self.batch, self.since) = (None, now);
                return;
            }
            match went {
                Poll::Pending => return,
                Poll::Ready(Ok(said)) => {
                    let is = p.states();
                    let changed = round::changed(&b.was, &is);
                    b.was = is;
                    let said = [said, changed].into_iter().filter(|s| !s.is_empty()).collect::<Vec<_>>();
                    b.told += &answered("ok", now - *began, line, &said.join(if said.iter().any(|s| s.contains('\n')) { "\n" } else { "; " }));
                    b.hand = None;
                }
                Poll::Ready(Err(e)) => {
                    // (With it all one needs to know why: where one is, and a picture.)
                    b.told += &answered("wrong", now - *began, line, &format!("{e}\n{}", p.here(false)));
                    self.held.let_go(p);
                    let at = b.many - b.left.len();
                    let left: String = b.left.iter().filter(|(_, o)| *o != Order::Close).map(|(l, _)| format!("not done  {l}\n")).collect();
                    b.wrong = Some((format!("stopped at {at} of {}\n", b.many), left));
                    b.hand = Some((String::new(), Hand::new(Order::Shot(WRONG.into(), false), &self.held), now));
                }
            }
        }
    }
}

/// An order's answer: how it went, how long it took, itself, then what it tells, further in.
fn answered(how: &str, s: f64, line: &str, said: &str) -> String {
    let mut out = format!("{how:<5} {s:>6.2} s  {line}");
    match said.lines().count() {
        0 => out.push('\n'),
        1 => out += &format!("  ->  {said}\n"),
        _ => {
            out.push('\n');
            said.lines().for_each(|l| out += &format!("    {l}\n"));
        }
    }
    out
}

/// A file's orders, each with its line; or every line that is not one, with why.
fn orders_of(text: &str) -> Result<Vec<(String, Order)>, String> {
    let (mut all, mut wrong) = (Vec::new(), String::new());
    for (k, line) in text.trim_start_matches('\u{feff}').lines().enumerate() {
        match orders::read(line) {
            Ok(Some(o)) => all.push((line.trim().to_string(), o)),
            Ok(None) => {}
            Err(e) => wrong += &format!("wrong  line {}: {}: {e}\n", k + 1, line.trim()),
        }
    }
    if wrong.is_empty() { Ok(all) } else { Err(wrong) }
}

/// `--reads=<file>`: a file of orders read, no more, for whoever is about to open a copy for them; each line that is not one said, with why. None: not asked;
/// else whether all of it is understood.
pub fn reads(mut args: impl Iterator<Item = String>) -> Option<bool> {
    let file = args.find_map(|a| a.strip_prefix("--reads=").map(String::from))?;
    let read = std::fs::read_to_string(&file).map_err(|e| format!("{file}: {e}\n")).and_then(|t| orders_of(&t));
    match &read {
        Ok(all) => println!("understood: {} orders", all.len()),
        Err(wrong) => print!("not all of it is understood\n{wrong}"),
    }
    Some(read.is_ok())
}

/// A driven program's window: behind the others, never taking the focus.
pub fn behind(a: WindowAttributes) -> WindowAttributes {
    a.with_active(false).with_window_level(WindowLevel::AlwaysOnBottom)
}
/// Whether an event is the window's own affair, heard while driven: its size, its place, its frames, its end; never what its owner's hand does.
pub fn windows_own(e: &WindowEvent) -> bool {
    matches!(e, WindowEvent::CloseRequested | WindowEvent::Resized(_) | WindowEvent::Moved(_) | WindowEvent::RedrawRequested | WindowEvent::ScaleFactorChanged { .. })
}
