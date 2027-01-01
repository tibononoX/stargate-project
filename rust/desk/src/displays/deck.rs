//! SHIP: what a ship's player sets of it, the second page of its display (rust/docs/systems/the-ships-own-screen.md; docs/rust-plan/16-flying-better/08-engineering.md; the owner, 2026-12-28: "a
//! dedicated screen to control individual groups of light in the jumper AND the tel'tak"): its power, its engine and its headlight always there; its lights and its doors in two lists that open
//! under their row ("Nest those into dropdowns like "Lights" "Doors" and keep critical not nested"); beside them its inside seen from above. Here what it holds, what its keys do and how it
//! moves; what it asks is done by the ship (`switched.rs`). Which groups and doors: the ship's own plan (`sim::craft::Plan`). Nothing here asks the computer for memory once made.
mod aired;
pub mod glass;
mod held;
pub mod map;
pub mod parts;
pub mod plated;
pub mod rows;

use sim::aboard::groups::{Held, Lit, Set};
use sim::airs::{HOLES, ROOMS};
use sim::craft::plan::{Mark, Plan};

use super::called::{eased, gone};
use crate::hud_signs::Sign;

/// A row: its power, its engine, its headlight; its lights, the night's dimming of them, each group; its doors, each (its hatch 0, the one between its rooms 1).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Row {
    Power,
    Engine,
    Head,
    Lights,
    Dims,
    Group(usize),
    Doors,
    Door(usize),
}
const MOST: usize = 14;
/// All there may be, in their order: each by its place here, whatever is shown.
#[rustfmt::skip]
pub const ROWS: [Row; MOST] = [
    Row::Power, Row::Engine, Row::Head, Row::Lights, Row::Dims, Row::Group(0), Row::Group(1), Row::Group(2), Row::Group(3), Row::Group(4), Row::Group(5), Row::Doors, Row::Door(1), Row::Door(0),
];
const HEAD: usize = 2;
const LIGHTS: usize = 3;
const DOORS: usize = 11;
/// So many rows are seen at once.
pub const SHOWN: usize = 9;
/// It opens in so long, s; what is asked twice waits so long.
const OPENS: f64 = 0.6;
const WAITS: f64 = 4.0;

/// A door as it is: how far open, where it goes to; whether it waits to be asked again; which rooms it would leave without air, opened.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Door {
    pub at: f64,
    pub to: bool,
    pub waits: bool,
    pub empties: [bool; ROOMS],
}
/// The ship as it is this frame: what is set; how far up each group is seen to be, the night's dimming with it; its power, its engine, its headlight; off the ground; its hatch, its door.
#[derive(Clone, Copy, Debug)]
pub struct Now {
    pub plan: &'static Plan,
    pub set: Set,
    pub levels: Lit,
    pub power: bool,
    pub engine: bool,
    pub head: bool,
    pub aloft: bool,
    pub doors: [Door; 2],
    /// Why its hatch does not open, or its landing gear stays where it is, if it was asked to and does not.
    pub warns: Option<&'static str>,
    /// Its landing gear, where it goes in: how far out it is and where it goes.
    pub gear: Option<[f64; 2]>,
    /// Where one sits in it: to port, along it.
    pub you: [f64; 2],
    /// Its rooms' air.
    pub airs: sim::airs::Held,
}
/// What is asked of it.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Ask {
    Power(Held),
    Engine,
    Head,
    Dims(bool),
    /// All of its lights, or one group, so many tenths up or down; one to so much; one put out, or lit again as it was.
    All(i8),
    By(usize, i8),
    To(usize, f64),
    Turned(usize),
    Door(usize),
}
/// What of it the cursor is on: a row; so many tenths of a row's; a lamp or a door of the map.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Spot {
    Row(usize),
    Tenth(usize, f64),
    Map(usize),
}
/// Where a row is, by its place in the list, and how much of it is there.
#[derive(Clone, Copy, Debug, Default)]
struct Laid {
    y: f64,
    v: f64,
}
/// How a row's value is said.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Tone {
    Plain,
    On,
    Asked,
}

pub struct Deck {
    pub open: bool,
    /// As the HUD in use has it: its colours and its sizes, how large its map is; whether that one's picture is drawn, and the parts of the ship it is drawn of.
    pub style: &'static rows::Style,
    pub full: [f64; 2],
    pub drawn: bool,
    pub opened: Vec<draw::cutaway::Drawn>,
    /// How long it has run, s: what is in hand beats by it.
    since: f64,
    v: f64,
    hand: usize,
    lists: [bool; 2],
    turns: [f64; 2],
    laid: [Laid; MOST],
    lit: f64,
    top: usize,
    top_at: f64,
    /// Asked once of what is asked twice: which row, for how long yet, s.
    asked: Option<(usize, f64)>,
    pub now: Option<Now>,
    /// Its headlight as the map has it; how much its whole hull is in hand.
    head: f64,
    whole: f64,
    /// How hard the air goes through each of its openings, as the map has it: -1 to 1, out of the room it is in more than 0.
    rush: [f64; HOLES],
    asks: ([Option<Ask>; 8], usize),
}
impl Default for Deck {
    fn default() -> Deck {
        let mut d = Deck {
            open: false,
            style: &rows::GLASS,
            full: glass::full(),
            drawn: false,
            opened: Vec::with_capacity(draw::cutaway::PARTS_MOST),
            since: 0.0,
            v: 0.0,
            hand: LIGHTS,
            lists: [true, false],
            turns: [1.0, 0.0],
            laid: [Laid::default(); MOST],
            lit: LIGHTS as f64,
            top: 0,
            top_at: 0.0,
            asked: None,
            now: None,
            head: 0.0,
            whole: 0.0,
            rush: [0.0; HOLES],
            asks: ([None; 8], 0),
        };
        d.settled();
        d
    }
}
fn list_of(row: usize) -> Option<usize> {
    match ROWS[row] {
        Row::Dims | Row::Group(_) => Some(LIGHTS),
        Row::Door(_) => Some(DOORS),
        _ => None,
    }
}
fn nest(row: usize) -> usize {
    usize::from(row == DOORS)
}
impl Deck {
    /// Opened, as it was left.
    pub fn opens(&mut self) {
        (self.open, self.asked) = (true, None);
    }
    pub fn shut(&mut self) {
        (self.open, self.asked) = (false, None);
    }
    /// How far it is open; how much of its list, of its map.
    pub fn out(&self) -> f64 {
        self.v
    }
    /// Whether a row is one of this ship's; whether it is shown.
    fn is_there(&self, row: usize) -> bool {
        !matches!(ROWS[row], Row::Group(k) if self.now.is_none_or(|n| k >= n.plan.groups.len()))
    }
    fn is_shown(&self, row: usize) -> bool {
        self.is_there(row) && list_of(row).is_none_or(|l| self.lists[nest(l)])
    }
    fn shown(&self) -> impl Iterator<Item = usize> + '_ {
        (0..MOST).filter(|r| self.is_shown(*r))
    }
    pub fn many(&self) -> usize {
        self.shown().count()
    }
    /// The place of a row among those shown; folded, its list's.
    fn nth(&self, row: usize) -> usize {
        let row = if self.is_shown(row) { row } else { list_of(row).unwrap_or(row) };
        self.shown().position(|r| r == row).unwrap_or(0)
    }
    /// All of it where it goes to.
    fn settled(&mut self) {
        for row in 0..MOST {
            self.laid[row] = Laid { y: self.nth(row) as f64, v: if self.is_shown(row) { 1.0 } else { 0.0 } };
        }
        (self.lit, self.top_at) = (self.nth(self.hand) as f64, self.top as f64);
    }
    /// The row in hand; whether it is that one.
    pub fn row(&self) -> Row {
        ROWS[self.hand]
    }
    pub fn holds(&self, row: Row) -> bool {
        self.row() == row
    }
    /// Another in hand, its list opened if it is in one.
    pub fn hand(&mut self, row: usize) {
        if !self.is_there(row) {
            return;
        }
        if let Some(l) = list_of(row) {
            self.lists[nest(l)] = true;
        }
        if self.hand != row {
            (self.hand, self.asked) = (row, None);
        }
        self.in_sight();
    }
    fn in_sight(&mut self) {
        let (at, last) = (self.nth(self.hand), self.many().saturating_sub(SHOWN));
        if at < self.top + 1 {
            self.top = at.saturating_sub(1);
        }
        if at + 2 > self.top + SHOWN {
            self.top = at + 2 - SHOWN;
        }
        self.top = self.top.min(last);
    }
    /// The next row, or the one before.
    pub fn on(&mut self, by: isize) {
        let to = self.nth(self.hand).saturating_add_signed(by).min(self.many().saturating_sub(1));
        let row = self.shown().nth(to);
        if let Some(row) = row {
            self.hand(row);
        }
    }
    /// The list moved under the cursor.
    pub fn scrolled(&mut self, by: isize) {
        self.top = self.top.saturating_add_signed(by).min(self.many().saturating_sub(SHOWN));
    }
    fn ask(&mut self, a: Ask) {
        if let Some(to) = self.asks.0.get_mut(self.asks.1) {
            (*to, self.asks.1) = (Some(a), self.asks.1 + 1);
        }
    }
    /// What was asked since this was last looked at.
    pub fn asks(&mut self) -> [Option<Ask>; 8] {
        core::mem::take(&mut self.asks).0
    }
    /// Asked of what is asked twice off the ground: whether it is the second time.
    fn sure(&mut self) -> bool {
        if self.now.is_none_or(|n| !n.aloft) || self.asked.is_some_and(|a| a.0 == self.hand) {
            self.asked = None;
            return true;
        }
        self.asked = Some((self.hand, WAITS));
        false
    }
    fn power(&mut self, to: Held) {
        if to != Held::Off || self.sure() {
            self.ask(Ask::Power(to));
        }
    }
    /// The way to the left or to the right: less or more of what is in hand. (Held down, `again`: its lights alone go on, or what is asked twice would be by one press.)
    pub fn aside(&mut self, by: f64, again: bool) {
        let Some(n) = self.now.filter(|_| !again || Deck::has_level(self.hand)) else { return };
        let (up, step) = (by > 0.0, if by > 0.0 { 1 } else { -1 });
        match self.row() {
            Row::Power => {
                let to = n.set.power.number().saturating_add_signed(isize::from(step)).min(Held::ALL.len() - 1);
                if to != n.set.power.number() {
                    self.power(Held::ALL[to]);
                }
            }
            Row::Engine if up != n.engine => self.does(),
            Row::Head if up != n.head => self.does(),
            Row::Engine | Row::Head => {}
            Row::Lights => self.ask(Ask::All(step)),
            Row::Dims => self.ask(Ask::Dims(up)),
            Row::Group(k) => self.ask(Ask::By(k, step)),
            Row::Doors => self.folds(DOORS, up),
            Row::Door(k) if up != n.doors[k].to => self.does(),
            Row::Door(_) => {}
        }
    }
    fn folds(&mut self, list: usize, open: bool) {
        self.lists[nest(list)] = open;
        if !open && list_of(self.hand) == Some(list) {
            self.hand = list;
        }
        self.in_sight();
    }
    /// What is in hand done: its list opened or closed; turned; put out, or lit as it was.
    pub fn does(&mut self) {
        let Some(n) = self.now else { return };
        match self.row() {
            Row::Lights => self.folds(LIGHTS, !self.lists[0]),
            Row::Doors => self.folds(DOORS, !self.lists[1]),
            Row::Power => self.power(Held::ALL[(n.set.power.number() + 1) % Held::ALL.len()]),
            Row::Engine if n.engine && !self.sure() => {}
            Row::Engine => self.ask(Ask::Engine),
            Row::Head => self.ask(Ask::Head),
            Row::Dims => self.ask(Ask::Dims(!n.set.dims)),
            Row::Group(k) => self.ask(Ask::Turned(k)),
            // (The ship itself asks twice for its hatch.)
            Row::Door(k) => self.ask(Ask::Door(k)),
        }
    }
    /// Back: out of a list to its row; whether it was in one.
    pub fn back(&mut self) -> bool {
        let list = list_of(self.hand);
        if let Some(l) = list {
            self.folds(l, false);
        }
        list.is_some()
    }
    /// The cursor on a part of it; clicked there.
    pub fn pointed(&mut self, s: Spot) {
        let (Spot::Row(row) | Spot::Tenth(row, _)) = s else { return };
        if row != self.hand && self.is_shown(row) {
            (self.hand, self.asked) = (row, None);
        }
    }
    pub fn clicked(&mut self, s: Spot) {
        match s {
            Spot::Row(row) => {
                self.hand(row);
                self.does();
            }
            Spot::Tenth(row, to) => {
                self.hand(row);
                match ROWS[row] {
                    Row::Group(k) => self.ask(Ask::To(k, to)),
                    _ => (0..self.now.map_or(0, |n| n.plan.groups.len())).for_each(|k| self.ask(Ask::To(k, to))),
                }
            }
            Spot::Map(row) => self.hand(row),
        }
    }
    /// A frame so long later.
    pub fn step(&mut self, dt: f64) {
        self.since += dt;
        self.v = gone(self.v, if self.open { 1.0 } else { 0.0 }, dt, OPENS);
        self.asked = self.asked.map(|(row, t)| (row, t - dt)).filter(|a| a.1 > 0.0);
        if !self.is_there(self.hand) {
            self.hand = LIGHTS;
        }
        for row in 0..MOST {
            let (to, shown) = (self.nth(row) as f64, self.is_shown(row));
            let l = &mut self.laid[row];
            *l = Laid { y: eased(l.y, to, dt, 0.06), v: eased(l.v, if shown { 1.0 } else { 0.0 }, dt, if shown { 0.07 } else { 0.03 }) };
        }
        for (t, open) in self.turns.iter_mut().zip(self.lists) {
            *t = eased(*t, if open { 1.0 } else { 0.0 }, dt, 0.05);
        }
        self.lit = eased(self.lit, self.nth(self.hand) as f64, dt, 0.045);
        self.top_at = eased(self.top_at, self.top as f64, dt, 0.06);
        self.head = gone(self.head, if self.now.is_some_and(|n| n.head) { 1.0 } else { 0.0 }, dt, 0.25);
        self.whole = eased(self.whole, if matches!(self.row(), Row::Power | Row::Engine) { 1.0 } else { 0.0 }, dt, 0.09);
        self.rushes(dt);
        if self.v == 0.0 {
            self.settled();
        }
    }

    /// How far a row is under the first shown, in rows; how much of it is there, less toward an end of the list where there is more.
    pub fn at(&self, row: usize) -> (f64, f64) {
        let (l, many) = (self.laid[row], self.many() as f64);
        let y = l.y - self.top_at;
        let more = ((SHOWN as f64 - 0.45 - y) / if self.top_at < many - SHOWN as f64 - 0.02 { 1.35 } else { 0.2 }).clamp(0.0, 1.0);
        let less = ((y + 0.45) / if self.top_at > 0.02 { 1.25 } else { 0.2 }).clamp(0.0, 1.0);
        (y, l.v * more.min(less))
    }
    /// Where the hand's band is, in rows; how much of a row is in hand.
    pub fn band(&self) -> f64 {
        self.lit - self.top_at
    }
    pub fn by(&self, row: usize) -> f64 {
        if self.is_shown(row) { (1.0 - (self.laid[row].y - self.lit).abs()).clamp(0.0, 1.0) } else { 0.0 }
    }
    pub fn is_nested(row: usize) -> bool {
        list_of(row).is_some()
    }
    /// How far a row's list is open; none: it has none.
    pub fn turned(row: usize) -> Option<usize> {
        matches!(ROWS[row], Row::Lights | Row::Doors).then(|| nest(row))
    }
    pub fn turn(&self, list: usize) -> f64 {
        self.turns[list]
    }
    /// The row shown so many rows down.
    pub fn row_at(&self, y: f64) -> Option<usize> {
        let i = (y + self.top_at).round();
        (i >= 0.0 && y > -0.5 && y < SHOWN as f64 - 0.5).then(|| self.shown().nth(i as usize)).flatten()
    }
    /// What a row is called; its sign.
    pub fn name(&self, row: usize) -> &'static str {
        let plan = self.now.map(|n| n.plan);
        match ROWS[row] {
            Row::Power => "Power",
            Row::Engine => "Engine",
            Row::Head => "Headlight",
            Row::Lights => "Lights",
            Row::Dims => "Night dimming",
            Row::Doors => "Doors",
            Row::Group(k) => plan.and_then(|p| p.groups.get(k)).map_or("", |g| g.name),
            Row::Door(k) => plan.map_or("", |p| p.doors[k].name),
        }
    }
    pub fn sign(&self, row: usize) -> Sign {
        let plan = self.now.map(|n| n.plan);
        let of = |m: Mark| match m {
            Mark::Overhead => Sign::Overhead,
            Mark::Side => Sign::Sides,
            Mark::Desk => Sign::Desk,
            Mark::Pod => Sign::Pod,
            Mark::Door => Sign::Door,
            Mark::Ramp => Sign::Ramp,
            Mark::Hatch => Sign::Hatch,
        };
        match ROWS[row] {
            Row::Power => Sign::Power,
            Row::Engine => Sign::Engine,
            Row::Head => Sign::Headlight,
            Row::Lights => Sign::Lights,
            Row::Dims => Sign::Night,
            Row::Doors => Sign::Door,
            Row::Group(k) => plan.and_then(|p| p.groups.get(k)).map_or(Sign::Overhead, |g| of(g.mark)),
            Row::Door(k) => plan.map_or(Sign::Door, |p| of(p.doors[k].mark)),
        }
    }
    /// What is told of the row in hand.
    pub fn says(&self) -> &'static str {
        let Some(n) = self.now else { return "" };
        match self.row() {
            Row::Power => match n.set.power {
                Held::Auto => "Auto: up with someone in a seat, down once all have left.",
                Held::On => "Up, whoever is aboard.",
                Held::Off => "All of it down, till its displays are called.",
            },
            Row::Engine => "Off, the ship drifts, or falls.",
            Row::Head => n.plan.head_says,
            Row::Lights => "All of them at once.",
            Row::Dims => "Off the ground by night, the cockpit goes dark.",
            Row::Doors => "The ways in, and between the rooms.",
            Row::Group(k) => n.plan.groups.get(k).map_or("", |g| g.says),
            Row::Door(0) => n.warns.unwrap_or(n.plan.doors[0].says),
            Row::Door(k) => n.plan.doors[k].says,
        }
    }
    /// What a row is now, in a word; none: told by its notches.
    pub fn value(&self, row: usize) -> Option<(&'static str, Tone)> {
        let n = self.now?;
        let asked = self.asked.is_some_and(|a| a.0 == row);
        let turned = |on: bool| if on { ("On", Tone::On) } else { ("Off", Tone::Plain) };
        Some(match ROWS[row] {
            Row::Power | Row::Engine if asked => ("Again, to turn off", Tone::Asked),
            Row::Power => match n.set.power {
                Held::Auto => ("Auto", Tone::Plain),
                Held::On => ("On", Tone::On),
                Held::Off => ("Off", Tone::Asked),
            },
            Row::Engine => turned(n.engine),
            Row::Head => (turned(n.head).0, Tone::Plain),
            Row::Dims => (turned(n.set.dims).0, Tone::Plain),
            Row::Doors => match n.doors.iter().filter(|d| d.to).count() {
                0 => ("Shut", Tone::Plain),
                1 => ("1 open", Tone::On),
                _ => ("2 open", Tone::On),
            },
            Row::Door(k) => match n.doors[k] {
                Door { waits: true, .. } => ("Again to open", Tone::Asked),
                Door { at, to: true, .. } if at < 0.99 => ("Opening", Tone::On),
                Door { to: true, .. } => ("Open", Tone::On),
                Door { at, .. } if at > 0.01 => ("Shutting", Tone::Plain),
                _ => ("Shut", Tone::Plain),
            },
            Row::Lights | Row::Group(_) => return None,
        })
    }
    /// What a row of lights is set to and what it gives now; none: its groups are not all alike.
    pub fn level(&self, row: usize) -> Option<(f64, f64)> {
        let n = self.now?;
        match ROWS[row] {
            Row::Group(k) => Some((n.set.levels[k], n.levels[k])),
            _ => {
                let of = &n.set.levels[..n.plan.groups.len()];
                of.iter().all(|l| (l - of[0]).abs() < 0.01).then(|| (of[0], n.levels[..of.len()].iter().copied().fold(0.0, f64::max)))
            }
        }
    }
    pub fn has_level(row: usize) -> bool {
        matches!(ROWS[row], Row::Lights | Row::Group(_))
    }
    /// What the ways aside do to what is in hand, and Enter, as the hints say it.
    pub fn hints(&self) -> (&'static str, &'static str) {
        let lit = |k: usize| self.now.is_some_and(|n| n.set.levels[k] > 0.0);
        let opens = |k: usize| self.now.is_some_and(|n| !n.doors[k].to);
        let list = |open: bool| if open { "Close the list" } else { "Open the list" };
        match self.row() {
            Row::Lights => ("Dimmer, brighter", list(self.lists[0])),
            Row::Doors => ("Open, close", list(self.lists[1])),
            Row::Group(k) => ("Dimmer, brighter", if lit(k) { "Out" } else { "Lit, as it was" }),
            Row::Door(k) => ("Open, shut", if opens(k) { "Open it" } else { "Shut it" }),
            _ => ("Change it", "Change it"),
        }
    }
    /// How strong what is in hand is lit on the map, beating slowly.
    pub fn beats(&self) -> f64 {
        0.8 + 0.2 * (3.4 * self.since).sin()
    }
    /// How much of the map's hull is in hand, how far its headlight is up.
    pub fn whole(&self) -> f64 {
        self.whole
    }
    pub fn head(&self) -> f64 {
        self.head
    }
}
/// As a test has a ship: on the ground, its engine off, all as it is made.
#[cfg(test)]
pub(super) fn now_of(craft: sim::craft::Craft) -> Now {
    Now {
        plan: &craft.spec().plan,
        set: Set::FIRST,
        levels: [1.0; sim::aboard::groups::GROUPS],
        power: true,
        engine: false,
        head: false,
        aloft: false,
        doors: [Door::default(), Door { at: 1.0, to: true, ..Door::default() }],
        warns: None,
        gear: None,
        you: [-0.6, 1.9],
        airs: Default::default(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use sim::craft::Craft;

    fn of(craft: Craft) -> Deck {
        let mut d = Deck { now: Some(now_of(craft)), ..Deck::default() };
        d.opens();
        (0..90).for_each(|_| d.step(1.0 / 60.0));
        d
    }
    fn asked(d: &mut Deck) -> Vec<Ask> {
        d.asks().into_iter().flatten().collect()
    }
    fn names(d: &Deck) -> Vec<&'static str> {
        d.shown().map(|r| d.name(r)).collect()
    }
    /// What is often used is always there; its lights and its doors open under their rows and close; back goes out of a list, then out of it.
    #[test]
    fn its_lists_open_under_their_rows() {
        let mut d = of(Craft::Jumper);
        assert_eq!(names(&d), ["Power", "Engine", "Headlight", "Lights", "Night dimming", "Cockpit", "Aft cabin", "Side lamps", "Dashboard", "Doors"]);
        d.on(2);
        assert_eq!((d.row(), d.hints().1), (Row::Group(0), "Out"));
        assert!(d.back());
        assert!(d.holds(Row::Lights) && d.open && d.many() == 5);
        d.on(1);
        d.does();
        assert_eq!(names(&d), ["Power", "Engine", "Headlight", "Lights", "Doors", "Cabin door", "Ramp"]);
        d.on(9);
        assert!(d.holds(Row::Door(0)));
        assert!(d.back() && !d.back(), "out of a list, then of the page");
        assert_eq!(names(&of(Craft::Teltak)).len(), 12, "six groups");
        assert!(d.asks().iter().all(Option::is_none), "nothing done by it");
    }
    /// Left and right are by tenths, Enter puts a group out; the row of all of them sets them all; a tenth clicked is that.
    #[test]
    fn its_lights_are_set() {
        let mut d = of(Craft::Teltak);
        d.aside(-1.0, false);
        d.on(3);
        assert!(d.holds(Row::Group(1)));
        d.aside(1.0, true);
        d.does();
        d.clicked(Spot::Tenth(5, 0.4));
        d.hand(4);
        d.does();
        assert_eq!(asked(&mut d), [Ask::All(-1), Ask::By(1, 1), Ask::Turned(1), Ask::To(0, 0.4), Ask::Dims(false)]);
        // (Alike, as one; not alike, no figure of them all.)
        assert_eq!(d.level(LIGHTS), Some((1.0, 1.0)));
        if let Some(n) = &mut d.now {
            n.set.levels[2] = 0.3;
        }
        assert_eq!((d.level(LIGHTS), d.level(7)), (None, Some((0.3, 1.0))));
    }
    /// On the ground its engine goes off at once; off it, that and its power are asked for twice, the second soon enough, with nothing else in hand between.
    #[test]
    fn what_would_drop_it_is_asked_for_twice() {
        let mut d = of(Craft::Jumper);
        let set = |d: &mut Deck, aloft: bool| {
            if let Some(n) = &mut d.now {
                (n.engine, n.aloft) = (true, aloft);
            }
        };
        set(&mut d, false);
        d.hand(1);
        d.does();
        assert_eq!(asked(&mut d), [Ask::Engine]);
        set(&mut d, true);
        d.does();
        assert_eq!((asked(&mut d), d.value(1)), (vec![], Some(("Again, to turn off", Tone::Asked))));
        d.step(WAITS + 0.1);
        d.does();
        assert!(asked(&mut d).is_empty(), "too late");
        d.does();
        assert_eq!(asked(&mut d), [Ask::Engine]);
        d.does();
        d.on(-1);
        d.on(1);
        d.does();
        assert!(asked(&mut d).is_empty(), "another in hand between");
        // (Its power: from as it holds itself up to on, at once; to off, twice.)
        d.hand(0);
        d.aside(-1.0, false);
        d.aside(1.0, false);
        assert_eq!(asked(&mut d), [Ask::Power(Held::On)]);
        if let Some(n) = &mut d.now {
            n.set.power = Held::On;
        }
        d.does();
        d.aside(1.0, true);
        assert!(asked(&mut d).is_empty(), "one press, held down, is not two");
        d.aside(1.0, false);
        assert_eq!(asked(&mut d), [Ask::Power(Held::Off)]);
    }
    /// The row in hand is always seen, one more after it until the last; one folded goes to its list's row.
    #[test]
    fn the_row_in_hand_is_seen() {
        let mut d = of(Craft::Teltak);
        d.hand(13);
        for by in [-1, 1] {
            for _ in 0..15 {
                d.on(by);
                (0..60).for_each(|_| d.step(1.0 / 60.0));
                let (y, there) = d.at(d.hand);
                assert!((-1e-6..SHOWN as f64 - 0.99).contains(&y) && there > 0.6, "{:?} {y} {there}", d.row());
                assert_eq!(d.row_at(y), Some(d.hand));
            }
        }
        assert!(d.back());
        assert!(d.holds(Row::Doors) && d.at(13).1 > 0.9);
        (0..60).for_each(|_| d.step(1.0 / 60.0));
        assert!(d.at(13).1 < 0.01);
    }
}
