//! An order done as a hand would, over as many frames as it takes: planned as acts in a row (`plan`), each let go on till it is done. A place named is
//! looked for on the screen as the last frame showed it, brought into view by its list if it is out of it, and reached only once it holds still.
use std::collections::VecDeque;
use std::task::Poll;

use ui::told::{Found, figure, into_view};
use winit::keyboard::KeyCode;

use super::flies::{Flies, Fly};
use super::goals::{Goal, Going};
use super::look::Look;
use super::help::HELP;
use super::orders::{Button, For, Order, Place, SETTLES, Than, To, typed};
use super::{Drives, Input, Sat};

/// A key or a button is down so long at the least (s, and frames): a beat reads what is held, so one pressed and let go of between two is not heard.
const TAPPED: f64 = 0.06;
const FRAMES: u32 = 2;
/// A name is looked for so long, s (what a click opens may take a moment); one out of sight may take so long to come into view.
const LOOKED: f64 = 4.0;
const SCROLLED: f64 = 2.5;
/// The pointer stays so many frames on what it was put on, and is put again so many times at the most: a view may lean after it, as the one the DHD's
/// key holds does, and what it was on goes from under it.
const STAYS: u32 = 3;
const AIMS: u32 = 30;
/// The view is clicked for the mouse to turn it: seen so many frames after at the least.
const CAUGHT: (u32, f64) = (6, 1.0);
/// A thing faced is looked for so many times, turning to it (aboard a ship that leans, the first leaves it aside).
const FACED: u32 = 6;
/// Settled once nothing has been waited for so long, s, over so many frames.
const STILL: (f64, u32) = (0.5, 20);

/// What the orders hold down between them, and where the pointer is, px.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct Held {
    pub keys: Vec<KeyCode>,
    pub buttons: Vec<Button>,
    pub at: Option<[f64; 2]>,
}
impl Held {
    /// All of it let go of.
    pub fn let_go(&mut self, p: &mut impl Drives) {
        for code in self.keys.drain(..).rev() {
            p.hears(Input::Key { code, down: false, text: None });
        }
        for b in self.buttons.drain(..) {
            p.hears(Input::Button(b, false));
        }
    }
    pub(super) fn hears(&mut self, p: &mut impl Drives, i: Input) {
        match &i {
            Input::Key { code, down, .. } => {
                self.keys.retain(|k| k != code);
                if *down {
                    self.keys.push(*code);
                }
            }
            Input::Button(b, down) => {
                self.buttons.retain(|x| x != b);
                if *down {
                    self.buttons.push(*b);
                }
            }
            Input::Pointer(at) => self.at = Some(*at),
            _ => {}
        }
        p.hears(i);
    }
    fn shift(&self) -> bool {
        self.keys.iter().any(|k| matches!(k, KeyCode::ShiftLeft | KeyCode::ShiftRight))
    }
    /// Held with these, a letter types nothing: it is a shortcut.
    fn commands(&self) -> bool {
        self.keys.iter().any(|k| matches!(k, KeyCode::ControlLeft | KeyCode::ControlRight | KeyCode::AltLeft | KeyCode::AltRight))
    }
}

#[derive(Clone, Debug)]
enum Act {
    Key(KeyCode, bool),
    Now(Input),
    /// So many frames and so long, both.
    Rest(u32, f64),
    /// The pointer put there, the control if it is one not dimmed.
    Aim(Place),
    /// The pointer moved on to there over so long.
    Slide(Place, f64),
    /// The mouse moved, as the device counts, over so long.
    Move([f64; 2], f64),
    /// The view clicked, if the mouse does not turn it and nothing else has it; `needs`: wrong where something has.
    Catch(bool),
    Turn([f64; 2], f64),
    /// Which time it is.
    Face(String, f64, u32),
    Bar(Place, To),
    Till(For, f64),
    Frames(f64),
    /// The screen's lines too, or where one is alone.
    Tell(bool),
    /// Gone about by a goal (`goals.rs`).
    Goal,
    /// A ship flown (`flies.rs`).
    Fly,
    /// The program's own to do; the same, one a look is made of.
    Own,
    Does(Order),
}

/// An order in hand.
pub struct Hand {
    order: Order,
    left: VecDeque<Act>,
    now: Now,
    said: Vec<String>,
    going: Option<Going>,
    flies: Option<Flies>,
    /// All waited to be in round the eye: whether it is not, out of time.
    pub lacks: Option<bool>,
    /// What a look's next picture is told with.
    notes: Vec<String>,
    /// What each wait for all round the eye waited for, and for how long: for the whole answer alone.
    pub waited: Vec<String>,
    /// Turned as far as it goes, short of what was asked.
    short: bool,
}
/// How far the act in hand has come: how many frames of it, since when; what it last saw, whether it asked for it to be brought into view; where it
/// began, how much of it is done, which try it is; since when (frames, s) it only looks; where the view looked, the longest frame, when the last was.
#[derive(Default)]
struct Now {
    frames: u32,
    since: Option<f64>,
    at: Option<[f32; 4]>,
    /// The control asked into view: it, and no other of its name, whichever comes first once all has moved.
    asked: Option<u64>,
    /// Since when what is looked for has been there, s after the first.
    seen: Option<f64>,
    from: [f64; 2],
    done: [f64; 2],
    tries: u32,
    quiet: Option<(u32, f64)>,
    last_way: Option<[f64; 2]>,
    longest: f64,
    last: f64,
    /// What was waited for last; each thing waited for round the eye, till when, s after the first.
    lacked: String,
    waits: Vec<(String, f64)>,
}

/// An order as acts in a row.
fn plan(order: &Order, held: &Held) -> Vec<Act> {
    let rest = |s: f64| Act::Rest(FRAMES, s);
    let clicked = |b: Button| [Act::Now(Input::Button(b, true)), rest(0.0), Act::Now(Input::Button(b, false)), rest(0.0)];
    match order {
        Order::Key(keys, s) => {
            let down = keys.iter().map(|k| Act::Key(*k, true));
            let up = keys.iter().rev().map(|k| Act::Key(*k, false));
            down.chain([rest(s.unwrap_or(0.0).max(TAPPED))]).chain(up).chain([rest(0.0)]).collect()
        }
        Order::Hold(keys) => keys.iter().map(|k| Act::Key(*k, true)).chain([rest(0.0)]).collect(),
        Order::Release(keys) => {
            let which = if keys.is_empty() { &held.keys } else { keys };
            which.iter().rev().map(|k| Act::Key(*k, false)).chain([rest(0.0)]).collect()
        }
        Order::Type(text) => vec![Act::Now(Input::Text(text.clone())), rest(0.0)],
        Order::Turn(by, s) => vec![Act::Catch(true), Act::Turn(*by, *s)],
        Order::Face(name, s) => vec![Act::Catch(true), Act::Face(name.clone(), *s, 1)],
        Order::Mouse(by, s) => vec![Act::Catch(false), Act::Move(*by, *s), rest(0.0)],
        Order::Pad(p, None) => vec![Act::Now(Input::Pad(p.clone())), rest(0.0)],
        Order::Pad(p, Some(s)) => vec![Act::Now(Input::Pad(p.clone())), rest(s.max(TAPPED)), Act::Now(Input::Pad(super::Pad::default())), rest(0.0)],
        Order::Point(at) => vec![Act::Aim(at.clone()), rest(0.0)],
        Order::Click(b, times, at) => {
            let aim = at.iter().flat_map(|at| [Act::Aim(at.clone()), rest(0.0)]);
            aim.chain((0..*times).flat_map(|_| clicked(*b))).collect()
        }
        Order::Pick(of, which) => {
            let one = |at: &Place| [Act::Aim(at.clone()), rest(0.0)].into_iter().chain(clicked(Button::Left));
            one(of).chain(one(which)).collect()
        }
        Order::Drag(b, from, to, s) => {
            let (down, up) = (Act::Now(Input::Button(*b, true)), Act::Now(Input::Button(*b, false)));
            vec![Act::Aim(from.clone()), rest(0.0), down, rest(0.0), Act::Slide(to.clone(), *s), rest(0.0), up, rest(0.0)]
        }
        Order::Wheel(lines) => vec![Act::Now(Input::Wheel(*lines)), Act::Rest(3, 0.0)],
        Order::Set(which, to) => vec![Act::Bar(which.clone(), *to)],
        Order::Wait(For::Seconds(s), _) => vec![Act::Rest(1, *s)],
        Order::Wait(what, most) => vec![Act::Till(what.clone(), *most)],
        Order::Expect(what) => vec![Act::Rest(FRAMES, 0.0), Act::Till(what.clone(), AT_ONCE)],
        Order::Frames(s) => vec![Act::Frames(*s)],
        Order::Screen(..) => vec![Act::Tell(true)],
        Order::Here(_) => vec![Act::Tell(false)],
        Order::Look(l) => looks(l),
        Order::Find(l) => vec![Act::Does(Order::Eye(Box::new(l.eyes[0].1.clone()))), Act::Rest(FRAMES, 0.0), Act::Does(Order::Looked)],
        Order::What(_) => vec![Act::Own],
        // (The view first, for those that look at what they use.)
        Order::Goal(Goal::Engine(_) | Goal::Leave) => vec![Act::Goal],
        Order::Goal(_) => vec![Act::Catch(true), Act::Goal],
        Order::Fly(Fly::To(..)) => vec![Act::Catch(true), Act::Own, Act::Fly],
        Order::Fly(_) => vec![Act::Catch(true), Act::Fly],
        Order::Shot(..) | Order::Held | Order::Person(_) | Order::Passes(_) | Order::Bears(_) | Order::Sheet(_) | Order::World(_) | Order::Respawn | Order::Keep(_) | Order::Back(_) | Order::Go(..) | Order::Near(..) | Order::NearBody(..) | Order::Spot(_) | Order::Be(_) | Order::Hour(_) | Order::Worn(_) | Order::Flare(..) | Order::Weather(_) | Order::State(_) | Order::Ground(_) | Order::Grounds(..) | Order::Sound(_) | Order::Sounds(..) | Order::Wormhole(_) | Order::Wormholes(..) => vec![Act::Own],
        Order::Eye(_) | Order::Level | Order::Looked | Order::SheetOf(..) | Order::Stay(_) | Order::Stops | Order::Help | Order::Close => Vec::new(),
    }
}

/// What is expected is so within this, s: what an order before it changed may show a moment later.
const AT_ONCE: f64 = 0.5;
/// So many frames of a thing that stands still, and its edges are smoothed of nothing that was before.
const STOOD: u32 = 24;
/// A look's: each eye put there, all of it waited for, its height put right by its ground, its picture; those of several on one sheet, each by itself in a folder of its name.
fn looks(l: &Look) -> Vec<Act> {
    let many = l.film.map_or(l.eyes.len(), |f| f.0 as usize);
    let folder = l.to.with_extension("");
    let of = |name: &str| if many > 1 { folder.join(format!("{}.png", name.trim())) } else { l.to.clone() };
    let mut acts = Vec::new();
    for (name, eye) in &l.eyes {
        acts.extend([Act::Does(Order::Eye(Box::new(eye.clone()))), Act::Till(For::Settled(false), SETTLES), Act::Does(Order::Level), Act::Rest(STOOD, 0.0)]);
        if let Some((n, every)) = l.film {
            acts.push(Act::Does(Order::Looked));
            acts.extend((0..n).flat_map(|k| [Act::Does(Order::Shot(of(&format!("{} s", (f64::from(k) * every * 100.0).round() / 100.0)), l.view)), Act::Rest(1, if k + 1 < n { every } else { 0.0 })]));
        } else {
            acts.push(Act::Does(Order::Shot(of(name), l.view)));
        }
    }
    acts.push(Act::Does(Order::Looked));
    if many > 1 {
        acts.push(Act::Does(Order::SheetOf(l.to.clone(), many)));
    }
    acts
}

impl Hand {
    /// A part of a look done: its pictures told, one or their sheet, with what is to be said of them.
    fn looked(&mut self, of: &Order, said: String) {
        let many = matches!(&self.order, Order::Look(l) if l.eyes.len() > 1 || l.film.is_some());
        match of {
            Order::Level if !said.is_empty() => {
                self.left.insert(1, Act::Till(For::Settled(false), SETTLES));
                self.notes.push(said);
            }
            Order::Shot(to, _) => {
                let notes = std::mem::take(&mut self.notes).join("; ");
                let name = to.file_stem().map_or(String::new(), |n| n.to_string_lossy().into_owned());
                match (many, notes.is_empty()) {
                    (false, true) => self.said.push(said),
                    (false, false) => self.said.push(format!("{said}; {notes}")),
                    (true, true) => {}
                    (true, false) => self.said.push(format!("{name}: {notes}")),
                }
            }
            Order::SheetOf(..) => self.said.insert(0, said),
            Order::Looked if matches!(self.order, Order::Find(_)) => self.said.append(&mut self.notes),
            _ => self.notes.extend((!said.is_empty()).then_some(said)),
        }
    }
    pub fn new(order: Order, held: &Held) -> Hand {
        let going = if let Order::Goal(g) = &order { Some(Going::new(g.clone())) } else { None };
        let flies = if let Order::Fly(g) = &order { Some(Flies::new(g.clone())) } else { None };
        let said = if order == Order::Help { vec![HELP.into()] } else { Vec::new() };
        Hand { left: plan(&order, held).into(), order, now: Now::default(), said, going, flies, lacks: None, notes: Vec::new(), waited: Vec::new(), short: false }
    }
    pub fn order(&self) -> &Order {
        &self.order
    }

    /// A frame of it, `now` the program's clock, s: gives what it tells once it is done, or what went wrong.
    pub fn beat(&mut self, p: &mut impl Drives, held: &mut Held, now: f64) -> Poll<Result<String, String>> {
        while let Some(act) = self.left.front().cloned() {
            let began = *self.now.since.get_or_insert(now);
            let went = self.one(&act, p, held, (now, now - began));
            self.now.frames += 1;
            self.now.last = now;
            match went {
                Poll::Pending => return Poll::Pending,
                Poll::Ready(Err(e)) => return Poll::Ready(Err(e)),
                Poll::Ready(Ok(())) => {
                    self.left.pop_front();
                    self.now = Now::default();
                }
            }
        }
        Poll::Ready(Ok(self.said.join("\n")))
    }

    /// A frame of one act, `gone` s after its first.
    fn one(&mut self, act: &Act, p: &mut impl Drives, held: &mut Held, (now, gone): (f64, f64)) -> Poll<Result<(), String>> {
        match act {
            Act::Key(code, down) => {
                let text = (*down && !held.commands()).then(|| typed(*code, held.shift())).flatten();
                held.hears(p, Input::Key { code: *code, down: *down, text });
            }
            Act::Now(i) => {
                if let (Input::Button(_, true), None) = (i, held.at) {
                    let [w, h] = p.size();
                    held.hears(p, Input::Pointer([f64::from(w) / 2.0, f64::from(h) / 2.0]));
                }
                held.hears(p, i.clone());
            }
            Act::Rest(frames, s) => {
                if self.now.frames < *frames || gone < *s {
                    return Poll::Pending;
                }
            }
            Act::Aim(place) => return self.aims(place, p, held, gone),
            Act::Slide(to, s) => return self.slides(to, *s, p, held, now),
            Act::Move(by, s) => return self.moves(*by, *s, p, held, gone),
            Act::Catch(needs) => return self.catches(*needs, p, held, gone),
            Act::Face(name, s, nth) => match p.toward(name) {
                Ok(by) if *nth > 1 && (self.short || by.iter().all(|b| b.abs() < 0.5)) => {}
                Ok(by) => {
                    self.left.insert(1, Act::Turn(by, *s));
                    if *nth < FACED {
                        self.left.insert(2, Act::Face(name.clone(), *s, nth + 1));
                    }
                }
                Err(e) => return Poll::Ready(Err(e)),
            },
            Act::Turn(by, s) => return self.turns(*by, *s, p, held, (now, gone)),
            Act::Bar(which, to) => return self.bar(which, *to, p, held, gone),
            Act::Till(what, most) => return self.till(what, *most, p, (now, gone)),
            Act::Frames(_) if !crate::bench::counts() => self.said.push(crate::bench::NOT.into()),
            Act::Frames(s) => {
                if self.now.frames > 0 {
                    self.now.longest = self.now.longest.max(now - self.now.last);
                }
                if gone < *s || self.now.frames == 0 {
                    return Poll::Pending;
                }
                self.said.push(format!("{:.1} frames a second, the longest {:.1} ms", f64::from(self.now.frames) / gone, self.now.longest * 1000.0));
            }
            Act::Tell(screen) => self.tells(*screen, p),
            Act::Goal => match self.going.as_mut().map(|g| g.beat(p, held, now)) {
                Some(Poll::Pending) => return Poll::Pending,
                Some(Poll::Ready(Err(e))) => return Poll::Ready(Err(e)),
                Some(Poll::Ready(Ok(said))) => self.said.extend((!said.is_empty()).then_some(said)),
                None => {}
            },
            Act::Fly => match self.flies.as_mut().map(|g| g.beat(p, held, now)) {
                Some(Poll::Pending) => return Poll::Pending,
                Some(Poll::Ready(Err(e))) => return Poll::Ready(Err(e)),
                Some(Poll::Ready(Ok(said))) => self.said.push(said),
                None => {}
            },
            Act::Own => match p.does(&self.order, self.now.frames == 0) {
                Poll::Ready(Ok(said)) => self.said.extend((!said.is_empty()).then_some(said)),
                Poll::Ready(Err(e)) => return Poll::Ready(Err(e)),
                Poll::Pending => return Poll::Pending,
            },
            Act::Does(o) => match p.does(o, self.now.frames == 0) {
                Poll::Ready(Ok(said)) => self.looked(o, said),
                Poll::Ready(Err(e)) => {
                    let _ = p.does(&Order::Looked, true);
                    return Poll::Ready(Err(e));
                }
                Poll::Pending => return Poll::Pending,
            },
        }
        Poll::Ready(Ok(()))
    }

    /// Where one is and what the screen shows, or only its lines that have some words.
    fn tells(&mut self, screen: bool, p: &mut impl Drives) {
        let (all, only) = match &self.order {
            Order::Screen(all, only) => (*all, only.clone()),
            Order::Here(all) => (*all, None),
            _ => (false, None),
        };
        if let Some(words) = only {
            let has = |l: &&str| l.to_lowercase().contains(&words.to_lowercase());
            let of: Vec<String> = p.screen().told(true).lines().filter(has).map(str::to_string).collect();
            return self.said.push(if of.is_empty() { format!("no \"{words}\" on the screen") } else { of.join("\n") });
        }
        self.said.push(p.here(all));
        if let Some(what) = p.waits() {
            self.said.push(format!("still waited for: {what}"));
        }
        if screen {
            self.said.push(p.screen().told(all).trim_end().to_string());
        }
    }

    /// A click in the view, as one does to have the mouse turn it, unless it does.
    fn catches(&mut self, needs: bool, p: &mut impl Drives, held: &mut Held, gone: f64) -> Poll<Result<(), String>> {
        if self.now.frames >= CAUGHT.0 && gone >= CAUGHT.1 {
            return Poll::Ready(if needs { Err("the view was clicked, and the mouse does not turn it".into()) } else { Ok(()) });
        }
        // (Pressed, seen some frames after; never let go of what a hand holds.)
        match (p.catches(), self.now.frames) {
            (Ok(None), n) if n == 0 || held.buttons.is_empty() => Poll::Ready(Ok(())),
            (Err(e), 0) => Poll::Ready(if needs { Err(e) } else { Ok(()) }),
            (Ok(Some(at)), 0) => {
                held.hears(p, Input::Pointer(at));
                Poll::Pending
            }
            (_, 2) => {
                held.hears(p, Input::Button(Button::Left, true));
                Poll::Pending
            }
            (_, 4) => {
                held.hears(p, Input::Button(Button::Left, false));
                Poll::Pending
            }
            _ => Poll::Pending,
        }
    }

    /// Where a place is, px (left, top, width, height): looked for a while, brought into view if it is out of it, taken once it is where it was the
    /// frame before.
    fn found(&mut self, place: &Place, p: &mut impl Drives, gone: f64) -> Poll<Result<[f32; 4], String>> {
        let (name, nth) = match place {
            Place::At([x, y]) => return Poll::Ready(Ok([*x as f32, *y as f32, 0.0, 0.0])),
            Place::Named(name, nth) => (name, *nth),
        };
        let own = self.now.asked.and_then(|id| p.screen().numbered(id));
        let (at, id, dimmed) = match own.map_or_else(|| p.screen().named(name, nth), Ok) {
            Err(e) if gone >= LOOKED => return Poll::Ready(Err(e)),
            Err(_) => return Poll::Pending,
            Ok(f) => (f.at(), f.id(), f.dimmed()),
        };
        let there = gone - *self.now.seen.get_or_insert(gone);
        match (at, id) {
            (Some(_), _) if dimmed => Poll::Ready(Err(format!("\"{name}\" is dimmed: it cannot be used now"))),
            // (One that never stands still is taken where it is.)
            (Some(at), _) if there >= SCROLLED || self.now.at.is_some_and(|was| (0..4).all(|k| (was[k] - at[k]).abs() < 0.3)) => {
                self.now.at = Some(at);
                Poll::Ready(Ok(at))
            }
            (Some(at), _) => {
                self.now.at = Some(at);
                Poll::Pending
            }
            (None, Some(id)) if self.now.asked.is_none() => {
                self.now.asked = Some(id);
                p.hears(Input::Ask(into_view(id)));
                Poll::Pending
            }
            (None, _) if there >= SCROLLED => Poll::Ready(Err(format!("\"{name}\" is there, but nothing brings it into view: hidden, or under something else"))),
            (None, _) => Poll::Pending,
        }
    }

    /// The pointer put on a place, and again till that stays under it.
    fn aims(&mut self, place: &Place, p: &mut impl Drives, held: &mut Held, gone: f64) -> Poll<Result<(), String>> {
        let at = match self.found(place, p, gone) {
            Poll::Ready(Ok(at)) => middle(at),
            Poll::Ready(Err(e)) => return Poll::Ready(Err(e)),
            Poll::Pending => return Poll::Pending,
        };
        let on = held.at.is_some_and(|h| (h[0] - at[0]).hypot(h[1] - at[1]) <= 1.0);
        let n = &mut self.now;
        match n.quiet {
            Some((put, _)) if on || n.tries >= AIMS => {
                if n.frames < put + STAYS {
                    Poll::Pending
                } else {
                    Poll::Ready(Ok(()))
                }
            }
            _ => {
                (n.tries, n.quiet) = (n.tries + 1, Some((n.frames, gone)));
                held.hears(p, Input::Pointer(at));
                Poll::Pending
            }
        }
    }

    fn slides(&mut self, to: &Place, s: f64, p: &mut impl Drives, held: &mut Held, now: f64) -> Poll<Result<(), String>> {
        // (Its end found first; then its clock starts.)
        if self.now.quiet.is_none() {
            let gone = now - self.now.since.unwrap_or(now);
            match self.found(to, p, gone) {
                Poll::Ready(Ok(at)) => (self.now.from, self.now.done, self.now.quiet) = (held.at.unwrap_or_default(), middle(at), Some((0, now))),
                Poll::Ready(Err(e)) => return Poll::Ready(Err(e)),
                Poll::Pending => return Poll::Pending,
            }
        }
        let t = self.now.quiet.map_or(1.0, |(_, from)| if s > 0.0 { ((now - from) / s).min(1.0) } else { 1.0 });
        let at = [0, 1].map(|k| self.now.from[k] + (self.now.done[k] - self.now.from[k]) * t);
        // (Windows tells both: where the pointer is, and how far the mouse went.)
        let was = held.at.unwrap_or(at);
        held.hears(p, Input::Pointer(at));
        held.hears(p, Input::Mouse([at[0] - was[0], at[1] - was[1]]));
        if t < 1.0 { Poll::Pending } else { Poll::Ready(Ok(())) }
    }

    fn moves(&mut self, by: [f64; 2], s: f64, p: &mut impl Drives, held: &mut Held, gone: f64) -> Poll<Result<(), String>> {
        let t = if s > 0.0 { (gone / s).min(1.0) } else { 1.0 };
        let step = [0, 1].map(|k| by[k] * t - self.now.done[k]);
        if step != [0.0; 2] {
            held.hears(p, Input::Mouse(step));
            self.now.done = by.map(|b| b * t);
        }
        if t < 1.0 { Poll::Pending } else { Poll::Ready(Ok(())) }
    }

    /// The view turned by the mouse, then put right by what is still lacking once it holds still, as one does looking at where one looks.
    fn turns(&mut self, by: [f64; 2], s: f64, p: &mut impl Drives, held: &mut Held, (now, gone): (f64, f64)) -> Poll<Result<(), String>> {
        const TRIES: u32 = 4;
        let f = match p.facing() {
            Ok(f) => f,
            Err(e) => return Poll::Ready(Err(e)),
        };
        match f.sat {
            Some(Sat::Stick(at, most)) => return self.steers(by, (f.way, at, most), p, held, (now, gone)),
            // (One's head first asked for, by a tap of its key: the mouse turns it once it is free.)
            Some(Sat::Tap(_)) if gone >= CAUGHT.1 => return Poll::Ready(Err("free view does not come on: the mouse turns nothing in this seat".into())),
            Some(Sat::Tap(code)) => {
                if self.now.frames == 0 || self.now.frames == FRAMES {
                    held.hears(p, Input::Key { code, down: self.now.frames == 0, text: None });
                }
                return Poll::Pending;
            }
            None => {}
        }
        // (Its button first, if it has one: turned once that is heard.)
        if let (Some((b, at)), 0) = (f.by, self.now.frames) {
            held.hears(p, Input::Pointer(at));
            held.hears(p, Input::Button(b, true));
        }
        if self.now.frames < FRAMES && f.by.is_some() {
            self.now.since = Some(now);
            return Poll::Pending;
        }
        let n = &mut self.now;
        if n.quiet.is_none() {
            (n.from, n.quiet) = (f.way, Some((n.frames, gone)));
        }
        let same = n.last_way.replace(f.way).is_some_and(|w| (0..2).all(|k| (w[k] - f.way[k]).abs() < 0.01));
        let t = if s > 0.0 { (gone / s).min(1.0) } else { 1.0 };
        if n.done != by {
            held.hears(p, Input::Mouse([0, 1].map(|k| (by[k] * t - n.done[k]) / f.each[k])));
            (n.done, n.quiet) = (by.map(|b| b * t), Some((n.frames, gone)));
            return Poll::Pending;
        }
        // (What was moved last is seen some frames after, and a view may ease after it.)
        if n.quiet.is_some_and(|(k, from)| n.frames < k + 4 || !same && gone < from + 1.5) {
            return Poll::Pending;
        }
        let round = |d: f64| (d + 180.0).rem_euclid(360.0) - 180.0;
        let off = if f.open { [0.0; 2] } else { [round(n.from[0] + by[0] - f.way[0]), n.from[1] + by[1] - f.way[1]] };
        if off.iter().any(|o| o.abs() > 0.05) && n.tries < TRIES {
            (n.tries, n.quiet) = (n.tries + 1, Some((n.frames, gone)));
            held.hears(p, Input::Mouse([0, 1].map(|k| off[k] / f.each[k])));
            return Poll::Pending;
        }
        if let Some((b, _)) = f.by {
            held.hears(p, Input::Button(b, false));
        }
        self.faces(f.way, off.iter().any(|o| o.abs() > 0.5));
        Poll::Ready(Ok(()))
    }
    /// Where the view looks at last, told once an order; `short`: it goes no further.
    fn faces(&mut self, way: [f64; 2], short: bool) {
        self.short = short;
        self.said.retain(|s| !s.starts_with("facing "));
        let end = if short { ", as far as it goes" } else { "" };
        self.said.push(format!("facing {:.1}\u{b0}, {:.1}\u{b0} {}{end}", way[0].rem_euclid(360.0), way[1].abs(), if way[1] < 0.0 { "down" } else { "up" }));
    }
    /// A ship turned by its stick till its nose is where it was asked, and still: pushed by how far it is yet, less the faster it turns.
    fn steers(&mut self, by: [f64; 2], (way, at, most): ([f64; 2], [f64; 2], f64), p: &mut impl Drives, held: &mut Held, (now, gone): (f64, f64)) -> Poll<Result<(), String>> {
        // (Near enough, degrees and degrees a second; s it may come no nearer.)
        const NEAR: [f64; 2] = [0.4, 0.6];
        const NO_NEARER: f64 = 4.0;
        let round = |d: f64| (d + 180.0).rem_euclid(360.0) - 180.0;
        let n = &mut self.now;
        if n.frames == 0 {
            n.from = way;
        }
        let off = [round(n.from[0] + by[0] - way[0]), n.from[1] + by[1] - way[1]];
        let dt = (now - n.last).max(1e-3);
        let was = n.last_way.replace(way).unwrap_or(way);
        let turns = [round(way[0] - was[0]) / dt, (way[1] - was[1]) / dt];
        // (`done`: how near it has come, and since when it has come no nearer.)
        let far = off[0].hypot(off[1]);
        if n.quiet.is_none() || far < n.done[0] - 0.3 {
            (n.done, n.quiet) = ([far, 0.0], Some((n.frames, gone)));
        }
        let there = (0..2).all(|k| off[k].abs() < NEAR[0] && turns[k].abs() < NEAR[1]);
        let stuck = n.quiet.is_some_and(|(_, from)| gone > from + NO_NEARER);
        let (by, on) = if there || stuck { ([0.0; 2], [0.0; 2]) } else { (off, turns) };
        held.hears(p, Input::Mouse(super::sat::pushed(by, on, (at, most))));
        if !there && !stuck {
            return Poll::Pending;
        }
        self.faces(way, stuck && !there);
        Poll::Ready(Ok(()))
    }

    /// A bar pressed and moved: so far along it, or till its figure is the one asked, by halves, its button held.
    fn bar(&mut self, which: &Place, to: To, p: &mut impl Drives, held: &mut Held, gone: f64) -> Poll<Result<(), String>> {
        const TRIES: u32 = 14;
        // (px: past what a click may move by, whatever the letters' size.)
        const ASIDE: f64 = 40.0;
        let n = &mut self.now;
        if n.quiet.is_none() {
            let at = match self.found(which, p, gone) {
                Poll::Ready(Ok(at)) => at,
                Poll::Ready(Err(e)) => return Poll::Ready(Err(e)),
                Poll::Pending => return Poll::Pending,
            };
            if at[2] < 3.0 {
                return Poll::Ready(Err("that is no bar".into()));
            }
            // (`done`: between which shares it is looked for.)
            (self.now.done, self.now.quiet) = ([0.0, 1.0], Some((self.now.frames, gone)));
        }
        let (Some([l, t, w, h]), Some((moved, _))) = (self.now.at, self.now.quiet) else { return Poll::Pending };
        let put = |share: f64| [f64::from(l) + 0.5 + share * (f64::from(w) - 1.0), f64::from(t + h / 2.0)];
        let value = match which {
            Place::Named(name, nth) => p.screen().named(name, *nth).map(|f| if let Found::Control(c) = f { c.value.clone() } else { String::new() }),
            Place::At(_) => Ok(String::new()),
        };
        let share = match to {
            To::Share(s) => s,
            To::Figure(_) => (self.now.done[0] + self.now.done[1]) / 2.0,
        };
        // (Pressed there, then where it is next; each time seen some frames after.)
        if self.now.tries == 0 {
            held.hears(p, Input::Pointer(put(share)));
            (self.now.tries, self.now.quiet) = (1, Some((self.now.frames, gone)));
            return Poll::Pending;
        }
        if self.now.tries == 1 && held.buttons.is_empty() {
            if self.now.frames >= moved + FRAMES {
                held.hears(p, Input::Button(Button::Left, true));
                // (Pressed and still, it is a click to come, and egui moves no bar for it: a little way off and back, it is held. Its figure read before
                // would be the one it had.)
                let on = put(share);
                held.hears(p, Input::Pointer([on[0], on[1] + ASIDE]));
                held.hears(p, Input::Pointer(on));
                self.now.quiet = Some((self.now.frames, gone));
            }
            return Poll::Pending;
        }
        if self.now.frames < moved + 4 {
            return Poll::Pending;
        }
        let value = match value {
            Ok(v) => v,
            Err(e) => return Poll::Ready(Err(e)),
        };
        if let To::Figure(want) = to {
            let Some(is) = figure(&value) else { return Poll::Ready(Err(format!("no figure beside it (\"{value}\"): set it by its share, 40%"))) };
            let near = (is - want).abs() <= 1e-6 * want.abs().max(1.0);
            if !near && self.now.tries < TRIES && (self.now.done[1] - self.now.done[0]) * f64::from(w) > 0.5 {
                self.now.done[usize::from(is > want)] = share;
                held.hears(p, Input::Pointer(put((self.now.done[0] + self.now.done[1]) / 2.0)));
                (self.now.tries, self.now.quiet) = (self.now.tries + 1, Some((self.now.frames, gone)));
                return Poll::Pending;
            }
        }
        held.hears(p, Input::Button(Button::Left, false));
        self.said.push(value);
        self.left.insert(1, Act::Rest(FRAMES, 0.0));
        Poll::Ready(Ok(()))
    }

    fn till(&mut self, what: &For, most: f64, p: &mut impl Drives, (now, gone): (f64, f64)) -> Poll<Result<(), String>> {
        let (there, lacks) = match what {
            For::Seconds(_) => (true, String::new()),
            For::Words(w) => (p.screen().says(w), format!("no \"{w}\" on the screen")),
            For::Is(name, how) => {
                let is = p.states().into_iter().find(|s| s.0.eq_ignore_ascii_case(name)).map(|s| s.1);
                // ("open" is so of "open, to world 3100", not of "opening".)
                let so = is.as_ref().is_some_and(|is| is.strip_prefix(how.as_str()).is_some_and(|more| more.is_empty() || more.starts_with([',', ' '])));
                let names = || p.states().iter().map(|s| format!("\"{}\"", s.0)).collect::<Vec<_>>().join(", ");
                let lacks = is.as_ref().map_or_else(|| format!("no \"{name}\" here: {}", names()), |is| format!("{name} is {is}, not {how}"));
                if is.is_none() {
                    return Poll::Ready(Err(lacks));
                }
                (so, lacks)
            }
            For::Figure(name, than, to) => match told_at(p, name) {
                Ok(is) => {
                    let (so, word) = match than {
                        Than::Over => (is > *to, "over"),
                        Than::Under => (is < *to, "under"),
                        Than::About => ((is - to).abs() <= (0.01 * to.abs()).max(0.01), "at"),
                    };
                    self.now.lacked = format!("{name} {is}");
                    (so, format!("{name} is {is}, not {word} {to}"))
                }
                Err(e) => return Poll::Ready(Err(e)),
            },
            For::NoWords(w) => (!p.screen().says(w), format!("\"{w}\" is still on the screen")),
            For::Settled(_) => {
                // (Nobody watches those frames.)
                if let Ok(f) = p.world() {
                    f.hurry();
                }
                let waits = p.waits();
                match (&waits, self.now.quiet) {
                    (Some(w), _) => {
                        self.now.quiet = None;
                        self.now.lacked.clone_from(w);
                        for one in w.split("; ").filter_map(|w| w.split(':').next()) {
                            match self.now.waits.iter_mut().find(|k| k.0 == one) {
                                Some(k) => k.1 = gone,
                                None => self.now.waits.push((one.to_string(), gone)),
                            }
                        }
                    }
                    (None, None) => self.now.quiet = Some((self.now.frames, now)),
                    _ => {}
                }
                let still = self.now.quiet.is_some_and(|(k, from)| now - from >= STILL.0 && self.now.frames >= k + STILL.1);
                (still, format!("still waited for: {}", waits.unwrap_or_default()))
            }
        };
        // (All in, or not in time: gone on, unless it is to stop there; the pictures say it.)
        if let For::Settled(stops) = what {
            let looks = matches!(self.order, Order::Look(_));
            self.lacks = Some(!there && !looks);
            if (there || gone >= most) && !self.now.waits.is_empty() {
                self.now.waits.sort_by(|a, b| b.1.total_cmp(&a.1));
                let all: Vec<String> = self.now.waits.iter().map(|(what, s)| format!("{what} {s:.1}")).collect();
                self.waited.push(format!("waited {gone:.1} s, {} frames: {}", self.now.frames, all.join(", ")));
            }
            if there && looks {
                return Poll::Ready(Ok(()));
            }
            if !there && looks && gone >= most {
                self.notes.push(format!("not all in after {gone:.0} s: {}", p.waits().unwrap_or_default()));
                return Poll::Ready(Ok(()));
            }
            if !there && !stops && gone >= most {
                self.said.push(format!("{lacks}, after {gone:.1} s: gone on"));
                return Poll::Ready(Ok(()));
            }
        }
        match there {
            true => {
                let last = if self.now.lacked.is_empty() { String::new() } else { format!(", the last of it {}", self.now.lacked) };
                self.said.push(format!("after {gone:.1} s{last}"));
                Poll::Ready(Ok(()))
            }
            false if gone >= most => Poll::Ready(Err(format!("{lacks}, after {gone:.1} s"))),
            false => Poll::Pending,
        }
    }
}

/// A figure by its name: the first number of its line in what `here all` tells, or what a bar of that name on the screen is at.
fn told_at(p: &mut impl Drives, name: &str) -> Result<f64, String> {
    let told = p.here(true);
    let rows: Vec<(&str, &str)> = told.lines().filter_map(|l| l.split_once(": ")).collect();
    let bars = p.screen().told(true);
    let bar = bars.lines().find(|l| l.to_lowercase().contains(&format!("\"{}\"", name.to_lowercase())));
    let of = rows.iter().find(|r| r.0.trim().eq_ignore_ascii_case(name)).map(|r| r.1).or(bar.and_then(|l| l.rsplit('"').next()));
    let Some(of) = of else {
        let names: Vec<&str> = rows.iter().filter(|r| figure(r.1).is_some()).map(|r| r.0.trim()).collect();
        return Err(format!("no figure \"{name}\" here: {}", names.join(", ")));
    };
    figure(of).ok_or_else(|| format!("{name} is \"{}\", no figure", of.trim()))
}

fn middle([l, t, w, h]: [f32; 4]) -> [f64; 2] {
    [f64::from(l + w / 2.0), f64::from(t + h / 2.0)]
}
