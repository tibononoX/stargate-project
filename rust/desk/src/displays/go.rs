//! WHERE TO GO: the display off the pillar (rust/docs/systems/the-jumpers-hud-displays.md; docs/rust-plan/16-flying-better/06-the-displays.md, step 4; the mockup's `going`
//! and `sight`): one list, every body of the system under what it goes round, and under the world the jumper is by, while it is close, its Stargate, one's own marks and the
//! nearest of its places (the owner, 2026-12-26); the row in hand large, its fact and its time there;
//! beside it the place itself in small, a line from it to where it is on the glass; bare icons over it: the list, its filter (`sift.rs`), the ship's options. It is made as it is called and holds still:
//! nothing moves under the cursor. Eight rows are shown, gone softly where there is more. Nothing here asks the computer for memory once its lists have their room.
pub mod about;
mod laid;
mod marks;
pub mod options;
pub mod plated;
pub mod sift;
mod tree;

use core::fmt::Write;

use rules::bodies::SystemBodies;
use world::other_world::Which;
use world::tiles::sights::Kind as Sight;

use super::called::{eased, gone};
use super::hand::{Kind, P2};
use super::heights::Round;
use super::sheet::go_spine;
use super::small::{Ball, V3};
use crate::arriving::Aim;
use crate::hud_painter::Words;
use crate::hud_places::{Here, Places};
use about::Known;
pub use laid::{behind, details, go, on_the_land};
pub use marks::{Mark, Marks, Spotted};

/// Where its first row is and how far each is under the last; so many shown; how wide it is.
const TOP: f64 = 216.0;
const PITCH: f64 = 32.0;
const SHOWN: usize = 8;
const WIDE: f64 = 250.0;
/// How far in a row is under the one it belongs to.
const IN: f64 = 12.0;
/// What is on a world is listed no higher over it than so many of its radii.
const CLOSE: f64 = 1.0;
/// So many of the land's places and of one's own marks at the most.
const LANDS: usize = 24;
pub const MARKS: usize = 32;
/// A row picked, the list goes by itself so long after, s.
const SHUT: f64 = 0.45;
/// The key held on a mark of one's own: let go within the first, s, it picks it; held for the second, it takes it off.
const TAPPED: f64 = 0.2;
const TAKES: f64 = 0.7;
/// What is picked is come to within so far of it, m: of a mark; of a place of the land, whose middle is a summit's or a mouth's.
const COME: P2 = [60.0, 300.0];
/// A place in small: how far it is from its middle to its edge, m, at the least and at the most; what is seen of a mark's.
const PLACE: P2 = [1_200.0, 14_000.0];
const MARKED: f64 = 1_400.0;

/// Its pages, by their icon and their name: where one may go, one list of it all (the owner, 2027-01-01: "one single navigation tab"); which types of it are listed (`sift.rs`); the
/// jumper's options (`options.rs`).
pub const PAGES: [(Kind, &str); 3] = [(Kind::All, "Navigation"), (Kind::Filter, "Filter"), (Kind::Gear, "Options")];
const NAVIGATION: usize = 0;
pub const FILTER: usize = 1;
const OPTIONS: usize = 2;

/// What a row is of: the gate; one of one's own marks, by its number; a place of the land, by its place among its world's; a body of the sky's; one of the jumper's options; a type on the filter's page.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Of {
    Gate,
    Mark(u64),
    Place(usize),
    Body(u32),
    /// Where one goes that is no row of the list: a ship, a place set on the star map.
    Spot,
    Option(usize),
    Type(usize),
}
impl Of {
    /// Whether it is a choice of a page, nowhere to go to.
    fn nowhere(self) -> bool {
        matches!(self, Of::Option(_) | Of::Type(_))
    }
}
/// A row of the list.
#[derive(Clone, Copy)]
pub struct Row {
    of: Of,
    /// How many it is under.
    deep: usize,
    kind: Kind,
    name: Words,
    fact: Words,
    /// Where it is from the planet's middle (a body's: where it was as the list was made), its radius, m.
    at: V3,
    radius: f64,
    /// How far from its middle to its edge it is seen in small, m. A type's: how many of it there are.
    wide: f64,
}
/// The gate as its DHD has it now: how many of its chevrons are locked, whether it is open and for how long yet, s; how far its ring is turned, radians.
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Dial {
    pub lit: usize,
    pub open: bool,
    pub left: Option<f64>,
    pub ring: f64,
}
/// What the list is read from this frame: what is seen through the glass, the land's places.
pub struct Near<'a> {
    pub here: &'a Here<'a>,
    pub places: &'a Places,
    pub which: Which,
}

pub struct State {
    of: Option<Which>,
    known: Vec<Known>,
    /// Its bodies in the list's order, how many each is under.
    order: Vec<(u32, usize)>,
    /// Whether the jumper is close to the world it is by; whether it is in space.
    close: bool,
    aloft: bool,
    /// Whether what is in hand is told on its screen, and how far that is out.
    details: bool,
    detailed: f64,
    /// The same, less as the jumper's display, which lies there, is out: what is not told there is told in the list.
    pub screen: f64,
    rows: Vec<Row>,
    /// The list is to be made again: it was called, another page is on it, a mark was set.
    anew: bool,
    /// How many times its land's places had changed when the list was last made.
    lands: u32,
    page: usize,
    /// The types that are not listed (`sift::ticked`); whether that was changed here, till its HUD has taken it.
    pub off: u32,
    pub sifted: bool,
    /// The row in hand, how far the hand's band has come to it; the first shown, how far the list has come to it.
    sel: usize,
    lit: f64,
    top: usize,
    top_at: f64,
    pub picked: Option<Of>,
    /// Where that is, where no row of the list is it.
    spot: Option<Spotted>,
    /// How long ago it was picked, and whether the list is to go for it, s.
    since: f64,
    shut: bool,
    /// Whether the jumper has been far from what is picked; where what it came to is, let go `since` s ago.
    away: bool,
    pub came: Option<V3>,
    pub marks: Vec<Mark>,
    /// How long ago the last was made, s.
    marked: f64,
    /// The key held on the mark in hand, to take it off: so long already, s.
    taking: Option<f64>,
    /// What was asked of them, to be done by who keeps them; how they were as they were told last (`marks_are`).
    pub asks: Vec<Marks>,
    told: Option<[u32; 2]>,
    /// The icon the cursor is on.
    pub tip: Option<usize>,
    /// Which body the jumper is by.
    me: u32,
    dial: Dial,
    ages: [f64; 9],
    open: f64,
    /// Which place is seen in small, and how formed it is.
    seen: Option<Round>,
    formed: f64,
    /// The jumper's options as they are; one turned here, what it is to be, till its HUD has taken it.
    pub set: options::Set,
    /// The HUD has screens to part (`tablet.rs`): that option is there, the first.
    parts: bool,
    pub turned: Option<(usize, u8)>,
    /// The ship's own screen was asked for (`deck.rs`).
    pub opens: bool,
}
impl Default for State {
    fn default() -> State {
        State {
            of: None,
            known: Vec::new(),
            order: Vec::new(),
            close: true,
            aloft: false,
            details: true,
            detailed: 1.0,
            screen: 1.0,
            rows: Vec::new(),
            anew: true,
            lands: 0,
            page: NAVIGATION,
            off: 0,
            sifted: false,
            sel: 0,
            lit: 0.0,
            top: 0,
            top_at: 0.0,
            picked: None,
            spot: None,
            since: 9.0,
            shut: false,
            away: false,
            came: None,
            marks: Vec::with_capacity(MARKS),
            marked: 9.0,
            taking: None,
            asks: Vec::new(),
            told: None,
            tip: None,
            me: u32::MAX,
            dial: Dial::default(),
            ages: [-1.0; 9],
            open: 0.0,
            seen: None,
            formed: 0.0,
            set: [0; options::MANY],
            parts: false,
            turned: None,
            opens: false,
        }
    }
}
/// What of it a place of the sheet is on: a row, a page's icon over the list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Spot {
    Row(usize),
    Page(usize),
}

/// The gate's chevrons, from its top one round to its right: each lights as so many are locked, the top one the last (its machine's order).
const NTH: [usize; 9] = [7, 1, 2, 3, 0, 0, 4, 5, 6];

fn far_side(y: f64) -> f64 {
    go_spine(y) + WIDE
}
fn length(a: V3) -> f64 {
    (a[0] * a[0] + a[1] * a[1] + a[2] * a[2]).sqrt()
}

impl State {
    /// Called: the list made again from where the jumper is, on what is picked.
    pub fn called(&mut self) {
        // (Its filter is gone to from the list, which one calls it for.)
        if self.filters() {
            self.turned_to(NAVIGATION);
        }
        (self.anew, self.shut, self.taking) = (true, false, None);
        if let Some(i) = self.picked.and_then(|p| self.rows.iter().position(|r| r.of == p)) {
            self.sel = i;
        }
    }
    /// The next row, or the one before.
    pub fn on(&mut self, by: isize) {
        self.taking = None;
        self.sel = self.sel.saturating_add_signed(by).min(self.rows.len().saturating_sub(1));
        self.in_sight();
    }
    /// A row pointed at, or an icon.
    pub fn hand(&mut self, s: Spot) {
        if let Spot::Row(i) = s {
            self.sel = i.min(self.rows.len().saturating_sub(1));
        }
        self.taking = None;
    }
    /// The list moved under the cursor.
    pub fn scrolled(&mut self, by: isize) {
        let was = self.top;
        self.top = self.top.saturating_add_signed(by).min(self.rows.len().saturating_sub(SHOWN));
        self.sel = (self.sel + self.top - was.min(self.sel + self.top)).min(self.rows.len().saturating_sub(1));
    }
    fn in_sight(&mut self) {
        let last = self.rows.len().saturating_sub(SHOWN);
        if self.sel < self.top + 1 {
            self.top = self.sel.saturating_sub(1);
        }
        if self.sel + 2 > self.top + SHOWN {
            self.top = self.sel + 2 - SHOWN;
        }
        self.top = self.top.min(last);
    }
    /// Another page: the next, or the one before.
    pub fn aside(&mut self, by: isize) {
        self.turned_to(self.page.saturating_add_signed(by).min(PAGES.len() - 1));
    }
    pub fn turned_to(&mut self, k: usize) {
        if k != self.page {
            (self.page, self.anew, self.taking) = (k, true, None);
        }
    }
    /// The types left out of it, as the player had them.
    pub fn sifts(&mut self, off: u32) {
        self.anew |= core::mem::replace(&mut self.off, off) != off;
    }
    /// Whether the HUD in use has screens to part.
    pub fn parted(&mut self, parts: bool) {
        self.anew |= core::mem::replace(&mut self.parts, parts) != parts;
    }
    /// Whether it lists the jumper's options.
    pub fn options(&self) -> bool {
        self.page == OPTIONS
    }
    /// Whether its filter is on it: nothing there has more told of it.
    pub fn filters(&self) -> bool {
        self.page == FILTER
    }
    /// Whether it lists where one may go.
    pub fn places(&self) -> bool {
        self.page == NAVIGATION
    }
    /// What is in hand picked: marked on the glass from now on; or let go, if it was. An option: the next of what it may be. A type: ticked, or not.
    pub fn pick(&mut self) {
        if let Some(Of::Type(k)) = self.rows.get(self.sel).map(|r| r.of) {
            (self.off, self.sifted) = (sift::turned(self.off, k), true);
            return;
        }
        if let Some(Of::Option(k)) = self.rows.get(self.sel).map(|r| r.of) {
            self.opens = k == options::SHIP;
            let to = options::next(k, self.set[k]);
            (self.set[k], self.turned) = (to, Some((k, to)));
            return;
        }
        let Some(r) = self.rows.get(self.sel).filter(|r| self.goes(r)) else { return };
        (self.away, self.came) = (false, None);
        if self.picked == Some(r.of) {
            self.picked = None;
        } else {
            (self.picked, self.since, self.shut) = (Some(r.of), 0.0, true);
        }
        self.asks.push(Marks::Go(self.picked));
    }
    /// Whether one may go to it: not to the world whose air one flies in.
    fn goes(&self, r: &Row) -> bool {
        self.aloft || r.of != self.order_own()
    }
    /// The screen that tells of what is in hand called, or put away.
    pub fn told_more(&mut self) {
        self.details = !self.details;
    }
    /// Whether it is.
    pub fn details_on(&self) -> bool {
        self.details
    }
    /// How far that screen is out.
    pub fn detailed(&self) -> f64 {
        self.detailed
    }
    /// The mark of one's own that is in hand.
    pub fn marked_in_hand(&self) -> Option<u64> {
        if let Some(Of::Mark(n)) = self.rows.get(self.sel).map(|r| r.of) { Some(n) } else { None }
    }
    /// What does it pressed: whether it waits to know if it is held, as it does on a mark.
    pub fn begins(&mut self) -> bool {
        self.taking = self.marked_in_hand().map(|_| 0.0);
        self.taking.is_some()
    }
    /// It is let go: not held long enough to take the mark off, that is picked.
    pub fn ends(&mut self) {
        if self.taking.take().is_some() {
            self.pick();
        }
    }
    /// The list is not in hand any more: nothing of it is held.
    pub fn rests(&mut self) {
        self.taking = None;
    }
    /// How far it is held to take the mark in hand off, of all it takes.
    fn taken(&self) -> f64 {
        self.taking.map_or(0.0, |t| ((t - TAPPED) / (TAKES - TAPPED)).clamp(0.0, 1.0))
    }
    /// The mark in hand taken off, here and, asked, where it is kept; the row after it in hand.
    fn take_off(&mut self) {
        let Some(n) = self.marked_in_hand() else { return };
        self.marks.retain(|m| m.id != n);
        self.rows.remove(self.sel);
        self.sel = self.sel.min(self.rows.len().saturating_sub(1));
        self.top = self.top.min(self.rows.len().saturating_sub(SHOWN));
        self.picked = self.picked.filter(|p| *p != Of::Mark(n));
        self.asks.push(Marks::Off(n));
    }
    /// A frame so long later; `out`: it is out; `resting`: nothing formed (it was away). Whether it is to go by itself.
    pub fn step(&mut self, dt: f64, d: &Dial) -> bool {
        self.lit = eased(self.lit, self.sel as f64, dt, 0.045);
        self.top_at = eased(self.top_at, self.top as f64, dt, 0.06);
        self.since += dt;
        self.marked += dt;
        self.taking = self.taking.map(|t| t + dt);
        if self.taking.is_some_and(|t| t >= TAKES) {
            self.taking = None;
            self.take_off();
        }
        self.formed = (self.formed + dt / 0.45).min(1.0);
        self.detailed = gone(self.detailed, if self.details && !self.filters() { 1.0 } else { 0.0 }, dt, 0.25);
        for (age, nth) in self.ages.iter_mut().zip(NTH) {
            let on = nth > 0 && d.lit >= nth;
            *age = if !on {
                -1.0
            } else if *age < 0.0 {
                0.0
            } else {
                *age + dt
            };
        }
        self.open = eased(self.open, if d.open { 1.0 } else { 0.0 }, dt, 0.09);
        self.dial = *d;
        let gone = self.shut && self.since >= SHUT;
        self.shut &= !gone;
        gone
    }
    fn y(&self, i: f64) -> f64 {
        TOP + (i - self.top_at) * PITCH
    }
    /// What of it is there.
    pub fn at(&self, [x, y]: P2) -> Option<Spot> {
        let on = |k: &usize| (x - icon(*k)[0]).hypot(y - icon(*k)[1]) < 16.0;
        if let Some(k) = (0..PAGES.len()).find(on) {
            return Some(Spot::Page(k));
        }
        let i = ((y - TOP) / PITCH + self.top_at).round();
        let inside = y > TOP - 15.0 && y < TOP + SHOWN as f64 * PITCH - 15.0 && x > go_spine(y) - 12.0 && x < far_side(y) + 14.0;
        (inside && i >= 0.0 && (i as usize) < self.rows.len()).then_some(Spot::Row(i as usize))
    }
    /// How many rows it has, the name of the one in hand, whether it is seen in small whole: told to a test.
    pub fn told(&self) -> (usize, Option<&str>, bool) {
        (self.rows.len(), self.rows.get(self.sel).map(|r| r.name.as_str()), self.formed >= 1.0)
    }
    /// How a body of its world's system looks in small.
    pub(super) fn ball(&self, id: u32) -> Option<Ball> {
        self.known.get(id as usize).map(|k| k.ball)
    }
    /// What Enter does there, as the hints say it.
    pub fn does(&self) -> Option<&'static str> {
        if self.options() {
            return Some(if self.rows.get(self.sel).is_some_and(|r| r.of == Of::Option(options::SHIP)) { "Open it" } else { "Change it" });
        }
        let r = self.rows.get(self.sel).filter(|r| self.goes(r))?;
        if let Of::Type(k) = r.of {
            return Some(if sift::ticked(self.off, k) { "Leave it out" } else { "List it" });
        }
        Some(if self.picked == Some(r.of) { "No more going there" } else { "Go there" })
    }

    /// Its world's bodies known, once a world; what was picked on another world let go, its own marks taken up.
    pub fn of(&mut self, which: Which, bodies: &SystemBodies, places: &Places) {
        // (The land's are found a moment after its world is there.)
        self.anew |= core::mem::replace(&mut self.lands, places.told) != places.told;
        if self.of == Some(which) {
            return;
        }
        // (Another body of the same system, gone to past this one, still is; come to, it is let go.)
        let same = self.of.is_some_and(|w| w.seed == which.seed);
        self.picked = self.picked.filter(|p| same && matches!(p, Of::Body(id) if *id as usize != places.me));
        (self.of, self.anew, self.sel, self.top, self.me) = (Some(which), true, 0, 0, places.me as u32);
        self.known.clear();
        self.known.extend((0..bodies.bodies.len()).map(|i| about::known(bodies, &bodies.bodies[i], places.name_of(i as u32))));
        self.order = tree::order(bodies);
        self.rows.clear();
        self.rows.reserve(1 + MARKS + LANDS + self.order.len());
    }
    /// The world the jumper is by.
    fn order_own(&self) -> Of {
        Of::Body(self.me)
    }
    /// Whether a type is listed, or what is picked is of it: that always is, to be let go there.
    fn lists(&self, k: usize, of: Of) -> bool {
        sift::ticked(self.off, k) || self.picked == Some(of)
    }
    /// One's own marks, the latest first.
    fn own_marks(&mut self, deep: usize) {
        let (off, picked) = (self.off, self.picked);
        for m in self.marks.iter().rev().filter(|m| sift::ticked(off, sift::MARKS) || picked == Some(Of::Mark(m.id))) {
            self.rows.push(Row { of: Of::Mark(m.id), deep, kind: Kind::Mark, name: m.name, fact: m.fact, at: m.at, radius: 0.0, wide: MARKED });
        }
    }
    /// What is on the world the jumper is by: its Stargate, one's own marks, the nearest of its places.
    fn on_it(&mut self, n: &Near<'_>, deep: usize) {
        let h = n.here;
        if let Some(at) = h.gate.filter(|_| self.lists(sift::GATE, Of::Gate)) {
            self.rows.push(Row { of: Of::Gate, deep, kind: Kind::Gate, name: words("Stargate"), fact: Words::default(), at, radius: 0.0, wide: 0.0 });
        }
        self.own_marks(deep);
        let r = h.from.radius;
        let place = |k: usize| n.places.list[k].way.map(|v| v * (r + n.places.list[k].high));
        let ticked = |k: &usize| n.places.list[*k].there && self.lists(sift::of_sight(n.places.list[*k].kind), Of::Place(*k));
        let all = (0..n.places.list.len()).filter(ticked).map(|k| (length(h.from.way(place(k))), k));
        let few = sift::Few::of(all.clone().map(|(far, k)| (far, n.places.list[k].kind)));
        let each = few.each(LANDS);
        let (near, many) = sift::nearest::<LANDS>(all.filter(|(far, k)| few.holds(*far, n.places.list[*k].kind, each) || self.picked == Some(Of::Place(*k))));
        for (_, k) in &near[..many] {
            let q = &n.places.list[*k];
            let wide = (600.0 * q.size).clamp(PLACE[0], PLACE[1]);
            self.rows.push(Row { of: Of::Place(*k), deep, kind: Kind::Place, name: words(q.what), fact: q.fact, at: place(*k), radius: 0.0, wide });
        }
    }
    /// The filter's page: all at once, then each type there is in this system and on the world the jumper is by, how many of it.
    fn types(&mut self, n: &Near<'_>) {
        let mut many = [0; sift::TYPES];
        (many[sift::GATE], many[sift::MARKS]) = (usize::from(n.here.gate.is_some()), self.marks.len());
        self.known.iter().for_each(|k| many[sift::of_body(k.kind)] += 1);
        n.places.list.iter().filter(|p| p.there).for_each(|p| many[sift::of_sight(p.kind)] += 1);
        let row = |k: usize, (kind, name): (Kind, &str), many: usize| Row {
            of: Of::Type(k),
            deep: 0,
            kind,
            name: words(name),
            fact: Words::default(),
            at: [0.0; 3],
            radius: 0.0,
            wide: many as f64,
        };
        self.rows.push(row(sift::EVERY, (Kind::All, sift::EVERY_NAME), 0));
        self.rows.extend((0..sift::TYPES).filter(|k| many[*k] > 0).map(|k| row(k, sift::ALL[k], many[k])));
    }
    /// The list made, every body under what it goes round; the same in hand as before.
    fn make(&mut self, n: &Near<'_>) {
        let held = self.rows.get(self.sel).map(|r| r.of);
        self.rows.clear();
        let h = n.here;
        let own = h.bodies.first().and_then(|b| b.id);
        if self.filters() {
            self.types(n);
        }
        if self.options() {
            let row = |(k, o): (usize, &options::Choice)| Row {
                of: Of::Option(k),
                deep: usize::from(k == options::DIMS),
                kind: Kind::Gear,
                name: words(o.name),
                fact: words(o.fact),
                at: [0.0; 3],
                radius: 0.0,
                wide: 0.0,
            };
            let first = [Some(options::SHIP), self.parts.then_some(options::SCREENS)];
            self.rows.extend(first.into_iter().flatten().chain(0..options::SCREENS).map(|k| row((k, &options::ALL[k]))));
        }
        let mut under = sift::Under::default();
        for k in 0..if self.places() { self.order.len() } else { 0 } {
            let (id, deep) = self.order[k];
            let there = h.bodies.iter().find(|b| b.id == Some(id)).zip(self.known.get(id as usize)).filter(|(_, q)| self.lists(sift::of_body(q.kind), Of::Body(id)));
            let [deep, on_it] = under.next(deep, there.is_some());
            if let Some((b, q)) = there {
                self.rows.push(Row { of: Of::Body(id), deep, kind: q.kind, name: q.name, fact: q.fact, at: b.at, radius: b.radius, wide: 0.0 });
            }
            if Some(id) == own && self.close {
                self.on_it(n, on_it);
            }
        }
        let home = self.rows.iter().position(|r| r.of == Of::Gate).or_else(|| self.rows.iter().position(|r| own.is_some_and(|id| r.of == Of::Body(id)))).unwrap_or(0);
        let row = |p: Of| self.rows.iter().position(|r| r.of == p);
        self.sel = held.and_then(row).or(self.picked.and_then(row)).unwrap_or(home);
        if self.top == 0 || self.sel < self.top || self.sel >= self.top + SHOWN {
            self.in_sight();
            (self.lit, self.top_at) = (self.sel as f64, self.top as f64);
        }
        self.anew = false;
    }
    /// The gate, one's marks and the land's places: where each is from the planet's middle, its kind, whether it is picked.
    pub fn near(&self, n: &Near<'_>, out: &mut dyn FnMut(V3, Kind, bool)) {
        if let Some(gate) = n.here.gate {
            out(gate, Kind::Gate, self.picked == Some(Of::Gate));
        }
        for m in &self.marks {
            out(m.at, Kind::Mark, self.picked == Some(Of::Mark(m.id)));
        }
        for (k, q) in n.places.list.iter().enumerate().filter(|(_, q)| q.there) {
            out(q.way.map(|v| v * (n.here.from.radius + q.high)), Kind::Place, self.picked == Some(Of::Place(k)));
        }
    }
    /// What is picked, to be marked on the glass whether the list is out or not (`Places::target`): where, its radius, its name.
    pub fn picked(&self, n: &Near<'_>) -> Option<(V3, f64, Words)> {
        if self.picked == Some(Of::Gate) { n.here.gate.map(|g| (g, 0.0, words("Stargate"))) } else { self.target(n) }
    }
    /// Of what kind it is.
    pub fn kind(&self) -> Option<Kind> {
        match self.picked? {
            Of::Gate => Some(Kind::Gate),
            Of::Mark(_) => Some(Kind::Mark),
            Of::Place(_) | Of::Spot => Some(Kind::Place),
            Of::Body(id) => self.known.get(id as usize).map(|k| k.kind),
            Of::Option(_) | Of::Type(_) => None,
        }
    }
    /// What is picked let go once the jumper has come to it. (The gate has its own mark; a body's world, come to, has a list of its own.)
    pub fn comes(&mut self, n: &Near<'_>) {
        let (over, was) = (n.here.from.at.y, self.close);
        self.aloft = n.here.space;
        // (What is on its world comes into the list, or goes: not back and forth.)
        self.close = over < CLOSE * n.here.from.radius * if was { 1.1 } else { 1.0 };
        self.anew |= self.close != was;
        // (In that world's own air: come to.)
        if !self.aloft && self.picked == Some(self.order_own()) {
            self.picked = None;
        }
        let within = match self.picked {
            Some(Of::Mark(_) | Of::Spot) => COME[0],
            // (A cave's mouth is as small as a mark.)
            Some(Of::Place(k)) => COME[usize::from(n.places.list.get(k).is_none_or(|p| p.kind != Sight::Cave))],
            _ => return,
        };
        if let Some((at, ..)) = self.target(n) {
            self.come(at, length(n.here.from.way(at)), within);
        }
    }
    /// So far from what is picked now: let go within so far of it, once it has been twice as far, so that one picked beside it stays.
    fn come(&mut self, at: V3, far: f64, within: f64) {
        self.away |= far > 2.0 * within;
        if self.away && far < within {
            (self.picked, self.came, self.since, self.away) = (None, Some(at), 0.0, false);
            self.asks.push(Marks::Came);
        }
    }
    /// What is kept as the target, the gate too: which, where, its radius.
    pub fn aim(&self, n: &Near<'_>) -> Option<Aim> {
        let of = self.picked?;
        let (at, radius) = if of == Of::Gate { (n.here.gate?, 0.0) } else { self.target(n).map(|(at, radius, _)| (at, radius))? };
        Some(Aim { of, at, radius })
    }
    /// Where what is picked is now, from the planet's middle, its radius, its name; none for the gate, which has its own mark.
    fn target(&self, n: &Near<'_>) -> Option<(V3, f64, Words)> {
        match self.picked? {
            Of::Gate | Of::Option(_) | Of::Type(_) => None,
            Of::Spot => self.spot.map(|s| (s.at, 0.0, s.name)),
            Of::Mark(k) => self.marks.iter().find(|m| m.id == k).map(|m| (m.at, 0.0, m.name)),
            Of::Place(k) => n.places.list.get(k).map(|q| (q.way.map(|v| v * (n.here.from.radius + q.high)), 0.0, words(q.what))),
            Of::Body(id) => {
                let b = n.here.bodies.iter().find(|b| b.id == Some(id))?;
                Some((b.at, b.radius, self.known.get(id as usize)?.name))
            }
        }
    }
}
fn words(s: &str) -> Words {
    let mut w = Words::default();
    let _ = w.write_str(s);
    w
}
/// Where the icons over the list are, from the first.
fn icon(k: usize) -> P2 {
    // (The title's own width: it never changes.)
    [super::sheet::pillar_x(176.0) + 8.0 + super::hand::TAB + 40.0 + 30.0 * k as f64, 169.0]
}

#[cfg(test)]
pub(super) mod tests {
    use super::*;

    pub(super) fn with(many: usize) -> State {
        let row = |k: usize| Row { of: Of::Place(k), deep: 0, kind: Kind::Place, name: words("Lake"), fact: Words::default(), at: [0.0, 1.0, 0.0], radius: 0.0, wide: 1.0 };
        State { rows: (0..many).map(row).collect(), anew: false, ..State::default() }
    }
    /// The gear's page is the last; its rows are the jumper's options, changed there by what does it, and nothing is picked by it.
    #[test]
    fn the_gear_lists_the_jumper_s_options() {
        let mut s = with(3);
        (0..9).for_each(|_| s.aside(1));
        assert!(s.options());
        s.aside(-1);
        assert_eq!(s.page, FILTER);
        s.aside(1);
        s.rows = (0..options::MANY).map(|k| Row { of: Of::Option(k), ..s.rows[0] }).collect();
        s.sel = options::LIGHT;
        s.set[options::LIGHT] = 4;
        s.pick();
        assert_eq!((s.turned, s.picked, s.does()), (Some((options::LIGHT, 0)), None, Some("Change it")));
        assert_eq!(s.at(icon(2)), Some(Spot::Page(OPTIONS)));
    }
    /// A type picked on the filter's page is out of the list, or in it again, and its HUD is told; nothing is gone to by it, and the list is what is called next.
    #[test]
    fn the_filter_ticks_a_type() {
        let mut s = with(3);
        s.turned_to(FILTER);
        s.rows = [sift::EVERY, 3, 15].map(|k| Row { of: Of::Type(k), ..s.rows[0] }).into();
        s.on(1);
        assert_eq!(s.does(), Some("Leave it out"));
        s.pick();
        assert!(s.sifted && !sift::ticked(s.off, 3) && sift::ticked(s.off, 15) && s.does() == Some("List it"));
        assert!(!s.lists(3, Of::Body(4)) && s.lists(15, Of::Place(0)));
        s.picked = Some(Of::Body(4));
        assert!(s.lists(3, Of::Body(4)), "where one goes is always listed");
        s.picked = None;
        s.on(-1);
        s.pick();
        assert_eq!((s.off, s.picked, s.asks.len()), (0, None, 0));
        s.called();
        assert!(s.places());
    }
    /// Going down a list of sixty, the row in hand is always shown, with one more after it until the last; back up the same.
    #[test]
    fn the_row_in_hand_is_always_shown() {
        let mut s = with(60);
        for by in [1, -1] {
            for _ in 0..70 {
                s.on(by);
                assert!(s.sel >= s.top && s.sel < s.top + SHOWN, "{} from {}", s.sel, s.top);
                assert!(s.sel == 59 || s.sel + 1 < s.top + SHOWN, "{} from {}", s.sel, s.top);
                assert!(s.top + SHOWN <= 60);
            }
        }
        assert_eq!((s.sel, s.top), (0, 0));
    }
    /// A mark in hand: its key let go soon picks it; held, it is taken off and asked off its store, the row after it in hand; nothing else is.
    #[test]
    fn a_mark_is_taken_off_by_the_key_held() {
        let mut s = with(4);
        s.of = Some(Which::gate(3000));
        let marks = [1, 2].map(|k| Mark { id: k, at: [k as f64, 0.0, 0.0], name: words("Taiga"), fact: words("taiga") });
        s.marks_are([1, 1], marks.into_iter(), |_| true);
        (s.rows[1].of, s.rows[2].of) = (Of::Mark(1), Of::Mark(2));
        let d = Dial::default();
        assert!(!s.begins(), "the first row is no mark");
        s.on(1);
        assert!(s.begins());
        s.step(0.1, &d);
        s.ends();
        assert_eq!((s.picked, s.marks.len()), (Some(Of::Mark(1)), 2), "let go soon: picked");
        assert!(s.begins());
        (0..7).for_each(|_| {
            s.step(0.1, &d);
        });
        s.ends();
        assert_eq!((s.picked, s.marks.len(), s.rows.len(), s.marked_in_hand()), (None, 1, 3, Some(2)), "held: taken off, the next in hand");
        assert_eq!(s.asks, [Marks::Go(Some(Of::Mark(1))), Marks::Off(1)]);
        // (Another row taken in hand meanwhile: nothing is.)
        assert!(s.begins());
        s.on(-1);
        (0..9).for_each(|_| {
            s.step(0.1, &d);
        });
        assert_eq!(s.marks.len(), 1);
    }
    /// What is picked is let go as the jumper comes to it, and only once it has been away: one picked beside it stays.
    #[test]
    fn what_is_come_to_is_let_go() {
        let mut s = with(4);
        s.pick();
        let picked = s.picked;
        for far in [30.0, 100.0, 30.0] {
            s.come([0.0; 3], far, 60.0);
        }
        assert_eq!((s.picked, s.came), (picked, None), "never away from it");
        s.come([1.0, 0.0, 0.0], 130.0, 60.0);
        s.come([1.0, 0.0, 0.0], 61.0, 60.0);
        assert_eq!(s.picked, picked);
        s.come([1.0, 0.0, 0.0], 59.0, 60.0);
        assert_eq!((s.picked, s.came, s.since), (None, Some([1.0, 0.0, 0.0]), 0.0));
        // (Picked again there, it stays; and what was come to is told no more.)
        s.pick();
        s.come([1.0, 0.0, 0.0], 20.0, 60.0);
        assert_eq!((s.picked, s.came), (picked, None));
    }
    /// The wheel moves the list, not the row under the cursor: the row in hand goes with it.
    #[test]
    fn the_wheel_moves_the_list_under_the_cursor() {
        let mut s = with(20);
        s.hand(Spot::Row(3));
        s.scrolled(1);
        assert_eq!((s.top, s.sel), (1, 4));
        s.scrolled(-1);
        s.scrolled(-1);
        assert_eq!((s.top, s.sel), (0, 3));
        for _ in 0..40 {
            s.scrolled(1);
        }
        assert_eq!(s.top, 12);
    }
    /// A row picked goes by itself a little later, and only once; picked again, it is let go.
    #[test]
    fn the_list_goes_once_a_row_is_picked() {
        let mut s = with(5);
        s.on(2);
        s.pick();
        assert_eq!(s.picked, Some(Of::Place(2)));
        let goes: usize = (0..120).filter(|_| s.step(1.0 / 60.0, &Dial::default())).count();
        assert_eq!(goes, 1);
        s.pick();
        assert_eq!(s.picked, None);
        assert!((0..120).all(|_| !s.step(1.0 / 60.0, &Dial::default())));
    }
    /// The chevrons light one after another as the DHD locks them, the top one the seventh; the two at the gate's foot never.
    #[test]
    fn the_chevrons_light_as_they_are_locked() {
        let mut s = with(1);
        let lit = |s: &State| s.ages.iter().map(|a| u8::from(*a >= 0.0)).collect::<Vec<_>>();
        s.step(0.1, &Dial { lit: 3, ..Dial::default() });
        assert_eq!(lit(&s), [0, 1, 1, 1, 0, 0, 0, 0, 0]);
        s.step(0.1, &Dial { lit: 7, ..Dial::default() });
        assert_eq!(lit(&s), [1, 1, 1, 1, 0, 0, 1, 1, 1]);
        assert!(s.ages[1] > s.ages[0]);
        s.step(0.1, &Dial::default());
        assert_eq!(lit(&s), [0; 9]);
    }
    /// A place of the sheet by its row or its icon; none past the list's foot.
    #[test]
    fn a_place_of_it_is_its_row() {
        let s = with(3);
        assert_eq!(s.at([go_spine(TOP + PITCH) + 40.0, TOP + PITCH]), Some(Spot::Row(1)));
        assert_eq!(s.at([go_spine(TOP + 4.0 * PITCH) + 40.0, TOP + 4.0 * PITCH]), None);
        assert_eq!([0, 1, 2, 3].map(|k| s.at(icon(k))), [Some(Spot::Page(0)), Some(Spot::Page(FILTER)), Some(Spot::Page(OPTIONS)), None]);
    }
}
