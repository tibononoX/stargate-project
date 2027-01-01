//! The game and the Ascended Editor driven while open (docs/ascended-editor-plan/07-driven-while-open.md; how: rust/docs/recipes/driving-an-open-copy.md):
//! `--drive=<folder>`, orders written there as files, done one after the other as a hand would do them and answered beside. What a hand does reaches the
//! program by the door Windows' own events go through (`Drives::hears`), so what a hand could not reach an order does not either. The program so driven
//! stays out of its owner's way: behind the other windows, taking neither the focus nor the mouse, deaf to all but its orders, a few frames a second
//! while it has none. For who works on the game: built with `driven`, in no player's build; in a page too, its orders by the
//! browser's storage (`in_a_page.rs`).
mod answer;
mod apart;
mod begins;
pub mod by_gate;
#[cfg(not(target_arch = "wasm32"))]
mod files;
#[cfg(target_arch = "wasm32")]
#[path = "in_a_page.rs"]
mod files;
pub mod finds;
pub mod flies;
mod goals;
mod hand;
mod help;
mod kept;
mod look;
mod looked;
mod meets;
pub mod orders;
pub mod over;
mod person;
mod pictured;
pub mod round;
mod sat;
mod sheet;
mod sides;
mod skies;
#[cfg(test)]
mod tests;
mod things;
mod typed;
mod walk;
mod way;
mod what;

use std::collections::VecDeque;
use std::path::Path;
use std::task::Poll;
use std::time::Duration;

use ui::told::{Ask, Screen};
use winit::event::WindowEvent;
use winit::keyboard::KeyCode;
use winit::window::{WindowAttributes, WindowLevel};

use crate::commands::{Command, NO_GROUND, be::up};
use crate::flown::Flown;
use answer::{Answer, CLOSED, Failed, told};
use files::Files;
use hand::{Hand, Held};
pub use crate::commands::be::sat_at_once;
pub use goals::{Goal, to_walk};
pub use help::{HELP, offered};
pub use orders::{Button, Order};
pub use over::Over;
pub use pictured::{Picture, Shooting, of_card, written};
pub use round::State;
pub use sheet::lettered;
pub use typed::Typed;

/// With no order in hand, a frame each so long.
const IDLE: Duration = Duration::from_millis(100);

/// With no order for so long, s, it closes by itself (`stay`: later): it stands still on its owner's screen and holds a turn that others wait for (the owner,
/// 2026-12-25: "some session recently seems to just hang and nothing moves even tho the game is open fine").
const LEFT: f64 = 180.0;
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
/// to be held for it to, and where (none: the mouse is caught); how it is of one sat in a ship.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Facing {
    pub way: [f64; 2],
    pub each: [f64; 2],
    pub by: Option<(Button, [f64; 2])>,
    pub sat: Option<Sat>,
    /// Out in space, turned round its own ways: where it looks over the land says nothing of how far it turned.
    pub open: bool,
}
/// Sat at a ship's controls, what the mouse does there: nothing, till this key is tapped for it to turn one's head; or it is the ship's stick, that stands so (right
/// and down, 1 at its end), so many px from the middle to its end.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Sat {
    Tap(KeyCode),
    Stick([f64; 2], f64),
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
    /// The one in hand: its line, since when.
    hand: Option<(String, Hand, f64)>,
    answer: Answer,
    /// How all was before the order in hand.
    was: Vec<State>,
    /// It stops at the first that goes wrong.
    stops: bool,
    /// What is in hand is the picture of one gone wrong: whether the world one is on is not the one that was meant.
    wrong: Option<bool>,
    /// It was only something expected: nothing after it hangs on that.
    alone: bool,
    /// Not all was in round the eye when it was to be: a picture taken since says what is still waited for.
    lacks: bool,
}
impl Batch {
    /// The next ones left that hung on one gone wrong: on to the first that begins anew, or that closes. The hour and the weather hang on nothing: they are kept. `lost`: on another world
    /// than was meant, what begins anew says which world.
    fn leaves(&mut self, mut lost: bool) -> Vec<String> {
        let (mut left, mut kept) = (Vec::new(), Vec::new());
        while let Some((line, order)) = self.left.pop_front() {
            if order == Order::Close || !self.stops && order.begins_anew(lost) {
                self.left.push_front((line, order));
                break;
            }
            lost |= order.moves_world();
            if !self.stops && matches!(order, Order::Does(Command::Hour(_)) | Order::Does(Command::Weather(_))) {
                kept.push((line, order));
            } else {
                left.push(line);
            }
        }
        // (With nothing after them, they are nothing's.)
        if self.left.iter().all(|l| l.1 == Order::Close) {
            left.extend(kept.drain(..).map(|k| k.0));
        }
        kept.into_iter().rev().for_each(|k| self.left.push_front(k));
        left
    }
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
        let sum = format!("closed at {} of {}\n", b.many - b.left.len(), b.many);
        self.files.answer(&b.name, &format!("{sum}{}{left}", b.answer.short), Some(&format!("{sum}{}{left}", b.answer.whole)));
        self.files.answer(&close, "done 1 of 1\n", None);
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
                Ok(orders) => self.batch = Some(Batch { name, many: orders.len(), left: orders.into(), hand: None, answer: Answer::default(), was: p.states(), stops: false, wrong: None, alone: false, lacks: false }),
                Err(wrong) => {
                    self.closes |= text.lines().filter_map(|l| orders::read(l).transpose()).next_back() == Some(Ok(Order::Close));
                    return self.files.answer(&name, &format!("nothing done: not all of it is understood\n{wrong}{}", if self.closes { CLOSED } else { "" }), None);
                }
            }
        }
        let Some(b) = &mut self.batch else { return };
        loop {
            if b.hand.is_none() {
                let Some((line, order)) = b.left.pop_front() else {
                    let held = if self.held.keys.is_empty() { String::new() } else { format!(", still held: {:?}", self.held.keys) };
                    let sum = format!("{}{held}", b.answer.sum(b.many));
                    self.files.answer(&b.name, &format!("{sum}\n{}", b.answer.short), Some(&format!("{sum}\n{}", b.answer.whole)));
                    (self.batch, self.since) = (None, now);
                    return;
                };
                self.closes |= order == Order::Close;
                b.stops |= order == Order::Stops;
                if let Order::Stay(s) = order {
                    self.stays = s;
                }
                b.hand = Some((line, Hand::new(order, &self.held), now));
            }
            let Some((line, hand, began)) = &mut b.hand else { return };
            let Poll::Ready(went) = hand.beat(p, &mut self.held, now) else { return };
            if let Some(lost) = b.wrong.take() {
                // (Its picture taken, or none could be.)
                let left = if core::mem::take(&mut b.alone) && !b.stops { Vec::new() } else { b.leaves(lost) };
                b.answer.left(went.ok(), left);
                (b.hand, b.was) = (None, p.states());
                continue;
            }
            match went {
                Ok(mut said) => {
                    let is = p.states();
                    let changed = round::changed(&b.was, &is);
                    b.was = is;
                    b.lacks = hand.lacks.unwrap_or(b.lacks);
                    if let (Order::Shot(..), true, Some(what)) = (hand.order(), b.lacks, p.waits()) {
                        said += &format!("; not all in yet: {what}");
                    }
                    b.answer.done((&*line, hand.order()), now - *began, [&*said, &*changed]);
                    b.answer.whole += &hand.waited.iter().map(|w| format!("    {w}\n")).collect::<String>();
                    if hand.lacks == Some(true) {
                        b.answer.short += &told("", line, &said);
                    }
                    b.hand = None;
                }
                Err(why) => {
                    // (With it all one needs to know why: where one is, and a picture.)
                    let failed = Failed { nth: b.many - b.left.len(), line: line.clone(), why, ..Failed::default() };
                    b.wrong = Some(hand.order().moves_world());
                    b.answer.wrong(now - *began, failed, &p.here(false));
                    b.alone = matches!(hand.order(), Order::Expect(_));
                    if !b.alone || b.stops {
                        self.held.let_go(p);
                    }
                    let shot = Order::Shot(answer::wrong(b.answer.failed.len()).into(), false);
                    b.hand = Some((String::new(), Hand::new(shot, &self.held), now));
                }
            }
        }
    }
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
/// else whether all of it is understood; and, for the game, where it is to begin (`begins.rs`), and what each order hangs on (`apart.rs`).
pub fn reads(mut args: impl Iterator<Item = String>) -> Option<bool> {
    let file = args.find_map(|a| a.strip_prefix("--reads=").map(String::from))?;
    let read = std::fs::read_to_string(&file).map_err(|e| format!("{file}: {e}\n")).and_then(|t| orders_of(&t));
    match &read {
        Ok(all) => {
            println!("understood: {} orders", all.len());
            if let Some(b) = begins::begins(all) {
                b.options.iter().for_each(|o| println!("begins {o}"));
                if b.done {
                    println!("begins done");
                }
            }
            all.iter().for_each(|(line, o)| println!("order {}", apart::told(line, o)));
        }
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
